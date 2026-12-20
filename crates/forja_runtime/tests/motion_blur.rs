//! `visual.motion_blur`: what moves in the picture leaves a trail as long as its way while the shutter is open, and only that.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all motion_blur::
use bevy::{image::Image, prelude::*};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

const SCREEN: [u32; 2] = [480, 270];
/// The frame of the photo: what goes at 12 meters per second from 4 meters to the left is in the middle of the picture.
const AT: u32 = 20;
const SPEED: f32 = 12.0;

/// Photos of `objects` (with a sun and a plain background) on these frames. `camera` has the parts of the camera's object, and
/// `scripts/go.rhai` is `script`.
fn photos(name: &str, quality: &str, mut camera: Value, blur: f32, objects: &Value, script: &str, frames: &[u32]) -> Vec<Image> {
    let root = std::env::temp_dir().join(format!("forja-blur-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Blur", "com.test.blur").unwrap();
    ops::write(&root.join("scripts/go.rhai"), script).unwrap();
    let parts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/animation");
    for (folder, file) in [("models", "figure.glb"), ("animations", "base.glb")] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
        std::fs::copy(parts.join(folder).join(file), root.join(folder).join(file)).unwrap();
    }
    if blur > 0.0 { camera["visual"]["motion_blur"] = json!(blur); }
    camera["script"] = json!({"path": "scripts/go.rhai"});
    let mut all = json!([
        {"id": "camera", "position": [0, 0, 6], "components": camera},
        {"id": "sun", "rotation": [-20, 10, 0], "components": {"light": {"kind": "directional", "intensity": 4000, "shadows": false}}},
    ]);
    all.as_array_mut().unwrap().extend(objects.as_array().unwrap().iter().cloned());
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "sky_color": "#102030"}, "objects": all}).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": frames[frames.len() - 1] + 2, "screen": SCREEN, "quality": quality, "screenshots": frames})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let shots = frames.iter().map(|f| {
        let bytes = std::fs::read(out.join(format!("frame_{f:05}.png"))).unwrap_or_else(|e| panic!("{name}: no photo of {f} ({e})"));
        if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("blur_{name}_{f}.png")), &bytes); }
        Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
    }).collect();
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    shots
}
/// The photo of frame `AT` with a camera that has nothing special.
fn photo(name: &str, quality: &str, blur: f32, objects: &Value, script: &str) -> Image {
    photos(name, quality, json!({"camera": {}, "visual": {}}), blur, objects, script, &[AT]).remove(0)
}

/// How much red a place has, from 0 to 255.
fn red(i: &Image, x: u32, y: u32) -> f32 { i.get_color_at(x, y).unwrap().to_srgba().red * 255.0 }
/// How many pixels it takes to go from the color of `from` to the color of `to` on line `y`: 0 or 1 in a sharp edge.
fn edge(i: &Image, y: u32, from: u32, to: u32) -> usize {
    let (a, b) = (red(i, from, y), red(i, to, y));
    assert!((a - b).abs() > 40.0, "no edge between {from} and {to} on line {y}: {a} and {b}");
    (from.min(to)..=from.max(to)).filter(|x| { let part = (red(i, *x, y) - a) / (b - a); part > 0.08 && part < 0.92 }).count()
}
/// The places that changed between two photos, and how much the one that changed the most did.
fn changed(a: &Image, b: &Image, skip: impl Fn(u32, u32) -> bool) -> (usize, f32) {
    let each = (0..SCREEN[0] * SCREEN[1]).map(|k| (k % SCREEN[0], k / SCREEN[0])).filter(|p| !skip(p.0, p.1)).map(|(x, y)| {
        let [a, b] = [a, b].map(|i| i.get_color_at(x, y).unwrap().to_srgba().to_vec3());
        (a - b).abs().max_element() * 255.0
    });
    each.fold((0, 0.0), |(n, most), d| (n + usize::from(d > 2.0), f32::max(most, d)))
}

