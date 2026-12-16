//! Operacoes da Forja. A CLI e o MCP chamam exatamente estas funcoes.
use forja_core::{ops, validate::{script_error, syntax_error, validate}, *};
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
}

pub fn guide(topic: &str) -> Res {
    let schema = |v: schemars::Schema| serde_json::to_value(v).unwrap();
    Ok(match topic {
        "" | "overview" => json!(include_str!("guide.md")),
        "script" => json!(include_str!("script.md")),
        "components" => schema(schemars::schema_for!(Components)),
        "object" => schema(schemars::schema_for!(GameObject)),
        "settings" => schema(schemars::schema_for!(SceneSettings)),
        "run" => schema(schemars::schema_for!(RunPlan)),
        one => {
            let all = schema(schemars::schema_for!(Components));
            let p = all["properties"].get(one).ok_or_else(|| format!("topico '{one}' nao existe. Use overview, script, components, object, settings, run ou um componente: {}",
                all["properties"].as_object().unwrap().keys().cloned().collect::<Vec<_>>().join(", ")))?;
            let name = p.to_string().split("$defs/").nth(1).and_then(|s| s.split('"').next()).unwrap_or("").to_string();
            let mut d = all["$defs"][&name].clone();
            // Junta os tipos citados (formas, ancoras) para o esquema ficar completo sozinho.
            let text = d.to_string();
            let used: serde_json::Map<String, Value> = all["$defs"].as_object().unwrap().iter().filter(|(k, _)| text.contains(&format!("$defs/{k}\""))).map(|(k, v)| (k.clone(), v.clone())).collect();
            if !used.is_empty() { d["$defs"] = Value::Object(used); }
            d
        }
    })
}

pub fn create(root: &Path, name: &str, bundle: &str) -> Res {
    let ok = bundle.split('.').count() >= 2 && bundle.split('.').all(|p| p.starts_with(|c: char| c.is_ascii_lowercase()) && p.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()));
    if !ok { return Err(format!("bundle_id invalido '{bundle}'. Use letras minusculas e pontos, como com.estudio.jogo")); }
    ops::create_project(root, name, bundle)?;
    info(root)
}

pub fn info(root: &Path) -> Res {
    let p = ops::load_project(root)?;
    let mut files = vec![];
    for d in ["scripts", "models", "images", "sounds"] { walk(root, &root.join(d), &mut files); }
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
    ids.iter().map(|id| s.objects.iter().find(|o| &o.id == id).map(|o| json!(o)).ok_or_else(|| format!("objeto '{id}' nao existe"))).collect::<Result<Vec<_>, _>>().map(Value::Array)
}

pub fn scene_edit(root: &Path, e: SceneEdit) -> Res {
    ops::load_project(root)?;
    let exists = ops::scene_path(root, &e.scene)?.exists();
    let mut s = if exists { ops::load_scene(root, &e.scene)? } else { Scene { settings: Default::default(), objects: vec![] } };
    let removed = if e.remove.is_empty() { vec![] } else { ops::remove(&mut s, &e.remove)? };
    let (created, changed) = ops::upsert(&mut s, &e.upsert.into_iter().map(Value::Object).collect::<Vec<_>>())?;
    if let Some(p) = e.settings {
        let mut v = json!(s.settings);
        ops::merge(&mut v, &Value::Object(p));
        s.settings = serde_json::from_value(v).map_err(|e| format!("settings: {e}"))?;
    }
    ops::save_scene(root, &e.scene, &s)?;
    Ok(json!({"created": created, "changed": changed, "removed": removed, "issues": validate(root, &s)}))
}

pub fn script_write(root: &Path, path: &str, source: &str) -> Res {
    ops::load_project(root)?;
    if !path.ends_with(".rhai") { return Err("o caminho precisa terminar em .rhai".into()); }
    let p = ops::inside(root, path)?;
    ops::write(&p, source)?;
    Ok(match script_error(&p) { None => json!({"written": path, "ok": true}), Some(e) => json!({"written": path, "ok": false, "error": e}) })
}

