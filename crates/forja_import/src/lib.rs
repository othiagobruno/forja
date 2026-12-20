//! Traz modelos 3D para o projeto: FBX (inclusive o fluxo do Mixamo), OBJ com .mtl e STL viram um .glb,
//! o unico formato que o jogo le. Com o Blender instalado, .blend, .dae, .3ds e .ply passam por ele.
//! So no computador (CLI e editor): o player do celular nao depende disto.
pub mod animate;
pub mod gltf;
mod fbx;
pub mod sculpt;

use serde::Serialize;
use std::{path::{Path, PathBuf}, time::Instant};

/// Que tipo de arquivo e, pela extensao.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind { Gltf, Fbx, Obj, Stl, Blender(String) }
pub const BLENDER_EXTS: [&str; 4] = ["blend", "dae", "3ds", "ply"];
pub fn kind(p: &Path) -> Option<Kind> {
    let e = p.extension()?.to_str()?.to_ascii_lowercase();
    Some(match e.as_str() {
        "glb" | "gltf" => Kind::Gltf,
        "fbx" => Kind::Fbx,
        "obj" => Kind::Obj,
        "stl" => Kind::Stl,
        x if BLENDER_EXTS.contains(&x) => Kind::Blender(x.into()),
        _ => return None,
    })
}

/// Personagem do Mixamo ("With Skin") e as animacoes dele ("Without Skin").
#[derive(Clone, Debug, PartialEq)]
pub struct Group { pub skin: PathBuf, pub clips: Vec<PathBuf> }
/// Reconhece um personagem com malha e varias animacoes do mesmo esqueleto (ossos mixamorig ou nomes iguais).
/// None quando nao ha exatamente um arquivo com malha ou quando os esqueletos nao batem.
pub fn mixamo_group(paths: &[PathBuf]) -> Option<Group> {
    let fbx: Vec<&PathBuf> = paths.iter().filter(|p| kind(p) == Some(Kind::Fbx)).collect();
    if fbx.len() < 2 || fbx.len() != paths.len() { return None; }
    let mut skin = None;
    let mut bones: Vec<std::collections::BTreeSet<String>> = vec![];
    for p in &fbx {
        let s = fbx::load(p, true).ok()?;
        let names = s.nodes.iter().filter(|n| n.bone.is_some()).map(|n| fbx::bone_key(&n.element.name).to_string()).collect();
        if s.meshes.iter().any(|m| !m.skin_deformers.is_empty()) && skin.replace((*p).clone()).is_some() { return None; }
        bones.push(names);
    }
    // Todos com pelo menos metade dos ossos em comum com o primeiro.
    let first = bones.first()?;
    if bones.iter().any(|b| b.intersection(first).count() * 2 < first.len().max(1)) { return None; }
    let skin = skin?;
    Some(Group { clips: fbx.into_iter().filter(|p| **p != skin).cloned().collect(), skin })
}

#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Varios arquivos: o que tem malha e o personagem, os outros viram animacoes dele (Mixamo)
    pub merge_animations: bool,
    /// Prende no lugar as animacoes que andam sozinhas (root motion): o quadril so sobe e desce
    pub in_place: bool,
    /// Escala extra. Sem isto, a unidade do arquivo vira metro sozinha (o Mixamo vem em centimetros)
    pub scale: Option<f32>,
    /// Meia volta para olhar para -Z, a frente do Forja. Sem isto: so quem tem esqueleto (personagem do Mixamo olha para +Z)
    pub turn_around: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub glb: PathBuf,
    pub meshes: usize,
    pub bones: usize,
    /// Nome e segundos de cada animacao, na ordem do arquivo. O nome e o que play_animation recebe
    pub clips: Vec<(String, f32)>,
    /// Largura, altura e profundidade em metros
    pub size: [f32; 3],
    pub bytes: u64,
    /// Animacoes que andam sozinhas e quantos metros (prenda com in_place)
    pub root_motion: Vec<(String, f32)>,
    /// Recebeu meia volta para olhar para -Z
    pub turned: bool,
    /// Unidade do arquivo de origem em metros (0,01 = centimetros, como no Mixamo); None = o formato nao diz
    pub source_unit_m: Option<f32>,
    pub warnings: Vec<String>,
    pub ms: u64,
}

