//! Prova dos estilos e temas de tela (testes/telas, cena estilos), sem janela, igual a `forja run`: menu e pausa so
//! com estilos de styles/ do projeto, nos 4 aparelhos da aba Jogo. O dedo troca o tema (light -> dark -> light),
//! abre e fecha a pausa, e toca no botao desligado, que nao responde. `FORJA_FOTOS=pasta` grava as fotos de cada
//! aparelho nos 2 temas (menu e pausa).
use forja_core::{RunPlan, ui_rect, validate::validate};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Os 4 aparelhos da aba Jogo (editor, viewport::DEVICES), em pontos.
const DEVICES: [(&str, f32, f32); 4] = [("iphone", 393.0, 852.0), ("iphone_pro_max", 440.0, 956.0), ("android", 412.0, 915.0), ("ipad", 820.0, 1180.0)];

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testes/telas") }

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() { if e.file_name() != ".forja" { copy_dir(&src, &dst) } } else { std::fs::copy(&src, &dst).unwrap(); }
    }
}

/// Centro do botao `id` da cena, de 0 a 1 na tela (o mesmo sistema do toque).
fn spot(scene: &Value, id: &str, screen: [f32; 2]) -> (f32, f32) {
    let o = scene["objects"].as_array().unwrap().iter().find(|o| o["id"] == id).unwrap_or_else(|| panic!("sem {id}"));
    let b: forja_core::Button = serde_json::from_value(o["components"]["button"].clone()).unwrap();
    let r = ui_rect(b.anchor, b.offset, b.size, screen);
    ((r[0] + r[2] / 2.0) / screen[0], (r[1] + r[3] / 2.0) / screen[1])
}

#[test]
fn menu_e_pausa_com_estilos_nos_4_aparelhos_e_2_temas() {
    let scene: Value = serde_json::from_str(&std::fs::read_to_string(root().join("scenes/estilos.scene.json")).unwrap()).unwrap();
    let issues: Vec<String> = validate(&root(), &forja_core::ops::load_scene(&root(), "estilos").unwrap()).into_iter()
        .filter(|i| i.level == "error").map(|i| format!("{} {} {}", i.object, i.code, i.message)).collect();
    assert!(issues.is_empty(), "a cena tem problemas: {issues:?}");
    let pictures = std::env::var_os("FORJA_FOTOS").map(PathBuf::from);
    for (name, w, h) in DEVICES {
        let screen = [w, h];
        let tap = |frame: u32, id: &str| { let (x, y) = spot(&scene, id, screen); json!({"do": "touch", "frame": frame, "x": x, "y": y, "frames": 3}) };
        // Menu claro (25), escuro (55), pausa escura (90), pausa clara (155).
        let plan: RunPlan = serde_json::from_value(json!({
            "scene": "estilos", "frames": 170, "screen": [(w * 2.0) as u32, (h * 2.0) as u32],
            "inputs": [tap(10, "jogar"), tap(30, "tema"), tap(40, "bloqueado"), tap(60, "pausa"), tap(100, "continuar"), tap(120, "tema"), tap(135, "pausa")],
            "screenshots": if pictures.is_some() { json!([25, 55, 90, 155]) } else { json!([]) },
            "expect": ["get_var(\"tema\") == \"light\"", "get_var(\"toques_bloqueado\") == 0", "get_var(\"pausas\") == 2", "get_var(\"pausado\") == true"],
        })).unwrap();
        let tmp = std::env::temp_dir().join(format!("forja-estilos-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let project = tmp.join("telas");
        copy_dir(&root(), &project);
        let pf = project.join("forja.json");
        if !pf.exists() { std::fs::write(&pf, r#"{"name": "Telas", "bundle_id": "com.forja.teste.telas", "start_scene": "estilos", "orientation": "portrait"}"#).unwrap(); }
        let out = pictures.as_ref().map_or_else(|| tmp.join("saida"), |p| p.join(name));
        std::fs::create_dir_all(&out).unwrap();
        let ok = forja_runtime::auto::run(&project, plan, &out);
        let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).expect("sem report.json")).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        let show = serde_json::to_string_pretty(&json!({"errors": rep["errors"], "expect": rep["expect"]})).unwrap();
        assert!(rep["errors"].as_array().is_some_and(|e| e.is_empty()), "{name}: erros\n{show}");
        assert!(rep["expect"].as_array().is_some_and(|c| c.len() == 4 && c.iter().all(|c| c["pass"] == true)), "{name}: verificacoes\n{show}");
        assert!(ok, "{name}: falhou\n{show}");
    }
}
