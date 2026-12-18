//! Peca 27, lado da tela: `@chave` em texto, botao, campo, abas e set_text aparece no idioma atual e troca na hora
//! quando o script chama set_language, sem reiniciar a cena. Chave que falta usa o idioma principal; chave que nao
//! existe aparece entre colchetes. Texto com valores (`set_text(id, "@chave", #{n: 5})`) e linha de lista tambem trocam. Texto comum posto por cima de uma chave para de trocar.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU32, Ordering};

static N: AtomicU32 = AtomicU32::new(0);

/// Roda a cena de idiomas por `frames` passos e devolve (chave do objeto -> texto mostrado, relatorio).
fn run(frames: u32) -> (Vec<(String, String, String)>, Value) {
    let root = std::env::temp_dir().join(format!("forja-idiomas-tela-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Teste", "com.teste.idiomas").unwrap();
    forja_core::lang::set(&root, "pt", json!({"titulo": "Bem-vindo", "jogar": "Jogar", "nome": "Seu nome", "aba.um": "Um", "aba.dois": "Dois", "pontos": "Pontos: {n}", "fruta": "Maçã", "so.pt": "Só pt"}).as_object().unwrap()).unwrap();
    forja_core::lang::set(&root, "en", json!({"titulo": "Welcome", "jogar": "Play", "nome": "Your name", "aba.um": "One", "aba.dois": "Two", "pontos": "Score: {n}", "fruta": "Apple"}).as_object().unwrap()).unwrap();
    let mut s = ops::load_scene(&root, "main").unwrap();
    ops::upsert(&mut s, &[
        json!({"id": "titulo", "components": {"text": {"text": "@titulo", "size": 30, "anchor": "top"}}}),
        json!({"id": "jogar", "components": {"button": {"action": "jogar", "label": "@jogar", "anchor": "center", "size": [200, 56]}}}),
        json!({"id": "nome", "components": {"text_field": {"anchor": "bottom", "placeholder": "@nome", "max_length": 12}}}),
        json!({"id": "pagina_um"}), json!({"id": "pagina_dois"}),
        json!({"id": "abas", "components": {"tabs": {"anchor": "top", "size": [336, 44], "labels": ["@aba.um", "@aba.dois"], "pages": ["pagina_um", "pagina_dois"]}}}),
        json!({"id": "falta", "components": {"text": {"text": "@so.pt", "size": 20, "anchor": "left"}}}),
        json!({"id": "nada", "components": {"text": {"text": "@nada", "size": 20, "anchor": "right"}}}),
        json!({"id": "placar", "components": {"text": {"text": "0", "size": 20, "anchor": "top_left"}}}),
        json!({"id": "livre", "components": {"text": {"text": "@titulo", "size": 20, "anchor": "bottom_left"}}}),
        json!({"id": "molde", "active": false, "components": {"panel": {"anchor": "top_left", "size": [300, 64]}}}),
        json!({"id": "molde_nome", "parent": "molde", "components": {"text": {"text": "{nome}", "size": 20, "anchor": "left"}}}),
        json!({"id": "lista", "components": {"list": {"item": "molde", "anchor": "center", "size": [300, 200], "item_size": [300, 64]}}}),
        json!({"id": "hud", "components": {"script": {"path": "scripts/hud.rhai"}}}),
    ]).unwrap();
    ops::save_scene(&root, "main", &s).unwrap();
    ops::write(&root.join("scripts/hud.rhai"), "fn on_start() {\n  set_text(\"placar\", \"@pontos\", #{n: 5});\n  set_list(\"lista\", [#{nome: \"@fruta\"}]);\n  after(0.3, \"trocar\");\n}\n\
        fn trocar() {\n  set_language(\"en\");\n  set_text(\"livre\", \"123\");\n}\n").unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": frames, "language": "pt"})).unwrap();
    let out = root.join("saida");
    forja_runtime::auto::run(&root, plan, &out);
    let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).expect("sem report.json")).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
    let keys = rep["keys"].as_array().cloned().unwrap_or_default().iter()
        .map(|k| (k["id"].as_str().unwrap().to_string(), k["key"].as_str().unwrap().to_string(), k["shown"].as_str().unwrap().to_string())).collect();
    (keys, rep)
}

fn has(keys: &[(String, String, String)], id: &str, key: &str, shown: &str) -> bool { keys.iter().any(|k| k.0 == id && k.1 == key && k.2 == shown) }

#[test]
fn chave_na_tela_troca_na_hora() {
    // Antes da troca (0,3 s = 18 passos): tudo em portugues.
    let (antes, rep) = run(10);
    for (id, key, shown) in [("titulo", "@titulo", "Bem-vindo"), ("jogar", "@jogar", "Jogar"), ("nome", "@nome", "Seu nome"), ("abas", "@aba.um", "Um"),
        ("abas", "@aba.dois", "Dois"), ("placar", "@pontos", "Pontos: 5"), ("falta", "@so.pt", "Só pt"), ("nada", "@nada", "[nada]"), ("livre", "@titulo", "Bem-vindo")] {
        assert!(has(&antes, id, key, shown), "{id} {key} devia mostrar '{shown}': {:#}", rep["keys"]);
    }
    // Depois: set_language("en") trocou tudo sem reiniciar a cena; falta usa o principal; texto comum por cima sai da lista.
    let (depois, rep) = run(40);
    for (id, key, shown) in [("titulo", "@titulo", "Welcome"), ("jogar", "@jogar", "Play"), ("nome", "@nome", "Your name"), ("abas", "@aba.um", "One"),
        ("abas", "@aba.dois", "Two"), ("placar", "@pontos", "Score: 5"), ("falta", "@so.pt", "Só pt"), ("nada", "@nada", "[nada]")] {
        assert!(has(&depois, id, key, shown), "{id} {key} devia mostrar '{shown}': {:#}", rep["keys"]);
    }
    assert!(!depois.iter().any(|k| k.0 == "livre"), "texto comum por cima da chave ainda troca: {:#}", rep["keys"]);
    // Linha da lista feita pelo molde: o campo do item com chave tambem troca.
    assert!(antes.iter().any(|k| k.1 == "@fruta" && k.2 == "Maçã") && depois.iter().any(|k| k.1 == "@fruta" && k.2 == "Apple"), "lista: {:#}", rep["keys"]);
    assert_eq!(depois.len(), 9, "{:#}", rep["keys"]);
}
