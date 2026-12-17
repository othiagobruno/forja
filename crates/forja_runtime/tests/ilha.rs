//! Regressao: o jogo de exemplo Ilha das Moedas, jogado do inicio ao fim por um bot.
//! Roda sem janela e sem placa de video (sem fotos), igual a `forja run`.
//!
//! Usa uma copia fixa da Ilha em `tests/dados/ilha`, nao `projects/ilha`: quem abre a Ilha no
//! `make dev` pode mexer nela a vontade sem quebrar este teste. Se a Ilha mudar de proposito
//! (fase nova, script novo), atualize a copia junto.
//! Se quebrar, rode o mesmo roteiro pela CLI e leia o relatorio:
//!   forja -p crates/forja_runtime/tests/dados/ilha run "$(cat crates/forja_runtime/tests/ilha_plan.json)"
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
fn ilha_e_vencida_pelo_bot() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let plan: RunPlan = serde_json::from_str(include_str!("ilha_plan.json")).expect("ilha_plan.json invalido");
    let frames = plan.frames;
    let tmp = std::env::temp_dir().join(format!("forja-ilha-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    // Copia para o temporario: o jogo pode gravar save e historico na pasta do projeto.
    let project = tmp.join("ilha");
    copy_dir(&manifest.join("tests/dados/ilha"), &project);
    let out = tmp.join("saida");
    std::fs::create_dir_all(&out).unwrap();

    let ok = forja_runtime::auto::run(&project, plan, &out);
    let text = std::fs::read_to_string(out.join("report.json")).expect("o jogo fechou sem report.json");
    let _ = std::fs::remove_dir_all(&tmp);
    let rep: Value = serde_json::from_str(&text).unwrap();
    let show = || serde_json::to_string_pretty(&serde_json::json!({
        "ok": rep["ok"], "frames": rep["frames"], "errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"],
        "ultimas_posicoes_player": rep["track"]["player"].as_array().map(|a| a.iter().rev().take(5).cloned().collect::<Vec<_>>()),
    })).unwrap();

    assert!(rep["errors"].as_array().is_some_and(|e| e.is_empty()), "erros de script ou do motor:\n{}", show());
    assert!(rep["expect"].as_array().is_some_and(|c| !c.is_empty() && c.iter().all(|c| c["pass"] == true)), "verificacoes falharam:\n{}", show());
    assert_eq!(rep["vars"]["lives"], 3, "o bot perdeu vida no caminho:\n{}", show());
    // O bot venceu antes do limite: o `until` encerrou a execucao.
    assert!(rep["frames"].as_u64().is_some_and(|f| f < frames as u64), "o bot nao terminou a fase em {frames} quadros:\n{}", show());
    assert!(ok, "auto::run devolveu falha:\n{}", show());
}