fn block(id: &str, position: [f32; 3], size: [f32; 3], color: &str) -> Value {
    json!({"id": id, "position": position, "components": {"mesh": {"shape": "box", "size": size, "color": color, "roughness": 1.0}}})
}

/// A box crosses the picture behind a post. Its free side leaves a trail; the post, the box that stands still and the empty
/// background do not change, and no color of the box gets on the post.
#[test]
fn what_moves_leaves_a_trail_and_the_rest_stays_sharp() {
    let objects = json!([block("runner", [-4.0, 0.0, 0.0], [1.0, 1.0, 1.0], "#ff4020"), block("post", [0.35, 0.0, 2.0], [0.3, 3.0, 0.3], "#20a0ff"), block("still", [2.5, 1.5, 0.0], [1.0, 1.0, 1.0], "#ff4020")]);
    let script = format!("fn on_update(dt) {{ this.x = (this.x ?? -4.0) + {SPEED:?} * dt; set_position(\"runner\", this.x, 0.0, 0.0); }}");
    for (name, quality, camera) in [("high", "high", json!({"camera": {}, "visual": {}})), ("medium", "medium", json!({"camera": {}, "visual": {}})),
        ("small", "medium", json!({"camera": {}, "visual": {"render_scale": 0.6}})), ("flat", "high", json!({"camera": {"orthographic": 7.0}, "visual": {}}))] {
        let shot = |part: &str, blur: f32| photos(&format!("{name}_{part}"), quality, camera.clone(), blur, &objects, &script, &[AT]).remove(0);
        let (off, on) = (shot("off", 0.0), shot("on", 1.0));
        // The free side of the box: found on the photo without the blur, going from its middle to the left.
        let middle = (0..SCREEN[0]).filter(|x| red(&off, *x, 135) > 120.0).collect::<Vec<_>>();
        let side = middle[0];
        let (sharp, soft) = (edge(&off, 135, side - 16, side + 14), edge(&on, 135, side - 16, side + 14));
        // 12 meters per second in 1/30 of a second are 0.4 m: 16 to 19 pixels where the box is.
        assert!(sharp <= 3 && (9..=20).contains(&soft), "{name}: the side of the box takes {sharp} pixels without the blur and {soft} with it");
        // The post: the same colors as without the blur, all along. Line 100 is above the box, and on the post with any lens.
        let post = (0..SCREEN[0]).filter(|x| off.get_color_at(*x, 100).unwrap().to_srgba().blue > 0.5).collect::<Vec<_>>();
        let (first, last) = (post[0] + 2, post[post.len() - 1] - 2);
        let leak = (first..=last).map(|x| (red(&on, x, 135) - red(&off, x, 135)).abs()).fold(0.0, f32::max);
        assert!(leak < 12.0, "{name}: the box got on the post: {leak}");
        // Away from the way of the box nothing changes.
        let (n, most) = changed(&off, &on, |x, y| (100..170).contains(&y) && (170..310).contains(&x));
        assert!(most <= 2.0, "{name}: {n} places away from the box changed, up to {most}");
        // Half of the amount, half of the trail.
        if name == "high" {
            let half = edge(&shot("half", 0.5), 135, side - 16, side + 14);
            assert!(half * 3 < soft * 2 && half > sharp, "half of the amount takes {half} pixels, the whole takes {soft}");
        }
    }
}

