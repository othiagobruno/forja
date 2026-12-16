//! Verifica uma cena e explica cada problema com o conserto, para a IA corrigir sozinha.
use crate::*;
use std::{collections::{HashMap, HashSet}, path::Path};

#[derive(Serialize, Clone, Debug)]
pub struct Issue {
    pub level: &'static str,
    pub code: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub object: String,
    pub message: String,
    pub fix: String,
}

pub fn validate(root: &Path, scene: &Scene) -> Vec<Issue> {
    let mut out = vec![];
    let mut add = |level, code, object: &str, message: String, fix: &str| out.push(Issue { level, code, object: object.into(), message, fix: fix.into() });
    let parents: HashMap<&str, Option<&str>> = scene.objects.iter().map(|o| (o.id.as_str(), o.parent.as_deref())).collect();
    let mut seen = HashSet::new();
    for c in [&scene.settings.sky_color, &scene.settings.ambient_color] {
        if parse_color(c).is_none() { add("error", "bad_color", "", format!("cor invalida '{c}' em settings"), "use #rrggbb"); }
    }
    for o in &scene.objects {
        let id = o.id.as_str();
        let c = &o.components;
        if !seen.insert(id) { add("error", "duplicate_id", id, "id repetido".into(), "use um id unico"); }
        if let Some(p) = &o.parent && !parents.contains_key(p.as_str()) {
            add("error", "missing_parent", id, format!("o pai '{p}' nao existe"), "crie o pai ou remova parent");
        }
        let (mut cur, mut steps) = (o.parent.as_deref(), 0);
        while let Some(p) = cur {
            steps += 1;
            if p == id || steps > scene.objects.len() { add("error", "parent_cycle", id, "o objeto e pai de si mesmo".into(), "corrija parent"); break; }
            cur = parents.get(p).copied().flatten();
        }
        let files = [c.model.as_ref().map(|m| &m.path), c.sprite.as_ref().map(|m| &m.image), c.mesh.as_ref().and_then(|m| m.texture.as_ref()),
            c.script.as_ref().map(|m| &m.path), c.audio.as_ref().map(|m| &m.path)];
        for f in files.into_iter().flatten() {
            match ops::inside(root, f) {
                Err(e) => add("error", "bad_path", id, e, "use um caminho relativo ao projeto"),
                Ok(p) if !p.is_file() => add("error", "missing_file", id, format!("arquivo '{f}' nao existe"), "crie o arquivo ou corrija o caminho"),
                Ok(p) if f.ends_with(".rhai") => if let Some(e) = script_error(&p) {
                    add("error", "script_syntax", id, format!("{f}: {e}"), "corrija a linha indicada");
                } else {
                    for (code, line, col, m) in crate::rhai_lex::check(&std::fs::read_to_string(&p).unwrap_or_default()) {
                        let (level, fix) = if code == "wrong_arity" { ("error", "corrija o numero de parametros") } else { ("warning", "corrija o nome da funcao") };
                        add(level, code, id, format!("{f}:{line}:{col}: {m}"), fix);
                    }
                },
                _ => {}
            }
        }
        let colors = [c.mesh.as_ref().map(|m| &m.color), c.sprite.as_ref().map(|m| &m.color), c.light.as_ref().map(|m| &m.color), c.particles.as_ref().map(|m| &m.color),
            c.text.as_ref().map(|m| &m.color), c.button.as_ref().map(|m| &m.color), c.bar.as_ref().map(|m| &m.color)];
        for x in colors.into_iter().flatten() {
            if parse_color(x).is_none() { add("error", "bad_color", id, format!("cor invalida '{x}'"), "use #rrggbb ou #rrggbbaa"); }
        }
        if o.scale.iter().any(|v| *v <= 0.0) { add("error", "bad_scale", id, "scale precisa ser maior que 0".into(), "use valores positivos"); }
        let sizes = [c.mesh.as_ref().map(|m| m.size), c.collider.as_ref().and_then(|m| m.size)];
        if sizes.into_iter().flatten().flatten().any(|v| v <= 0.0) { add("error", "bad_size", id, "size precisa ser maior que 0".into(), "use valores positivos"); }
        if let Some(col) = &c.collider && col.shape.is_none() && c.mesh.is_none() {
            add("error", "collider_without_shape", id, "collider sem shape e sem mesh".into(), "defina collider.shape e collider.size");
        }
        if let Some(b) = &c.rigidbody {
            if b.mass <= 0.0 { add("error", "bad_mass", id, "mass precisa ser maior que 0".into(), "use um valor positivo"); }
            if c.collider.is_none() { add("warning", "body_without_collider", id, "rigidbody sem collider atravessa tudo".into(), "adicione \"collider\": {}"); }
            if o.parent.is_some() && b.kind == BodyKind::Dynamic { add("warning", "nested_body", id, "corpo dinamico dentro de outro objeto".into(), "deixe o corpo dinamico na raiz"); }
        }
        if let Some(v) = &c.vehicle {
            if c.collider.is_none() || c.rigidbody.as_ref().is_none_or(|b| b.kind != BodyKind::Dynamic) {
                add("error", "vehicle_body", id, "vehicle precisa de corpo dinamico e collider".into(), "adicione \"rigidbody\": {\"kind\": \"dynamic\", \"mass\": 1000} e \"collider\": {}");
            }
            if v.wheels.len() < 2 { add("error", "vehicle_wheels", id, "vehicle precisa de pelo menos 2 rodas".into(), "liste as rodas em vehicle.wheels"); }
            if !v.wheels.iter().any(|w| w.drive) { add("warning", "vehicle_no_drive", id, "nenhuma roda recebe o motor".into(), "use \"drive\": true nas rodas de tracao"); }
            if [v.wheel_radius, v.max_speed, v.suspension_hz].iter().any(|x| *x <= 0.0) || [v.engine_force, v.brake_force, v.grip, v.suspension_travel, v.suspension_damping].iter().any(|x| *x < 0.0) {
                add("error", "vehicle_value", id, "valor invalido em vehicle".into(), "wheel_radius, max_speed e suspension_hz maiores que 0; os outros nao podem ser negativos");
            }
            for w in &v.wheels {
                match scene.objects.iter().find(|x| x.id == w.object) {
                    None => add("error", "missing_wheel", id, format!("a roda '{}' nao existe", w.object), "crie o objeto da roda com parent no carro"),
                    Some(x) if x.parent.as_deref() != Some(id) => add("error", "wheel_parent", id, format!("a roda '{}' nao e filha do carro", w.object), "defina parent com o id do carro"),
                    Some(x) if x.components.collider.is_some() => add("warning", "wheel_collider", &x.id, "roda com collider atrapalha a suspensao".into(), "remova o collider da roda"),
                    _ => {}
                }
            }
        }
        if let Some(t) = c.camera.as_ref().and_then(|m| m.follow.as_ref()) && !parents.contains_key(t.as_str()) {
            add("error", "missing_target", id, format!("camera.follow aponta para '{t}', que nao existe"), "corrija o id");
        }
    }
    match scene.objects.iter().filter(|o| o.active && o.components.camera.is_some()).count() {
        0 => add("error", "no_camera", "", "a cena nao tem camera ativa".into(), "crie um objeto com \"camera\": {}"),
        1 => {}
        _ => add("warning", "many_cameras", "", "mais de uma camera ativa; so a primeira aparece".into(), "deixe uma ativa"),
    }
    if !scene.objects.iter().any(|o| o.active && o.components.light.is_some()) && scene.objects.iter().any(|o| o.components.mesh.is_some()) {
        add("warning", "no_light", "", "a cena nao tem luz".into(), "crie uma light directional");
    }
    let shadows = scene.objects.iter().filter(|o| o.active && o.components.light.as_ref().is_some_and(|l| l.shadows)).count();
    if shadows > 1 { add("warning", "mobile_shadows", "", format!("{shadows} luzes com sombra pesam no celular"), "deixe sombra so na luz principal"); }
    out
}

