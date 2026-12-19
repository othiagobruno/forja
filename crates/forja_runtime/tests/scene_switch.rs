//! Troca de cena com comandos na fila: um sistema do Update que deixa um comando para um objeto da cena (o Bevy aplica
//! no fim do passo) nao pode cair no objeto que a troca acabou de apagar. Antes a troca rodava no meio do Update e, quando
//! a ordem dos sistemas punha o comando antes dela, o motor fechava com "Entity despawned" (no celular, 3 de 5 aberturas
//! do menu para a oficina). Aqui um sistema poe um componente em todos os objetos a cada quadro, como qualquer sistema do
//! Bevy ou do jogo, e o bot troca de cena a cada 2 a 5 quadros com o modelo ainda carregando (troca de modelo no mesmo
//! passo), com tela, botao e texto animando.
use bevy::prelude::*;
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

#[derive(Component)]
struct Touched;

fn scene(mark: &str) -> Vec<Value> {
    vec![
        json!({"id": mark, "components": {}}),
        json!({"id": "camera", "position": [0, 2, 6], "components": {"camera": {}}}),
        json!({"id": "figura", "components": {"model": {"path": "models/figure.glb"}}}),
        json!({"id": "tela", "components": {"panel": {"anchor": "center", "size": [300, 200], "color": "#203040"}}}),
        json!({"id": "titulo", "parent": "tela", "components": {"text": {"text": "Oficina", "size": 28, "anchor": "top"}}}),
        json!({"id": "botao", "parent": "tela", "components": {"button": {"action": "ir", "label": "Ir", "anchor": "bottom", "size": [140, 50]}}}),
    ]
}

const BOT: &str = r#"fn on_update(dt) {
    let n = get_var("n", 0) + 1; set_var("n", n);
    try { set_model("figura", if n % 2 == 0 { "models/figure.glb" } else { "models/other.glb" }); } catch {}
    try { ui_to("tela", #{offset: [0, -20], alpha: 0.6, scale: 1.1}, 0.3); } catch {}
    try { set_text("titulo", "Oficina " + n); } catch {}
    // Item dentro de outro escondido no passo da troca: o Update guarda como ele era (comando Folded, a queda do celular).
    try { set_visible("titulo", n % 2 == 0); set_visible("botao", n % 3 != 0); } catch {}
    if n < 220 && n >= get_var("next", 2) {
        let k = get_var("trocas", 0) + 1; set_var("trocas", k);
        let gaps = [2, 3, 5, 4, 2, 5, 3]; set_var("next", n + gaps[k % 7]);
        load_scene(if k % 2 == 0 { "a" } else { "b" });
    }
}"#;

#[test]
fn scene_switch_with_commands_queued_for_the_old_scene() {
    let root = std::env::temp_dir().join(format!("forja-troca-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Troca", "com.teste.troca").unwrap();
    let models = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation/models/figure.glb");
    std::fs::create_dir_all(root.join("models")).unwrap();
    std::fs::copy(&models, root.join("models/figure.glb")).unwrap();
    std::fs::copy(&models, root.join("models/other.glb")).unwrap();
    for n in ["a", "b"] {
        let mut s = ops::load_scene(&root, "main").unwrap();
        s.objects.clear();
        ops::upsert(&mut s, &scene(&format!("so_{n}"))).unwrap();
        ops::save_scene(&root, n, &s).unwrap();
    }
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(root.join("forja.json")).unwrap()).unwrap();
    p["start_scene"] = json!("a");
    ops::write(&root.join("forja.json"), &serde_json::to_string_pretty(&p).unwrap()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan = RunPlan { frames: 300, bot: Some(BOT.into()), expect: vec!["get_var(\"trocas\") >= 40".into()], ..Default::default() };
    forja_runtime::auto::run_with(&root, plan, &out, |app| {
        app.add_systems(Update, |mut c: Commands, objs: Query<Entity, With<forja_runtime::Obj>>| {
            for e in &objs { c.entity(e).insert(Touched); }
        });
    });
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(r["ok"], true, "{r:#}");
}
