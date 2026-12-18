//! Prova das telas (test_scenes/screens, cena list_and_tabs), sem janela, igual a `forja run`: a lista de 80 itens rola com o dedo
//! e com inercia, o bot rola ate o item 60 e toca no botao dele, troca de aba, digita num campo, abre e fecha um
//! painel de pausa animado, e o painel da janela segura o toque no botao que esta atras dele.
//! Se quebrar, rode o mesmo roteiro pela CLI e leia o relatorio:
//!   forja -p test_scenes/screens run "$(cat crates/forja_runtime/tests/screens_plan.json)"
use forja_core::RunPlan;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() { copy_dir(&src, &dst) } else { std::fs::copy(&src, &dst).unwrap(); }
    }
}

#[test]
fn lista_rola_toca_digita_e_pausa() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/screens");
    let plan: RunPlan = serde_json::from_str(include_str!("screens_plan.json")).expect("screens_plan.json invalido");
    let tmp = std::env::temp_dir().join(format!("forja-telas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let project = tmp.join("telas");
    copy_dir(&root, &project);
    let out = tmp.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let ok = forja_runtime::auto::run(&project, plan, &out);
    let text = std::fs::read_to_string(out.join("report.json")).expect("o jogo fechou sem report.json");
    let _ = std::fs::remove_dir_all(&tmp);
    let rep: Value = serde_json::from_str(&text).unwrap();
    let show = || serde_json::to_string_pretty(&serde_json::json!({"ok": rep["ok"], "errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"]})).unwrap();
    assert!(rep["errors"].as_array().is_some_and(|e| e.is_empty()), "erros:\n{}", show());
    assert!(rep["expect"].as_array().is_some_and(|c| !c.is_empty() && c.iter().all(|c| c["pass"] == true)), "verificacoes falharam:\n{}", show());
    assert!(ok, "auto::run devolveu falha:\n{}", show());
}

/// Item 23 no computador: a cena `keyboard` tem um campo de letras no alto e um de numeros embaixo. O bot digita
/// nos dois pelo teclado do computador; o de numeros so aceita algarismos (tambem ao colar) e corta no maximo.
/// O teclado do celular (que sobe a tela) tem teste proprio em screen.rs e prova no emulador do Modo de teste.
#[test]
fn campos_de_letras_e_de_numeros() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/screens");
    let plan: RunPlan = serde_json::from_value(serde_json::json!({
        "scene": "keyboard", "frames": 90,
        "inputs": [
            {"do": "touch", "frame": 10, "x": 0.5, "y": 0.2346, "frames": 3},
            {"do": "text", "frame": 20, "text": "Ana Lú\n"},
            {"do": "touch", "frame": 40, "x": 0.5, "y": 0.8886, "frames": 3},
            {"do": "text", "frame": 50, "text": "12a3-4567\n"}
        ],
        "expect": [r#"get_var("nome", "") == "Ana Lú""#, r#"get_var("codigo", "") == "123456""#]
    })).unwrap();
    let tmp = std::env::temp_dir().join(format!("forja-teclado-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let project = tmp.join("telas");
    copy_dir(&root, &project);
    let out = tmp.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let ok = forja_runtime::auto::run(&project, plan, &out);
    let text = std::fs::read_to_string(out.join("report.json")).expect("o jogo fechou sem report.json");
    let _ = std::fs::remove_dir_all(&tmp);
    let rep: Value = serde_json::from_str(&text).unwrap();
    let show = serde_json::to_string_pretty(&serde_json::json!({"errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"]})).unwrap();
    assert!(ok && rep["expect"].as_array().is_some_and(|c| c.len() == 2 && c.iter().all(|c| c["pass"] == true)), "{show}");
}
