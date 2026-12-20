//! Operacoes da Forja. A CLI e o MCP chamam exatamente estas funcoes.
use crate::textures::Card;
use forja_core::{history, live, ops, validate::{script_error, syntax_error, validate}, *};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, process::Command, time::{Duration, Instant}};

pub type Res = Result<Value, String>;

#[derive(Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields, default)]
pub struct SceneEdit {
    /// Nome da cena. Uma cena nova e criada se nao existir
    pub scene: String,
    /// Objetos a criar ou alterar (JSON Merge Patch). Cada um precisa de "id"
    pub upsert: Vec<serde_json::Map<String, Value>>,
    /// ids a remover, junto com os filhos
    pub remove: Vec<String>,
    /// Campos de settings a alterar
    pub settings: Option<serde_json::Map<String, Value>>,
    /// Blocos a pintar, apagar ou encher em objetos com tilemap, depois do upsert
    pub paint: Vec<forja_core::tiles::Paint>,
}

pub fn guide(topic: &str) -> Res {
    let schema = |v: schemars::Schema| serde_json::to_value(v).unwrap();
    Ok(match topic {
        "" | "overview" => json!(include_str!("guide.md")),
        "script" => json!(include_str!("script.md").replace("{{FUNCOES}}", &forja_core::script_api::markdown())),
        "components" => schema(schemars::schema_for!(Components)),
        "object" => schema(schemars::schema_for!(GameObject)),
        "settings" => schema(schemars::schema_for!(SceneSettings)),
        "run" => schema(schemars::schema_for!(RunPlan)),
        "store" | "publish" => json!({"doc": include_str!("../../../skills/forja-store/SKILL.md"), "rules": "docs/STORE_RULES.md (limits per field and image, checked by validate)",
            "store_json": schema(schemars::schema_for!(forja_core::store::Settings)), "listing_file": schema(schemars::schema_for!(forja_core::store::Texts)),
            "screenshots": forja_core::store::DEVICES.iter().map(|d| json!({"folder": format!("store/screenshots/{}/{}/<lang|all>/", d.shop.key(), d.name), "label": d.label, "sizes": d.sizes, "min": d.min, "max": d.max, "required": d.required})).collect::<Vec<_>>(),
            "forms": {"age_rating": schema(schemars::schema_for!(forja_core::store::AgeRating)), "export_compliance": schema(schemars::schema_for!(forja_core::store::ExportCompliance)),
                "ads": schema(schemars::schema_for!(forja_core::store::Ads)), "review": schema(schemars::schema_for!(forja_core::store::Review)),
                "privacy": schema(schemars::schema_for!(forja_core::store::Privacy)), "data_safety": schema(schemars::schema_for!(forja_core::store::DataSafety)),
                "age_rating_questions": {"frequency": forja_core::store::AGE_FREQUENCY, "yes_no": forja_core::store::AGE_YES_NO}}}),
        "prefab" | "prefabs" => json!({"prefab_file": schema(schemars::schema_for!(forja_core::prefab::Prefab)), "doc": "prefabs/<name>.prefab.json: objects[0] is the root, every other object is inside it. In a scene, an instance is its root with \"prefab\": \"<name>\"; its parts are \"<instance>/<part>\". Use the prefab tool to create, place, apply and revert"}),
        "video" => json!(include_str!("video.md")),
        // Capturas e video de previa das lojas feitos jogando (S4): como montar store/capture.json, e o formato dele.
        "store_capture" | "capture" => json!({"doc": include_str!("store_capture.md"), "file": schema(schemars::schema_for!(forja_core::capture::StoreCapture)),
            "devices": forja_core::capture::DEVICES.iter().map(|d| json!({"id": d.id, "store": d.store, "portrait": d.size, "label": d.label, "required": d.required, "default": d.default})).collect::<Vec<_>>()}),
        "mixamo" | "models" => json!(include_str!("mixamo.md")),
        "sculpt" | "sculta" => json!(format!("{}{}\n", include_str!("sculpt.md"), forja_import::sculpt::language())),
        "animation" | "animations" => json!(include_str!("animation.md")),
        // Formato dos arquivos de estilo e tema de tela (styles/), com a descricao de cada campo.
        "styles" | "style" => json!({"style_file": schema(schemars::schema_for!(forja_core::style::Style)), "theme_file": schema(schemars::schema_for!(forja_core::style::Theme)), "doc": "styles/<name>.style.json and styles/<name>.theme.json; see style_list"}),
        // Mesmo texto das skills do repositorio (skills/): configurar, gerar e montar o pipeline do app.
        "app" => json!(include_str!("../../../skills/forja-app/SKILL.md")),
        "build" => json!(include_str!("../../../skills/forja-build/SKILL.md")),
        "ci" => json!(include_str!("../../../skills/forja-ci/SKILL.md")),
        // Como criar o jogo da pessoa: menor versao jogavel, duas jogadas de prova, conserto mais barato.
        "jogo" | "game" => json!(include_str!("../../../skills/forja-game/SKILL.md")),
        // Guia inteiro de shaders (antes so no meio do overview), o esquema do componente e os blocos do grafo.
        "shader" | "shaders" | "shader_graph" => json!({"doc": include_str!("shader.md"), "component": component("shader")?,
            "graph_file": schema(schemars::schema_for!(forja_core::shader_graph::Graph)), "graph_blocks": forja_core::shader_graph::catalog(),
            "examples": {"wgsl": forja_core::shader::LIBRARY.iter().map(|e| e.0).collect::<Vec<_>>(), "graph": forja_core::shader_graph::LIBRARY.iter().map(|e| e.0).collect::<Vec<_>>()}}),
        one => component(one)?,
    })
}

/// Esquema de um componente, com os tipos que ele cita.
fn component(one: &str) -> Res {
    let all = serde_json::to_value(schemars::schema_for!(Components)).unwrap();
    let p = all["properties"].get(one).ok_or_else(|| format!("topic '{one}' does not exist. Use overview, script, components, object, settings, run, prefab, store, video, store_capture, shader, mixamo, animation, sculpt, styles, app, build, ci, game or a component: {}",
        all["properties"].as_object().unwrap().keys().cloned().collect::<Vec<_>>().join(", ")))?;
    let name = p.to_string().split("$defs/").nth(1).and_then(|s| s.split('"').next()).unwrap_or("").to_string();
    let mut d = all["$defs"][&name].clone();
    // Junta os tipos citados (formas, ancoras), e os citados por eles (animator: camada > estado > blend tree),
    // para o esquema ficar completo sozinho.
    let defs = all["$defs"].as_object().unwrap();
    let mut used = serde_json::Map::new();
    let mut text = d.to_string();
    loop {
        let new: Vec<(String, Value)> = defs.iter().filter(|(k, _)| !used.contains_key(*k) && text.contains(&format!("$defs/{k}\""))).map(|(k, v)| (k.clone(), v.clone())).collect();
        if new.is_empty() { break; }
        for (k, v) in new { text.push_str(&v.to_string()); used.insert(k, v); }
    }
    if !used.is_empty() { d["$defs"] = Value::Object(used); }
    Ok(d)
}

pub fn create(root: &Path, name: &str, bundle: &str) -> Res {
    let ok = bundle.split('.').count() >= 2 && bundle.split('.').all(|p| p.starts_with(|c: char| c.is_ascii_lowercase()) && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
    if !ok { return Err(format!("invalid bundle_id '{bundle}'. Use lowercase letters and dots, like com.studio.game")); }
    ops::create_project(root, name, bundle)?;
    info(root)
}

pub fn info(root: &Path) -> Res {
    let p = ops::load_project(root)?;
    let mut files = vec![];
    for d in ["scripts", "models", "animations", "images", "sounds"] { walk(root, &root.join(d), &mut files); }
    files.sort();
    Ok(json!({"root": root, "project": p, "scenes": ops::list_scenes(root), "files": files}))
}
fn walk(root: &Path, d: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { walk(root, &p, out); } else if let Ok(r) = p.strip_prefix(root) { out.push(r.to_string_lossy().into()); }
    }
}

pub fn scene_get(root: &Path, scene: &str, ids: &[String]) -> Res {
    let s = ops::load_scene(root, scene)?;
    if ids.is_empty() { return Ok(ops::summary(&s)); }
    ids.iter().map(|id| s.objects.iter().find(|o| &o.id == id).map(|o| json!(o)).ok_or_else(|| format!("object '{id}' does not exist"))).collect::<Result<Vec<_>, _>>().map(Value::Array)
}

/// Uma gravacao por vez: o MCP atende chamadas em paralelo e cada edicao le, muda e grava o arquivo inteiro.
pub(crate) fn writing() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Guarda a mudanca no historico. Falha no historico nao desfaz a edicao: vira aviso na resposta.
pub(crate) fn record(root: &Path, by: &str, change: Option<history::Change>, out: &mut Value) {
    let Some(c) = change else { return };
    match history::record(root, by, None, c) { Ok(n) => out["history"] = json!(n), Err(e) => out["history_error"] = json!(e) }
}

