//! FBX e OBJ (com .mtl) pela ufbx: malha, material, textura, esqueleto e animacao, ja em metros e Y para cima.
use crate::gltf::{self, Channel, Clip, Image, Material, Mesh, Model, Node, Path as P, Prim, Skin};
use std::{collections::HashMap, path::Path};

/// Cena lida do arquivo, ja convertida para o jeito do glTF.
pub fn load(path: &Path, geometry: bool) -> Result<ufbx::SceneRoot, String> {
    let name = path.to_str().ok_or("caminho com caracteres invalidos")?;
    let opts = ufbx::LoadOpts {
        target_axes: ufbx::CoordinateAxes::right_handed_y_up(),
        target_unit_meters: 1.0,
        space_conversion: ufbx::SpaceConversion::ModifyGeometry,
        geometry_transform_handling: ufbx::GeometryTransformHandling::ModifyGeometry,
        generate_missing_normals: true,
        // O .mtl do OBJ e as texturas fora do arquivo.
        load_external_files: geometry,
        ignore_missing_external_files: true,
        ignore_geometry: !geometry,
        ignore_embedded: !geometry,
        ..Default::default()
    };
    ufbx::load_file(name, opts).map_err(|e| format!("{} nao abriu: {}", file(path), &*e.description))
}
fn file(p: &Path) -> String { p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default() }

/// Nome do osso sem o prefixo do programa: "mixamorig:Hips" e "mixamorig1:Hips" viram "Hips".
pub fn bone_key(name: &str) -> &str { name.rsplit(':').next().unwrap_or(name) }

fn v3(v: ufbx::Vec3) -> [f32; 3] { [v.x as f32, v.y as f32, v.z as f32] }
fn q4(q: ufbx::Quat) -> [f32; 4] { [q.x as f32, q.y as f32, q.z as f32, q.w as f32] }
fn mat(m: &ufbx::Matrix) -> [f32; 16] {
    [m.m00, m.m10, m.m20, 0.0, m.m01, m.m11, m.m21, 0.0, m.m02, m.m12, m.m22, 0.0, m.m03, m.m13, m.m23, 1.0].map(|x| x as f32)
}

/// Resultado de ler um arquivo: o modelo e, para cada no da ufbx (typed_id), o no do modelo.
pub struct Read { pub model: Model, pub warnings: Vec<String> }

