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
/// Radius of the ball that comes from a file. Not 1: the short points of a model go from -1 to 1, and reading them as if they
/// were meters has to show.
const BALL: f32 = 0.7;
const MOVE: &str = "// @param by vec3 = 0 0 0 How far it goes, in meters\n// @param blow float = 0 How many seconds of wind it goes along\n\
    // @param slope float = 0 How much it climbs to the right\n// @reach 12\n\
    fn displace(v: Point, p: Params) -> vec3<f32> {\n    return p.by + v.wind * p.blow + vec3(0.0, (v.position.x - v.origin.x) * p.slope, 0.0);\n}\n\
    fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, vec3(0.9, 0.5, 0.2), 0.2), 1.0); }\n";

/// Every input of `displace` that a model brings from its file: the point, the normal, the place in the image and the color.
const WAVY: &str = "// @param by float = 0.3 How far it goes, in meters\n// @reach 2\n\
    fn displace(v: Point, p: Params) -> vec3<f32> {\n    return v.normal * p.by * sin(v.uv.x * 25.132741) + vec3(0.0, v.local.y * v.uv.y, 0.0) * v.color.a;\n}\n\
    fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, mix(vec3(0.9, 0.5, 0.2), vec3(0.2, 0.4, 0.9), step(0.5, s.uv.y)), 0.2), 1.0); }\n";

/// Everything that a point of the mesh has, in one movement.
const TEXT: &str = "// @param by float = 0.2 How far it goes, in meters\n// @reach 2\n\
    fn displace(v: Point, p: Params) -> vec3<f32> {\n    return v.normal * sin(v.uv.x * 25.0 + v.time) * p.by + vec3(0.0, v.local.y * v.color.a, 0.0) + v.wind * 0.02 + (v.origin - v.position) * 0.1;\n}\n\
    fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_lit(s, vec3(0.9, 0.5, 0.2), 0.0, 0.3), 1.0); }\n";
/// The same, made of blocks (the shader graph).
fn blocks() -> String {
    let node = |id: u32, kind: &str, values: Value| json!({"id": id, "kind": kind, "values": values});
    let wire = |from: u32, out: &str, to: u32, input: &str| json!({"from": from, "out": out, "to": to, "in": input});
    let graph = json!({"reach": 2, "nodes": [
        node(1, "output", json!({"base": [0.9, 0.5, 0.2], "smooth": 0.3})), node(2, "param_float", json!({"name": "by", "default": 0.2})),
        node(3, "uv", json!({})), node(4, "split", json!({})), node(5, "multiply", json!({"b": 25})), node(6, "time", json!({})), node(7, "add", json!({})), node(8, "sin", json!({})),
        node(9, "normal", json!({})), node(10, "multiply", json!({})), node(11, "multiply", json!({})),
        node(12, "local", json!({})), node(13, "split", json!({})), node(14, "vertex_color", json!({})), node(15, "multiply", json!({})), node(16, "combine", json!({})),
        node(17, "wind", json!({})), node(18, "multiply", json!({"b": 0.02})),
        node(19, "origin", json!({})), node(20, "position", json!({})), node(21, "subtract", json!({})), node(22, "multiply", json!({"b": 0.1})),
        node(23, "add", json!({})), node(24, "add", json!({})), node(25, "add", json!({})),
    ], "links": [
        wire(3, "uv", 4, "in"), wire(4, "x", 5, "a"), wire(5, "out", 7, "a"), wire(6, "seconds", 7, "b"), wire(7, "out", 8, "x"),
        wire(9, "out", 10, "a"), wire(8, "out", 10, "b"), wire(10, "out", 11, "a"), wire(2, "out", 11, "b"),
        wire(12, "out", 13, "in"), wire(13, "y", 15, "a"), wire(14, "a", 15, "b"), wire(15, "out", 16, "y"), wire(17, "out", 18, "a"),
        wire(19, "out", 21, "a"), wire(20, "out", 21, "b"), wire(21, "out", 22, "a"),
        wire(11, "out", 23, "a"), wire(16, "xyz", 23, "b"), wire(23, "out", 24, "a"), wire(18, "out", 24, "b"), wire(24, "out", 25, "a"), wire(22, "out", 25, "b"),
        wire(25, "out", 1, "displace"),
    ]});
    forja_core::shader_graph::generate(&serde_json::from_value(graph).unwrap(), "shaders/blocks.shadergraph.json").unwrap()
}

