//! `visual.antialias: "taa"`: the picture is close to one drawn with 16 samples per pixel, standing still and moving, and what
//! moves leaves no ghost behind.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all temporal::
use bevy::{image::Image, prelude::*};
use forja_core::{RunPlan, ops};
use forja_runtime::Flow;
use serde_json::{Value, json};
use std::path::PathBuf;

const SCREEN: [u32; 2] = [480, 270];
/// The frame of the photo.
const AT: u32 = 40;
/// The exact picture is drawn this many times bigger on each side, and shrunk.
const BIGGER: u32 = 4;

/// A picture in light (not in the numbers of the file), three for each pixel.
struct Picture { size: [u32; 2], light: Vec<Vec3> }

/// The first scene takes this many more frames to open, with nothing on the picture in them.
pub fn opens_late(app: &mut App, more: u32) {
    if more == 0 { return; }
    // After the scene is there, in the same frame: its first picture is already empty.
    app.add_systems(Update, move |mut flow: ResMut<Flow>, mut left: Local<Option<u32>>, mut things: Query<&mut Visibility, With<Mesh3d>>| {
        let Flow::Warmup(n) = &mut *flow else { return };
        let left = left.get_or_insert(more);
        for mut v in &mut things { v.set_if_neq(if *left > 0 { Visibility::Hidden } else { Visibility::Inherited }); }
        if *left > 0 { (*left, *n) = (*left - 1, 5); }
    });
}

/// Photos of `objects` on these frames, with a camera that has this `visual`. `scripts/go.rhai` is on the camera.
fn photos(name: &str, quality: &str, visual: Value, objects: &Value, script: &str, size: [u32; 2], frames: &[u32]) -> Vec<Picture> {
    photos_after(0, name, quality, visual, objects, script, size, frames)
}
/// The same, in a scene that `opens_late`.
#[allow(clippy::too_many_arguments)]
fn photos_after(more: u32, name: &str, quality: &str, visual: Value, objects: &Value, script: &str, size: [u32; 2], frames: &[u32]) -> Vec<Picture> {
    let root = std::env::temp_dir().join(format!("forja-taa-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Smooth", "com.test.smooth").unwrap();
    ops::write(&root.join("scripts/go.rhai"), script).unwrap();
    let mut all = json!([
        {"id": "camera", "position": [0, 0, 6], "components": {"camera": {}, "visual": visual, "script": {"path": "scripts/go.rhai"}}},
        {"id": "sun", "rotation": [-35, 25, 0], "components": {"light": {"kind": "directional", "intensity": 6000, "shadows": false}}},
    ]);
    all.as_array_mut().unwrap().extend(objects.as_array().unwrap().iter().cloned());
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "sky_color": "#406080"}, "objects": all}).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": frames[frames.len() - 1] + 2, "screen": size, "quality": quality, "screenshots": frames})).unwrap();
    forja_runtime::auto::run_with(&root, plan, &out, |app| opens_late(app, more));
    let shots = frames.iter().map(|f| {
        let bytes = std::fs::read(out.join(format!("frame_{f:05}.png"))).unwrap_or_else(|e| panic!("{name}: no photo of {f} ({e})"));
        if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("taa_{name}_{f}.png")), &bytes); }
        let i = Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap();
        assert_eq!([i.width(), i.height()], size, "{name}");
        let light = i.data.as_ref().unwrap().as_chunks::<4>().0.iter().map(|p| Color::srgb_u8(p[0], p[1], p[2]).to_linear().to_vec3()).collect();
        Picture { size, light }
    }).collect();
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    shots
}

/// The same picture with each square of `BIGGER` x `BIGGER` pixels joined in one.
fn shrunk(p: &Picture) -> Picture {
    let [w, h] = p.size.map(|s| s / BIGGER);
    let light = (0..w * h).map(|k| {
        let (x, y) = (k % w * BIGGER, k / w * BIGGER);
        (0..BIGGER * BIGGER).map(|i| p.light[((y + i / BIGGER) * p.size[0] + x + i % BIGGER) as usize]).sum::<Vec3>() / (BIGGER * BIGGER) as f32
    }).collect();
    Picture { size: [w, h], light }
}

