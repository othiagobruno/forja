//! `visual.auto_exposure`: the picture gets used to the light of the place, little by little, and only when asked for.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all auto_exposure::
use bevy::{image::Image, prelude::*};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

const SCREEN: [u32; 2] = [480, 270];
/// The light of a picture that stays as it is (the same as in auto_exposure.rs).
const MIDDLE: f32 = 0.3;

/// Photos of a scene on these frames. `every`: draws the frames between them too. `scripts/go.rhai` is on the camera.
fn photos(name: (&str, &str), visual: &Value, sky: &str, objects: &Value, script: &str, frames: &[u32], every: bool) -> Vec<Image> {
    photos_after(0, name, visual, sky, objects, script, frames, every)
}
/// The same, in a scene that takes this many more frames to open, with nothing on the picture in them.
#[allow(clippy::too_many_arguments)]
fn photos_after(more: u32, (name, quality): (&str, &str), visual: &Value, sky: &str, objects: &Value, script: &str, frames: &[u32], every: bool) -> Vec<Image> {
    let root = std::env::temp_dir().join(format!("forja-exposure-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Exposure", "com.test.exposure").unwrap();
    ops::write(&root.join("scripts/go.rhai"), script).unwrap();
    let mut all = json!([
        {"id": "camera", "position": [0, 0, 6], "components": {"camera": {}, "visual": visual, "script": {"path": "scripts/go.rhai"}}},
        {"id": "sun", "components": {"light": {"kind": "directional", "intensity": 4000, "shadows": false}}},
    ]);
    all.as_array_mut().unwrap().extend(objects.as_array().unwrap().iter().cloned());
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "sky_color": sky}, "objects": all}).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let mut plan = json!({"frames": frames[frames.len() - 1] + 2, "screen": SCREEN, "quality": quality, "screenshots": frames});
    if every { plan["until"] = json!("false"); }
    let plan: RunPlan = serde_json::from_value(plan).unwrap();
    forja_runtime::auto::run_with(&root, plan, &out, |app| crate::temporal::opens_late(app, more));
    let shots = frames.iter().map(|f| {
        let bytes = std::fs::read(out.join(format!("frame_{f:05}.png"))).unwrap_or_else(|e| panic!("{name}: no photo of {f} ({e})"));
        if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("exposure_{name}_{f}.png")), &bytes); }
        Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), bevy::image::CompressedImageFormats::NONE, true, bevy::image::ImageSampler::Default, bevy::asset::RenderAssetUsages::all()).unwrap()
    }).collect();
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    shots
}
/// The light in the middle of a photo, as the graphics card counts it: twice the number is twice the light.
fn light(i: &Image) -> f32 { i.get_color_at(SCREEN[0] / 2, SCREEN[1] / 2).unwrap().to_linear().green }
/// How many times brighter `b` is than `a`, in stops.
fn stops(a: f32, b: f32) -> f32 { (b / a).log2() }

/// One picture with a single color: what comes out is known. "none" draws the light as it is, without a curve.
#[test]
fn a_dark_place_gets_brighter_and_a_bright_one_darker() {
    let shot = |name: &str, quality: &str, sky: &str, visual: Value| {
        let mut v = json!({"tonemapping": "none"});
        v.as_object_mut().unwrap().extend(visual.as_object().unwrap().clone());
        light(&photos((name, quality), &v, sky, &json!([]), "fn on_update(dt) {}", &[20], false)[0])
    };
    for quality in ["high", "medium"] {
        for (place, sky) in [("dark", "#3c3c3c"), ("bright", "#f5f5f5")] {
            let name = |part: &str| format!("{quality}_{place}_{part}");
            let off = shot(&name("off"), quality, sky, json!({}));
            let far = stops(off, MIDDLE);
            assert!((1.4..2.9).contains(&far.abs()), "{place}: the test needs a place far from the middle, inside the limit of 3 stops, and {off} is {far} stops away");
            for (part, visual, expected) in [
                ("whole", json!({"auto_exposure": 1.0}), far), ("half", json!({"auto_exposure": 0.5}), far * 0.5), ("limit", json!({"auto_exposure": 1.0, "auto_exposure_limit": 1.0}), far.signum()),
                // What the camera asks for goes on top.
                ("less", json!({"auto_exposure": 1.0, "exposure": -1.0}), far - 1.0),
                // With everything else on, the picture still gets the same light.
                ("all", json!({"auto_exposure": 1.0, "antialias": "taa", "motion_blur": 0.5, "render_scale": 0.6, "ambient_occlusion": 0.5}), far),
            ] {
                let got = stops(off, shot(&name(part), quality, sky, visual));
                assert!((got - expected).abs() < 0.12, "{}: {got} stops, and {expected} were expected", name(part));
            }
        }
    }
    assert_eq!(shot("low_off", "low", "#303030", json!({})), shot("low_on", "low", "#303030", json!({"auto_exposure": 1.0})), "low goes without it");
}

