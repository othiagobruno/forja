//! A project shader with `displace` moves the points of the mesh. The picture, the shadow and the light are the ones of an
//! object that really is there, and it shows up even when the object's own place is off the screen.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all shader_moves::
use bevy::{image::Image, prelude::*};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const SCREEN: [u32; 2] = [480, 270];
/// How far the shader takes the object: its own place is out of the picture.
const FAR: f32 = 12.0;
const MOVE: &str = "// @param by vec3 = 0 0 0 How far it goes, in meters\n// @param blow float = 0 How many seconds of wind it goes along\n\
    // @param slope float = 0 How much it climbs to the right\n// @reach 12\n\
    fn displace(v: Point, p: Params) -> vec3<f32> {\n    return p.by + v.wind * p.blow + vec3(0.0, (v.position.x - v.origin.x) * p.slope, 0.0);\n}\n\
    fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, vec3(0.9, 0.5, 0.2), 0.2), 1.0); }\n";

/// The object alone on a floor with a sun that casts shadows, weak enough for no color to reach its limit.
fn photo(name: &str, quality: &str, object: Value, script: &str) -> Image {
    let root = std::env::temp_dir().join(format!("forja-moves-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Moves", "com.test.moves").unwrap();
    ops::write(&root.join("shaders/move.wgsl"), MOVE).unwrap();
    ops::write(&root.join("shaders/wind.wgsl"), include_str!("../../forja_core/library/shaders/wind.wgsl")).unwrap();
    ops::write(&root.join("scripts/wind.rhai"), script).unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation/models/figure.glb"), root.join("models/figure.glb")).unwrap();
    let mut objects = json!([
        {"id": "camera", "position": [0, 2.6, 6], "rotation": [-16, 0, 0], "components": {"camera": {}, "script": {"path": "scripts/wind.rhai"}}},
        {"id": "sun", "rotation": [-50, 35, 0], "components": {"light": {"kind": "directional", "intensity": 2500, "shadows": true}}},
        {"id": "floor", "components": {"mesh": {"shape": "plane", "size": [60, 1, 60], "color": "#b0b0b0"}}},
    ]);
    if !object.is_null() { objects.as_array_mut().unwrap().push(object); }
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "sky_color": "#406080"}, "objects": objects}).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 14, "screen": SCREEN, "quality": quality, "screenshots": [12]})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00012.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("moves_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
}

/// Mean color (0 to 255) of a square of 10 pixels.
fn mean(i: &Image, at: UVec2) -> Vec3 {
    (0..100).map(|k| i.get_color_at(at.x + k % 10, at.y + k / 10).unwrap().to_srgba().to_vec3()).sum::<Vec3>() * 2.55
}
/// The square that changed the most between two photos, and how much.
fn apart(a: &Image, b: &Image) -> (f32, UVec2) {
    (0..SCREEN[0] / 10 * (SCREEN[1] / 10)).map(|k| UVec2::new(k % (SCREEN[0] / 10), k / (SCREEN[0] / 10)) * 10)
        .map(|at| ((mean(a, at) - mean(b, at)).abs().max_element(), at)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}

/// High quality draws the depth first; medium goes straight to the color. Both draw the shadow.
#[test]
fn the_object_is_drawn_where_the_shader_takes_it() {
    let at = |x: f32, draw: &Value, params: Value| {
        let mut c = draw.clone();
        c["shader"] = json!({"path": "shaders/move.wgsl", "params": params});
        json!({"id": "thing", "position": [x, 0, 0], "rotation": [0, 30, 0], "components": c})
    };
    let wind = "fn on_update(dt) { this.n = (this.n ?? 0) + 1; if this.n == 3 { set_wind(10, 0, 0); } }";
    for quality in ["high", "medium"] {
        let floor = photo(&format!("{quality}_floor"), quality, Value::Null, "");
        for (kind, draw) in [("sphere", json!({"mesh": {"shape": "sphere", "size": [2, 2, 2]}})), ("figure", json!({"model": {"path": "models/figure.glb"}}))] {
            let name = |s: &str| format!("{quality}_{kind}_{s}");
            let there = photo(&name("there"), quality, at(0.0, &draw, json!({})), "");
            assert!(apart(&floor, &there).0 > 40.0, "{}: the object is in the picture", name("there"));
            for (case, params, script) in [("taken", json!({"by": [FAR, 0, 0]}), ""), ("blown", json!({"blow": FAR / 10.0}), wind)] {
                let (diff, square) = apart(&there, &photo(&name(case), quality, at(-FAR, &draw, params), script));
                assert!(diff < 2.0, "{}: the square at {square} changed {diff}", name(case));
            }
        }
    }
}

/// High quality draws the color only where the depth is the one it drew first: both have to put every point in the very same
/// place. A cloth in the wind covers the whole picture, and nothing behind it may show.
#[test]
fn the_wind_opens_no_holes() {
    let cloth = json!({"id": "thing", "position": [0, 1.91, 3.6], "rotation": [74, 0, 0], "components": {
        "mesh": {"shape": "plane", "size": [8, 1, 5], "divisions": 40},
        "shader": {"path": "shaders/wind.wgsl", "params": {"color": "#ff2010", "size": 3, "flutter": 0.05, "breeze": 8}}}});
    for quality in ["high", "medium"] {
        let i = photo(&format!("{quality}_cloth"), quality, cloth.clone(), "");
        let seen = |k: &u32| { let c = i.get_color_at(k % SCREEN[0], k / SCREEN[0]).unwrap().to_srgba(); c.red < c.blue * 1.5 };
        assert_eq!((0..SCREEN[0] * SCREEN[1]).filter(seen).count(), 0, "{quality}: pixels that show what is behind the cloth");
    }
}

/// A plane that the shader tilts takes the light of a plane that is tilted.
#[test]
fn the_light_follows_the_shape() {
    let plane = |turn: f32, slope: f32| json!({"id": "thing", "position": [0, 1.4, 0], "rotation": [0, 0, turn], "components": {
        "mesh": {"shape": "plane", "size": [3, 1, 3], "divisions": 8}, "shader": {"path": "shaders/move.wgsl", "params": {"slope": slope}}}});
    let center = |name: &str, turn: f32, slope: f32| mean(&photo(name, "medium", plane(turn, slope), ""), UVec2::from(SCREEN) / 2 - UVec2::new(5, 22));
    let (flat, turned, climbed) = (center("flat", 0.0, 0.0), center("turned", 0.5f32.atan().to_degrees(), 0.0), center("climbed", 0.0, 0.5));
    assert!((flat - turned).abs().max_element() > 15.0, "the tilt changes the light: {flat} and {turned}");
    assert!((turned - climbed).abs().max_element() < 2.0, "{turned} and {climbed}");
}