/// How far two pictures are as the eye sees them, from 0 to 255: on average, and at the worst of each thousand places.
fn far(a: &Picture, b: &Picture, places: impl Fn(u32, u32) -> bool) -> (f32, f32) {
    let seen = |c: Vec3| LinearRgba::from_vec3(c).to_vec3().map(|v| Color::linear_rgb(v, v, v).to_srgba().red) * 255.0;
    let mut all: Vec<f32> = (0..a.light.len()).filter(|k| places(*k as u32 % a.size[0], *k as u32 / a.size[0])).map(|k| (seen(a.light[k]) - seen(b.light[k])).abs().max_element()).collect();
    all.sort_by(f32::total_cmp);
    (all.iter().sum::<f32>() / all.len() as f32, all[(all.len() - 1) * 999 / 1000])
}

fn bar(id: String, position: [f32; 3], turn: f32, size: [f32; 3], color: &str) -> Value {
    json!({"id": id, "position": position, "rotation": [0, 0, turn], "components": {"mesh": {"shape": "box", "size": size, "color": color, "roughness": 1.0}}})
}
/// What is hard to draw: a fence of thin bars that lean, two thin lines almost level, and boxes with clean sides.
fn fence() -> Value {
    let mut all: Vec<Value> = (0..24).map(|i| bar(format!("bar{i}"), [-3.4 + 0.3 * i as f32, 0.4, 0.0], 9.0, [0.03, 2.4, 0.03], "#f0f0e0")).collect();
    all.push(bar("low".into(), [0.0, -1.2, 0.0], 3.0, [7.0, 0.02, 0.02], "#f0f0e0"));
    all.push(bar("lower".into(), [0.0, -1.5, 0.0], -5.0, [7.0, 0.04, 0.04], "#101010"));
    all.push(bar("box".into(), [-2.0, -2.2, 0.0], 20.0, [1.0, 1.0, 1.0], "#ff4020"));
    all.push(bar("dark".into(), [1.5, -2.2, 0.0], 40.0, [1.0, 1.0, 1.0], "#202020"));
    json!(all)
}
const STILL: &str = "fn on_update(dt) {}";
/// A little less than one pixel of the fence in each frame, sideways and up.
const SLOW: &str = "fn on_update(dt) { this.t = (this.t ?? 0.0) + dt; set_position(this.id, 1.3 * this.t, 0.4 * this.t, 6.0); }";

/// Standing still, the smoothed picture is closer to the exact one than any other way of one sample per pixel. Moving, these thin
/// lines get a little soft, and it is still a lot closer than without it.
#[test]
fn it_is_close_to_the_exact_picture() {
    for (name, script) in [("still", STILL), ("moving", SLOW)] {
        let exact = shrunk(&photos(&format!("{name}_exact"), "high", json!({"antialias": "off"}), &fence(), script, SCREEN.map(|s| s * BIGGER), &[AT])[0]);
        let shot = |tag: &str, visual: Value| far(&photos(&format!("{name}_{tag}"), "high", visual, &fence(), script, SCREEN, &[AT])[0], &exact, |_, _| true);
        let [off, fxaa, smaa, msaa, taa] = ["off", "fxaa", "smaa", "msaa", "taa"].map(|a| shot(a, json!({"antialias": a})));
        eprintln!("{name}: off {off:?}, fxaa {fxaa:?}, smaa {smaa:?}, msaa {msaa:?}, taa {taa:?}");
        assert!(taa.0 < off.0 * 0.8 && taa.1 < off.1 * 0.7, "{name}: {taa:?}; off {off:?}, fxaa {fxaa:?}, smaa {smaa:?}");
        if name == "still" { assert!(taa.0 < fxaa.0.min(smaa.0) && taa.1 < fxaa.1.min(smaa.1) * 0.8, "{name}: {taa:?}; fxaa {fxaa:?}, smaa {smaa:?}"); }
        // Half of the size: the places of the last frames give back most of what is missing.
        let [plain, taa] = ["fxaa", "taa"].map(|a| shot(&format!("half_{a}"), json!({"antialias": a, "render_scale": 0.5})));
        eprintln!("{name}, half of the size: fxaa {plain:?}, taa {taa:?}");
        assert!(taa.0 < plain.0 * if name == "still" { 0.3 } else { 0.65 }, "{name}, half of the size: {taa:?}, without it {plain:?}");
    }
}