/// `by` diz quem mudou (mcp, cli) e vai para o historico.
pub fn scene_edit(root: &Path, by: &str, e: SceneEdit) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    let exists = ops::scene_path(root, &e.scene)?.exists();
    let before = if exists { Some(ops::load_scene(root, &e.scene)?) } else { None };
    // A new scene: one flat color behind (it can be 2D, or a night), and the light of that color on the 3D objects.
    let mut s = before.clone().unwrap_or(Scene { settings: SceneSettings { sky_light: 1.0, ..Default::default() }, objects: vec![] });
    let removed = if e.remove.is_empty() { vec![] } else { ops::remove(&mut s, &e.remove)? };
    // Nome de material ("mesh": {"material": "brick"}, "materials": {"*": "gold"}) vira valores; copia o preset
    // e a textura da biblioteca para o projeto so quando falta.
    let mut patches: Vec<Value> = e.upsert.into_iter().map(Value::Object).collect();
    let mut installed = vec![];
    material_lib::check_names(root, &patches)?;
    for p in &mut patches { installed.extend(material_lib::expand(root, p, &|n| material_lib::library_texture(n).map(<[u8]>::to_vec))?); }
    // Estilo de tela da biblioteca ("style": "button_primary"): o arquivo, a imagem e os temas vao para styles/ so na primeira vez.
    installed.extend(forja_core::style::install_used(root, &patches)?);
    let (mut created, changed) = ops::upsert(&mut s, &patches)?;
    // {"id": "e1", "prefab": "enemy"} brings the prefab parts with it.
    created.extend(forja_core::prefab::settle(root, &mut s, &created)?);
    if let Some(p) = e.settings {
        let mut v = json!(s.settings);
        ops::merge(&mut v, &Value::Object(p));
        s.settings = serde_json::from_value(v).map_err(|e| format!("settings: {e}"))?;
    }
    // Blocos pintados entram como objetos alterados: a diferenca e o desfazer saem no mesmo passo.
    let mut changed = changed;
    for id in forja_core::tiles::paint(&mut s, &e.paint)? { if !created.contains(&id) && !changed.contains(&id) { changed.push(id); } }
    ops::save_scene(root, &e.scene, &s)?;
    // A diferenca e calculada uma vez, so nos objetos tocados: vai para o historico e para o tempo
    // real (o editor aberto recebe so o que mudou, sem esperar o disco).
    let change = history::scene_change(&e.scene, before, &s, &created, &changed, &removed);
    let empty = Scene { settings: Default::default(), objects: vec![] };
    match &change {
        Some(history::Change::SceneEdit { redo, .. }) => { live::net::send(root, by, (**redo).clone()); }
        Some(_) => if let Some(c) = live::Change::scene_diff(&e.scene, &empty, &s) { live::net::send(root, by, c); },
        None => {}
    }
    let mut out = json!({"created": created, "changed": changed, "removed": removed, "issues": validate(root, &s)});
    if !installed.is_empty() { out["files_added"] = json!(installed); }
    record(root, by, change, &mut out);
    Ok(out)
}

#[derive(Deserialize, JsonSchema, Default)]
#[serde(deny_unknown_fields, default)]
pub struct PrefabCall {
    /// list (prefabs and where each is used), open (the prefab's objects), create (object and children become a prefab
    /// and the object its instance), place (new instance), changes (what an instance object changed), apply (put changes
    /// into the prefab file), revert (take the prefab's value back), edit (change the prefab file itself)
    pub action: String,
    /// Prefab name, file prefabs/<name>.prefab.json: letters, digits, _ and -
    pub name: String,
    /// Scene, for create, place, changes, apply and revert
    pub scene: String,
    /// create: the object to turn into a prefab. place: the new instance id. changes, apply, revert: an object of the
    /// instance (its root or a part, "enemy_1/gun")
    pub id: String,
    /// apply, revert: one field as a JSON pointer ("/components/mesh/color"). Without it, every change of the object;
    /// on the root, of the whole instance (its position, rotation and scale stay)
    pub field: Option<String>,
    /// apply on a nested prefab: which prefab receives the change (default: the outermost)
    pub into: Option<String>,
    /// place: position [x, y, z]
    pub position: V3,
    /// place: parent object id
    pub parent: Option<String>,
    /// edit: objects of the prefab to create or change (JSON Merge Patch with "id", the prefab's own ids)
    pub upsert: Vec<serde_json::Map<String, Value>>,
    /// edit: prefab object ids to remove, with their children
    pub remove: Vec<String>,
}

/// Prefabs: one file in prefabs/ reused in any scene. Scene changes go to the history and to the open editor.
pub fn prefab(root: &Path, by: &str, a: PrefabCall) -> Res {
    use forja_core::prefab as pf;
    let _w = writing();
    ops::load_project(root)?;
    let need = |v: &str, what: &str| if v.is_empty() { Err(format!("'{what}' is missing for action '{}'", a.action)) } else { Ok(()) };
    // A prefab file written: history (undo brings the old text back) and the open editor and game reload it.
    let file_written = |f: &Path, before: Option<String>, out: &mut Value| {
        let rel = f.strip_prefix(root).unwrap_or(f).to_string_lossy().replace('\\', "/");
        let after = std::fs::read_to_string(f).unwrap_or_default();
        if before.as_deref() != Some(after.as_str()) { live::net::send(root, by, live::Change::Asset { path: rel.clone() }); }
        if let Some(c) = history::script_change(&rel, before, &after) { let _ = history::record(root, by, None, c); }
        match out.get_mut("files_written").and_then(Value::as_array_mut) { Some(v) => v.push(json!(rel)), None => out["files_written"] = json!([rel]) }
    };
    match a.action.as_str() {
        "list" => Ok(json!({"prefabs": pf::list(root).into_iter().map(|n| { let used = pf::uses(root, &n); json!({"name": n, "used_in": used.into_iter().map(|(w, c)| json!({"in": w, "copies": c})).collect::<Vec<_>>()}) }).collect::<Vec<_>>()})),
        "open" => { need(&a.name, "name")?; Ok(json!({"name": a.name, "objects": pf::open(root, &a.name)?.objects})) }
        "changes" => {
            need(&a.scene, "scene")?; need(&a.id, "id")?;
            let s = ops::load_scene(root, &a.scene)?;
            let mut p = pf::Prefabs::new(root);
            let src = serde_json::to_value(pf::source(&s, &a.id, &mut p)?).unwrap();
            let fields: Vec<Value> = pf::overrides(&s, &a.id, &mut p)?.into_iter().map(|f| json!({"field": f, "prefab": src.pointer(&f)})).collect();
            Ok(json!({"id": a.id, "in": pf::chain(&s, &a.id).into_iter().map(|(r, n)| json!({"instance": r, "prefab": n})).collect::<Vec<_>>(), "changes": fields}))
        }
        "edit" => {
            need(&a.name, "name")?;
            let f = pf::path(root, &a.name)?;
            let before = std::fs::read_to_string(&f).ok();
            let mut s = pf::open(root, &a.name)?;
            let removed = if a.remove.is_empty() { vec![] } else { ops::remove(&mut s, &a.remove)? };
            let patches: Vec<Value> = a.upsert.into_iter().map(Value::Object).collect();
            let (created, changed) = ops::upsert(&mut s, &patches)?;
            pf::save(root, &a.name, &s.objects, &mut [])?;
            let mut out = json!({"name": a.name, "created": created, "changed": changed, "removed": removed});
            file_written(&f, before, &mut out);
            Ok(out)
        }
        "create" | "place" | "apply" | "revert" => {
            need(&a.scene, "scene")?; need(&a.id, "id")?;
            let before = ops::load_scene(root, &a.scene)?;
            let mut s = before.clone();
            let mut out = json!({"scene": a.scene, "id": a.id});
            let field = a.field.as_deref();
            let mut files: Vec<(PathBuf, Option<String>)> = vec![];
            let mut keep = |f: PathBuf| { let b = std::fs::read_to_string(&f).ok(); files.push((f, b)); };
            match a.action.as_str() {
                "create" => { need(&a.name, "name")?; keep(pf::path(root, &a.name)?); pf::create(root, &mut s, &a.id, &a.name)?; }
                "place" => { need(&a.name, "name")?; out["created"] = json!(pf::instantiate(root, &mut s, &a.name, &a.id, a.position, a.parent.as_deref())?); }
                "apply" => {
                    let chain = pf::chain(&s, &a.id);
                    let target = a.into.clone().or_else(|| chain.first().map(|(_, n)| n.clone())).ok_or_else(|| format!("'{}' is not part of a prefab instance", a.id))?;
                    keep(pf::path(root, &target)?);
                    pf::apply_in(root, &mut s, &a.id, field, &target)?;
                }
                _ => pf::revert(root, &mut s, &a.id, field)?,
            }
            ops::save_scene(root, &a.scene, &s)?;
            for (f, b) in files { file_written(&f, b, &mut out); }
            let change = history::scene_change(&a.scene, Some(before), &s, &[], &[], &[]);
            if let Some(history::Change::SceneEdit { redo, .. }) = &change { live::net::send(root, by, (**redo).clone()); }
            out["issues"] = json!(validate(root, &s));
            record(root, by, change, &mut out);
            Ok(out)
        }
        other => Err(format!("unknown action '{other}'. Use list, open, create, place, changes, apply, revert or edit")),
    }
}