/// The camera goes sideways and takes a box with it: the box stays sharp, what stands still in the world gets the trail.
/// On low quality there is no blur at all.
#[test]
fn what_goes_along_with_the_camera_stays_sharp() {
    let mut along = block("along", [0.0, 0.0, -5.0], [1.0, 1.0, 1.0], "#ff4020");
    along["parent"] = json!("camera");
    let objects = json!([along, block("a", [-2.0, 1.2, 0.0], [1.0, 1.0, 1.0], "#ff4020"), block("b", [2.0, 1.2, 0.0], [1.0, 1.0, 1.0], "#ff4020")]);
    let script = format!("fn on_update(dt) {{ this.x = (this.x ?? -4.0) + {SPEED:?} * dt; set_position(this.id, this.x, 0.0, 6.0); }}");
    for quality in ["high", "medium", "low"] {
        let shot = |part: &str, blur: f32| photo(&format!("along_{quality}_{part}"), quality, blur, &objects, &script);
        let (off, on) = (shot("off", 0.0), shot("on", 1.0));
        if quality == "low" { assert_eq!(changed(&off, &on, |_, _| false).0, 0, "low goes without the blur"); continue; }
        let side = |y: u32, from: u32| (from..SCREEN[0]).find(|x| red(&off, *x, y) > 120.0).unwrap();
        let near = side(135, 0);
        let (sharp, soft) = (edge(&off, 135, near - 12, near + 12), edge(&on, 135, near - 12, near + 12));
        assert!(soft <= sharp + 1, "{quality}: the box that goes along takes {soft} pixels, and {sharp} without the blur");
        let far = side(85, 0);
        let (sharp, soft) = (edge(&off, 85, far - 16, far + 14), edge(&on, 85, far - 16, far + 14));
        assert!(sharp <= 3 && (9..=20).contains(&soft), "{quality}: what stands still takes {sharp} pixels without the blur and {soft} with it");
    }
}

/// A camera that jumps to another place did not travel there: that frame has no trail. Neither has a picture where nothing
/// moves, which is the same as without the effect, pixel by pixel.
#[test]
fn a_jump_or_a_still_picture_has_no_trail() {
    let objects = json!([block("a", [-2.0, 1.2, 0.0], [1.0, 1.0, 1.0], "#ff4020"), block("b", [2.0, -1.2, 0.0], [1.0, 1.0, 1.0], "#ff4020")]);
    let jump = format!("fn on_update(dt) {{ this.n = (this.n ?? 0) + 1; set_position(this.id, if this.n < {AT} {{ -3.0 }} else {{ 0.0 }}, 0.0, 6.0); }}");
    for (name, script) in [("jump", jump.as_str()), ("still", "fn on_update(dt) {}")] {
        let frames = [AT - 2, AT - 1, AT, AT + 1, AT + 2];
        let shot = |part: &str, blur: f32| photos(&format!("{name}_{part}"), "high", json!({"camera": {}, "visual": {}}), blur, &objects, script, &frames);
        let (off, on) = (shot("off", 0.0), shot("on", 1.0));
        // The jump is on one of the photos: the first one and the last one are of different places.
        assert_eq!(changed(&off[0], &off[4], |_, _| false).0 > 0, name == "jump");
        for (k, frame) in frames.iter().enumerate() {
            let (n, most) = changed(&off[k], &on[k], |_, _| false);
            assert!(n == 0 && most == 0.0, "{name}: {n} places of frame {frame} changed, up to {most}");
        }
    }
}

/// The arms and the legs of a character that walks on the spot leave a trail; its body and what is around it do not.
#[test]
fn the_bones_of_a_character_move_the_trail() {
    let figure = |id: &str, x: f32, animation: &str, speed: f32| json!({"id": id, "position": [x, -1.0, 3.0], "rotation": [0, 90, 0],
        "components": {"model": {"path": "models/figure.glb", "animations_from": ["animations/base.glb"], "animation": animation, "animation_speed": speed}}});
    let objects = json!([figure("walks", -1.0, "andar", 4.0), figure("stands", 1.0, "parado", 0.01)]);
    let shot = |part: &str, blur: f32| photo(&format!("figure_{part}"), "high", blur, &objects, "fn on_update(dt) {}");
    let (off, on) = (shot("off", 0.0), shot("on", 1.0));
    let (walks, _) = changed(&off, &on, |x, _| x >= SCREEN[0] / 2);
    let (stands, most) = changed(&off, &on, |x, _| x < SCREEN[0] / 2);
    assert!(walks > 150, "only {walks} places of the one who walks changed");
    assert!(stands < 10 && most < 12.0, "{stands} places of the one who stands changed, up to {most}");
}