/// Malhas, materiais, esqueleto e as animacoes do proprio arquivo.
pub fn read(scene: &ufbx::Scene, path: &Path) -> Read {
    let mut m = Model::default();
    let mut warnings = vec![];
    let mut map: Vec<Option<usize>> = vec![None; scene.nodes.len()];
    let mut src: Vec<&ufbx::Node> = vec![];
    // Pais antes dos filhos, como o glTF pede.
    let mut todo: Vec<(&ufbx::Node, Option<usize>)> = scene.root_node.children.iter().rev().map(|c| (&**c, None)).collect();
    while let Some((n, parent)) = todo.pop() {
        let i = m.nodes.len();
        let lt = &n.local_transform;
        let mut node = Node::new(&n.element.name, parent);
        (node.t, node.r, node.s) = (v3(lt.translation), q4(lt.rotation), v3(lt.scale));
        m.nodes.push(node);
        src.push(n);
        map[n.element.typed_id as usize] = Some(i);
        todo.extend(n.children.iter().rev().map(|c| (&**c, Some(i))));
    }
    let dir = path.parent().unwrap_or(Path::new("."));
    // Material, imagem e esqueleto ja convertidos, pelo typed_id da ufbx.
    let mut mats: HashMap<u32, usize> = HashMap::new();
    let mut imgs: HashMap<u32, Option<usize>> = HashMap::new();
    let mut skins: HashMap<u32, usize> = HashMap::new();
    for (i, n) in src.iter().enumerate() {
        let Some(mesh) = &n.mesh else { continue };
        let skin = mesh.skin_deformers.first();
        if let Some(s) = skin {
            let k = *skins.entry(s.element.typed_id).or_insert_with(|| {
                let joints = s.clusters.iter().map(|c| c.bone_node.as_ref().and_then(|b| map[b.element.typed_id as usize]).unwrap_or(i)).collect();
                let ibm = s.clusters.iter().map(|c| mat(&c.geometry_to_bone)).collect();
                m.skins.push(Skin { joints, ibm, root: None });
                m.skins.len() - 1
            });
            m.nodes[i].skin = Some(k);
        }
        let mut out = Mesh { name: mesh.element.name.to_string(), prims: vec![] };
        let mut tri = vec![0u32; mesh.max_face_triangles * 3];
        let slots = if n.materials.is_empty() { &mesh.materials } else { &n.materials };
        for part in mesh.material_parts.iter() {
            if part.num_triangles == 0 { continue; }
            let mut p = Prim::default();
            let mut seen: HashMap<[u32; 9], u32> = HashMap::new();
            for &f in part.face_indices.iter() {
                let face = mesh.faces[f as usize];
                let count = ufbx::triangulate_face(&mut tri, mesh, face) as usize;
                for t in 0..count {
                    let mut c = [tri[t * 3], tri[t * 3 + 1], tri[t * 3 + 2]];
                    if mesh.reversed_winding { c.swap(1, 2); }
                    for ix in c.map(|x| x as usize) {
                        let pos = v3(mesh.vertex_position[ix]);
                        let nrm = if mesh.vertex_normal.exists { v3(mesh.vertex_normal[ix]) } else { [0.0, 1.0, 0.0] };
                        let uv = if mesh.vertex_uv.exists { let u = mesh.vertex_uv[ix]; [u.x as f32, 1.0 - u.y as f32] } else { [0.0; 2] };
                        let vert = mesh.vertex_indices[ix];
                        let key = [pos[0].to_bits(), pos[1].to_bits(), pos[2].to_bits(), nrm[0].to_bits(), nrm[1].to_bits(), nrm[2].to_bits(), uv[0].to_bits(), uv[1].to_bits(), vert];
                        let next = p.pos.len() as u32;
                        let id = *seen.entry(key).or_insert_with(|| {
                            p.pos.push(pos);
                            p.nrm.push(nrm);
                            if mesh.vertex_uv.exists { p.uv.push(uv); }
                            if let Some(s) = skin { let (j, w) = weights(s, vert as usize); p.joints.push(j); p.weights.push(w); }
                            next
                        });
                        p.idx.push(id);
                    }
                }
            }
            if let Some(mt) = slots.get(part.index as usize) {
                p.mat = Some(*mats.entry(mt.element.typed_id).or_insert_with(|| material(mt, &mut m, &mut imgs, dir, &mut warnings)));
            }
            out.prims.push(p);
        }
        if out.prims.is_empty() { continue; }
        m.meshes.push(out);
        m.nodes[i].mesh = Some(m.meshes.len() - 1);
    }
    let stem = path.file_stem().map(|s| s.to_string_lossy().trim().to_string()).unwrap_or_default();
    m.clips = clips(scene, &map, &stem, &mut warnings);
    Read { model: m, warnings }
}

/// Os 4 ossos que mais puxam o vertice, com pesos que somam 1.
fn weights(s: &ufbx::SkinDeformer, v: usize) -> ([u16; 4], [f32; 4]) {
    let Some(sv) = s.vertices.get(v) else { return ([0; 4], [1.0, 0.0, 0.0, 0.0]) };
    let all: &[ufbx::SkinWeight] = &s.weights;
    let mut w: Vec<(u32, f32)> = all[sv.weight_begin as usize..][..sv.num_weights as usize].iter().map(|x| (x.cluster_index, x.weight as f32)).collect();
    w.sort_by(|a, b| b.1.total_cmp(&a.1));
    w.truncate(4);
    let sum: f32 = w.iter().map(|x| x.1).sum();
    if sum <= 0.0 { return ([0; 4], [1.0, 0.0, 0.0, 0.0]); }
    let (mut j, mut k) = ([0u16; 4], [0f32; 4]);
    for (n, (c, x)) in w.into_iter().enumerate() { (j[n], k[n]) = (c as u16, x / sum); }
    (j, k)
}

