//! `scatter`: copies of an object spread over an area. The proof is always the same picture made another way: the copies against
//! the same objects put by hand, one by one.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all scatter::
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use forja_core::{RunPlan, ops, scatter::Scatter};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const SCREEN: [u32; 2] = [480, 270];
/// Leans each object to a side that depends on where it is, more at the top than at the bottom.
const LEAN: &str = "// @reach 1\n\
    fn displace(v: Point, p: Params) -> vec3<f32> {\n    return vec3(sin(v.origin.x * 3.0), 0.0, cos(v.origin.z * 2.0)) * (v.local.y + 0.5) * 0.4;\n}\n\
    fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, vec3(0.8, 0.1, 0.1), 0.2), 1.0); }\n";
/// Its own color times the one of each copy; the second also moves the points.
const DYE: &str = "// @param color color = #ffffff\n\
    fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, p.color.rgb * s.color.rgb, 0.2), 1.0); }\n";
const DYE_LEAN: &str = "fn displace(v: Point, p: Params) -> vec3<f32> { return vec3(sin(v.origin.x * 3.0) * (v.local.y + 0.5) * 0.4, 0.0, 0.0); }\n";
const PAINT: &str = "fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, vec3(0.8, 0.1, 0.1), 0.2), 1.0); }\n";

struct Shot<'a> { quality: &'a str, camera: Value, edits: Value, script: &'a str, frames: u32 }
impl Default for Shot<'_> {
    fn default() -> Self { Shot { quality: "medium", camera: json!({"position": [0, 3.2, 6], "rotation": [-28, 0, 0]}), edits: json!([]), script: "", frames: 14 } }
}
/// The camera straight above the scene: X goes right and Z goes down.
fn from_above(height: f32) -> Value { json!({"position": [0, height, 0], "rotation": [-90, 0, 0]}) }

