//! Terreno de imagem de relevo com um veiculo de 4 rodas: sobe e desce um morro e para na encosta.
//! E 20 agentes (`nav_agent`) que dao a volta nos paredoes para alcancar um alvo que anda.
//! Tambem roda no terminal: `forja -p test_scenes/terrain run "$(cat test_scenes/terrain/proof.json)"` (ou proof_walk.json).
use forja_core::{RunPlan, ops};
use serde_json::Value;

#[test]
fn veiculo_anda_no_relevo_com_as_rodas_no_chao() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/terrain");
    for scene in ["valley", "heightmap", "large", "large_no_lod", "versions", "vehicle", "walk", "walk_large", "scatter"] {
        let bad: Vec<_> = forja_core::validate::validate(&root, &ops::load_scene(&root, scene).unwrap()).into_iter().filter(|i| i.level != "info").collect();
        assert!(bad.is_empty(), "{scene}: {bad:?}");
    }
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    let out = std::env::temp_dir().join(format!("forja-prova-terreno-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert_eq!(r["ok"], true, "{:#}", r["expect"]);
}

/// Agentes a ate 235 m do alvo, com paredoes no meio: a volta de cada um tem de 200 a 460 m. Todos chegam, com o
/// pe no chao que o desenho mostra. Vale para corpo kinematic (a cena) e dynamic; o dynamic e fisica de verdade e
/// pode sair do chao ao passar correndo por cima de um morro, entao nele so vale chegar.
#[test]
fn agentes_dao_a_volta_no_relevo() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/terrain").canonicalize().unwrap();
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof_walk.json")).unwrap()).unwrap();
    for kind in ["kinematic", "dynamic"] {
        let dir = std::env::temp_dir().join(format!("forja-prova-andar-{kind}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("scenes")).unwrap();
        for d in ["images", "scripts", "models"] { std::os::unix::fs::symlink(root.join(d), dir.join(d)).unwrap(); }
        std::fs::copy(root.join("forja.json"), dir.join("forja.json")).unwrap();
        for s in ["valley", "walk"] { std::fs::write(dir.join(format!("scenes/{s}.scene.json")), std::fs::read_to_string(root.join(format!("scenes/{s}.scene.json"))).unwrap().replace("\"kinematic\"", &format!("\"{kind}\""))).unwrap(); }
        forja_runtime::auto::run(&dir, plan.clone(), &dir.join("out"));
        let r: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("out/report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        println!("{kind}: {} {}", r["vars"], r["timing"]["nav_ms"]);
        let failed: Vec<&Value> = r["expect"].as_array().unwrap().iter().filter(|e| e["pass"] != true && (kind == "kinematic" || !e["expr"].as_str().unwrap().contains("no_ar"))).collect();
        assert!(failed.is_empty(), "{kind}: {failed:?} {}", r["vars"]);
    }
}