/// A box crosses in front of the fence: where it was, the picture is the exact one again, with nothing of the box on it.
#[test]
fn what_moves_leaves_no_ghost() {
    let mut objects = fence();
    objects.as_array_mut().unwrap().push(bar("runner".into(), [-4.0, 0.4, 1.0], 0.0, [0.8, 0.8, 0.8], "#ff2010"));
    let script = "fn on_update(dt) { this.t = (this.t ?? 0.0) + dt; set_position(\"runner\", -4.0 + 6.0 * this.t, 0.4, 1.0); }";
    let exact = shrunk(&photos("ghost_exact", "high", json!({"antialias": "off"}), &objects, script, SCREEN.map(|s| s * BIGGER), &[AT])[0]);
    for (name, visual) in [("full", json!({"antialias": "taa"})), ("half", json!({"antialias": "taa", "render_scale": 0.5}))] {
        let taa = &photos(&format!("ghost_{name}"), "high", visual, &objects, script, SCREEN, &[AT])[0];
        // Red is only on the box: where the exact picture has none, there is none.
        let red = |p: &Picture, x: u32, y: u32| { let c = p.light[(y * SCREEN[0] + x) as usize]; c.x - c.y.max(c.z) };
        let mut ghost = (0.0f32, 0, 0);
        for y in 2..SCREEN[1] * 2 / 3 { for x in 2..SCREEN[0] - 2 {
            let near = (0..25).map(|k| red(&exact, x + k % 5 - 2, y + k / 5 - 2)).fold(-1.0, f32::max);
            if near < 0.02 && red(taa, x, y) > ghost.0 { ghost = (red(taa, x, y), x, y); }
        } }
        assert!(ghost.0 < 0.03, "{name}: the box left {} of red at {} {}", ghost.0, ghost.1, ghost.2);
    }
}

/// The frame where the camera jumps to another place has nothing of the old one, and a still picture does not tremble.
#[test]
fn a_jump_starts_again_and_a_still_picture_is_quiet() {
    let jump = format!("fn on_update(dt) {{ this.n = (this.n ?? 0) + 1; set_position(this.id, if this.n < {AT} {{ 0.0 }} else {{ 40.0 }}, 0.0, 6.0); }}");
    let [before, after] = <[Picture; 2]>::try_from(photos("jump", "high", json!({"antialias": "taa"}), &fence(), &jump, SCREEN, &[AT - 1, AT])).ok().unwrap();
    let sky = after.light[0];
    let (change, _) = far(&before, &after, |_, _| true);
    assert!(change > 5.0, "the camera did not jump: {change}");
    let left = after.light.iter().map(|c| (*c - sky).abs().max_element()).fold(0.0, f32::max);
    assert!(left < 0.01, "{left} of the old place stayed");
    let frames = [AT, AT + 1, AT + 2, AT + 3];
    let all = photos("quiet", "high", json!({"antialias": "taa"}), &fence(), STILL, SCREEN, &frames);
    for k in 1..frames.len() {
        let (mean, worst) = far(&all[0], &all[k], |_, _| true);
        eprintln!("frame {}: {mean} {worst}", frames[k]);
        assert!(mean < 0.6 && worst < 14.0, "the picture trembles: {mean} on average, {worst} at the worst places");
    }
}

/// Low quality has no depth to look at: it is FXAA there.
#[test]
fn low_quality_goes_with_fxaa() {
    let [fxaa, taa] = ["fxaa", "taa"].map(|a| photos(&format!("low_{a}"), "low", json!({"antialias": a}), &fence(), SLOW, SCREEN, &[AT]).remove(0));
    assert_eq!(fxaa.light, taa.light);
}

/// A busy computer takes more frames to open a scene, and what the camera saw meanwhile is not the same. The photos are.
#[test]
fn a_photo_does_not_depend_on_how_long_the_scene_took_to_open() {
    let visual = json!({"antialias": "taa", "motion_blur": 1.0, "contact_shadows": 1.0});
    let all = |more: u32| photos_after(more, &format!("after_{more}"), "high", visual.clone(), &fence(), SLOW, SCREEN, &[1, 2, 12]);
    let usual = all(0);
    for more in [1, 6, 35] {
        for (frame, (a, b)) in [1, 2, 12].iter().zip(usual.iter().zip(&all(more))) {
            let changed = a.light.iter().zip(&b.light).filter(|(a, b)| a != b).count();
            assert_eq!(changed, 0, "pixels of frame {frame} that changed when the scene took {more} more frames to open");
        }
    }
}