/// Converte e grava `out` (.glb). Um arquivo, ou varios com `merge_animations`.
pub fn to_glb(inputs: &[PathBuf], out: &Path, opt: &Options) -> Result<Report, String> { to_glb_with(inputs, out, opt, &|_, _| {}) }

/// O mesmo, avisando o andamento (0 a 1 e o que esta fazendo) para mostrar na tela.
pub fn to_glb_with(inputs: &[PathBuf], out: &Path, opt: &Options, progress: &dyn Fn(f32, &str)) -> Result<Report, String> {
    let start = Instant::now();
    let Some(first) = inputs.first() else { return Err("nenhum arquivo para importar".into()) };
    for p in inputs { if !p.is_file() { return Err(format!("{} nao existe", p.display())); } }
    if inputs.len() > 1 && !opt.merge_animations {
        return Err("varios arquivos so viram um modelo juntando as animacoes (merge_animations); para modelos separados, importe um de cada vez".into());
    }
    let n = inputs.len() as f32;
    let mut warnings = vec![];
    let mut source_unit_m = None;
    let mut model = match kind(first) {
        None => return Err(format!("{}: formato nao suportado; use glb, gltf, fbx, obj ou stl (com o Blender instalado: {})", first.display(), BLENDER_EXTS.join(", "))),
        Some(Kind::Gltf) if inputs.len() == 1 => return copy_gltf(first, out, start),
        Some(Kind::Blender(ext)) if inputs.len() == 1 => return blender(first, &ext, out, start),
        Some(Kind::Stl) if inputs.len() == 1 => { progress(0.1, "lendo o STL"); stl(first, &mut warnings)? }
        Some(Kind::Fbx | Kind::Obj) => {
            // O personagem e o primeiro com malha; sem malha em nenhum, o primeiro.
            let mut base = 0;
            if inputs.len() > 1 {
                if inputs.iter().any(|p| kind(p) != Some(Kind::Fbx)) { return Err("para juntar animacoes, todos os arquivos precisam ser .fbx".into()); }
                base = inputs.iter().position(|p| fbx::load(p, true).is_ok_and(|s| !s.meshes.is_empty())).unwrap_or(0);
            }
            progress(0.05, &format!("lendo {}", name(&inputs[base])));
            let scene = fbx::load(&inputs[base], true)?;
            if kind(&inputs[base]) == Some(Kind::Fbx) { source_unit_m = Some(scene.settings.original_unit_meters as f32); }
            let r = fbx::read(&scene, &inputs[base]);
            warnings.extend(r.warnings);
            let mut model = r.model;
            for (i, p) in inputs.iter().enumerate().filter(|(i, _)| *i != base) {
                progress(0.1 + 0.7 * i as f32 / n, &format!("lendo a animacao {}", name(p)));
                let s = fbx::load(p, false)?;
                let clips = fbx::clips_onto(&s, &model, p, &mut warnings)?;
                if clips.is_empty() { warnings.push(format!("{} nao tem animacao", name(p))); }
                model.clips.extend(clips);
            }
            model
        }
        Some(_) => return Err("so arquivos .fbx podem ser juntados como animacoes".into()),
    };
    if model.meshes.is_empty() { warnings.push("o arquivo nao tem malha: o modelo fica invisivel".into()); }
    // Nomes repetidos ganham um numero; o jogo toca a animacao pelo nome.
    let mut seen: Vec<String> = vec![];
    for c in &mut model.clips {
        let base = c.name.clone();
        let mut k = 2;
        while seen.contains(&c.name) { c.name = format!("{base} {k}"); k += 1; }
        seen.push(c.name.clone());
    }
    let mut root_motion = vec![];
    if let Some(h) = fbx::hips(&model) {
        let rest = model.nodes[h].t;
        for c in &mut model.clips {
            let d = fbx::travel(c, h);
            if d < 0.3 { continue; }
            if opt.in_place { fbx::pin(c, h, rest); } else { root_motion.push((c.name.clone(), round(d))); }
        }
    }
    if !root_motion.is_empty() {
        let list: Vec<String> = root_motion.iter().map(|(c, d)| format!("'{c}' ({} m)", d.to_string().replace('.', ","))).collect();
        warnings.push(format!("animacoes que andam sozinhas: {}. O personagem sai do lugar ao tocar; para mover pelo script, importe com in_place", list.join(", ")));
    }
    if let Some(k) = opt.scale { model.scale(k); }
    let turned = opt.turn_around.unwrap_or(!model.skins.is_empty() || fbx::hips(&model).is_some());
    if turned { model.turn_around(); }
    progress(0.9, "gravando o .glb");
    let bytes = gltf::write(&model);
    write(out, &bytes)?;
    let size = model.size().map(round);
    // Personagem com esqueleto fora da altura de gente: fica registrado, para conferir se e o modelo ou a escala.
    if !model.skins.is_empty() && !(1.4..=2.1).contains(&size[1]) {
        let unit = source_unit_m.map(|u| format!(" (arquivo em {})", if (u - 0.01).abs() < 1e-6 { "centimetros".to_string() } else if (u - 1.0).abs() < 1e-6 { "metros".into() } else { format!("unidades de {u} m") })).unwrap_or_default();
        warnings.push(format!("personagem com {} m de altura{unit}; gente do Mixamo costuma ter 1,7 a 1,9 m. Se nao for o tamanho do modelo, use scale", size[1].to_string().replace('.', ",")));
    }
    if size.iter().any(|s| *s > 50.0) { warnings.push(format!("o modelo tem {} m; se ficou grande demais, use scale (0,01 para centimetros, 0,001 para milimetros)", size.iter().fold(0.0f32, |a, b| a.max(*b)))); }
    progress(1.0, "pronto");
    Ok(Report {
        glb: out.into(), meshes: model.meshes.len(), bones: model.skins.iter().map(|s| s.joints.len()).max().unwrap_or(0),
        clips: model.clips.iter().map(|c| (c.name.clone(), round(c.secs()))).collect(), size, bytes: bytes.len() as u64,
        root_motion, turned, source_unit_m, warnings, ms: start.elapsed().as_millis() as u64,
    })
}
fn round(v: f32) -> f32 { (v * 100.0).round() / 100.0 }
fn name(p: &Path) -> String { p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default() }
fn write(out: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(d) = out.parent() && !d.as_os_str().is_empty() { std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?; }
    std::fs::write(out, bytes).map_err(|e| format!("{}: {e}", out.display()))
}