/// Shader do projeto (.wgsl): grava, avisa o editor e o jogo aberto (que trocam na hora) e devolve o erro com
/// linha e coluna, ou os parametros que o arquivo declara.
fn shader_write(root: &Path, by: &str, path: &str, source: &str) -> Res {
    let p = ops::inside(root, path)?;
    let before = std::fs::read_to_string(&p).ok();
    ops::write(&p, source)?;
    if before.as_deref() != Some(source) { live::net::send(root, by, live::Change::Asset { path: path.into() }); }
    Ok(match forja_core::shader::check(source) {
        Ok(h) => json!({"path": path, "ok": true, "params": h.params, "blend": h.blend}),
        Err(e) => json!({"path": path, "ok": false, "error": e.show(path), "line": e.line, "col": e.column,
            "fix": "fix the line shown; the file writes fn surface(s: Surface, p: Params) -> vec4<f32>"}),
    })
}
/// Shader graph (U6): grava o grafo e o .wgsl que ele gera (o editor e o jogo aberto trocam na hora). Devolve o
/// .wgsl e os parametros, ou o erro com o bloco que causou e a lista de blocos.
fn graph_write(root: &Path, by: &str, path: &str, source: &str) -> Res {
    use forja_core::shader_graph as sg;
    let g = match sg::parse(source) {
        Ok(g) => g,
        Err(e) => return Ok(json!({"path": path, "ok": false, "error": e, "fix": "write the graph as JSON: {\"nodes\": [{\"id\": 1, \"kind\": \"output\"}], \"links\": []}", "blocks": sg::catalog()})),
    };
    let wgsl = sg::wgsl_path(path);
    let before = std::fs::read_to_string(ops::inside(root, &wgsl)?).ok();
    match sg::save(root, path, &g) {
        Ok(w) => {
            let src = std::fs::read_to_string(ops::inside(root, &w)?).unwrap_or_default();
            if before.as_deref() != Some(src.as_str()) { live::net::send(root, by, live::Change::Asset { path: w.clone() }); }
            let h = forja_core::shader::header(&src).unwrap_or_default();
            Ok(json!({"path": path, "ok": true, "wgsl": w, "params": h.params, "blend": h.blend}))
        }
        Err(e) => Ok(json!({"path": path, "ok": false, "error": e.message, "node": e.node, "fix": "fix that block or wire; the graph was saved and the old .wgsl stays", "blocks": sg::catalog()})),
    }
}
/// Arquivo de animator do projeto (U2): confere o JSON antes de gravar e devolve os problemas do formato. Os nomes de
/// animacao e de osso dependem do modelo e saem no `check` da cena.
fn animator_write(root: &Path, path: &str, source: &str) -> Res {
    let a: forja_core::animator::Animator = match serde_json::from_str(source) {
        Ok(a) => a,
        Err(e) => return Ok(json!({"path": path, "ok": false, "error": format!("{path}:{}:{}: {e}", e.line(), e.column()), "fix": "write the animator as JSON; see guide('animator')"})),
    };
    ops::write(&ops::inside(root, path)?, source)?;
    let problems = a.problems();
    Ok(json!({"written": path, "ok": problems.is_empty(), "problems": problems, "use": format!("\"animator\": {{\"controller\": \"{path}\"}} on the object with the model")}))
}
pub fn script_write(root: &Path, by: &str, path: &str, source: &str) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    if path.ends_with(".wgsl") { return shader_write(root, by, path, source); }
    if path.ends_with(&format!(".{}", forja_core::shader_graph::EXT)) { return graph_write(root, by, path, source); }
    if path.ends_with(forja_core::animator::EXT) { return animator_write(root, path, source); }
    if !path.ends_with(".rhai") { return Err("the path must end in .rhai (script), .wgsl (shader) or .shadergraph.json (shader graph)".into()); }
    let p = ops::inside(root, path)?;
    let before = std::fs::read_to_string(&p).ok();
    ops::write(&p, source)?;
    if before.as_deref() != Some(source) { live::net::send(root, by, live::Change::Script { path: path.into(), source: source.into() }); }
    let mut out = match script_error(&p) {
        None => {
            let modules = forja_core::rhai_lex::check_modules(source, &|i| forja_core::validate::module_source(root, &p, i));
            let issues: Vec<Value> = forja_core::rhai_lex::check(source).into_iter().chain(modules).map(|(code, line, col, message)| {
                json!({"level": if code == "wrong_arity" { "error" } else { "warning" }, "code": code, "line": line, "col": col, "message": message})
            }).collect();
            json!({"written": path, "ok": !issues.iter().any(|i| i["level"] == "error"), "issues": issues})
        }
        Some(e) => json!({"written": path, "ok": false, "error": e}),
    };
    record(root, by, history::script_change(path, before, source), &mut out);
    Ok(out)
}

/// Grava um arquivo de dados (`data/<nome>.json` ou as regras `data/_rules.json`) e confere todos os dados do
/// projeto: uma mudanca aqui pode quebrar a referencia de outro arquivo. JSON quebrado nao e gravado.
pub fn data_write(root: &Path, by: &str, path: &str, text: &str) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    let file = path.strip_prefix(&format!("{}/", forja_core::data::DIR)).ok_or_else(|| format!("'{path}': data lives in {}/, like {}/items.json", forja_core::data::DIR, forja_core::data::DIR))?;
    let name = file.strip_suffix(".json").ok_or("the path must end in .json")?;
    if name != forja_core::data::RULES.trim_end_matches(".json") && (!forja_core::data::name_ok(name) || name.starts_with('_')) { return Err(format!("invalid name '{name}': use letters, digits, _ or -")); }
    if text.len() > 8 << 20 { return Err("data file larger than 8 MB".into()); }
    let bad = if file == forja_core::data::RULES { forja_core::data::parse_rules(text).err() } else { forja_core::data::parse(file, text).err() };
    if let Some(e) = bad { return Ok(json!({"written": false, "ok": false, "issues": [e]})); }
    let p = ops::inside(root, path)?;
    let before = std::fs::read_to_string(&p).ok();
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    ops::write(&p, text)?;
    if before.as_deref() != Some(text) { live::net::send(root, by, live::Change::Asset { path: path.into() }); }
    let issues = forja_core::data::check(root);
    let mut out = json!({"written": path, "ok": !issues.iter().any(|i| i.level == "error"), "issues": issues});
    record(root, by, history::script_change(path, before, text), &mut out);
    Ok(out)
}

/// Idiomas do jogo: chaves de cada um, o que falta traduzir e as chaves usadas que nao existem.
/// Materiais prontos: os do projeto (materials/) e os da biblioteca, com o nome na tela e os valores.
pub fn materials(root: &Path) -> Res {
    ops::load_project(root)?;
    let (_, errors) = material_lib::read_project(root);
    Ok(json!({"materials": material_lib::list(root), "errors": errors,
        "how": "apply with scene_edit: \"mesh\": {\"material\": \"brick\"} on a shape, or \"materials\": {\"*\": \"gold\"} (or the name of a part) on a model. Copies the preset and texture into the project only the first time; the project's materials/<name>.material.json can be edited and counts for the game."}))
}

pub fn styles(root: &Path) -> Res {
    ops::load_project(root)?;
    let (book, errors) = forja_core::style::Book::load(root);
    let styles: Vec<Value> = book.styles.iter().map(|(k, s)| json!({"name": k, "names": s.names, "for": s.for_items, "in_project": book.own.contains(k), "in_library": forja_core::style::library_file(k).is_some(), "style": s})).collect();
    let themes: Vec<Value> = book.themes.iter().map(|(k, t)| json!({"name": k, "names": t.names, "in_project": book.own.contains(&format!("{k}.theme")), "colors": t.colors})).collect();
    Ok(json!({"styles": styles, "themes": themes, "start_theme": book.start_theme(), "errors": errors,
        "how": "use by name in the style field of any screen item in scene_edit (\"button\": {\"action\": \"play\", \"style\": \"button_primary\"}); the library style, image and themes go into styles/ only the first time. Your own style: create styles/<name>.style.json (format in guide topic styles). Colors \"$name\" come from the theme; in a script, set_theme(\"dark\"), set_style(id, name) and set_enabled(id, on)."}))
}

