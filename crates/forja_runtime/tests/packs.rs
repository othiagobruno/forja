//! Peca 22, lado do script: baixar e soltar pacotes extras de arquivos (pack_load, pack_unload, pack_state,
//! on_pack) no `run`, onde a descida e simulada. Tambem roda no terminal:
//! `forja -p test_scenes/packs run "$(cat test_scenes/packs/proof.json)"`.
use forja_core::RunPlan;
use serde_json::Value;

fn run(plan: RunPlan, tag: &str) -> Value {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/packs");
    let out = std::env::temp_dir().join(format!("forja-prova-pacotes-{tag}-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    r
}
fn failed(r: &Value) -> Vec<&Value> { r["expect"].as_array().unwrap().iter().filter(|e| e["pass"] != true).collect() }

/// Sem bot: o pacote chega no proximo passo, a fase abre com os arquivos dele e solta o pacote ao entrar.
#[test]
fn load_opens_the_level_and_unload_frees_it() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/packs");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof.json")).unwrap()).unwrap();
    let r = run(plan, "prova");
    assert!(failed(&r).is_empty() && r["errors"].as_array().is_none_or(|e| e.is_empty()), "{r:#}");
    let logs = r["logs"].to_string();
    // O tamanho simulado e o da pasta do pacote no projeto.
    assert!(logs.contains("Pack fase2: downloading 0% (") && logs.contains("Pack fase2 ready") && logs.contains("Pack fase2 released from memory"), "{logs}");
}

/// bot_pack: descida de 1 s com o progresso subindo, e falha com o motivo para a tela de erro.
#[test]
fn bot_chooses_time_and_failure() {
    let plan = RunPlan { frames: 120, bot: Some("fn on_start() { bot_pack(\"fase2\", 1.0); }".into()), expect: [
        "get_var(\"baixando\")", "get_var(\"progresso\") > 0.0 && get_var(\"progresso\") < 1.0",
        "get_var(\"fim_fase2\") == \"ready\"", "get_var(\"na_fase2\")",
    ].map(String::from).to_vec(), ..Default::default() };
    let r = run(plan, "devagar");
    assert!(failed(&r).is_empty(), "{r:#}");
    // Console como no catalogo de textos: um aviso a cada quarto da descida.
    let logs = r["logs"].to_string();
    assert!(["downloading 25%", "downloading 50%", "downloading 75%"].iter().all(|l| logs.contains(&format!("Pack fase2: {l}"))), "{logs}");
    // Com 0,5 s de jogo o pacote ainda esta descendo: a fase nao abriu.
    let plan = RunPlan { frames: 40, bot: Some("fn on_start() { bot_pack(\"fase2\", 1.0); }".into()), expect: [
        "pack_state(\"fase2\").state == \"downloading\"", "get_var(\"fim_fase2\", \"\") == \"\"", "!get_var(\"na_fase2\", false)",
    ].map(String::from).to_vec(), ..Default::default() };
    let r = run(plan, "meio");
    assert!(failed(&r).is_empty(), "{r:#}");
    let plan = RunPlan { frames: 60, bot: Some("fn on_start() { bot_pack(\"fase2\", 0.3, \"sem internet\"); }".into()), expect: [
        "get_var(\"fim_fase2\") == \"failed\"", "get_var(\"erro\") == \"sem internet\"", "!get_var(\"na_fase2\", false)",
        "pack_state(\"fase2\").state == \"failed\"",
    ].map(String::from).to_vec(), ..Default::default() };
    let r = run(plan, "falha");
    assert!(failed(&r).is_empty(), "{r:#}");
    assert!(r["logs"].to_string().contains("Pack fase2 didn't arrive: sem internet"), "{r:#}");
}