/// .glb ou .gltf ja prontos: so copia (o .gltf precisa dos arquivos dele ao lado).
fn copy_gltf(p: &Path, out: &Path, start: Instant) -> Result<Report, String> {
    let mut warnings = vec![];
    if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("gltf")) { warnings.push("um .gltf usa arquivos ao lado dele (.bin, imagens); copie-os junto ou exporte .glb".into()); }
    if p != out { let b = std::fs::read(p).map_err(|e| e.to_string())?; write(out, &b)?; }
    let index = glb_index(out);
    let clips = index.as_ref().and_then(|j| j["animations"].as_array().cloned()).unwrap_or_default().iter().enumerate()
        .map(|(i, a)| (a["name"].as_str().map_or_else(|| i.to_string(), Into::into), 0.0)).collect();
    let count = |k: &str| index.as_ref().and_then(|j| j[k].as_array().map(Vec::len)).unwrap_or(0);
    Ok(Report { glb: out.into(), meshes: count("meshes"), bones: 0, clips, size: [0.0; 3], bytes: std::fs::metadata(out).map(|m| m.len()).unwrap_or(0), root_motion: vec![], turned: false, source_unit_m: None, warnings, ms: start.elapsed().as_millis() as u64 })
}
/// Indice JSON de um .glb.
pub fn glb_index(p: &Path) -> Option<serde_json::Value> {
    let b = std::fs::read(p).ok()?;
    if b.get(..4)? != b"glTF" { return serde_json::from_slice(&b).ok(); }
    let n = u32::from_le_bytes(b.get(12..16)?.try_into().ok()?) as usize;
    serde_json::from_slice(b.get(20..20 + n)?).ok()
}

