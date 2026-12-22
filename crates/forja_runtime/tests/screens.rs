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
/// O de senha mostra uma bolinha por letra (screen.rs) e o script le o texto de verdade.
/// O teclado do celular (que sobe a tela) tem teste proprio em screen.rs e prova no emulador do Modo de teste.
#[test]
fn campos_de_letras_e_de_numeros() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/screens");
    let plan: RunPlan = serde_json::from_value(serde_json::json!({
        "scene": "keyboard", "frames": 120,
        "inputs": [
            {"do": "touch", "frame": 10, "x": 0.5, "y": 0.2346, "frames": 3},
            {"do": "text", "frame": 20, "text": "Ana Lú\n"},
            {"do": "touch", "frame": 40, "x": 0.5, "y": 0.8886, "frames": 3},
            {"do": "text", "frame": 50, "text": "12a3-4567\n"},
            {"do": "touch", "frame": 70, "x": 0.5, "y": 0.6209, "frames": 3},
            {"do": "text", "frame": 80, "text": "Sé gredo1\n"}
        ],
        "expect": [r#"get_var("nome", "") == "Ana Lú""#, r#"get_var("codigo", "") == "123456""#, r#"get_var("senha", "") == "Sé gredo1""#]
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
    assert!(ok && rep["expect"].as_array().is_some_and(|c| c.len() == 3 && c.iter().all(|c| c["pass"] == true)), "{show}");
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

/// Roda a cena `turn` (telas giradas e o vidro escuro) e devolve o relatorio e a pasta das fotos.
fn run_turn(tag: &str, blend: &str, plan: Value) -> (bool, Value, PathBuf) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/screens");
    let tmp = std::env::temp_dir().join(format!("forja-giro-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let project = tmp.join("telas");
    copy_dir(&root, &project);
    let pf = project.join("forja.json");
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(&pf).unwrap()).unwrap();
    if blend != "linear" { p["ui_blend"] = blend.into(); }
    std::fs::write(&pf, p.to_string()).unwrap();
    let out = tmp.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let ok = forja_runtime::auto::run(&project, serde_json::from_value::<RunPlan>(plan).unwrap(), &out);
    let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).expect("o jogo fechou sem report.json")).unwrap();
    (ok, rep, tmp)
}

/// Pedido da migracao: `rotation` em image, panel, button e text, `set_rotation(id, graus)` e `rotation` no `ui_to`.
/// - set_rotation 90 na imagem larga: a caixa de fora fica em pe (60 x 200);
/// - botao 240 x 40 girado 90 na cena: o toque na ponta de cima (fora da caixa sem giro) pega; o toque ao lado,
///   dentro da caixa sem giro mas fora do botao girado, nao pega;
/// - ui_to com rotation (0,2 s) deixa o painel em pe.
#[test]
fn screen_items_turn_and_touch_follows() {
    let (w, h) = (390.0, 844.0);
    let plan = serde_json::json!({
        "scene": "turn", "frames": 60, "screen": [390, 844], "inspect": [50],
        "inputs": [
            {"do": "touch", "frame": 10, "x": 195.0 / w, "y": (422.0 - 100.0) / h, "frames": 3},
            {"do": "touch", "frame": 20, "x": (195.0 + 100.0) / w, "y": 422.0 / h, "frames": 3}
        ],
        "expect": [r#"get_var("knob", 0) == 1"#]
    });
    let (ok, rep, tmp) = run_turn("toque", "linear", plan);
    let _ = std::fs::remove_dir_all(&tmp);
    let ui = rep["inspect"][0]["ui"].as_array().cloned().unwrap_or_default();
    let item = |id: &str| ui.iter().find(|u| u["id"] == id).cloned().unwrap_or_default();
    let size = |id: &str| { let r: [f64; 4] = serde_json::from_value(item(id)["rect"].clone()).unwrap_or_default(); ((r[2] - r[0]) * w, (r[3] - r[1]) * h) };
    let show = serde_json::to_string_pretty(&serde_json::json!({"errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"], "ui": ui})).unwrap();
    assert!(ok && rep["expect"].as_array().is_some_and(|c| c.len() == 1 && c.iter().all(|c| c["pass"] == true)), "{show}");
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1.5 && (a.1 - b.1).abs() < 1.5;
    assert!(near(size("wheel"), (60.0, 200.0)), "imagem girada 90: caixa em pe\n{show}");
    assert!(near(size("dial"), (20.0, 100.0)), "ui_to rotation 90: painel em pe\n{show}");
    assert_eq!(item("knob")["rotation"], 90.0, "{show}");
}

/// Pedido da migracao: `ui_blend: "gamma"` mistura a transparencia como o Unity em Gamma (cena `glass`). Vidro preto com alfa 0.5:
/// em gama o pixel e metade do fundo (em numeros sRGB); em linear, bem mais claro. Linear continua o padrao.
#[test]
fn dark_glass_mixes_in_gamma() {
    let pixel = |blend: &str| {
        let plan = serde_json::json!({"scene": "glass", "frames": 12, "screen": [390, 844], "screenshots": [10]});
        let (_, rep, tmp) = run_turn(blend, blend, plan);
        let bytes = std::fs::read(tmp.join("out/frame_00010.png")).unwrap_or_else(|e| panic!("{blend}: sem foto ({e}) {}", rep["errors"]));
        let _ = std::fs::remove_dir_all(&tmp);
        let img = bevy::image::Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true,
            bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap();
        let px = |x: u32, y: u32| img.get_color_at(x, y).unwrap().to_srgba().red * 255.0;
        // Fundo ao lado do vidro e o meio do vidro (painel 120 x 120 no canto de cima, abaixo da area segura).
        // Cinza opaco sai igual nos dois modos: so a transparencia muda.
        assert!((px(60, 422) - 128.0).abs() < 2.0, "{blend}: cinza opaco {}", px(60, 422));
        (px(195, 110), px(60, 110))
    };
    let (bg, lin) = pixel("linear");
    let (bg2, gam) = pixel("gamma");
    let dec = |v: f32| bevy::color::LinearRgba::from(bevy::color::Srgba::new(v / 255.0, 0.0, 0.0, 1.0)).red;
    let enc = |v: f32| bevy::color::Srgba::from(bevy::color::LinearRgba::new(v, 0.0, 0.0, 1.0)).red * 255.0;
    assert!((bg - bg2).abs() < 2.0, "o fundo nao muda: {bg} {bg2}");
    assert!((gam - bg * 0.5).abs() < 3.0, "gama: metade do fundo ({bg}) -> {gam}");
    assert!((lin - enc(dec(bg) * 0.5)).abs() < 3.0, "linear: mistura fisica ({bg}) -> {lin}");
    assert!(lin - gam > 15.0, "em gama o vidro escuro fica mais escuro: linear {lin}, gama {gam}");
}

/// Pedidos da migracao: irmaos seguem a ordem da cena (raiz, dentro do painel e no modelo de lista), `set_image`
/// troca a imagem e `ui_to` com scale leva sombra e contorno junto. Cena `order`: o que vem depois cobre o de antes.
#[test]
fn draw_order_follows_the_scene_and_set_image() {
    let plan = serde_json::json!({"scene": "order", "frames": 30, "screen": [390, 844], "screenshots": [25], "inspect": [25]});
    let (_, rep, tmp) = run_turn("ordem", "linear", plan);
    let bytes = std::fs::read(tmp.join("out/frame_00025.png")).unwrap_or_else(|e| panic!("sem foto ({e}) {}", rep["errors"]));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::copy(tmp.join("out/frame_00025.png"), PathBuf::from(keep).join("order.png")); }
    let _ = std::fs::remove_dir_all(&tmp);
    let img = bevy::image::Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true,
        bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap();
    let px = |x: u32, y: u32| { let c = img.get_color_at(x, y).unwrap().to_srgba(); [c.red, c.green, c.blue].map(|v| (v * 255.0).round() as i32) };
    let show = format!("erros {}: raiz {:?} {:?}, painel {:?}, lista {:?}, troca {:?}", rep["errors"], px(70, 104), px(250, 104), px(70, 204), px(70, 384), px(70, 504));
    assert!(rep["errors"].as_array().is_some_and(|e| e.is_empty()), "{show}");
    let is = |c: [i32; 3], want: [i32; 3]| c.iter().zip(want).all(|(a, b)| (a - b).abs() < 30);
    assert!(is(px(70, 104), [0, 0, 255]), "raiz: painel depois da imagem fica na frente\n{show}");
    assert!(px(250, 104)[0] > 150 && px(250, 104)[1] < 80, "raiz: imagem depois do painel fica na frente\n{show}");
    assert!(is(px(70, 204), [0, 0, 255]), "dentro do painel: o filho de baixo na cena fica na frente\n{show}");
    assert!(is(px(70, 384), [0, 0, 255]), "modelo de lista: filhos na ordem da cena\n{show}");
    assert!(is(px(70, 504), [0, 0, 0]), "set_image trocou a imagem\n{show}");
    // ui_to scale 2 num texto sem caixa: cresce em volta dele (antes ia para fora da tela, em volta do meio da tela),
    // e a sombra e o contorno crescem junto (pixel vermelho da sombra a 8 pontos do texto, nao a 4).
    let ui = rep["inspect"][0]["ui"].as_array().cloned().unwrap_or_default();
    let r: [f64; 4] = ui.iter().find(|u| u["id"] == "loose").and_then(|u| serde_json::from_value(u["rect"].clone()).ok()).expect("loose");
    assert!(r[3] < 1.0 && (r[3] - r[1]) * 844.0 > 50.0, "texto sem caixa com scale 2 fica na tela e dobra: {r:?}\n{show}");

}

/// Tela fechada sai do Bevy UI (o Node fica guardado) e volta igual: mesmo lugar no quadro em que abre, toque de
/// novo; fechada, o toque no lugar do botao nao pega.
#[test]
fn closed_screen_leaves_ui_and_comes_back_the_same() {
    let (w, h) = (390.0, 844.0);
    let (cx, cy) = (0.5, (54.0 + (844.0 - 54.0 - 30.0) / 2.0) / h);
    let open_y = 1.0 - (30.0 + 40.0 + 30.0) / h;
    let plan = serde_json::json!({
        "scene": "hidden", "frames": 60, "screen": [390, 844], "inspect": [5, 31],
        "inputs": [
            {"do": "touch", "frame": 10, "x": cx, "y": cy, "frames": 3},
            {"do": "touch", "frame": 20, "x": cx, "y": cy, "frames": 3},
            {"do": "touch", "frame": 29, "x": 0.5, "y": open_y, "frames": 2},
            {"do": "touch", "frame": 40, "x": cx, "y": cy, "frames": 3}
        ],
        "expect": [r#"get_var("ok", 0) == 2"#]
    });
    let (ok, rep, tmp) = run_turn("fechada", "linear", plan);
    let _ = std::fs::remove_dir_all(&tmp);
    let rect = |i: usize, id: &str| rep["inspect"][i]["ui"].as_array().and_then(|u| u.iter().find(|u| u["id"] == id).cloned()).map(|u| (u["rect"].clone(), u["visible"].clone()));
    let show = serde_json::to_string_pretty(&serde_json::json!({"errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"], "a": rect(0, "ok"), "b": rect(1, "ok")})).unwrap();
    assert!(ok && rep["expect"][0]["pass"] == true, "{show}");
    let (a, b) = (rect(0, "ok").expect("ok antes"), rect(1, "ok").expect("ok depois"));
    assert_eq!(a, b, "aberto de novo: mesmo lugar, visivel\n{show}");
    assert_eq!(a.1, true, "{show}");
    let _ = w;
}

/// Pedido da migracao: `stretch` em panel e image. Em 16:9 e 20:9 (deitado, 390 pontos no lado menor), o fundo cobre a
/// tela, a barra vai de borda a borda com 10 pontos de margem, o botao ancorado a direita dela fica na borda e pega o
/// toque, o filho que tambem estica conta da barra e o painel em pe vai de cima a baixo com 20 de margem.
#[test]
fn stretch_fills_long_screens() {
    for (name, w) in [("16x9", 1600.0), ("20x9", 2000.0)] {
        let h = 900.0;
        let k = h / 390.0;
        let (bx, by) = ((w - 10.0 * k - 40.0 * k) / w, 30.0 * k / h);
        let plan = serde_json::json!({
            "scene": "stretch", "frames": 30, "screen": [w as u32, h as u32], "inspect": [20],
            "inputs": [{"do": "touch", "frame": 10, "x": bx, "y": by, "frames": 3}],
            "expect": [r#"get_var("right", 0) == 1"#]
        });
        let (ok, rep, tmp) = run_turn(&format!("estica-{name}"), "linear", plan);
        let _ = std::fs::remove_dir_all(&tmp);
        let ui = rep["inspect"][0]["ui"].as_array().cloned().unwrap_or_default();
        let rect = |id: &str| -> [f64; 4] { ui.iter().find(|u| u["id"] == id).and_then(|u| serde_json::from_value(u["rect"].clone()).ok()).unwrap_or_default() };
        let show = serde_json::to_string_pretty(&serde_json::json!({"name": name, "errors": rep["errors"], "expect": rep["expect"], "ui": ui})).unwrap();
        assert!(ok && rep["expect"][0]["pass"] == true, "{show}");
        let near = |a: f64, b: f64| (a - b).abs() < 0.002;
        let (bg, bar, fill, right, side) = (rect("bg"), rect("bar"), rect("fill"), rect("right"), rect("side"));
        assert!(near(bg[0], 0.0) && near(bg[1], 0.0) && near(bg[2], 1.0) && near(bg[3], 1.0), "{name}: fundo cobre a tela\n{show}");
        assert!(near(bar[0], 10.0 * k / w) && near(bar[2], 1.0 - 10.0 * k / w), "{name}: barra de borda a borda\n{show}");
        assert!(near(right[2], bar[2]), "{name}: botao na borda direita da barra\n{show}");
        assert!(near(fill[0], 15.0 * k / w) && near(fill[2], 1.0 - 15.0 * k / w), "{name}: filho que estica conta da barra\n{show}");
        assert!(near(side[1], 20.0 * k / h) && near(side[3], 1.0 - 20.0 * k / h) && ((side[2] - side[0]) * w - 50.0 * k).abs() < 2.0, "{name}: em pe\n{show}");
    }
}

/// Regressao da 0.2.0: tela fechada (Node guardado) e aberta de novo tem que desenhar igual, inclusive o texto (que
/// precisa medir de novo). Teste por foto: antes (10), fechado (25) e depois (50); os pixels voltam iguais.
#[test]
fn reopened_items_draw_the_same() {
    let plan = serde_json::json!({"scene": "reopen", "frames": 52, "screen": [390, 844], "screenshots": [10, 25, 50]});
    let (_, rep, tmp) = run_turn("reabre", "linear", plan);
    let load = |f: u32| {
        let bytes = std::fs::read(tmp.join(format!("out/frame_{f:05}.png"))).unwrap_or_else(|e| panic!("sem foto {f} ({e}) {}", rep["errors"]));
        if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("reopen_{f}.png")), &bytes); }
        bevy::image::Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true,
            bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
    };
    let (a, mid, b) = (load(10), load(25), load(50));
    let _ = std::fs::remove_dir_all(&tmp);
    let diff = |x: &bevy::image::Image, y: &bevy::image::Image, y0: u32, y1: u32| {
        let mut n = 0;
        for py in y0..y1 { for px in 0..390 {
            let (c, d) = (x.get_color_at(px, py).unwrap().to_srgba(), y.get_color_at(px, py).unwrap().to_srgba());
            if (c.red - d.red).abs() + (c.green - d.green).abs() + (c.blue - d.blue).abs() > 0.06 { n += 1; }
        } }
        n
    };
    // Faixas (y em pixels, area segura de 54 em cima): texto solto, sem largura, painel, layer, imagem+botao, barra.
    for (name, y0, y1) in [("texto solto", 114, 150), ("texto sem largura", 164, 200), ("texto no painel", 224, 324),
        ("texto com layer", 344, 444), ("imagem e botao", 464, 534), ("barra", 554, 578)] {
        assert!(diff(&a, &mid, y0, y1) > 50, "{name}: fechado tem que sumir (o teste nao ve nada)");
        let d = diff(&a, &b, y0, y1);
        assert!(d < 20, "{name}: aberto de novo tem que voltar igual ({d} pixels diferentes) {}", rep["errors"]);
    }
    assert!(diff(&a, &b, 54, 100) < 20, "o texto que nunca fechou fica igual");
}

