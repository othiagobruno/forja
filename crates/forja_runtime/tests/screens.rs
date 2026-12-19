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

/// Pedidos 3, 4 e 5 da migracao (cena `cards`, tela 390 x 844 = 1 ponto por pixel, entalhe de 54 em cima):
/// - painel com `clip`: o botao que passa da borda so pega o toque na parte de dentro;
/// - lista `horizontal`: arrastar para o lado rola (com inercia) e o toque acha um cartao mais adiante;
/// - `set_size` aumenta o botao (o toque fora do tamanho antigo pega) e `ui_to` com `size` estica a barra;
/// - texto com `width`: caixa de 150 pontos posta como imagem (sem o respiro de 16), quebrando em varias linhas.
#[test]
fn clip_horizontal_list_size_and_text_box() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/screens");
    let (w, h) = (390.0, 844.0);
    let at = |x: f64, y: f64| (x / w, y / h);
    let (clipped, inside, grown, row) = (at(245.0, 204.0), at(195.0, 204.0), at(180.0, 384.0), 714.0 / h);
    let plan: RunPlan = serde_json::from_value(serde_json::json!({
        "scene": "cards", "frames": 180, "screen": [390, 844], "inspect": [100],
        "inputs": [
            {"do": "touch", "frame": 10, "x": clipped.0, "y": clipped.1, "frames": 3},
            {"do": "touch", "frame": 20, "x": inside.0, "y": inside.1, "frames": 3},
            {"do": "touch", "frame": 30, "x": grown.0, "y": grown.1, "frames": 3},
            {"do": "touch", "frame": 60, "x": 330.0 / w, "y": row, "frames": 20, "to": [60.0 / w, row]},
            {"do": "touch", "frame": 160, "x": 100.0 / w, "y": row, "frames": 3}
        ],
        "expect": [r#"get_var("half", 0) == 1"#, r#"get_var("grow", 0) == 1"#, r#"get_var("tapped", -1) >= 2"#]
    })).unwrap();
    let tmp = std::env::temp_dir().join(format!("forja-cartoes-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let project = tmp.join("telas");
    copy_dir(&root, &project);
    let out = tmp.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let ok = forja_runtime::auto::run(&project, plan, &out);
    let text = std::fs::read_to_string(out.join("report.json")).expect("o jogo fechou sem report.json");
    let _ = std::fs::remove_dir_all(&tmp);
    let rep: Value = serde_json::from_str(&text).unwrap();
    let ui = rep["inspect"][0]["ui"].as_array().cloned().unwrap_or_default();
    let rect = |id: &str| ui.iter().find(|u| u["id"] == id).and_then(|u| serde_json::from_value::<[f64; 4]>(u["rect"].clone()).ok());
    let show = serde_json::to_string_pretty(&serde_json::json!({"errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"], "ui": ui})).unwrap();
    assert!(ok && rep["expect"].as_array().is_some_and(|c| c.len() == 3 && c.iter().all(|c| c["pass"] == true)), "{show}");
    let near = |a: f64, b: f64| (a - b).abs() < 1.5;
    let bar = rect("bar").expect("bar");
    assert!(near((bar[2] - bar[0]) * w, 300.0), "ui_to size: barra de 300 pontos\n{show}");
    let wrap = rect("wrap").expect("wrap");
    assert!(near(wrap[0] * w, 20.0) && near((wrap[2] - wrap[0]) * w, 150.0), "caixa de 150 pontos em x 20\n{show}");
    assert!((wrap[3] - wrap[1]) * h > 60.0, "quebrou em 3 linhas ou mais\n{show}");
    let plain = rect("plain").expect("plain");
    assert!(near(plain[0] * w, 16.0), "sem width: 16 pontos de respiro\n{show}");
}
