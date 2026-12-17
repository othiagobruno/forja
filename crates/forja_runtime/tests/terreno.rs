//! Terreno de imagem de relevo com um veiculo de 4 rodas: sobe e desce um morro e para na encosta.
//! Tambem roda no terminal: `forja -p testes/terreno run "$(cat testes/terreno/prova.json)"`.
use forja_core::{RunPlan, ops};
use serde_json::Value;

#[test]
fn veiculo_anda_no_relevo_com_as_rodas_no_chao() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testes/terreno");
    for scene in ["vale", "relevo", "grande", "grande_sem_lod", "versoes", "veiculo"] {
        let bad: Vec<_> = forja_core::validate::validate(&root, &ops::load_scene(&root, scene).unwrap()).into_iter().filter(|i| i.level != "info").collect();
        assert!(bad.is_empty(), "{scene}: {bad:?}");
    }
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("prova.json")).unwrap()).unwrap();
    let out = std::env::temp_dir().join(format!("forja-prova-terreno-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{:#}", r["expect"]);
}