/// A screen is made while the game plays, and its script hides some of its items at once. Shown later, they are in their place: an
/// item that was hidden before it went inside of its panel never came back.
#[test]
fn items_hidden_at_birth_come_back() {
    let tmp = std::env::temp_dir().join(format!("forja-born-hidden-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let write = |p: &str, t: String| { let p = tmp.join(p); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, t).unwrap(); };
    write("forja.json", serde_json::json!({"name": "Test", "bundle_id": "com.example.test", "start_scene": "main"}).to_string());
    write("scenes/main.scene.json", serde_json::json!({"objects": [{"id": "camera", "position": [0, 2, 8], "components": {"camera": {}}}]}).to_string());
    write("prefabs/box.prefab.json", serde_json::json!({"objects": [
        {"id": "box"},
        {"id": "panel", "parent": "box", "components": {"panel": {"size": [300, 400], "anchor": "center"}}},
        {"id": "group", "parent": "panel"},
        {"id": "ok", "parent": "group", "components": {"button": {"action": "ok", "label": "OK", "anchor": "center", "size": [100, 60]}}},
        {"id": "words", "parent": "panel", "components": {"text": {"text": "Words", "size": 24, "anchor": "top"}}},
        {"id": "always", "parent": "panel", "components": {"text": {"text": "Always", "size": 24, "anchor": "bottom"}}}
    ]}).to_string());
    // The world stops in the step that makes the copy: scripts go on, once more in that same frame (`world_paused`).
    let bot = r#"fn on_update(dt) { let n = get_var("n", 0) + 1; set_var("n", n);
        if n == 5 { set_var("c", create("box", 0.0, 0.0, 0.0)); set_time_scale(0.0); }
        if n == 6 { for i in ["ok", "words"] { set_visible(get_var("c") + "/" + i, false); } }
        if n == 15 { for i in ["ok", "words"] { set_visible(get_var("c") + "/" + i, true); } } }"#;
    for pictures in [vec![], vec![20]] {
        let out = tmp.join("out");
        std::fs::create_dir_all(&out).unwrap();
        let plan = serde_json::json!({"scene": "main", "frames": 22, "screen": [390, 844], "inspect": [10, 21], "screenshots": pictures, "bot": bot});
        let ok = forja_runtime::auto::run(&tmp, serde_json::from_value::<RunPlan>(plan).unwrap(), &out);
        let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        assert!(ok, "{}", rep["errors"]);
        let seen = |i: usize| -> Vec<(String, bool, bool)> { rep["inspect"][i]["ui"].as_array().unwrap().iter()
            .map(|u| (u["id"].as_str().unwrap().rsplit('/').next().unwrap().to_string(), u["visible"] == true, u["rect"][2].as_f64().unwrap() > u["rect"][0].as_f64().unwrap())).collect() };
        for (id, visible, _) in seen(0) { assert_eq!(visible, !["ok", "words"].contains(&id.as_str()), "{id} at frame 10, pictures {pictures:?}"); }
        for (id, visible, sized) in seen(1) { assert!(visible && sized, "{id} did not come back, pictures {pictures:?}: {}", rep["inspect"][1]["ui"]); }
    }
    let _ = std::fs::remove_dir_all(&tmp);
}