fn material(mt: &ufbx::Material, m: &mut Model, imgs: &mut HashMap<u32, Option<usize>>, dir: &Path, warnings: &mut Vec<String>) -> usize {
    let pbr = &mt.pbr;
    let base = &pbr.base_color;
    let f = if pbr.base_factor.has_value { pbr.base_factor.value_vec4.x as f32 } else { 1.0 };
    // Sem cor PBR, vale a cor difusa classica (Kd do .mtl, Diffuse do FBX).
    let base = if base.has_value { base } else { &mt.fbx.diffuse_color };
    let color = if base.has_value { [base.value_vec4.x as f32 * f, base.value_vec4.y as f32 * f, base.value_vec4.z as f32 * f, 1.0] } else { [0.8, 0.8, 0.8, 1.0] };
    let tex = base.texture.as_ref().or(mt.fbx.diffuse_color.texture.as_ref());
    let texture = tex.and_then(|t| *imgs.entry(t.element.typed_id).or_insert_with(|| {
        let bytes = if !t.content.is_empty() { Some(t.content.to_vec()) } else {
            let names = [t.absolute_filename.to_string(), dir.join(&*t.relative_filename).to_string_lossy().into_owned(),
                Path::new(&*t.filename).file_name().map(|f| dir.join(f).to_string_lossy().into_owned()).unwrap_or_default()];
            names.iter().filter(|n| !n.is_empty()).find_map(|n| std::fs::read(n).ok())
        };
        let name = Path::new(&*t.filename).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| t.element.name.to_string());
        match bytes {
            None => { warnings.push(format!("textura '{name}' nao foi achada; ponha o arquivo ao lado do modelo")); None }
            Some(b) => match gltf::mime(&b) {
                Some(mime) => { m.images.push(Image { bytes: b, mime }); Some(m.images.len() - 1) }
                None => { warnings.push(format!("textura '{name}' nao e PNG nem JPEG; converta para PNG")); None }
            },
        }
    }));
    let val = |x: &ufbx::MaterialMap, d: f32| if x.has_value { (x.value_vec4.x as f32).clamp(0.0, 1.0) } else { d };
    m.materials.push(Material { name: mt.element.name.to_string(), color, metallic: val(&pbr.metalness, 0.0), roughness: val(&pbr.roughness, 0.8), texture, double_sided: false });
    m.materials.len() - 1
}

/// Animacoes assadas a 30 quadros por segundo. `map` leva o no da ufbx (typed_id) ao no do modelo.
pub fn clips(scene: &ufbx::Scene, map: &[Option<usize>], stem: &str, warnings: &mut Vec<String>) -> Vec<Clip> {
    let mut out: Vec<Clip> = vec![];
    for stack in scene.anim_stacks.iter() {
        let opts = ufbx::BakeOpts { resample_rate: 30.0, trim_start_time: true, key_reduction_enabled: true, ..Default::default() };
        let baked = match ufbx::bake_anim(scene, &stack.anim, opts) {
            Ok(b) => b,
            Err(e) => { warnings.push(format!("animacao '{}' nao foi lida: {}", &*stack.element.name, &*e.description)); continue; }
        };
        let mut channels = vec![];
        for bn in baked.nodes.iter() {
            let Some(Some(node)) = map.get(bn.typed_id as usize) else { continue };
            let keys = |path: P, times: Vec<f32>, values: Vec<f32>| Channel { node: *node, path, times, values };
            channels.push(keys(P::T, bn.translation_keys.iter().map(|k| k.time as f32).collect(), bn.translation_keys.iter().flat_map(|k| v3(k.value)).collect()));
            channels.push(keys(P::R, bn.rotation_keys.iter().map(|k| k.time as f32).collect(), bn.rotation_keys.iter().flat_map(|k| q4(k.value)).collect()));
            channels.push(keys(P::S, bn.scale_keys.iter().map(|k| k.time as f32).collect(), bn.scale_keys.iter().flat_map(|k| v3(k.value)).collect()));
        }
        channels.retain(|c| !c.times.is_empty());
        if channels.is_empty() { continue; }
        let clip = Clip { name: stack.element.name.to_string(), channels };
        // Um quadro so e a pose parada (a pose T do Mixamo), nao uma animacao.
        if clip.secs() < 0.05 { warnings.push(format!("{stem}: '{}' tem um quadro so (pose parada) e ficou de fora", clip.name)); continue; }
        out.push(clip);
    }
    // Uma animacao so leva o nome do arquivo (correr.fbx -> "correr"); o Mixamo chama todas de "mixamo.com".
    if out.len() == 1 { out[0].name = stem.to_string(); }
    out
}