/// These objects on a floor that holds copies, with a sun that casts shadows.
fn photo(name: &str, shot: Shot, objects: Vec<Value>) -> Image {
    let root = std::env::temp_dir().join(format!("forja-scatter-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Scatter", "com.test.scatter").unwrap();
    ops::write(&root.join("shaders/lean.wgsl"), LEAN).unwrap();
    ops::write(&root.join("shaders/paint.wgsl"), PAINT).unwrap();
    ops::write(&root.join("shaders/dye.wgsl"), DYE).unwrap();
    ops::write(&root.join("shaders/dye_lean.wgsl"), &format!("{DYE}{DYE_LEAN}")).unwrap();
    ops::write(&root.join("scripts/play.rhai"), shot.script).unwrap();
    for d in ["models", "images"] { std::fs::create_dir_all(root.join(d)).unwrap(); }
    for m in ["tests/data/robot.glb", "../../test_scenes/terrain/models/tree.glb"] {
        let from = Path::new(env!("CARGO_MANIFEST_DIR")).join(m);
        std::fs::copy(&from, root.join("models").join(from.file_name().unwrap())).unwrap();
    }
    // Left half black, right half white.
    let half: Vec<u8> = (0..32 * 32).flat_map(|i| if i % 32 < 16 { [0, 0, 0, 255] } else { [255; 4] }).collect();
    let half = Image::new(Extent3d { width: 32, height: 32, depth_or_array_layers: 1 }, TextureDimension::D2, half, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
    half.try_into_dynamic().unwrap().save(root.join("images/half.png")).unwrap();
    let mut camera = shot.camera;
    (camera["id"], camera["components"]) = (json!("camera"), json!({"camera": {"fov": 45}, "script": {"path": "scripts/play.rhai"}}));
    let mut all = vec![
        camera,
        json!({"id": "sun", "rotation": [-50, 35, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": true}}}),
        json!({"id": "floor", "position": [0, -0.5, 0], "tags": ["ground"], "components": {"mesh": {"shape": "box", "size": [60, 1, 60], "color": "#b0b0b0"}, "collider": {}}}),
    ];
    all.extend(objects);
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "sky_color": "#ff00ff"}, "objects": all}).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": shot.frames, "screen": SCREEN, "quality": shot.quality, "screenshots": [shot.frames - 2], "edits": shot.edits})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join(format!("frame_{:05}.png", shot.frames - 2))).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("scatter_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap()
}

/// The same copies, each one an object of the scene. The object only turns around Y. `rest` = how far above the ground the place
/// of a copy is, in meters.
fn by_hand(object: &Value, rest: f32) -> Vec<Value> {
    let v3 = |k: &str, none: f32| object[k].as_array().map_or(Vec3::splat(none), |a| Vec3::from_slice(&a.iter().map(|x| x.as_f64().unwrap() as f32).collect::<Vec<_>>()));
    let (place, size) = (v3("position", 0.0), v3("scale", 1.0));
    let own = Quat::from_rotation_y(v3("rotation", 0.0).y.to_radians());
    let s: Scatter = serde_json::from_value(object["components"]["scatter"].clone()).unwrap();
    let mut draw = object["components"].clone();
    draw.as_object_mut().unwrap().remove("scatter");
    s.spots(|_, _| 1.0).iter().enumerate().map(|(i, p)| {
        let lean = Quat::from_axis_angle(Vec3::new(p.lean_to.cos(), 0.0, p.lean_to.sin()), p.lean);
        let at = place + own * Vec3::new(p.x, 0.0, p.z) + lean * Vec3::Y * rest * p.size;
        let (y, x, z) = (lean * Quat::from_rotation_y(p.turn) * own).to_euler(EulerRot::YXZ);
        let turn = [x, y, z].map(f32::to_degrees);
        json!({"id": format!("copy{i}"), "position": at.to_array(), "rotation": turn, "scale": (size * p.size).to_array(), "components": draw})
    }).collect()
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
/// The mean of something over a piece of the floor, in a photo from `height` meters above. `min` and `max` in meters (X, Z).
fn over(i: &Image, height: f32, min: [f32; 2], max: [f32; 2], of: impl Fn(Vec3) -> f32) -> f32 {
    let scale = SCREEN[1] as f32 / (2.0 * height * 22.5f32.to_radians().tan());
    let at = |p: [f32; 2]| ((Vec2::from(p) * scale) + Vec2::new(SCREEN[0] as f32, SCREEN[1] as f32) / 2.0).round().as_uvec2();
    let (a, b) = (at(min), at(max));
    let (mut n, mut sum) = (0.0, 0.0);
    for y in a.y..b.y { for x in a.x..b.x { n += 1.0; sum += of(i.get_color_at(x, y).unwrap().to_srgba().to_vec3()); } }
    sum / n
}
/// How much of a piece of the floor has this color.
fn part(i: &Image, height: f32, min: [f32; 2], max: [f32; 2], is: fn(Vec3) -> bool) -> f32 { over(i, height, min, max, |c| if is(c) { 1.0 } else { 0.0 }) }
fn red(c: Vec3) -> bool { c.x > c.y * 1.6 && c.x > c.z * 1.6 }
/// The sky, also mixed with the floor. A red copy in the shade is a little purple too, but with little blue.
fn sky(c: Vec3) -> bool { c.z > 0.45 && c.x > c.y * 1.6 && c.z > c.y * 1.6 }

/// A box is small: its copies become one mesh. A sphere has many points: each copy is an object. A model has many parts. In all
/// of them the picture, the light and the shadow are the ones of objects put by hand. High quality draws the depth first.
#[test]
fn the_copies_are_like_objects_put_by_hand() {
    let spread = json!({"count": 40, "area": [5, 4], "size": [0.6, 1.4], "tilt": 25, "distance": 0, "seed": 3});
    for quality in ["high", "medium"] {
        for (kind, draw, scale, rest) in [
            ("box", json!({"mesh": {"shape": "box", "size": [0.3, 0.8, 0.2], "color": "#c03020"}}), [1.0, 1.5, 1.0], 0.6),
            ("sphere", json!({"mesh": {"shape": "sphere", "size": [0.5, 0.5, 0.5], "color": "#c03020"}}), [1.0, 1.0, 1.0], 0.25),
            ("model", json!({"model": {"path": "models/robot.glb"}}), [0.5, 0.5, 0.5], 0.0),
        ] {
            let mut object = json!({"id": "thing", "position": [0.3, 0, 0], "rotation": [0, 25, 0], "scale": scale, "components": draw});
            object["components"]["scatter"] = spread.clone();
            let name = |s: &str| format!("{quality}_{kind}_{s}");
            let hand = photo(&name("hand"), Shot { quality, ..default() }, by_hand(&object, rest));
            let empty = photo(&name("empty"), Shot { quality, ..default() }, vec![]);
            assert!(apart(&empty, &hand).0 > 40.0, "{}: they are in the picture", name("hand"));
            let (diff, square) = apart(&hand, &photo(&name("copies"), Shot { quality, ..default() }, vec![object]));
            assert!(diff < 3.0, "{}: the square at {square} changed {diff}", name("copies"));
        }
    }
}

/// A shader that moves the points sees each copy as an object of its own, with its own place, also when they share one mesh.
#[test]
fn a_shader_that_moves_the_points_moves_each_copy() {
    for quality in ["high", "medium"] {
        let object = json!({"id": "thing", "rotation": [0, 25, 0], "scale": [1.5, 1.5, 1.5], "components": {
            "mesh": {"shape": "box", "size": [0.2, 0.8, 0.2]}, "shader": {"path": "shaders/lean.wgsl"},
            "scatter": {"count": 40, "area": [5, 4], "size": [0.6, 1.4], "tilt": 15, "distance": 0, "seed": 3}}});
        let mut still = by_hand(&object, 0.6);
        let moved = photo(&format!("{quality}_lean_hand"), Shot { quality, ..default() }, still.clone());
        for o in &mut still { o["components"]["shader"]["path"] = json!("shaders/paint.wgsl"); }
        assert!(apart(&photo(&format!("{quality}_lean_still"), Shot { quality, ..default() }, still), &moved).0 > 30.0, "the shader does move them");
        let (diff, square) = apart(&moved, &photo(&format!("{quality}_lean_copies"), Shot { quality, ..default() }, vec![object]));
        assert!(diff < 3.0, "{quality}: the square at {square} changed {diff}");
    }
}

/// With `vary_color` each copy has its own color, with the material and with a shader that reads `s.color`. The same as objects
/// put by hand, each one with the color that its copy should have.
#[test]
fn each_copy_has_its_own_color() {
    let hex = |c: LinearRgba| Srgba::from(c).to_hex();
    let linear = |c: &str| LinearRgba::from(Srgba::hex(c).unwrap());
    let (own, vary) = (linear("#f0d890"), linear("#4060c0"));
    // A small shape has a color for each copy; a big one, 4 of them.
    let tint = |t: f32, big: bool| {
        let t = if big { (t * 4.0).floor() / 3.0 } else { t };
        let by = Vec3::ONE.lerp(vary.to_vec3(), t);
        hex(LinearRgba::from_vec3(own.to_vec3() * by))
    };
    for quality in ["high", "medium"] {
        for (kind, shape, shader, big) in [("box", "box", "", false), ("sphere", "sphere", "", true), ("dye", "box", "dye", false), ("dye_lean", "box", "dye_lean", false), ("dye_sphere", "sphere", "dye", true)] {
            let mut object = json!({"id": "thing", "position": [0.3, 0, 0], "components": {"mesh": {"shape": shape, "size": [0.5, 0.5, 0.5]},
                "scatter": {"count": 40, "area": [5, 4], "size": [0.6, 1.4], "tilt": 25, "distance": 0, "seed": 3}}});
            let color = |o: &mut Value, c: String| if shader.is_empty() { o["components"]["mesh"]["color"] = json!(c) } else { o["components"]["shader"] = json!({"path": format!("shaders/{shader}.wgsl"), "params": {"color": c}}) };
            color(&mut object, hex(own));
            let s: Scatter = serde_json::from_value(object["components"]["scatter"].clone()).unwrap();
            let name = |s: &str| format!("color_{quality}_{kind}_{s}");
            let mut hand = by_hand(&object, 0.25);
            let alike = photo(&name("alike"), Shot { quality, ..default() }, hand.clone());
            for (o, p) in hand.iter_mut().zip(s.spots(|_, _| 1.0)) { color(o, tint(p.tint, big)); }
            let hand = photo(&name("hand"), Shot { quality, ..default() }, hand);
            assert!(apart(&alike, &hand).0 > 30.0, "{}: the colors show", name("hand"));
            object["components"]["scatter"]["vary_color"] = json!(hex(vary));
            let (diff, square) = apart(&hand, &photo(&name("copies"), Shot { quality, ..default() }, vec![object]));
            assert!(diff < 3.0, "{}: the square at {square} changed {diff}", name("copies"));
        }
    }
}

/// The mask, the tag of the ground, what stands on it and how steep it is say where there are copies.
#[test]
fn the_copies_go_where_they_can() {
    let copies = |id: &str, x: f32, more: Value| {
        let mut s = json!({"count": 900, "area": [4, 8], "size": [1, 1], "tilt": 0, "distance": 0});
        s.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        json!({"id": id, "position": [x, 0, 0], "components": {"mesh": {"shape": "box", "size": [0.12, 0.05, 0.12], "color": "#e01010"}, "scatter": s}})
    };
    let still = |id: &str, at: [f32; 3], turn: f32, size: [f32; 3], tags: Value| json!({"id": id, "position": at, "rotation": [0, 0, turn], "tags": tags, "components": {"collider": {"shape": "box", "size": size}}});
    let i = photo("where", Shot { camera: from_above(12.0), ..default() }, vec![
        copies("masked", -5.0, json!({"mask_image": "images/half.png"})),
        copies("free", 0.0, json!({"ground_tag": "ground"})),
        // Nothing to see in them: only the copies that are not there.
        still("house", [0.0, 1.0, -2.5], 0.0, [2.0, 2.0, 2.0], json!([])),
        still("bridge", [0.0, 6.0, 0.0], 0.0, [4.0, 0.2, 1.0], json!([])),
        still("steep", [0.0, 1.0, 2.5], 60.0, [2.0, 0.1, 2.0], json!(["ground"])),
        copies("none", 5.0, json!({"ground_tag": "water"})),
    ]);
    let red_in = |min, max| part(&i, 12.0, min, max, red);
    // The mask goes from black to white in 12 centimeters, and half a box goes beyond its place.
    assert_eq!(red_in([-6.9, -3.0], [-5.2, 3.0]), 0.0, "black = none");
    assert!(red_in([-4.9, -3.0], [-3.1, 3.0]) > 0.25, "white = copies: {}", red_in([-4.9, -3.0], [-3.1, 3.0]));
    assert!(red_in([-1.8, -1.2], [1.8, 1.0]) > 0.25, "on the ground, also below the bridge: {}", red_in([-1.8, -1.2], [1.8, 1.0]));
    assert_eq!(red_in([-0.9, -3.4], [0.9, -1.6]), 0.0, "none inside the house");
    assert_eq!(red_in([-0.35, 1.6], [0.35, 3.4]), 0.0, "none on the steep ground, nor below it");
    assert_eq!(red_in([3.2, -3.8], [6.8, 3.8]), 0.0, "no object has that tag");
}

/// Far away there are fewer copies, then a last group that fades, then none. Nothing opens a hole to the sky: where a copy
/// fades, the floor behind it shows.
#[test]
fn far_away_they_thin_out_and_fade() {
    let shot = |name: &str, quality: &'static str, draw: &Value, distance: f32| {
        let mut object = json!({"id": "thing", "components": draw});
        object["components"]["scatter"] = json!({"count": 400, "area": [4, 4], "size": [1, 1], "tilt": 0, "distance": distance});
        let i = photo(&format!("far_{quality}_{name}_{distance}"), Shot { quality, camera: from_above(10.0), ..default() }, vec![object]);
        assert_eq!(part(&i, 10.0, [-7.0, -3.5], [7.0, 3.5], sky), 0.0, "{quality} {name} {distance}: a hole to the sky");
        // What fades is red dots, that the smoothing of the edges (FXAA) mixes with the floor: the total of red, not the dots.
        (part(&i, 10.0, [-2.0, -2.0], [2.0, 2.0], red), over(&i, 10.0, [-2.0, -2.0], [2.0, 2.0], |c| (c.x - c.y.max(c.z)).max(0.0)))
    };
    let up = photo("far_sky", Shot { camera: json!({"position": [0, 1, 0], "rotation": [90, 0, 0]}), ..default() }, vec![]);
    assert_eq!(part(&up, 10.0, [-7.0, -3.5], [7.0, 3.5], sky), 1.0, "a hole would be seen");
    let small = json!({"mesh": {"shape": "box", "size": [0.12, 0.05, 0.12], "color": "#e01010"}});
    // The copies of a distance of 12 end at 12, 9.6, 7.2 and 4.8 m; the camera is at 10.
    let ((all, _), (few, whole), (none, _)) = (shot("box", "medium", &small, 0.0), shot("box", "medium", &small, 12.0), shot("box", "medium", &small, 9.0));
    assert!(all > 0.2 && (0.15..0.4).contains(&(few / all)) && none == 0.0, "all {all}, a quarter {few}, none {none}");
    let with = |shader: &str| { let mut d = small.clone(); d["shader"] = json!({"path": format!("shaders/{shader}.wgsl")}); d };
    for quality in ["high", "medium"] {
        for (name, draw) in [("box", small.clone()), ("paint", with("paint")), ("lean", with("lean")), ("sphere", json!({"mesh": {"shape": "sphere", "size": [0.14, 0.14, 0.14], "color": "#e01010"}}))] {
            // Half of the way from where the last group starts to fade to where it ends.
            let (_, fading) = shot(name, quality, &draw, 10.4);
            assert!(fading > 0.1 * whole && fading < 0.8 * whole, "{quality} {name}: {fading} of {whole}");
        }
    }
}

/// A script moves the object and the copies go along. A change while the game runs (the editor, an AI) makes them again, and
/// without the component the object is back.
#[test]
fn they_follow_the_object_and_the_changes() {
    let thing = |x: f32, count: u32| json!({"id": "thing", "position": [x, 0.4, 0], "components": {"mesh": {"shape": "box", "size": [0.3, 0.8, 0.3], "color": "#c03020"},
        "scatter": {"count": count, "area": [3, 3], "on_ground": false, "distance": 0}}});
    let want = photo("follow_want", Shot::default(), vec![thing(1.5, 30)]);
    assert!(apart(&photo("follow_empty", Shot::default(), vec![]), &want).0 > 40.0, "the copies are in the picture");
    let script = "fn on_update(dt) { this.n = (this.n ?? 0) + 1; if this.n == 3 { set_position(\"thing\", 1.5, 0.4, 0.0); } }";
    let moved = photo("follow_moved", Shot { script, ..default() }, vec![thing(-1.5, 30)]);
    assert!(apart(&want, &moved).0 < 3.0, "moved by a script: {:?}", apart(&want, &moved));
    let edit = |scatter: Value| json!([{"frame": 4, "upsert": [{"id": "thing", "components": {"scatter": scatter}}], "remove": []}]);
    let changed = photo("follow_changed", Shot { edits: edit(json!({"count": 30})), ..default() }, vec![thing(1.5, 12)]);
    assert!(apart(&want, &changed).0 < 3.0, "other copies: {:?}", apart(&want, &changed));
    let mut alone = thing(1.5, 30);
    alone["components"].as_object_mut().unwrap().remove("scatter");
    // The model was in the game without copies: only its points were left in memory, and its file comes again. Its trunk is small
    // and its crown is big.
    let tree = |scatter: Value| json!({"id": "thing", "position": [1.5, 0, 0], "scale": [0.3, 0.3, 0.3], "components": {"model": {"path": "models/tree.glb"}, "scatter": scatter}});
    let spread = json!({"count": 30, "area": [3, 3], "distance": 0});
    let (first, later) = (photo("follow_model", Shot::default(), vec![tree(spread.clone())]), photo("follow_model_later", Shot { edits: edit(spread), frames: 150, ..default() }, vec![tree(Value::Null)]));
    assert!(apart(&first, &later).0 < 3.0, "copies of a model that was already there: {:?}", apart(&first, &later));
    let back = photo("follow_back", Shot { edits: edit(Value::Null), ..default() }, vec![thing(1.5, 30)]);
    let one = photo("follow_one", Shot::default(), vec![alone]);
    assert!(apart(&one, &back).0 < 3.0 && apart(&one, &want).0 > 40.0, "only the object: {:?}", apart(&one, &back));
}