/// Nome fora do forja.json e soltar o pacote de instalacao avisam com o que fazer.
#[test]
fn wrong_names_explain() {
    let plan = RunPlan { frames: 3, bot: Some("fn on_start() { pack_load(\"nada\"); }".into()), ..Default::default() };
    let e = run(plan, "nome")["errors"].to_string();
    assert!(e.contains("pack 'nada'") && e.contains("it has: inicio, fase2"), "{e}");
    let plan = RunPlan { frames: 3, bot: Some("fn on_start() { pack_unload(\"inicio\"); }".into()), ..Default::default() };
    let e = run(plan, "instalacao")["errors"].to_string();
    assert!(e.contains("install_time"), "{e}");
}

/// Soltar o pacote baixa a memoria: o pacote grande traz duas fotos de 1024 x 1024 (4 MB cada na memoria). Com a
/// foto A fora e o pacote solto, a imagem dela sai; a foto B ainda esta na cena e segura a sua ate sair tambem.
/// As amostras de memoria do `run` sao por quadro (a cada 30), entao o teste nao depende do relogio da maquina.
#[test]
fn unload_frees_the_pack_files_from_memory() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/packs");
    let plan: RunPlan = serde_json::from_str(&std::fs::read_to_string(root.join("proof_memory.json")).unwrap()).unwrap();
    let out = std::env::temp_dir().join(format!("forja-prova-pacotes-memoria-{}", std::process::id()));
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let p: Value = serde_json::from_str(&std::fs::read_to_string(out.join("profile.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&out);
    assert!(failed(&r).is_empty() && r["errors"].as_array().is_none_or(|e| e.is_empty()), "{r:#}");
    let images: Vec<f64> = p["memory"].as_array().unwrap().iter().map(|m| m["images_mb"].as_f64().unwrap()).collect();
    let total: Vec<f64> = p["memory"].as_array().unwrap().iter().map(|m| m["total_mb"].as_f64().unwrap()).collect();
    let has = |m: &Value, name: &str| m["biggest"].to_string().contains(name);
    let samples = p["memory"].as_array().unwrap();
    eprintln!("imagens (MB) a cada 30 quadros: {images:.2?}\nprocesso (MB): {total:.0?}");
    // Antes: nada do pacote. Carregado: as duas fotos. Solto: so a B. No fim: nenhuma.
    let before = samples.iter().position(|m| !has(m, "photo_")).expect("amostra antes do pacote");
    let loaded = samples.iter().position(|m| has(m, "photo_a") && has(m, "photo_b")).expect("amostra com as duas fotos");
    let released = samples.iter().position(|m| !has(m, "photo_a") && has(m, "photo_b")).expect("amostra com o pacote solto e a foto B na cena");
    assert!(before < loaded && loaded < released, "{images:?}");
    let (a, b, c, end) = (images[before], images[loaded], images[released], *images.last().unwrap());
    // 4 MB por foto, mais um terco com as versoes menores (mipmaps, mips.rs), que a foto de um objeto 3D ganha.
    let mb4: f64 = if std::env::var_os("FORJA_X_SEM_MIPS").is_some() { 4.0 } else { 4.0 * 4.0 / 3.0 };
    assert!((b - a - 2.0 * mb4).abs() < 0.5, "carregar devia somar as duas fotos ({:.2} MB): {a} -> {b}", 2.0 * mb4);
    assert!((b - c - mb4).abs() < 0.5, "soltar devia tirar a foto A ({mb4:.2} MB): {b} -> {c}");
    assert!((end - a).abs() < 0.5 && !has(samples.last().unwrap(), "photo_"), "sem as fotos a memoria volta ao comeco: {a} -> {end}");
    // As fotos ficam so na placa de video: a copia na memoria comum (images_ram_mb) nao sobe com elas.
    let ram = |i: usize| samples[i]["images_ram_mb"].as_f64().unwrap();
    assert!((ram(loaded) - ram(before)).abs() < 0.5, "as fotos nao podem ficar na RAM: {} -> {}", ram(before), ram(loaded));
}