fn wall(id: &str, x: f32, color: &str) -> Value {
    json!({"id": id, "position": [x, 0, 0], "components": {"mesh": {"shape": "box", "size": [60, 60, 1], "color": color, "roughness": 1.0}}})
}

/// A wall gets brighter, and then dark again: the picture follows in the time that was asked for, and the dark takes twice as
/// long.
#[test]
fn it_takes_its_time() {
    let script = "fn on_update(dt) { this.n = (this.n ?? 0) + 1; if this.n == 30 { set_color(\"wall\", \"#909090\"); } if this.n == 130 { set_color(\"wall\", \"#303030\"); } }";
    let frames: Vec<u32> = [20].into_iter().chain(28..=34).chain([44, 64, 120]).chain(128..=134).chain([144, 164, 184, 300]).collect();
    let shot = |part: &str, visual: Value| photos((&format!("time_{part}"), "high"), &visual, "#000000", &json!([wall("wall", 0.0, "#303030")]), script, &frames, true);
    let off: Vec<f32> = shot("off", json!({"tonemapping": "none"})).iter().map(light).collect();
    let on: Vec<f32> = shot("on", json!({"tonemapping": "none", "auto_exposure": 0.5, "auto_exposure_seconds": 0.5})).iter().map(light).collect();
    let added: Vec<f32> = off.iter().zip(&on).map(|(a, b)| stops(*a, *b)).collect();
    let at = |frame: u32| frames.iter().position(|f| *f == frame).unwrap();
    for (from, until, seconds) in [(28, 120, 0.5), (128, 300, 1.0)] {
        // The frame when the wall changed, without the effect.
        let first = (at(from)..at(until)).find(|i| stops(off[at(from)], off[*i]).abs() > 1.0).unwrap();
        let (start, end) = (added[at(from)], added[at(until)]);
        assert!((start - end).abs() > 1.0, "from {start} to {end} stops");
        for i in first..at(until) {
            let passed = (frames[i] + 1 - frames[first]) as f32 / 60.0;
            let (left, expected) = ((added[i] - end) / (start - end), (-3.0 * passed / seconds).exp());
            assert!((left - expected).abs() < 0.07, "{passed} s after the change {left} of the way is left, and {expected} was expected");
        }
    }
}

/// A camera that jumps to another place is already used to its light on the first frame there.
#[test]
fn a_new_shot_starts_used_to_its_light() {
    let objects = json!([wall("dark", 0.0, "#303030"), wall("bright", 200.0, "#909090")]);
    let script = "fn on_update(dt) { this.n = (this.n ?? 0) + 1; if this.n == 30 { set_position(this.id, 200.0, 0.0, 6.0); } }";
    let frames = [29, 30, 31, 32, 90];
    let on: Vec<f32> = photos(("shot", "high"), &json!({"tonemapping": "none", "auto_exposure": 0.5}), "#000000", &objects, script, &frames, true).iter().map(light).collect();
    let first = on.iter().position(|l| stops(on[0], *l).abs() > 0.5).expect("the camera never got to the bright wall");
    for l in &on[first..] { assert!(stops(*l, on[4]).abs() < 0.03, "the light changed after the jump: {on:?}"); }
}

/// While a scene opens, its things are still arriving. The game starts used to the light of the whole scene, and not to the one
/// of the first picture.
#[test]
fn a_scene_starts_used_to_its_light() {
    let visual = json!({"tonemapping": "none", "auto_exposure": 0.5});
    let on = |more: u32| -> Vec<f32> {
        photos_after(more, (&format!("open_{more}"), "high"), &visual, "#000000", &json!([wall("wall", 0.0, "#909090")]), "fn on_update(dt) {}", &[1, 2, 60], true).iter().map(light).collect()
    };
    let usual = on(0);
    assert!(usual.iter().all(|l| stops(*l, usual[0]).abs() < 0.03), "nothing changes in this scene: {usual:?}");
    for more in [1, 9] { assert_eq!(on(more), usual, "the scene took {more} more frames to open"); }
}
