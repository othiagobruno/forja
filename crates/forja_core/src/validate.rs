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
        let colors = [c.mesh.as_ref().map(|m| &m.color), c.sprite.as_ref().map(|m| &m.color), c.light.as_ref().map(|m| &m.color), c.particles.as_ref().map(|m| &m.color), c.trail.as_ref().map(|m| &m.color),
            c.text.as_ref().map(|m| &m.color), c.button.as_ref().map(|m| &m.color), c.bar.as_ref().map(|m| &m.color)];
        for x in colors.into_iter().flatten() {
            if parse_color(x).is_none() { add("error", "bad_color", id, format!("cor invalida '{x}'"), "use #rrggbb ou #rrggbbaa"); }
        }
        if o.scale.iter().any(|v| *v <= 0.0) { add("error", "bad_scale", id, "scale precisa ser maior que 0".into(), "use valores positivos"); }
        let sizes = [c.mesh.as_ref().map(|m| m.size), c.collider.as_ref().and_then(|m| m.size)];
        if sizes.into_iter().flatten().flatten().any(|v| v <= 0.0) { add("error", "bad_size", id, "size precisa ser maior que 0".into(), "use valores positivos"); }
        if let Some(col) = &c.collider {
            if col.shape.is_none() && c.mesh.is_none() && c.model.is_none() { add("error", "collider_without_shape", id, "collider sem shape, mesh ou model".into(), "defina collider.shape e collider.size"); }
            if col.fit.is_some() && c.model.is_none() { add("warning", "fit_without_model", id, "collider.fit so vale com model".into(), "remova fit"); }
            if col.fit == Some(Fit::Exact) && c.rigidbody.as_ref().is_some_and(|b| b.kind == BodyKind::Dynamic) {
                add("error", "exact_dynamic", id, "collider exact nao funciona em corpo dynamic".into(), "use \"fit\": \"hull\" ou uma shape simples");
            }
        }
        if let Some(b) = &c.rigidbody {
            if b.mass <= 0.0 { add("error", "bad_mass", id, "mass precisa ser maior que 0".into(), "use um valor positivo"); }
            if c.collider.is_none() { add("warning", "body_without_collider", id, "rigidbody sem collider atravessa tudo".into(), "adicione \"collider\": {}"); }
            if o.parent.is_some() && b.kind == BodyKind::Dynamic { add("warning", "nested_body", id, "corpo dinamico dentro de outro objeto".into(), "deixe o corpo dinamico na raiz"); }
        }
        if let Some(t) = &c.trail && (t.lifetime <= 0.0 || t.width <= 0.0 || t.width_end < 0.0) {
            add("error", "trail_value", id, "valor invalido em trail".into(), "lifetime e width maiores que 0; width_end nao pode ser negativo");
        }
        if let Some(j) = &c.joint {
            let moves = |o: &GameObject| o.components.rigidbody.as_ref().is_some_and(|b| b.kind == BodyKind::Dynamic);
            if c.rigidbody.is_none() { add("error", "joint_body", id, "joint precisa de corpo".into(), "adicione \"rigidbody\": {\"kind\": \"dynamic\"}"); }
            let other = j.to.as_ref().map(|t| (t, scene.objects.iter().find(|x| &x.id == t)));
            match other {
                Some((t, _)) if t == id => add("error", "joint_self", id, "joint preso em si mesmo".into(), "escolha outro objeto em to"),
                Some((t, None)) => add("error", "missing_joint_target", id, format!("joint.to: '{t}' nao existe"), "corrija to, ou remova para prender no mundo"),
                Some((t, Some(x))) if x.components.rigidbody.is_none() => add("error", "joint_target_body", id, format!("joint.to: '{t}' nao tem corpo"), "adicione rigidbody no outro objeto; static se ele nao se move"),
                _ => {}
            }
            if c.rigidbody.is_some() && !moves(o) && !other.and_then(|(_, x)| x).is_some_and(moves) { add("warning", "joint_static", id, "nenhum dos dois lados do joint se move".into(), "use rigidbody dynamic em pelo menos um"); }
            if j.axis == [0.0; 3] { add("error", "joint_axis", id, "joint.axis nao pode ser zero".into(), "use [0,1,0], [1,0,0] ou [0,0,1]"); }
            if j.min.zip(j.max).is_some_and(|(a, b)| a > b) { add("error", "joint_limits", id, "joint.min maior que joint.max".into(), "troque os dois valores"); }
            if j.length.is_some_and(|l| l < 0.0) || j.spring_hz <= 0.0 || j.spring_damping < 0.0 || [j.break_force, j.motor_force].into_iter().flatten().any(|f| f <= 0.0) {
                add("error", "joint_value", id, "valor invalido em joint".into(), "spring_hz, break_force e motor_force maiores que 0; length e spring_damping nao podem ser negativos");
            }
        }
        if let Some(v) = &c.vehicle {
            if c.collider.is_none() || c.rigidbody.as_ref().is_none_or(|b| b.kind != BodyKind::Dynamic) {
                add("error", "vehicle_body", id, "vehicle precisa de corpo dinamico e collider".into(), "adicione \"rigidbody\": {\"kind\": \"dynamic\", \"mass\": 1000} e \"collider\": {}");
            }
            if v.wheels.len() < 2 { add("error", "vehicle_wheels", id, "vehicle precisa de pelo menos 2 rodas".into(), "liste as rodas em vehicle.wheels"); }
            // Reboque: anda puxado por uma junta.
            if c.joint.is_none() && !v.wheels.iter().any(|w| w.drive) { add("warning", "vehicle_no_drive", id, "nenhuma roda recebe o motor".into(), "use \"drive\": true nas rodas de tracao"); }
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
        let pos = if e.1.is_none() { String::new() } else { format!(" ({})", e.1) };
        format!("{}{pos}", pt(&e.0))
    })
}