/// The object alone on a floor with a sun that casts shadows, weak enough for no color to reach its limit.
fn photo(name: &str, quality: &str, object: Value, script: &str) -> Image {
    let root = std::env::temp_dir().join(format!("forja-moves-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Moves", "com.test.moves").unwrap();
    ops::write(&root.join("shaders/move.wgsl"), MOVE).unwrap();
    ops::write(&root.join("shaders/wavy.wgsl"), WAVY).unwrap();
    ops::write(&root.join("shaders/text.wgsl"), TEXT).unwrap();
    ops::write(&root.join("shaders/blocks.wgsl"), &blocks()).unwrap();
    ops::write(&root.join("shaders/wind.wgsl"), include_str!("../../forja_core/library/shaders/wind.wgsl")).unwrap();
    ops::write(&root.join("scripts/wind.rhai"), script).unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation/models/figure.glb"), root.join("models/figure.glb")).unwrap();
    crate::model_vertices::paint(&root);
    crate::model_vertices::save(&root, "ball", &forja_runtime::shapes::build(forja_core::Shape::Sphere, [BALL * 2.0; 3], 1, 0.0), None);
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

/// On the video card a model from a file has short vertices (vertices.rs). The shader gets the same numbers as from the same
/// shape made by the engine, whose vertices are whole.
#[test]
fn a_model_from_a_file_moves_like_the_shape_of_the_engine() {
    let size = BALL * 2.0;
    let ball = |by: f32, mut draw: Value| {
        draw["shader"] = json!({"path": "shaders/wavy.wgsl", "params": {"by": by}});
        json!({"id": "thing", "position": [0, 1.4, 1], "rotation": [20, 40, 0], "components": draw})
    };
    let (shape, model) = (json!({"mesh": {"shape": "sphere", "size": [size, size, size]}}), json!({"model": {"path": "models/ball.gltf"}}));
    for quality in ["high", "medium"] {
        let one = |name: &str, by: f32, draw: &Value| photo(&format!("{quality}_{name}"), quality, ball(by, draw.clone()), "");
        let (whole, short, round) = (one("shape", 0.3, &shape), one("model", 0.3, &model), one("round", 0.0, &shape));
        assert!(apart(&whole, &round).0 > 40.0, "{quality}: the waves show");
        let (diff, square) = apart(&whole, &short);
        assert!(diff < 2.0, "{quality}: the square at {square} changed {diff}");
    }
}

/// The blocks of the shader graph reach the same point, the same light and the same shadow as the text a person would write.
#[test]
fn the_blocks_move_like_the_text() {
    let wind = "fn on_update(dt) { this.n = (this.n ?? 0) + 1; if this.n == 3 { set_wind(10, 0, 0); } }";
    for quality in ["high", "medium"] {
        let one = |name: &str, shader: &str, by: f32| photo(&format!("{quality}_{name}"), quality, json!({"id": "thing", "position": [0, 1.4, 1], "rotation": [20, 40, 0], "components": {
            "mesh": {"shape": "sphere", "size": [1.4, 1.4, 1.4]}, "shader": {"path": format!("shaders/{shader}.wgsl"), "params": {"by": by}}}}), wind);
        let (text, blocks, calm) = (one("text", "text", 0.2), one("blocks", "blocks", 0.2), one("calm", "blocks", 0.0));
        assert!(apart(&blocks, &calm).0 > 20.0, "{quality}: the parameter of the graph moves the points");
        let (diff, square) = apart(&text, &blocks);
        assert!(diff < 1.0, "{quality}: the square at {square} changed {diff}");
    }
}
