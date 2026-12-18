//! Prova dos estilos e temas de tela (test_scenes/screens, cena styles), sem janela, igual a `forja run`: menu e pausa so
//! com estilos de styles/ do projeto, nos 4 aparelhos da aba Jogo. O dedo troca o tema (light -> dark -> light),
//! abre e fecha a pausa (o veu segura o toque no menu atras), abre a lista de opcoes e rola, e toca no botao
//! desligado, que nao responde. `FORJA_FOTOS=pasta` grava as fotos de cada
//! aparelho nos 2 temas (menu e pausa).
use forja_core::{Anchor, RunPlan, ui_rect, ui_rect_in, validate::validate};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Os 4 aparelhos da aba Jogo (editor, viewport::DEVICES), em pontos.
const DEVICES: [(&str, f32, f32); 4] = [("iphone", 393.0, 852.0), ("iphone_pro_max", 440.0, 956.0), ("android", 412.0, 915.0), ("ipad", 820.0, 1180.0)];

fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/screens") }

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dst) = (e.path(), to.join(e.file_name()));
        if src.is_dir() { if e.file_name() != ".forja" { copy_dir(&src, &dst) } } else { std::fs::copy(&src, &dst).unwrap(); }
    }
}

/// Caixa de um item em pixels: no topo, pela tela; dentro de um panel (parent), pela area interna dele, como o motor.
fn rect(scene: &Value, id: &str, screen: [f32; 2]) -> [f32; 4] {
    let o = scene["objects"].as_array().unwrap().iter().find(|o| o["id"] == id).unwrap_or_else(|| panic!("sem {id}"));
    let c = &o["components"];
    let item = c.get("button").or_else(|| c.get("panel")).or_else(|| c.get("list")).unwrap_or_else(|| panic!("{id} sem caixa"));
    let anchor: Anchor = serde_json::from_value(item["anchor"].clone()).unwrap_or_default();
    let offset: [f32; 2] = serde_json::from_value(item["offset"].clone()).unwrap_or_default();
    let size: [f32; 2] = serde_json::from_value(item["size"].clone()).unwrap();
    let Some(parent) = o["parent"].as_str() else { return ui_rect(anchor, offset, size, screen) };
    let p = rect(scene, parent, screen);
    let pp = &scene["objects"].as_array().unwrap().iter().find(|x| x["id"] == parent).unwrap()["components"]["panel"];
    let k = screen[0].min(screen[1]) / forja_core::UI_SHORT_SIDE;
    let r = ui_rect_in(anchor, offset, size, [p[2] / k, p[3] / k], pp["padding"].as_f64().unwrap_or(12.0) as f32);
    [p[0] + r[0] * k, p[1] + r[1] * k, r[2] * k, r[3] * k]
}
/// Centro do item `id`, de 0 a 1 na tela (o mesmo sistema do toque).
fn spot(scene: &Value, id: &str, screen: [f32; 2]) -> (f32, f32) {
    let r = rect(scene, id, screen);
    ((r[0] + r[2] / 2.0) / screen[0], (r[1] + r[3] / 2.0) / screen[1])
}

#[test]
fn menu_e_pausa_com_estilos_nos_4_aparelhos_e_2_temas() {
    let scene: Value = serde_json::from_str(&std::fs::read_to_string(root().join("scenes/styles.scene.json")).unwrap()).unwrap();
    let issues: Vec<String> = validate(&root(), &forja_core::ops::load_scene(&root(), "styles").unwrap()).into_iter()
        .filter(|i| i.level == "error").map(|i| format!("{} {} {}", i.object, i.code, i.message)).collect();
    assert!(issues.is_empty(), "a cena tem problemas: {issues:?}");
    let pictures = std::env::var_os("FORJA_FOTOS").map(PathBuf::from);
    for (name, w, h) in DEVICES {
        let screen = [w, h];
        let tap = |frame: u32, id: &str| { let (x, y) = spot(&scene, id, screen); json!({"do": "touch", "frame": frame, "x": x, "y": y, "frames": 3}) };
        let (lx, ly) = spot(&scene, "lista", screen);
        let drag = json!({"do": "touch", "frame": 115, "x": lx, "y": ly + 0.08, "frames": 30, "to": [lx, ly - 0.08]});
        // Fotos: menu claro (25), menu escuro (55), pausa escura (90), opcoes escura rolada (175), pausa clara (205),
        // opcoes clara (240, a lista guarda a rolagem). Em 75 o dedo toca onde esta o Jogar, atras do veu: o veu segura.
        let plan: RunPlan = serde_json::from_value(json!({
            "scene": "styles", "frames": 250, "screen": [(w * 2.0) as u32, (h * 2.0) as u32],
            "inputs": [tap(10, "jogar"), tap(30, "tema"), tap(40, "bloqueado"), tap(60, "pausa"), tap(75, "jogar"), tap(100, "continuar"),
                tap(108, "opcoes"), drag, tap(180, "fechar"), tap(185, "tema"), tap(192, "pausa"), tap(212, "continuar"), tap(220, "opcoes")],
            "screenshots": if pictures.is_some() { json!([25, 55, 90, 175, 205, 240]) } else { json!([]) },
            "expect": ["get_var(\"tema\") == \"light\"", "get_var(\"toques_bloqueado\") == 0", "get_var(\"jogadas\") == 1",
                "get_var(\"pausas\") == 2", "get_var(\"listas\") == 2", "get_var(\"aberta\") == \"opcoes_janela\""],
        })).unwrap();
        let tmp = std::env::temp_dir().join(format!("forja-estilos-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let project = tmp.join("telas");
        copy_dir(&root(), &project);
        let pf = project.join("forja.json");
        if !pf.exists() { std::fs::write(&pf, r#"{"name": "Telas", "bundle_id": "com.forja.teste.telas", "start_scene": "styles", "orientation": "portrait"}"#).unwrap(); }
        let out = pictures.as_ref().map_or_else(|| tmp.join("saida"), |p| p.join(name));
        std::fs::create_dir_all(&out).unwrap();
        let ok = forja_runtime::auto::run(&project, plan, &out);
        let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).expect("sem report.json")).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        let show = serde_json::to_string_pretty(&json!({"errors": rep["errors"], "expect": rep["expect"]})).unwrap();
        assert!(rep["errors"].as_array().is_some_and(|e| e.is_empty()), "{name}: erros\n{show}");
        assert!(rep["expect"].as_array().is_some_and(|c| c.len() == 6 && c.iter().all(|c| c["pass"] == true)), "{name}: verificacoes\n{show}");
        assert!(ok, "{name}: falhou\n{show}");
    }
}