/// Erro de sintaxe do Rhai em portugues. A posicao continua "(line N, position M)", que o editor e
/// a IA leem; o que nao tiver traducao sai como o Rhai escreveu.
fn pt(e: &rhai::ParseErrorType) -> String {
    use rhai::{LexError as L, ParseErrorType as P};
    let quoted = |d: &str| d.split('\'').nth(1).unwrap_or("").to_string();
    match e {
        P::UnexpectedEOF => "O script termina no meio: falta fechar algum '}', ')' ou ']'".into(),
        P::BadInput(L::UnexpectedInput(s)) => format!("'{s}' não era esperado aqui"),
        P::BadInput(L::UnterminatedString) => "Texto sem aspas de fechamento: feche com \" na mesma linha".into(),
        P::BadInput(L::MalformedNumber(s)) => format!("Número inválido: '{s}'"),
        P::BadInput(L::MalformedIdentifier(s)) => format!("Nome inválido: '{s}'. Use letras, números e _"),
        P::BadInput(L::MalformedEscapeSequence(s)) => format!("Sequência com \\ inválida: '{s}'"),
        P::BadInput(L::ImproperSymbol(s, d)) if d.is_empty() => format!("Símbolo inválido: '{s}'"),
        P::UnknownOperator(s) => format!("Operador desconhecido: '{s}'"),
        P::MissingToken(t, d) => {
            let n = quoted(d);
            let onde = [
                ("separate the arguments", format!("entre os valores passados para {n}(…)")),
                ("close the arguments list", format!("para fechar a chamada de {n}(…)")),
                ("start arguments list", "para abrir a chamada da função".into()),
                ("separate the parameters", format!("entre os parâmetros de {n}")),
                ("close the parameters list", format!("para fechar os parâmetros de {n}")),
                ("terminate this statement", "no fim desta instrução".into()),
                ("start a statement block", "para abrir o bloco".into()),
                ("terminate this block", "para fechar o bloco".into()),
                ("items of this array", "entre os itens da lista".into()),
                ("end this array", "para fechar a lista".into()),
                ("items of this object map", "entre os campos do mapa".into()),
                ("end this object map", "para fechar o mapa".into()),
                ("matching (", "para fechar o '('".into()),
                ("matching [", "para fechar o '['".into()),
            ].into_iter().find(|(k, _)| d.contains(k)).map(|(_, v)| v);
            match onde { Some(o) => format!("Falta '{t}' {o}"), None => format!("Falta '{t}' {d}") }
        }
        P::MissingSymbol(s) if s.is_empty() => "Falta um símbolo aqui".into(),
        P::ExprExpected(s) => format!("Falta uma expressão ({s}) aqui"),
        P::VariableExpected => "Falta o nome da variável".into(),
        P::PropertyExpected => "Falta o nome do campo depois do '.'".into(),
        P::Reserved(s) => format!("Palavra reservada da linguagem: '{s}'. Escolha outro nome"),
        P::ForbiddenVariable(s) => format!("Este nome não pode ser usado em variável: '{s}'"),
        P::DuplicatedVariable(s) => format!("Variável repetida: '{s}'"),
        P::DuplicatedProperty(s) => format!("Campo repetido no mapa: '{s}'"),
        P::FnDuplicatedDefinition(s, n) => format!("A função {s} com {n} parâmetro(s) já existe neste script"),
        P::FnMissingName => "Falta o nome da função depois de 'fn'".into(),
        P::FnMissingParams(s) => format!("Faltam os parênteses dos parâmetros de {s}: fn {s}() {{ … }}"),
        P::FnDuplicatedParam(s, a) => format!("Parâmetro '{a}' repetido em {s}"),
        P::FnMissingBody(s) => format!("Falta o bloco {{ … }} da função {s}"),
        P::WrongFnDefinition => "Funções 'fn' ficam fora de outras funções e blocos".into(),
        P::AssignmentToConstant(s) => format!("Não dá para mudar a constante {s}"),
        P::AssignmentToInvalidLHS(_) => "Não dá para guardar um valor aqui: o lado esquerdo do '=' precisa ser uma variável ou campo".into(),
        P::LoopBreak => "'break' só funciona dentro de um loop".into(),
        P::ExprTooDeep => "Expressão complicada demais: quebre em partes menores".into(),
        P::MismatchedType(r, a) => format!("Esperava {r}, veio {a}"),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn syntax_errors_in_portuguese() {
        let e = syntax_error("fn on_start() {\n    set_var(\"vidas\" 3);\n}").unwrap();
        assert!(e.starts_with("Falta ',' entre os valores passados para set_var(…)"), "{e}");
        assert!(e.ends_with("(line 2, position 21)"), "{e}");
        assert!(syntax_error("fn on_start() {").unwrap().contains("Falta '}' para fechar o bloco"));
        assert!(syntax_error("let x = \"oi;").unwrap().contains("aspas"));
    }
    #[test]
    fn model_collider_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id":"a","components":{"collider":{"fit":"hull"},"trail":{"width":0,"color":"azul"}}}), json!({"id":"b","components":{"model":{"path":"m.glb"},"collider":{"fit":"exact"},"rigidbody":{"kind":"dynamic"}}})]).unwrap();
        let found: Vec<_> = validate(Path::new("/"), &s).into_iter().map(|i| (i.code, i.object)).collect();
        for (c, o) in [("collider_without_shape", "a"), ("fit_without_model", "a"), ("trail_value", "a"), ("bad_color", "a"), ("exact_dynamic", "b")] { assert!(found.contains(&(c, o.into())), "{c}: {found:?}"); }
        assert!(!found.contains(&("collider_without_shape", "b".into())));
    }
    #[test]
    fn joint_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        let j = |id: &str, v: serde_json::Value| json!({"id": id, "components": {"rigidbody": {"kind": "static"}, "joint": v}});
        ops::upsert(&mut s, &[json!({"id":"cam","components":{"camera":{}}}), json!({"id":"a","components":{"joint":{"kind":"rope"}}}),
            j("b", json!({"kind":"hinge","to":"b","axis":[0,0,0],"min":3,"max":1})), j("c", json!({"kind":"spring","to":"nada","spring_hz":0})), j("d", json!({"kind":"fixed","to":"cam"}))]).unwrap();
        let codes: Vec<_> = validate(Path::new("/"), &s).into_iter().map(|i| i.code).collect();
        for c in ["joint_body", "joint_self", "joint_axis", "joint_limits", "missing_joint_target", "joint_value", "joint_target_body", "joint_static"] { assert!(codes.contains(&c), "{c}: {codes:?}"); }
    }
    #[test]
    fn vehicle_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id":"cam","components":{"camera":{}}}), json!({"id":"solta"}),
            json!({"id":"carro","components":{"vehicle":{"wheels":[{"object":"solta"},{"object":"nada"}],"max_speed":0}}})]).unwrap();
        let codes: Vec<_> = validate(Path::new("/"), &s).into_iter().map(|i| i.code).collect();
        for c in ["vehicle_body", "vehicle_no_drive", "vehicle_value", "wheel_parent", "missing_wheel"] { assert!(codes.contains(&c), "{c}: {codes:?}"); }
    }
}
