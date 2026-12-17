//! Prova das telas (testes/telas, cena lista_e_abas), sem janela, igual a `forja run`: a lista de 80 itens rola com o dedo
//! e com inercia, o bot rola ate o item 60 e toca no botao dele, troca de aba, digita num campo, abre e fecha um
//! painel de pausa animado, e o painel da janela segura o toque no botao que esta atras dele.
//! Se quebrar, rode o mesmo roteiro pela CLI e leia o relatorio:
//!   forja -p testes/telas run "$(cat crates/forja_runtime/tests/telas_plan.json)"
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
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testes/telas");
    let plan: RunPlan = serde_json::from_str(include_str!("telas_plan.json")).expect("telas_plan.json invalido");
    let tmp = std::env::temp_dir().join(format!("forja-telas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let project = tmp.join("telas");
    copy_dir(&root, &project);
    let out = tmp.join("saida");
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