pub fn languages(root: &Path) -> Res {
    let p = ops::load_project(root)?;
    let langs = lang::Langs::load(root, &p.main_language);
    let mut used = std::collections::BTreeSet::new();
    for n in ops::list_scenes(root) {
        let Ok(s) = ops::load_scene(root, &n) else { continue };
        used.extend(lang::scene_keys(&s).into_iter().map(|(_, k)| k));
        for o in &s.objects {
            if let Some(sc) = &o.components.script && let Ok(src) = std::fs::read_to_string(root.join(&sc.path)) { used.extend(lang::script_keys(&src).into_iter().map(|(k, _)| k)); }
        }
    }
    let unknown: Vec<_> = used.iter().filter(|k| !langs.has(k)).collect();
    let tables: serde_json::Map<String, Value> = langs.tables.iter().map(|(c, t)| (c.clone(), json!(t))).collect();
    Ok(json!({"main_language": p.main_language, "languages": tables, "missing": langs.missing(), "unknown_keys": unknown}))
}

/// Junta textos no arquivo de um idioma (cria se faltar). null apaga a chave.
pub fn language_set(root: &Path, by: &str, code: &str, entries: &serde_json::Map<String, Value>) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    let n = lang::set(root, code, entries)?;
    let path = format!("{}/{code}.json", lang::dir(root));
    live::net::send(root, by, live::Change::Asset { path: path.clone() });
    let missing = lang::Langs::load(root, &ops::load_project(root)?.main_language).missing().remove(code).unwrap_or_default();
    Ok(json!({"written": path, "keys": n, "missing": missing}))
}

/// Ultimas mudancas feitas por fora do editor, da mais nova para a mais antiga, sem o conteudo.
pub fn history(root: &Path, limit: usize) -> Res {
    ops::load_project(root)?;
    Ok(json!({"changes": history::briefs(root).iter().rev().take(limit.max(1)).map(history::Brief::json).collect::<Vec<_>>()}))
}

/// Desfaz uma mudanca do historico, se o arquivo ainda esta como ela deixou.
pub fn undo(root: &Path, by: &str, seq: u64) -> Res {
    let _w = writing();
    ops::load_project(root)?;
    let e = history::undo(root, seq, by)?;
    let mut out = e.brief();
    crate::sculpt::after_undo(root, by, &e, &mut out);
    if let history::Change::SceneEdit { redo, .. } = &e.change { live::net::send(root, by, (**redo).clone()); }
    if let Some(scene) = e.change.scene() && let Ok(s) = ops::load_scene(root, scene) { out["issues"] = json!(validate(root, &s)); }
    Ok(out)
}

pub fn check(root: &Path) -> Res {
    let p = ops::load_project(root)?;
    let mut all = serde_json::Map::new();
    let mut errors = 0;
    let scenes = ops::list_scenes(root);
    if !scenes.contains(&p.start_scene) { return Err(format!("the start scene '{}' does not exist", p.start_scene)); }
    // Uma cena nao depende da outra: divide entre os nucleos.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![Value::Null; scenes.len()]);
    std::thread::scope(|t| for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()).min(scenes.len()) {
        t.spawn(|| while let Some((i, n)) = { let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); scenes.get(i).map(|n| (i, n)) } {
            let v = match ops::load_scene(root, n) { Ok(s) => json!(validate(root, &s)), Err(e) => json!([{"level": "error", "code": "parse", "message": e}]) };
            done.lock().unwrap()[i] = v;
        });
    });
    for (n, v) in scenes.into_iter().zip(done.into_inner().unwrap()) {
        errors += v.as_array().unwrap().iter().filter(|i| i["level"] == "error").count();
        all.insert(n, v);
    }
    let data = forja_core::data::check(root);
    errors += data.iter().filter(|i| i.level == "error").count();
    let mut out = json!({"ok": errors == 0, "errors": errors, "scenes": all});
    if !data.is_empty() { out["data"] = json!(data); }
    // Pacotes extras do Android: avisos (tamanho perto dos limites da Play, biblioteca do Google); nao contam como erro.
    let packs = forja_core::native::pack_warnings(root, &p.android.asset_packs);
    if !packs.is_empty() { out["packs"] = json!(packs.iter().map(|m| json!({"level": "warning", "code": "asset_pack", "message": m})).collect::<Vec<_>>()); }
    Ok(out)
}

fn player() -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("FORJA_PLAYER") { return Ok(p.into()); }
    let p = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("forja_player");
    if p.is_file() { Ok(p) } else { Err(format!("{} is missing. Run: cargo build -p forja_player", p.display())) }
}

pub fn run(root: &Path, plan: RunPlan) -> Res { run_with(root, plan, false) }

/// Makes the ready textures and models that the editor, `play` and `run` read in the place of the project's files
/// (forja_core::ready).
pub fn textures(root: &Path) -> Res {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let want = ops::load_project(&root)?.build;
    if !want.ready() {
        return Ok(json!({"ok": true, "textures": 0, "summary": "off: build.compress_textures and build.compress_models are false in forja.json, so the game reads the images and the models as they are"}));
    }
    let (_, r) = crate::textures::prepare(&root, Card::Computer, &want, &mut crate::textures::progress(|l| eprintln!("{l}")))?;
    let mut v = r.json();
    (v["ok"], v["summary"], v["warnings"]) = (true.into(), r.line().into(), r.warnings.into());
    Ok(v)
}

/// Calculates the reflection probes of a scene: runs it with drawing on and the player saves each probe in
/// probes/<scene>/<id>.probe. Returns what it saved.
pub fn probes(root: &Path, scene: &str) -> Res {
    let s = ops::load_scene(root, scene)?;
    let ids: Vec<&str> = s.objects.iter().filter(|o| o.components.reflection_probe.is_some()).map(|o| o.id.as_str()).collect();
    if ids.is_empty() { return Err(format!("scene '{scene}' has no object with reflection_probe; add one with scene_edit first")); }
    let plan = RunPlan { scene: Some(scene.into()), frames: 60, screenshots: vec![50], ..Default::default() };
    let rep = run_with(root, plan, true)?;
    let saved: Vec<Value> = rep["logs"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|l| l.starts_with("probe ")).map(|l| json!(l)).collect();
    let ok = saved.len() >= ids.len() && rep["errors"].as_array().is_none_or(|e| e.is_empty());
    Ok(json!({"ok": ok, "scene": scene, "probes": ids, "saved": saved, "errors": rep["errors"], "screenshots": rep["screenshots"]}))
}

fn run_with(root: &Path, mut plan: RunPlan, bake_probes: bool) -> Res {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    Video::fit(&mut plan);
    let project = ops::load_project(&root)?;
    let name = plan.scene.clone().unwrap_or(project.start_scene);
    let bad: Vec<_> = validate(&root, &ops::load_scene(&root, &name)?).into_iter().filter(|i| i.level == "error").collect();
    if !bad.is_empty() { return Ok(json!({"ok": false, "stage": "validate", "issues": bad})); }
    if plan.frames == 0 || plan.frames > 36000 { return Err("frames must be between 1 and 36000".into()); }
    if plan.screen.iter().any(|v| !(64..=4096).contains(v)) { return Err("screen must be between 64 and 4096".into()); }
    if plan.timeout_s.is_some_and(|t| !(10..=3600).contains(&t)) { return Err("timeout_s must be between 10 and 3600 seconds".into()); }
    if let Some(f) = plan.screenshots.iter().find(|f| **f == 0 || **f > plan.frames) { return Err(format!("screenshot at frame {f}, outside 1 to {}", plan.frames)); }
    if let Some(f) = plan.inspect.iter().chain(plan.closeups.iter().map(|c| &c.frame)).find(|f| **f == 0 || **f > plan.frames) { return Err(format!("inspect or closeup at frame {f}, outside 1 to {}", plan.frames)); }
    if plan.inspect.len() > 20 || plan.closeups.len() > 12 { return Err("at most 20 frames in inspect and 12 closeups per run".into()); }
    for (n, x) in plan.bot.iter().map(|x| ("bot", x)).chain(plan.until.iter().map(|x| ("until", x))).chain(plan.expect.iter().map(|x| ("expect", x))) {
        if let Some(e) = syntax_error(x) { return Err(format!("{n}: {e}")); }
    }
    if let Some(v) = &plan.video {
        if v.fps != 30 && v.fps != 60 { return Err("video.fps must be 30 or 60".into()); }
        if let Some(n) = &v.name && (n.is_empty() || n.len() > 64 || !n.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))) { return Err("video.name: use letters, digits, _ or -".into()); }
        if v.frames(plan.frames).count() > 3600 { return Err("video of at most 1 minute at 60 frames per second, or 2 minutes at 30".into()); }
    }
    // The game stops itself at the plan's limit and writes the report; this one only catches a game that froze. Twice
    // the limit: a run that starts over with the video card (forja_runtime::auto::run) has it again.
    let (plan_video, plan_screen, stuck) = (plan.video.clone(), plan.screen, plan.timeout() as u64 * 2 + 60);
    let (out, _alone) = run_dir(&root)?;
    let _ = std::fs::remove_dir_all(&out);
    let file = out.join("plan.json");
    ops::write(&file, &serde_json::to_string(&plan).unwrap())?;
    let log = std::fs::File::create(out.join("log.txt")).map_err(|e| e.to_string())?;
    let mut cmd = Command::new(player()?);
    if bake_probes { cmd.env("FORJA_BAKE_PROBES", &root); }
    let mut child = cmd.arg(&root).arg("--plan").arg(&file).arg("--out").arg(&out)
        .stdin(std::process::Stdio::null()).stdout(log.try_clone().map_err(|e| e.to_string())?).stderr(log).spawn().map_err(|e| e.to_string())?;
    let start = Instant::now();
    loop {
        if child.try_wait().map_err(|e| e.to_string())?.is_some() { break; }
        if start.elapsed() > Duration::from_secs(stuck) { let _ = child.kill(); let _ = child.wait(); return Err(format!("the run got stuck and was stopped after {stuck} s")); }
        std::thread::sleep(Duration::from_millis(15));
    }
    match std::fs::read_to_string(out.join("report.json")) {
        Ok(s) => {
            let mut rep: Value = serde_json::from_str(&s).map_err(|e| e.to_string())?;
            closeups(&out, &mut rep);
            if let Some(v) = &plan_video { rep["video"] = film(&root, &out, v, plan_screen, &rep["sound_log"]); }
            Ok(rep)
        }
        Err(_) => {
            let l = std::fs::read_to_string(out.join("log.txt")).unwrap_or_default();
            Err(format!("the game closed without a report:\n{}", last_words(&l)))
        }
    }
}