pub fn check(root: &Path) -> Res {
    let p = ops::load_project(root)?;
    let mut all = serde_json::Map::new();
    let mut errors = 0;
    let scenes = ops::list_scenes(root);
    if !scenes.contains(&p.start_scene) { return Err(format!("a cena inicial '{}' nao existe", p.start_scene)); }
    for n in scenes {
        let v = match ops::load_scene(root, &n) { Ok(s) => json!(validate(root, &s)), Err(e) => json!([{"level": "error", "code": "parse", "message": e}]) };
        errors += v.as_array().unwrap().iter().filter(|i| i["level"] == "error").count();
        all.insert(n, v);
    }
    Ok(json!({"ok": errors == 0, "errors": errors, "scenes": all}))
}

fn player() -> Result<PathBuf, String> {
    if let Some(p) = std::env::var_os("FORJA_PLAYER") { return Ok(p.into()); }
    let p = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("forja_player");
    if p.is_file() { Ok(p) } else { Err(format!("falta {}. Rode: cargo build -p forja_player", p.display())) }
}

pub fn run(root: &Path, plan: RunPlan) -> Res {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let project = ops::load_project(&root)?;
    let name = plan.scene.clone().unwrap_or(project.start_scene);
    let bad: Vec<_> = validate(&root, &ops::load_scene(&root, &name)?).into_iter().filter(|i| i.level == "error").collect();
    if !bad.is_empty() { return Ok(json!({"ok": false, "stage": "validate", "issues": bad})); }
    if plan.frames == 0 || plan.frames > 36000 { return Err("frames precisa ficar entre 1 e 36000".into()); }
    if plan.screen.iter().any(|v| !(64..=4096).contains(v)) { return Err("screen precisa ficar entre 64 e 4096".into()); }
    if let Some(f) = plan.screenshots.iter().find(|f| **f == 0 || **f > plan.frames) { return Err(format!("captura no quadro {f}, fora de 1 a {}", plan.frames)); }
    for (n, x) in plan.bot.iter().map(|x| ("bot", x)).chain(plan.until.iter().map(|x| ("until", x))).chain(plan.expect.iter().map(|x| ("expect", x))) {
        if let Some(e) = syntax_error(x) { return Err(format!("{n}: {e}")); }
    }
    let out = root.join(".forja/run");
    let _ = std::fs::remove_dir_all(&out);
    let file = out.join("plan.json");
    ops::write(&file, &serde_json::to_string(&plan).unwrap())?;
    let log = std::fs::File::create(out.join("log.txt")).map_err(|e| e.to_string())?;
    let mut child = Command::new(player()?).arg(&root).arg("--plan").arg(&file).arg("--out").arg(&out)
        .stdin(std::process::Stdio::null()).stdout(log.try_clone().map_err(|e| e.to_string())?).stderr(log).spawn().map_err(|e| e.to_string())?;
    let start = Instant::now();
    loop {
        if child.try_wait().map_err(|e| e.to_string())?.is_some() { break; }
        if start.elapsed() > Duration::from_secs(180) { let _ = child.kill(); let _ = child.wait(); return Err("a execucao travou e foi encerrada apos 180 s".into()); }
        std::thread::sleep(Duration::from_millis(15));
    }
    match std::fs::read_to_string(out.join("report.json")) {
        Ok(s) => serde_json::from_str(&s).map_err(|e| e.to_string()),
        Err(_) => {
            let l = std::fs::read_to_string(out.join("log.txt")).unwrap_or_default();
            let tail: Vec<&str> = l.lines().rev().take(25).collect();
            Err(format!("o jogo fechou sem relatorio:\n{}", tail.into_iter().rev().collect::<Vec<_>>().join("\n")))
        }
    }
}

pub fn play(root: &Path) -> Res {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    ops::load_project(&root)?;
    let s = Command::new(player()?).arg(&root).env("FORJA_SAVE_DIR", root.join(".forja")).status().map_err(|e| e.to_string())?;
    Ok(json!({"ok": s.success()}))
}