/// Erro de sintaxe de um script, com linha e coluna.
pub fn script_error(path: &Path) -> Option<String> {
    let src = match std::fs::read_to_string(path) { Ok(s) => s, Err(e) => return Some(e.to_string()) };
    syntax_error(&src)
}
/// Limites de memoria dos scripts: um texto, lista ou recursao sem fim vira erro em vez de travar o
/// aparelho. O motor e a checagem de sintaxe usam os mesmos.
pub fn limit(e: &mut rhai::Engine) {
    e.set_max_string_size(65_536);
    e.set_max_array_size(10_000);
    e.set_max_map_size(10_000);
    e.set_max_call_levels(64);
    e.set_max_expr_depths(64, 32);
}

pub fn syntax_error(src: &str) -> Option<String> {
    let mut e = rhai::Engine::new();
    limit(&mut e);
    e.compile(src).err().map(|e| {
        let m = e.to_string();
        if m.contains("reserved keyword") { format!("{m}. Palavra reservada da linguagem: escolha outro nome") } else { m }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn vehicle_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id":"cam","components":{"camera":{}}}), json!({"id":"solta"}),
            json!({"id":"carro","components":{"vehicle":{"wheels":[{"object":"solta"},{"object":"nada"}],"max_speed":0}}})]).unwrap();
        let codes: Vec<_> = validate(Path::new("/"), &s).into_iter().map(|i| i.code).collect();
        for c in ["vehicle_body", "vehicle_no_drive", "vehicle_value", "wheel_parent", "missing_wheel"] { assert!(codes.contains(&c), "{c}: {codes:?}"); }
    }
}