/// STL: so triangulos, sem cor. Vem quase sempre com Z para cima (impressao 3D): vira Y para cima.
fn stl(p: &Path, warnings: &mut Vec<String>) -> Result<gltf::Model, String> {
    let mut f = std::fs::File::open(p).map_err(|e| e.to_string())?;
    let mesh = stl_io::read_stl(&mut f).map_err(|e| format!("{} nao abriu: {e}", name(p)))?;
    let up = |v: [f32; 3]| [v[0], v[2], -v[1]];
    let mut prim = gltf::Prim { mat: Some(0), ..Default::default() };
    for t in &mesh.faces {
        let [a, b, c] = t.vertices.map(|i| up(mesh.vertices[i].0));
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let n = if len > 0.0 { n.map(|x| x / len) } else { [0.0, 1.0, 0.0] };
        for x in [a, b, c] { prim.idx.push(prim.pos.len() as u32); prim.pos.push(x); prim.nrm.push(n); }
    }
    if prim.idx.is_empty() { return Err(format!("{} nao tem triangulos", name(p))); }
    warnings.push("STL nao tem cor nem unidade: ficou cinza, em metros e com Z virado para cima".into());
    let mut m = gltf::Model::default();
    m.materials.push(gltf::Material { name: "stl".into(), color: [0.75, 0.75, 0.78, 1.0], metallic: 0.0, roughness: 0.6, texture: None, double_sided: false });
    m.meshes.push(gltf::Mesh { name: name(p), prims: vec![prim] });
    let mut node = gltf::Node::new(&p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), None);
    node.mesh = Some(0);
    m.nodes.push(node);
    Ok(m)
}

