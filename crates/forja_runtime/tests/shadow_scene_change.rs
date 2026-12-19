//! Troca de cena com sol de sombra num jogo que nao desenhou por um tempo (run que so desenha perto das fotos, app em
//! segundo plano): a camera ligada de novo tem que ganhar as cascatas de sombra antes de desenhar. Antes, o motor
//! fechava em bevy_pbr light.rs (`cascades.get(&entity).unwrap()`) quando o primeiro quadro desenhado era o 60 ou o 90.
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};

fn scene(sky: &str, mark: &str) -> Vec<Value> {
    vec![
        json!({"id": mark, "components": {}}),
        json!({"id": "camera", "position": [0, 4, 10], "rotation": [-15, 0, 0], "components": {"camera": {}}}),
        json!({"id": "sol", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true}}}),
        json!({"id": "chao", "components": {"mesh": {"shape": "box", "size": [20, 1, 20], "color": sky}, "collider": {}}}),
        json!({"id": "caixa", "position": [0, 1.5, 0], "components": {"mesh": {"shape": "box", "size": [1, 2, 1]}}}),
        // Sonda de reflexo: as 6 cameras dela ligam sozinhas, perto da hora em que o jogo volta a desenhar.
        json!({"id": "sonda", "position": [0, 2, 0], "components": {"reflection_probe": {"size": [40, 10, 40], "resolution": 64}}}),
    ]
}

fn run(name: &str, plan: RunPlan) -> Value {
    let root = std::env::temp_dir().join(format!("forja-sombra-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Sombra", "com.teste.sombra").unwrap();
    for (n, c) in [("a", "#808080"), ("b", "#6a8f5a")] {
        let mut s = ops::load_scene(&root, "main").unwrap();
        s.objects.clear();
        ops::upsert(&mut s, &scene(c, &format!("so_{n}"))).unwrap();
        ops::save_scene(&root, n, &s).unwrap();
    }
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(root.join("forja.json")).unwrap()).unwrap();
    p["start_scene"] = json!("a");
    ops::write(&root.join("forja.json"), &serde_json::to_string_pretty(&p).unwrap()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let r: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let shot = out.join("frame_00060.png").exists() || out.join(format!("frame_{:05}.png", 90)).exists();
    let _ = std::fs::remove_dir_all(&root);
    assert!(shot, "{name}: sem foto: {r:#}");
    r
}

#[test]
fn scene_change_then_first_drawn_frame_keeps_the_sun_shadow() {
    for first in [60u32, 90] {
        let plan = RunPlan {
            frames: first + 10,
            screen: [640, 360],
            screenshots: vec![first],
            bot: Some("fn on_update(dt) { this.n = (this.n ?? 0) + 1; if this.n == 30 { load_scene(\"b\"); } }".into()),
            expect: vec!["exists(\"so_b\") && !exists(\"so_a\")".into()],
            ..Default::default()
        };
        let r = run(&format!("q{first}"), plan);
        assert_eq!(r["ok"], true, "primeiro desenho no quadro {first}: {r:#}");
    }
}