/// What a game that closed wrote in its log: the first error, which explains the others, and the end. Without the colors.
fn last_words(log: &str) -> String {
    let mut clean = String::with_capacity(log.len());
    for (i, part) in log.split("\x1b[").enumerate() { clean.push_str(if i == 0 { part } else { part.split_once('m').map_or("", |p| p.1) }); }
    let lines: Vec<&str> = clean.lines().collect();
    let end = lines.len().saturating_sub(15);
    match lines.iter().position(|l| l.contains(" ERROR ") || l.contains("panicked at")) {
        Some(i) if i < end => format!("{}\n...\n{}", lines[i..(i + 10).min(end)].join("\n"), lines[end..].join("\n")),
        _ => lines[end..].join("\n"),
    }
}

/// Pasta desta execucao: `.forja/run`, ou outra se alguem ja roda este projeto agora (duas gravacoes ao mesmo
/// tempo apagavam os quadros uma da outra). A trava solta sozinha quando a execucao acaba.
fn run_dir(root: &Path) -> Result<(PathBuf, Option<std::fs::File>), String> {
    let base = root.join(".forja");
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let lock = std::fs::File::create(base.join("run.lock")).map_err(|e| e.to_string())?;
    if lock.try_lock().is_err() {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        return Ok((base.join(format!("run-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))), None));
    }
    // Sobras de execucoes simultaneas antigas.
    for d in std::fs::read_dir(&base).into_iter().flatten().flatten() {
        let old = d.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e > Duration::from_secs(3600)));
        if old && d.file_name().to_string_lossy().starts_with("run-") { let _ = std::fs::remove_dir_all(d.path()); }
    }
    Ok((base.join("run"), Some(lock)))
}
/// Junta as fotos de .forja/run/video num MP4 (H.264, abre em qualquer celular e no TikTok) em
/// .forja/videos/. Sem ffmpeg, as fotos ficam na pasta e o relatorio diz como instalar.
fn film(root: &Path, out: &Path, v: &forja_core::Video, screen: [u32; 2], sounds: &Value) -> Value {
    let fps = v.fps;
    let dir = out.join("video");
    let n = std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0);
    if n == 0 { return json!({"error": "no frame was filmed"}); }
    let name = format!("{}.mp4", v.name.clone().unwrap_or_else(|| format!("video-{}", history::now_ms())));
    let file = root.join(".forja/videos").join(&name);
    if let Some(d) = file.parent() { let _ = std::fs::create_dir_all(d); }
    let ff = ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"].into_iter().find(|p| Path::new(p).is_file()).unwrap_or("ffmpeg");
    let seconds = n as f64 / fps as f64;
    // Som do jogo: o misturador do motor gravou a partida inteira; o video leva o pedaco dele.
    let start = (v.from.max(1) - 1) as f64 / 60.0;
    let mut cmd = Command::new(ff);
    cmd.args(["-hide_banner", "-loglevel", "error", "-y", "-framerate", &fps.to_string(), "-i"]).arg(dir.join("%05d.png"));
    let mut missing = vec![];
    let mut heard = 0;
    for e in sounds.as_array().into_iter().flatten() {
        let (Some(t), Some(p), looped) = (e[0].as_f64(), e[1].as_str(), e[3].as_bool().unwrap_or(false)) else { continue };
        if t - start >= seconds || (t < start && !looped) { continue; }
        if ops::inside(root, p).is_ok_and(|f| f.is_file()) { heard += 1; } else { missing.push(p.to_string()); }
    }
    let track = out.join("audio.wav");
    if heard > 0 && track.is_file() {
        cmd.args(["-ss", &format!("{start:.4}"), "-i"]).arg(&track).args(["-filter_complex", &format!("[1:a]apad,atrim=0:{seconds:.3}[a]"), "-map", "0:v", "-map", "[a]", "-c:a", "aac", "-b:a", "160k"]);
    }
    let (preset, crf) = match v.quality { forja_core::VideoQuality::High => ("medium", "17"), forja_core::VideoQuality::Normal => ("veryfast", "23") };
    let st = cmd.args(["-c:v", "libx264", "-preset", preset, "-crf", crf, "-pix_fmt", "yuv420p", "-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2", "-t", &format!("{seconds:.3}"), "-movflags", "+faststart"]).arg(&file)
        .stdin(std::process::Stdio::null()).output();
    match st {
        Ok(o) if o.status.success() => {
            let _ = std::fs::remove_dir_all(&dir);
            let bytes = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
            // Um quadro do meio, para a IA conferir o video sem abrir o MP4.
            let thumb = file.with_extension("png");
            let _ = Command::new(ff).args(["-hide_banner", "-loglevel", "error", "-y", "-ss", &format!("{:.2}", seconds / 2.0), "-i"]).arg(&file).args(["-frames:v", "1", "-vf", "scale=-2:720"]).arg(&thumb).output();
            let mut j = json!({"file": file, "thumbnail": thumb, "frames": n, "fps": fps, "seconds": (seconds * 100.0).round() / 100.0, "size": screen, "bytes": bytes, "sounds": heard});
            if !missing.is_empty() { j["sounds_missing"] = json!(missing); }
            j
        }
        Ok(o) => json!({"error": format!("ffmpeg failed: {}", String::from_utf8_lossy(&o.stderr).trim()), "frames_dir": dir}),
        Err(_) => json!({"error": "ffmpeg not found; install it with `brew install ffmpeg`", "frames_dir": dir}),
    }
}

/// Recorta as fotos de perto da captura do quadro e amplia para pelo menos 256 pontos no lado menor.
fn closeups(out: &Path, rep: &mut Value) {
    let Some(list) = rep["closeups"].as_array_mut() else { return };
    for c in list {
        let (Some(from), Ok(b)) = (c["from"].as_str().map(String::from), serde_json::from_value::<[f32; 4]>(c["rect"].clone())) else { continue };
        let made = image::open(&from).map_err(|e| e.to_string()).and_then(|img| {
            let (w, h) = (img.width() as f32, img.height() as f32);
            let (x, y) = ((b[0] * w) as u32, (b[1] * h) as u32);
            let (cw, ch) = ((((b[2] - b[0]) * w) as u32).max(1).min(img.width() - x.min(img.width() - 1)), (((b[3] - b[1]) * h) as u32).max(1).min(img.height() - y.min(img.height() - 1)));
            let part = img.crop_imm(x, y, cw, ch);
            let k = (256.0 / cw.min(ch) as f32).clamp(1.0, 4.0);
            let part = if k > 1.0 { part.resize((cw as f32 * k) as u32, (ch as f32 * k) as u32, image::imageops::FilterType::Lanczos3) } else { part };
            let id: String = c["id"].as_str().unwrap_or("x").chars().map(|ch| if ch.is_alphanumeric() { ch } else { '_' }).collect();
            let file = out.join(format!("closeup_{:05}_{id}.png", c["frame"].as_u64().unwrap_or(0)));
            part.save_with_format(&file, image::ImageFormat::Png).map_err(|e| e.to_string())?;
            Ok(file.to_string_lossy().to_string())
        });
        match made { Ok(f) => c["file"] = json!(f), Err(e) => c["error"] = json!(format!("could not crop: {e}")) }
        if let Some(o) = c.as_object_mut() { o.remove("from"); }
    }
}

/// Mede o dia a dia num projeto grande (docs/LIGHTWEIGHT.md). Com `keep`, o projeto fica nessa pasta para outras medidas.
pub fn bench_big(keep: Option<&Path>) -> Res {
    let tmp = std::env::temp_dir().join(format!("forja-grande-{}", std::process::id()));
    let dir = keep.unwrap_or(&tmp);
    if dir.exists() { return Err(format!("{} already exists; pick a new folder", dir.display())); }
    let time = |f: &mut dyn FnMut() -> Res| -> std::result::Result<f64, String> { let t = Instant::now(); f()?; Ok((t.elapsed().as_secs_f64() * 10_000.0).round() / 10.0) };
    let work = || -> Res {
        forja_core::bench::write_big(dir)?;
        let first = time(&mut || check(dir))?;
        let script = dir.join("scripts/s7.rhai");
        ops::write(&script, &(std::fs::read_to_string(&script).map_err(|e| e.to_string())? + "// mudou\n"))?;
        let again = time(&mut || check(dir))?;
        let log = dir.join(history::FILE);
        let mut edits = vec![];
        for x in 0..5 {
            let e: SceneEdit = serde_json::from_value(json!({"scene": "main", "upsert": [{"id": "prop_5000", "position": [x, 1, 2]}]})).map_err(|e| e.to_string())?;
            let mut e = Some(e);
            edits.push(time(&mut || scene_edit(dir, "bench", e.take().unwrap()))?);
        }
        let bytes = std::fs::metadata(&log).map(|m| m.len()).unwrap_or(0);
        edits.sort_by(f64::total_cmp);
        let r = run(dir, RunPlan { frames: 300, seed: 1, ..Default::default() })?;
        Ok(json!({"ok": r["ok"], "check_ms": first, "check_after_one_change_ms": again, "edit_one_object_ms": edits[2], "history_bytes_after_5_edits": bytes,
            "run": r["timing"], "errors": r["errors"], "objects": forja_core::bench::BIG.objects, "scenes": forja_core::bench::BIG_SCENES + 1, "scripts": forja_core::bench::BIG_SCRIPTS}))
    };
    let r = work();
    if keep.is_none() { let _ = std::fs::remove_dir_all(&tmp); }
    r
}

/// Sem `until` o `run` so desenha perto das fotos; com uma condicao que nunca vale, desenha todo quadro.
const DRAW_ALWAYS: &str = "false";

/// Prova de escala (docs/BENCH.md): gera um projeto com muitos modelos, texturas e sons, copiados dos arquivos
/// reais do repositorio (texturas do Codex nos tamanhos de 256 a 2048, sons do ElevenLabs, modelos .glb dos
/// testes), e mede checar, ler as cenas e rodar cada cena com a placa de video (carga e quadro p50/p95).
pub fn bench_media(m: forja_core::bench::Media, keep: Option<&Path>, frames: u32) -> Res {
    use forja_core::bench::{MEDIA_SCENES, media_model, media_sound, media_texture, media_texture_side, write_media};
    let tmp = std::env::temp_dir().join(format!("forja-midia-{}", std::process::id()));
    let dir = keep.unwrap_or(&tmp);
    if dir.exists() { return Err(format!("{} already exists; pick a new folder", dir.display())); }
    if m.models == 0 || m.textures == 0 || m.sounds == 0 { return Err("models, textures and sounds must be at least 1".into()); }
    let ms = |t: Instant| (t.elapsed().as_secs_f64() * 10_000.0).round() / 10.0;
    let work = || -> Res {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let pick = |dir: &str, ext: &str| -> Result<Vec<PathBuf>, String> {
            let mut v: Vec<PathBuf> = std::fs::read_dir(repo.join(dir)).map_err(|e| format!("{dir}: {e} (the proof uses the files from the Forja repository)"))?
                .flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == ext)).collect();
            v.sort();
            if v.is_empty() { Err(format!("no .{ext} in {dir}")) } else { Ok(v) }
        };
        let t = Instant::now();
        let models = [repo.join("test_scenes/materials/models/lamp.glb"), repo.join("crates/forja_runtime/tests/data/robot.glb")];
        let sounds = pick("test_scenes/basic/sounds", "wav")?;
        let textures = pick("crates/forja_editor/assets/materials/textures", "png")?;
        write_media(dir, m)?;
        for d in ["models", "textures", "sounds"] { std::fs::create_dir_all(dir.join(d)).map_err(|e| e.to_string())?; }
        let copy = |from: &Path, to: &str| -> Result<(), String> { std::fs::copy(from, dir.join(to)).map(|_| ()).map_err(|e| format!("{}: {e}", from.display())) };
        for i in 0..m.models { copy(&models[i as usize % models.len()], &media_model(i))?; }
        for i in 0..m.sounds { copy(&sounds[i as usize % sounds.len()], &media_sound(i))?; }
        // Cada textura do Codex sai uma vez em cada tamanho; as copias reaproveitam o arquivo pronto.
        let mut made: std::collections::HashMap<(usize, u32), PathBuf> = Default::default();
        for i in 0..m.textures {
            let (src, side) = (i as usize % textures.len(), media_texture_side(i));
            let to = media_texture(i);
            if let Some(f) = made.get(&(src, side)) { copy(f, &to)?; continue; }
            let img = image::open(&textures[src]).map_err(|e| format!("{}: {e}", textures[src].display()))?;
            let file = dir.join(&to);
            img.resize_exact(side, side, image::imageops::FilterType::Triangle).save_with_format(&file, image::ImageFormat::Png).map_err(|e| e.to_string())?;
            made.insert((src, side), file);
        }
        // FORJA_TEXTURAS=astc or bc7: the textures as they are in the app for a phone or for a computer, to measure the memory.
        let card = match std::env::var("FORJA_TEXTURAS").as_deref() { Ok("astc") => Some(Card::Phone), Ok("bc7") => Some(Card::Computer), _ => None };
        let packed = match card { Some(c) => Some(crate::textures::in_place(dir, c)?.json()), None => None };
        let make_ms = ms(t);
        let disk: u64 = ["models", "textures", "sounds"].iter().flat_map(|d| std::fs::read_dir(dir.join(d)).into_iter().flatten().flatten()).filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum();
        let t = Instant::now();
        let c = check(dir)?;
        let check_ms = ms(t);
        let t = Instant::now();
        for (name, ..) in MEDIA_SCENES { ops::load_scene(dir, name)?; }
        let read_ms = ms(t);
        // Primeira execucao: inclui compilar os shaders da placa de video. Fica de fora das cenas, que medem a carga quente.
        let cold = run(dir, RunPlan { scene: Some(MEDIA_SCENES[0].0.to_string()), frames: 2, seed: 1, screenshots: vec![2], ..Default::default() })?;
        let mut scenes = serde_json::Map::new();
        for (k, (name, ..)) in MEDIA_SCENES.iter().enumerate() {
            let s = forja_core::bench::media_scene(m, k);
            let n = |key: &str| s["objects"].as_array().unwrap().iter().filter(|o| !o["components"][key].is_null()).count();
            let plan = RunPlan { scene: Some(name.to_string()), frames, seed: 1, screenshots: vec![frames], until: Some(DRAW_ALWAYS.into()), ..Default::default() };
            let r = run(dir, plan)?;
            scenes.insert(name.to_string(), json!({"ok": r["ok"], "objects": s["objects"].as_array().unwrap().len(), "models": n("model"),
                "textured": s["objects"].as_array().unwrap().iter().filter(|o| o.pointer("/components/mesh/texture").is_some_and(|t| !t.is_null())).count(),
                "sounds": n("audio"), "load_ms": r["timing"]["load_ms"], "frame_ms": r["timing"]["frame_ms"], "errors": r["errors"]}));
        }
        // Percurso (peca 20): a camera anda de ponta a ponta; o jogo conta as malhas desenhadas a cada quadro.
        let path_frames = (forja_core::bench::PATH_SECONDS * 60.0) as u32;
        // SAFETY: so esta linha de execucao mexe no ambiente, antes de abrir o jogo.
        unsafe { std::env::set_var("FORJA_SERIE", "1") };
        let p = run(dir, RunPlan { scene: Some(forja_core::bench::PATH_SCENE.into()), frames: path_frames, seed: 1, screenshots: vec![path_frames], until: Some(DRAW_ALWAYS.into()), ..Default::default() });
        unsafe { std::env::remove_var("FORJA_SERIE") };
        let p = p?;
        let t = &p["timing"];
        let worst = t["per_second"].as_array().and_then(|v| v.iter().max_by(|a, b| a["max_ms"].as_f64().partial_cmp(&b["max_ms"].as_f64()).unwrap())).cloned();
        let path = json!({"ok": p["ok"], "objects": forja_core::bench::media_path_scene(m)["objects"].as_array().map(|v| v.len()), "length_m": forja_core::bench::PATH_LENGTH,
            "frames": path_frames, "load_ms": t["load_ms"], "frame_ms": t["frame_ms"], "fps_avg": t["frame_ms"]["avg"].as_f64().map(|a| (1000.0 / a).round()),
            "drawn": t["drawn"], "regions": t["regions"], "worst_second": worst, "per_second": t["per_second"], "errors": p["errors"]});
        Ok(json!({"ok": c["ok"] == true && scenes.values().all(|s| s["ok"] == true) && p["ok"] == true, "path": path, "models": m.models, "textures": m.textures, "sounds": m.sounds,
            "media_mb": (disk as f64 / 1e5).round() / 10.0, "make_ms": make_ms, "check_ms": check_ms, "check_errors": c["errors"], "read_scenes_ms": read_ms, "first_load_ms": cold["timing"]["load_ms"],
            "frames": frames, "render": true, "scenes": scenes, "project": keep.map(|p| p.display().to_string()), "textures_packed": packed}))
    };
    let r = work();
    if keep.is_none() { let _ = std::fs::remove_dir_all(&tmp); }
    r
}

