//! Prova da cena em regioes (peca 20, test_scenes/regions, cena city_regions), sem janela, igual a `forja run`: a camera
//! atravessa uma cidade de 360 m; as regioes nascem e saem pelo caminho, o gerente (etiqueta always) fica e recebe
//! on_region, e a cena tem bem menos objetos de cada vez do que a mesma cidade sem regioes.
//!   forja -p test_scenes/regions run '{"scene": "city_regions", "frames": 660}'
use serde_json::Value;
use std::path::{Path, PathBuf};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() { copy_dir(&src, &dst) } else { std::fs::copy(&src, &dst).unwrap(); }
    }
}

fn run(scene: &str) -> Value { run_with(scene, serde_json::json!([])) }
fn run_with(scene: &str, edits: Value) -> Value {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/regions");
    // Uma pasta por rodada: os testes rodam juntos com a mesma cena e o mesmo processo.
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("forja-regioes-{scene}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    copy_dir(&root, &tmp.join("p"));
    std::fs::create_dir_all(tmp.join("out")).unwrap();
    let plan = serde_json::from_value(serde_json::json!({"scene": scene, "frames": 660, "edits": edits})).unwrap();
    forja_runtime::auto::run(&tmp.join("p"), plan, &tmp.join("out"));
    let rep: Value = serde_json::from_str(&std::fs::read_to_string(tmp.join("out/report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
    rep
}

#[test]
fn regioes_nascem_e_saem_pelo_caminho() {
    let rep = run("city_regions");
    assert!(rep["errors"].as_array().is_some_and(|e| e.is_empty()), "erros: {}", rep["errors"]);
    let r = &rep["timing"]["regions"];
    assert!(r["entered"].as_u64().unwrap() >= 20 && r["left"].as_u64().unwrap() >= 20, "a camera anda 380 m: regioes entram e saem\n{r}");
    assert_eq!(rep["vars"]["entraram"], r["entered"], "o gerente (always) recebeu cada on_region");
    // 6 colunas x 5 fileiras pelo caminho (32 com 2 cantos): sem o vai e volta do primeiro quadro (camera ainda em zero).
    assert!(r["entered"].as_u64().unwrap() <= 36, "regioes entraram e sairam a toa\n{r}");
    assert!(r["worst_ms"].as_f64().unwrap() < 4.0, "o trabalho de um quadro fica no prazo de 2 ms (com folga para maquina ocupada)\n{r}");
    assert!(r["asleep"].as_u64().unwrap() > 0, "objetos longe dormem");
    // Uma textura por fileira: a carga nao pede as de longe, e a regiao que sai solta as dela.
    let img = &r["images"];
    let (first, peak, now) = (img["first"].as_u64().unwrap(), img["peak"].as_u64().unwrap(), img["now"].as_u64().unwrap());
    assert!(first + 5 <= peak, "a carga ja tinha as texturas de longe: {img}");
    assert!(now + 5 <= peak, "as texturas das regioes que sairam ficaram na memoria: {img}");
    assert!(now <= first + 2, "no fim, so as texturas das regioes perto da camera (como no comeco): {img}");
    // Figura animada em cada ponta: a do comeco sai do cache de animacao com a regiao dela.
    assert_eq!(r["anim_models"], serde_json::json!(["models/figure_tall.glb"]), "cache de animacao no fim\n{r}");
    // A camera chegou ao fim: o gerente e a camera nunca sairam.
    let z = rep["vars"]["camera_z"].as_f64().unwrap();
    assert!(z < -180.0, "camera atravessou a cidade: z = {z}");
}

/// Mudanca num objeto de uma regiao que nao esta carregada (como no editor): ele nao nasce antes da hora, e quando a
/// regiao dele entra, nasce ja com a mudanca.
#[test]
fn mudanca_longe_espera_a_regiao_e_chega_inteira() {
    let rep = run_with("city_regions", serde_json::json!([{"frame": 10, "upsert": [{"id": "predio_15_0", "position": [0.0, 77.0, -180.0]}]}]));
    assert!(rep["errors"].as_array().is_some_and(|e| e.is_empty()), "erros: {}", rep["errors"]);
    assert!(rep["vars"].get("cedo").is_none(), "o predio do fim nasceu antes da camera chegar: {}", rep["vars"]);
    assert_eq!(rep["vars"]["altura"], 77.0, "nasceu com a mudanca feita enquanto a regiao estava fora: {}", rep["vars"]);
}

/// A mesma cena da sempre o mesmo resultado, mesmo com o Mac ocupado: o run espera a regiao carregar com o passo da
/// simulacao parado, em vez de contar tempo de relogio. Duas rodadas ao mesmo tempo (uma atrapalha a outra).
#[test]
fn mesma_cena_mesmas_entradas_e_saidas() {
    let (a, b) = std::thread::scope(|s| { let a = s.spawn(|| run("city_regions")); let b = s.spawn(|| run("city_regions")); (a.join().unwrap(), b.join().unwrap()) });
    let (la, lb) = (&a["timing"]["regions"]["log"], &b["timing"]["regions"]["log"]);
    assert!(la.as_array().is_some_and(|l| l.len() > 40), "entradas e saidas pelo passo: {la}");
    assert_eq!(la, lb, "as duas rodadas tiveram entradas e saidas em passos diferentes");
    assert_eq!(a["vars"], b["vars"], "scripts viram coisas diferentes");
}