/// Animacoes de um arquivo so de animacao (Mixamo "Without Skin") no esqueleto do personagem, pelo nome dos ossos.
pub fn clips_onto(scene: &ufbx::Scene, target: &Model, path: &Path, warnings: &mut Vec<String>) -> Result<Vec<Clip>, String> {
    let by_name: HashMap<&str, usize> = target.nodes.iter().enumerate().map(|(i, n)| (bone_key(&n.name), i)).collect();
    let map: Vec<Option<usize>> = scene.nodes.iter().map(|n| by_name.get(bone_key(&n.element.name)).copied()).collect();
    let bones = scene.nodes.iter().filter(|n| n.bone.is_some()).count();
    let hit = scene.nodes.iter().filter(|n| n.bone.is_some() && by_name.contains_key(bone_key(&n.element.name))).count();
    if hit == 0 { return Err(format!("{}: nenhum osso tem o mesmo nome dos ossos do personagem; baixe as animacoes do mesmo esqueleto (Mixamo)", file(path))); }
    if hit < bones { warnings.push(format!("{}: {} de {bones} ossos nao existem no personagem e ficam parados", file(path), bones - hit)); }
    let stem = path.file_stem().map(|s| s.to_string_lossy().trim().to_string()).unwrap_or_default();
    Ok(clips(scene, &map, &stem, warnings))
}

/// O osso que anda pelo mundo: "Hips" do Mixamo ou, sem ele, o osso mais alto com animacao de posicao.
pub fn hips(m: &Model) -> Option<usize> {
    m.nodes.iter().position(|n| bone_key(&n.name).eq_ignore_ascii_case("hips"))
}
/// Quanto o quadril anda no chao (x, z) do comeco ao ponto mais longe, em metros.
pub fn travel(c: &Clip, hips: usize) -> f32 {
    let Some(ch) = c.channels.iter().find(|ch| ch.node == hips && ch.path == P::T) else { return 0.0 };
    let (x0, z0) = (ch.values.first().copied().unwrap_or(0.0), ch.values.get(2).copied().unwrap_or(0.0));
    ch.values.as_chunks::<3>().0.iter().map(|v| ((v[0] - x0).powi(2) + (v[2] - z0).powi(2)).sqrt()).fold(0.0, f32::max)
}
/// Prende no lugar: o quadril fica no x e z da pose inicial do personagem e so sobe e desce.
pub fn pin(c: &mut Clip, hips: usize, rest: [f32; 3]) {
    for ch in c.channels.iter_mut().filter(|ch| ch.node == hips && ch.path == P::T) {
        for v in ch.values.as_chunks_mut::<3>().0 { v[0] = rest[0]; v[2] = rest[2]; }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bone_names_without_prefix() {
        assert_eq!(super::bone_key("mixamorig:Hips"), "Hips");
        assert_eq!(super::bone_key("mixamorig9:LeftHand"), "LeftHand");
        assert_eq!(super::bone_key("Spine"), "Spine");
    }
}