/// Cena de estresse numa pasta temporaria, rodada sem janela; devolve so as medidas.
pub fn bench(s: forja_core::bench::Stress, frames: u32) -> Res {
    let dir = std::env::temp_dir().join(format!("forja-bench-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    forja_core::bench::write_project(&dir, s)?;
    let r = run(&dir, RunPlan { frames, seed: 1, ..Default::default() });
    let _ = std::fs::remove_dir_all(&dir);
    let r = r?;
    Ok(json!({"ok": r["ok"], "objects": s.objects, "bodies": s.bodies, "scripts": s.scripts, "frames": r["frames"],
        "timing": r["timing"], "errors": r["errors"], "render": false}))
}

pub fn play(root: &Path) -> Res {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    ops::load_project(&root)?;
    let s = Command::new(player()?).arg(&root).env("FORJA_SAVE_DIR", root.join(".forja")).status().map_err(|e| e.to_string())?;
    Ok(json!({"ok": s.success()}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closed_game_shows_its_first_error() {
        let mut log = String::from("start\n\x1b[2m10:00\x1b[0m \x1b[31mERROR\x1b[0m the card refused it\nCaused by:\n  too many images\n");
        for i in 0..40 { log += &format!("\x1b[33m WARN\x1b[0m leftover {i}\n"); }
        let said = last_words(&log);
        assert!(said.starts_with("10:00 ERROR the card refused it\nCaused by:\n  too many images\n") && said.ends_with(" WARN leftover 39"), "{said}");
        assert!(!said.contains('\x1b') && said.lines().count() == 26, "{said}");
        assert_eq!(last_words("one\ntwo"), "one\ntwo");
        assert_eq!(last_words("one\nthread 'main' panicked at x.rs"), "one\nthread 'main' panicked at x.rs");
    }

    #[test]
    fn two_runs_at_once_do_not_share_the_folder() {
        let root = std::env::temp_dir().join(format!("forja-api-{}-pastas", std::process::id()));
        let a = run_dir(&root).unwrap();
        let b = run_dir(&root).unwrap();
        assert!(a.0.ends_with("run") && a.0 != b.0, "{:?} {:?}", a.0, b.0);
        drop(a);
        assert!(run_dir(&root).unwrap().0.ends_with("run"), "livre de novo quando a primeira acaba");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn prefab_tool_creates_places_and_applies() {
        let root = std::env::temp_dir().join(format!("forja-api-{}-prefab", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Test", "com.test.game").unwrap();
        let call = |v: Value| prefab(&root, "mcp", serde_json::from_value(v).unwrap());
        let e: SceneEdit = serde_json::from_value(json!({"scene": "main", "upsert": [
            {"id": "coin", "position": [2, 1, 0], "components": {"mesh": {"shape": "cylinder", "color": "#ffcc00"}}},
            {"id": "shine", "parent": "coin", "components": {"light": {"kind": "point", "intensity": 800}}}]})).unwrap();
        scene_edit(&root, "mcp", e).unwrap();
        let out = call(json!({"action": "create", "scene": "main", "id": "coin", "name": "coin"})).unwrap();
        assert_eq!(out["files_written"], json!(["prefabs/coin.prefab.json"]));
        assert!(out["issues"].as_array().unwrap().iter().all(|i| i["level"] != "error"), "{out}");
        call(json!({"action": "place", "scene": "main", "id": "coin2", "name": "coin", "position": [5, 1, 0]})).unwrap();
        // scene_edit with only "prefab" brings the parts too.
        let e: SceneEdit = serde_json::from_value(json!({"scene": "main", "upsert": [{"id": "coin3", "prefab": "coin"}]})).unwrap();
        assert_eq!(scene_edit(&root, "mcp", e).unwrap()["created"], json!(["coin3", "coin3/shine"]));
        let e: SceneEdit = serde_json::from_value(json!({"scene": "main", "upsert": [{"id": "coin2", "components": {"mesh": {"color": "#ff0000"}}}]})).unwrap();
        scene_edit(&root, "mcp", e).unwrap();
        let ch = call(json!({"action": "changes", "scene": "main", "id": "coin2"})).unwrap();
        assert_eq!(ch["changes"], json!([{"field": "/components/mesh/color", "prefab": "#ffcc00"}]));
        call(json!({"action": "apply", "scene": "main", "id": "coin2", "field": "/components/mesh/color"})).unwrap();
        let s = ops::load_scene(&root, "main").unwrap();
        assert!(s.objects.iter().filter(|o| o.prefab.is_some()).all(|o| o.components.mesh.as_ref().unwrap().color == "#ff0000"));
        assert!(call(json!({"action": "explode"})).unwrap_err().contains("unknown action"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn parallel_edits_keep_everything() {
        let root = std::env::temp_dir().join(format!("forja-api-{}-parallel", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.jogo").unwrap();
        let jobs: Vec<_> = (0..8).map(|i| {
            let root = root.clone();
            std::thread::spawn(move || {
                let e: SceneEdit = serde_json::from_value(json!({"scene": "main", "upsert": [{"id": format!("o{i}")}]})).unwrap();
                scene_edit(&root, "mcp", e).unwrap()["history"].as_u64().unwrap()
            })
        }).collect();
        let mut seqs: Vec<u64> = jobs.into_iter().map(|j| j.join().unwrap()).collect();
        seqs.sort();
        assert_eq!(seqs, (1..=8).collect::<Vec<_>>(), "cada edicao tem seu numero");
        let s = ops::load_scene(&root, "main").unwrap();
        assert!((0..8).all(|i| s.objects.iter().any(|o| o.id == format!("o{i}"))), "nenhuma edicao se perdeu");
    }

    /// Os exemplos do manual de scripts compilam e so usam funcoes que existem, com o numero certo de parametros.
    #[test]
    fn script_manual_examples_are_valid() {
        let md = [include_str!("script.md"), include_str!("video.md"), include_str!("mixamo.md")].join("\n");
        let blocks: Vec<&str> = md.split("```rust").skip(1).map(|b| b.split("```").next().unwrap()).collect();
        assert!(blocks.len() >= 6);
        for b in blocks {
            assert_eq!(syntax_error(b), None, "{b}");
            let bad: Vec<_> = forja_core::rhai_lex::check(b);
            assert!(bad.is_empty(), "{bad:?}\n{b}");
        }
    }

    /// A IA grava dados pelo MCP e ve o erro com arquivo e linha; JSON quebrado nao e gravado; o check soma os erros.
    #[test]
    fn data_write_and_check() {
        let root = std::env::temp_dir().join(format!("forja-api-{}-dados", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        create(&root, "Meu Jogo", "com.teste.data").unwrap();
        data_write(&root, "t", "data/grupos.json", r#"{"a": {}, "b": {}}"#).unwrap();
        data_write(&root, "t", "data/_rules.json", r#"{"itens": {"fields": {"grupo": {"ref": "grupos", "required": true}}}}"#).unwrap();
        let r = data_write(&root, "t", "data/itens.json", "[\n {\"id\": \"x\", \"grupo\": \"a\"},\n {\"id\": \"y\", \"grupo\": \"c\"}\n]").unwrap();
        assert_eq!((r["ok"].clone(), r["issues"][0]["file"].clone(), r["issues"][0]["line"].clone()), (json!(false), json!("data/itens.json"), json!(3)), "{r:#}");
        assert!(r["history"].is_u64());
        let c = check(&root).unwrap();
        assert_eq!((c["ok"].clone(), c["errors"].clone()), (json!(false), json!(1)), "{c:#}");
        let r = data_write(&root, "t", "data/itens.json", "[{\"id\": ").unwrap();
        assert_eq!(r["written"], false);
        assert!(std::fs::read_to_string(root.join("data/itens.json")).unwrap().contains("\"y\""));
        assert!(data_write(&root, "t", "scripts/x.json", "{}").is_err());
        assert!(data_write(&root, "t", "data/../forja.json", "{}").is_err());
        data_write(&root, "t", "data/itens.json", r#"[{"id": "x", "grupo": "b"}]"#).unwrap();
        assert_eq!(check(&root).unwrap()["ok"], true);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Prova da peca 14: o catalogo de 80 itens de test_scenes/data confere em menos de 1 s, e uma referencia
    /// quebrada aparece com arquivo, linha e o id parecido.
    #[test]
    fn catalog_of_80_items_checks_fast() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/data");
        let root = std::env::temp_dir().join(format!("forja-api-{}-catalogo", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["", "data", "scenes", "scripts"] { std::fs::create_dir_all(root.join(d)).unwrap(); }
        for f in ["forja.json", "data/items.json", "data/groups.json", "data/day_rules.json", "data/_rules.json", "scenes/main.scene.json", "scripts/catalog.rhai"] { std::fs::copy(src.join(f), root.join(f)).unwrap(); }
        let t = Instant::now();
        assert_eq!(check(&root).unwrap()["ok"], true);
        let itens = std::fs::read_to_string(root.join("data/items.json")).unwrap().replacen("\"grupo\": \"raro\"", "\"grupo\": \"rar\"", 1);
        std::fs::write(root.join("data/items.json"), itens).unwrap();
        let c = check(&root).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(c["errors"], 1, "{c:#}");
        let i = &c["data"][0];
        assert_eq!((i["file"].as_str(), i["line"].as_u64(), i["fix"].as_str()), (Some("data/items.json"), Some(5), Some("Did you mean 'raro'?")), "{c:#}");
        assert!(ms < 1000.0, "duas conferencias em {ms:.0} ms");
        eprintln!("catalogo de 80 itens: duas conferencias do projeto em {ms:.1} ms");
    }

    /// A IA ve o que falta traduzir e preenche; chave usada sem texto aparece em unknown_keys.
    #[test]
    fn languages_list_and_fill() {
        let root = std::env::temp_dir().join(format!("forja-api-{}-languages", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        create(&root, "Jogo", "com.teste.languages").unwrap();
        scene_edit(&root, "t", SceneEdit { scene: "main".into(), upsert: vec![json!({"id": "titulo", "components": {"text": {"text": "@menu.titulo"}}}).as_object().unwrap().clone()], remove: vec![], settings: None, paint: vec![] }).unwrap();
        language_set(&root, "t", "pt", json!({"menu.titulo": "Meu Jogo", "menu.jogar": "Jogar"}).as_object().unwrap()).unwrap();
        let r = language_set(&root, "t", "en", json!({"menu.jogar": "Play"}).as_object().unwrap()).unwrap();
        assert_eq!(r["missing"], json!(["menu.titulo"]));
        script_write(&root, "t", "scripts/a.rhai", "fn on_start() { log(t(\"fim\")); }").unwrap();
        scene_edit(&root, "t", SceneEdit { scene: "main".into(), upsert: vec![json!({"id": "titulo", "components": {"script": {"path": "scripts/a.rhai"}}}).as_object().unwrap().clone()], remove: vec![], settings: None, paint: vec![] }).unwrap();
        let l = languages(&root).unwrap();
        assert_eq!(l["main_language"], "pt");
        assert_eq!(l["missing"], json!({"en": ["menu.titulo"]}));
        assert_eq!(l["unknown_keys"], json!(["fim"]));
        assert!(language_set(&root, "t", "en", json!({"x": 3}).as_object().unwrap()).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Com um editor aberto, a edicao da IA chega ao hub dele na hora, so com o que mudou.
    #[test]
    fn mcp_edits_reach_the_open_editor() {
        let root = std::env::temp_dir().join(format!("forja-api-{}-live", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.jogo").unwrap();
        let hub: &'static live::Hub = Box::leak(Box::default());
        let rx = hub.subscribe("editor");
        let _srv = live::net::serve(&root, hub).unwrap();
        let e: SceneEdit = serde_json::from_value(json!({"scene": "main", "upsert": [{"id": "moeda", "position": [1, 2, 3]}]})).unwrap();
        scene_edit(&root, "mcp", e).unwrap();
        let p = rx.recv_timeout(std::time::Duration::from_secs(1)).expect("patch da cena");
        assert_eq!(p.by, "mcp");
        assert_eq!(p.change, live::Change::Scene { scene: "main".into(), upsert: vec![json!({"id": "moeda", "position": [1.0, 2.0, 3.0], "components": {}})], remove: vec![], settings: None, order: None, place: Default::default() });
        script_write(&root, "mcp", "scripts/a.rhai", "fn on_start() {}\n").unwrap();
        let p = rx.recv_timeout(std::time::Duration::from_secs(1)).expect("patch do script");
        assert!(matches!(p.change, live::Change::Script { ref path, .. } if path == "scripts/a.rhai"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Prova F25 (IA pelo MCP): na cena neutra test_scenes/tilemap, cada pedido de pintura (lote de casas, area, balde e
    /// apagar) chega ao editor aberto, que aplica a mudanca; cada pedido e um passo de desfazer. Mede e mostra o tempo
    /// de cada pedido (gravar + chegar + aplicar no editor) num mapa de 200 x 50; sem limite por relogio no teste.
    #[test]
    fn mcp_paints_tiles_and_editor_follows() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/tilemap");
        let root = std::env::temp_dir().join(format!("forja-api-{}-blocos", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["scenes", "images"] { std::fs::create_dir_all(root.join(d)).unwrap(); }
        for f in ["forja.json", "scenes/main.scene.json", "images/tilemap.png", "images/character.png"] { std::fs::copy(src.join(f), root.join(f)).unwrap(); }
        let hub: &'static live::Hub = Box::leak(Box::default());
        let rx = hub.subscribe("editor");
        let _srv = live::net::serve(&root, hub).unwrap();
        let mut editor = ops::load_scene(&root, "main").unwrap();
        let map = |s: &Scene| s.objects.iter().find(|o| o.id == "mapa").unwrap().components.tilemap.as_ref().unwrap().map.clone();
        let follow = |editor: &mut Scene| {
            let p = rx.recv_timeout(Duration::from_secs(2)).expect("o editor recebe o pedido");
            assert_eq!(p.by, "mcp");
            p.change.apply(editor).unwrap();
        };
        let ground: Vec<[i64; 2]> = (0..200).map(|c| [c, 49]).chain((20..40).map(|c| [c, 40])).collect();
        let asks = [
            ("lote de 220 casas (o mapa cresce para 200 x 50)", json!([{"id": "mapa", "tile": 1, "cells": ground}])),
            ("area de 100 x 15", json!([{"id": "mapa", "tile": 2, "rect": [50, 20, 100, 15]}])),
            ("balde no vazio (~8 mil casas)", json!([{"id": "mapa", "tile": 3, "fill": [0, 0]}])),
            ("apagar: balde de volta e 20 casas", json!([{"id": "mapa", "tile": -1, "fill": [0, 0]}, {"id": "mapa", "tile": -1, "cells": (20..40).map(|c| [c, 40]).collect::<Vec<_>>()}])),
        ];
        let mut maps = vec![map(&editor)];
        let mut seqs = vec![];
        for (what, paint) in asks {
            let t = Instant::now();
            let e = SceneEdit { scene: "main".into(), paint: serde_json::from_value(paint).unwrap(), ..Default::default() };
            let r = scene_edit(&root, "mcp", e).unwrap();
            follow(&mut editor);
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(r["changed"], json!(["mapa"]), "{r:#}");
            let disk = ops::load_scene(&root, "main").unwrap();
            assert_eq!(map(&editor), map(&disk), "{what}: o editor ve o mesmo que o disco");
            eprintln!("pintar pelo MCP, {what}: {ms:.2} ms (gravar + chegar + aplicar no editor)");
            seqs.push(r["history"].as_u64().unwrap());
            maps.push(map(&disk));
        }
        let m = &maps[1];
        assert_eq!((m.len(), m[0].len()), (50, 200), "o mapa cresceu para 200 x 50");
        assert!(m[49].chars().all(|c| c == '1') && m[40][20..40].chars().all(|c| c == '1'));
        assert!(maps[2][20][50..150].chars().all(|c| c == '2') && maps[3][0].chars().all(|c| c == '3'));
        let mut left = maps[2].clone();
        left[40].replace_range(20..40, &".".repeat(20));
        assert_eq!(maps[4], left, "o balde e as casas apagaram o que foi pintado, so sobrou o resto");
        let whole = json!([{"id": "mapa", "components": {"tilemap": {"map": maps[2]}}}]).to_string().len();
        let area = json!([{"id": "mapa", "tile": 2, "rect": [50, 20, 100, 15]}]).to_string().len();
        eprintln!("pedido da area: {whole} bytes reescrevendo map no upsert, {area} bytes com paint");
        let bytes = std::fs::metadata(root.join(history::FILE)).unwrap().len();
        eprintln!("historico depois de {} pedidos num mapa de 200 x 50: {} KB", seqs.len(), bytes / 1024);
        // Um passo de desfazer por pedido, do mais novo ao mais velho; o editor acompanha cada um.
        for (i, seq) in seqs.iter().enumerate().rev() {
            let t = Instant::now();
            undo(&root, "mcp", *seq).unwrap();
            follow(&mut editor);
            eprintln!("desfazer o pedido {}: {:.2} ms", i + 1, t.elapsed().as_secs_f64() * 1000.0);
            assert_eq!(map(&ops::load_scene(&root, "main").unwrap()), maps[i], "desfazer {} volta um passo", i + 1);
            assert_eq!(map(&editor), maps[i]);
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