/// O Blender instalado: FORJA_BLENDER, `blender` no PATH ou o app do macOS.
pub fn blender_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("FORJA_BLENDER").map(PathBuf::from) && p.is_file() { return Some(p); }
    let path = std::env::var_os("PATH").unwrap_or_default();
    let exe = if cfg!(windows) { "blender.exe" } else { "blender" };
    std::env::split_paths(&path).map(|d| d.join(exe)).chain([PathBuf::from("/Applications/Blender.app/Contents/MacOS/Blender")]).find(|p| p.is_file())
}
/// Pede ao Blender, sem janela, para abrir o arquivo e exportar .glb.
fn blender(p: &Path, ext: &str, out: &Path, start: Instant) -> Result<Report, String> {
    let Some(bin) = blender_path() else {
        return Err(format!("{}: .{ext} precisa do Blender instalado (gratuito, blender.org). Sem ele: abra o arquivo no seu programa 3D e exporte como glTF 2.0 (.glb), FBX ou OBJ, e traga esse arquivo.", name(p)));
    };
    let target = out.with_extension("glb");
    let quote = |s: &Path| format!("{:?}", s.to_string_lossy());
    let open = match ext {
        "blend" => String::new(),
        "dae" => format!("bpy.ops.wm.collada_import(filepath={})", quote(p)),
        "ply" => format!("bpy.ops.wm.ply_import(filepath={})", quote(p)),
        _ => format!("bpy.ops.import_scene.max3ds(filepath={})", quote(p)),
    };
    let script = format!("import bpy\n{}{open}\nbpy.ops.export_scene.gltf(filepath={}, export_format='GLB')\n",
        if ext == "blend" { "" } else { "bpy.ops.wm.read_factory_settings(use_empty=True)\n" }, quote(&target));
    let mut cmd = std::process::Command::new(bin);
    cmd.arg("-b");
    if ext == "blend" { cmd.arg(p); }
    let o = cmd.args(["--python-exit-code", "1", "--python-expr", &script]).output().map_err(|e| format!("o Blender nao abriu: {e}"))?;
    if !o.status.success() || !target.is_file() {
        let err = String::from_utf8_lossy(&o.stderr);
        let last = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("sem mensagem");
        return Err(format!("o Blender nao converteu {}: {last}. Tente exportar como .glb pelo proprio Blender.", name(p)));
    }
    copy_gltf(&target, &target, start)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("forja-import-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    #[test]
    fn kinds_by_extension() {
        assert_eq!(kind(Path::new("a/Heroi.FBX")), Some(Kind::Fbx));
        assert_eq!(kind(Path::new("x.blend")), Some(Kind::Blender("blend".into())));
        assert_eq!(kind(Path::new("x.png")), None);
    }
    #[test]
    fn obj_with_mtl_becomes_glb() {
        let d = tmp("obj");
        std::fs::write(d.join("caixa.mtl"), "newmtl vermelho\nKd 1 0 0\n").unwrap();
        std::fs::write(d.join("caixa.obj"), "mtllib caixa.mtl\nv 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nusemtl vermelho\nf 1 2 3 4\n").unwrap();
        let r = to_glb(&[d.join("caixa.obj")], &d.join("out/caixa.glb"), &Options::default()).unwrap();
        let j = glb_index(&r.glb).unwrap();
        assert_eq!(r.meshes, 1);
        assert_eq!(j["materials"][0]["pbrMetallicRoughness"]["baseColorFactor"], serde_json::json!([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(j["accessors"][j["meshes"][0]["primitives"][0]["indices"].as_u64().unwrap() as usize]["count"], 6, "quadrado = 2 triangulos");
        assert!((r.size[0] - 1.0).abs() < 1e-3 && (r.size[1] - 1.0).abs() < 1e-3, "{:?}", r.size);
    }
    #[test]
    fn stl_turns_z_up_into_y_up() {
        let d = tmp("stl");
        std::fs::write(d.join("peca.stl"), "solid p\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 2 0 0\nvertex 0 0 3\nendloop\nendfacet\nendsolid p\n").unwrap();
        let r = to_glb(&[d.join("peca.stl")], &d.join("peca.glb"), &Options { scale: Some(0.5), ..Default::default() }).unwrap();
        assert_eq!(r.size, [1.0, 1.5, 0.0], "z de 3 vira y de 3, vezes 0,5");
        assert!(r.warnings.iter().any(|w| w.contains("Z virado")));
    }
    #[test]
    fn clear_errors() {
        let d = tmp("erros");
        std::fs::write(d.join("a.blend"), b"x").unwrap();
        std::fs::write(d.join("a.xyz"), b"x").unwrap();
        if blender_path().is_none() { assert!(to_glb(&[d.join("a.blend")], &d.join("a.glb"), &Options::default()).unwrap_err().contains("precisa do Blender instalado")); }
        assert!(to_glb(&[d.join("a.xyz")], &d.join("a.glb"), &Options::default()).unwrap_err().contains("formato nao suportado"));
        assert!(to_glb(&[d.join("a.xyz"), d.join("a.blend")], &d.join("a.glb"), &Options::default()).unwrap_err().contains("merge_animations"));
        assert!(to_glb(&[d.join("nada.fbx")], &d.join("a.glb"), &Options::default()).unwrap_err().contains("nao existe"));
    }
}
