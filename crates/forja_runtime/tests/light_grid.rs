//! The light grid of a baked scene (bake_grid.rs, light_grid.wesl): whatever moves gets the light and the shade of its place, throws
//! its shadow on the baked floor and shines with the light of the place. Each scene also runs with a light baked before the grid
//! existed: the second photo shows that the check sees the difference.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all light_grid::
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}, light::{IrradianceVolume, NotShadowReceiver}, math::{Quat, Vec3}, pbr::Lightmap, prelude::With};
use forja_core::{RunPlan, lightmap, ops, validate::validate};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}};

const SIZE: [f32; 2] = [640.0, 360.0];
const FOV: f32 = 60.0;

/// A camera that only looks up and down: where it is and its X rotation.
#[derive(Clone, Copy)]
struct Eye { at: [f32; 3], pitch: f32 }
/// Above the yard, looking down at its center.
const ABOVE: Eye = Eye { at: [0.0, 11.0, 11.0], pitch: -45.0 };

struct Photo { px: Vec<u8>, eye: Eye }
impl Photo {
    /// Light (linear, 0 to 1) of the 5 x 5 pixels around a place in the world.
    fn at(&self, place: [f32; 3]) -> Vec3 {
        let p = Quat::from_rotation_x(-self.eye.pitch.to_radians()) * (Vec3::from(place) - Vec3::from(self.eye.at));
        let k = SIZE[1] / 2.0 / (FOV / 2.0).to_radians().tan() / -p.z;
        let (x, y) = ((SIZE[0] / 2.0 + p.x * k) as i32, (SIZE[1] / 2.0 - p.y * k) as i32);
        assert!(p.z < 0.0 && (2..SIZE[0] as i32 - 2).contains(&x) && (2..SIZE[1] as i32 - 2).contains(&y), "{place:?} is out of the picture: {x} {y}");
        let mut sum = Vec3::ZERO;
        for (i, j) in (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))) {
            let at = ((y + j) * SIZE[0] as i32 + x + i) as usize * 4;
            sum += Vec3::from_array(std::array::from_fn(|c| bevy::color::Srgba::gamma_function(self.px[at + c] as f32 / 255.0)));
        }
        sum / 25.0
    }
    fn lum(&self, place: [f32; 3]) -> f32 { self.at(place).element_sum() / 3.0 }
    /// A ball of 1 m, on the side of its surface that looks to `n`.
    fn ball(&self, center: [f32; 3], n: [f32; 3]) -> Vec3 { self.at((Vec3::from(center) + Vec3::from(n).normalize() * 0.5).to_array()) }
}

fn project(name: &str, settings: Value, objects: Vec<Value>) -> PathBuf {
    let root = std::env::temp_dir().join(format!("forja-light-grid-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Light grid", "com.test.grid").unwrap();
    ops::write(&root.join("shaders/plain.wgsl"), "fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, vec3(0.8), 0.0), 1.0); }\n").unwrap();
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": settings, "objects": objects}).to_string()).unwrap();
    forja_runtime::bake::headless(&root, "main", &Default::default(), &Default::default()).unwrap();
    root
}
/// The same scene with a light baked before the grid existed.
fn without_grid(root: &Path) -> PathBuf {
    let to = root.with_extension("old");
    let _ = std::fs::remove_dir_all(&to);
    for f in ["forja.json", "scenes/main.scene.json", "shaders/plain.wgsl"] { ops::write(&to.join(f), &std::fs::read_to_string(root.join(f)).unwrap()).unwrap(); }
    let dir = "lightmaps/main";
    for f in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
        std::fs::create_dir_all(to.join(dir)).unwrap();
        if f.file_name() != lightmap::GRID_FILE { std::fs::copy(f.path(), to.join(dir).join(f.file_name())).unwrap(); }
    }
    let mut map = lightmap::load(&to, "main").unwrap();
    map.grid = None;
    ops::write(&to.join(lightmap::map_path("main")), &serde_json::to_string(&map).unwrap()).unwrap();
    to
}
/// The same scene and the same baked light, without an object that moves: it is not in the bake.
fn without(root: &Path, id: &str) -> PathBuf {
    let to = root.with_extension("alone");
    let _ = std::fs::remove_dir_all(&to);
    for f in ["forja.json", "shaders/plain.wgsl"] { ops::write(&to.join(f), &std::fs::read_to_string(root.join(f)).unwrap()).unwrap(); }
    let mut scene: Value = serde_json::from_str(&std::fs::read_to_string(root.join("scenes/main.scene.json")).unwrap()).unwrap();
    scene["objects"].as_array_mut().unwrap().retain(|o| o["id"] != id);
    ops::write(&to.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    let dir = "lightmaps/main";
    std::fs::create_dir_all(to.join(dir)).unwrap();
    for f in std::fs::read_dir(root.join(dir)).unwrap().flatten() { std::fs::copy(f.path(), to.join(dir).join(f.file_name())).unwrap(); }
    to
}
/// Codes of the warnings about the baked light.
fn warnings(root: &Path) -> Vec<&'static str> { validate(root, &ops::load_scene(root, "main").unwrap()).iter().map(|i| i.code).filter(|c| c.starts_with("lightmap")).collect() }

fn photo(root: &Path, quality: &str, eye: Eye, name: &str) -> Photo {
    let out = root.join("out");
    let plan: RunPlan = serde_json::from_value(json!({"frames": 32, "screen": SIZE.map(|v| v as u32), "quality": quality, "screenshots": [30]})).unwrap();
    forja_runtime::auto::run_with(root, plan, &out, |_| {});
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    assert_eq!(report["errors"], json!([]), "{name} {quality}");
    let png = std::fs::read(out.join("frame_00030.png")).unwrap();
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(Path::new(&keep).join(format!("grid_{name}_{quality}.png")), &png); }
    let img = Image::from_buffer(&png, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap();
    Photo { px: img.data.unwrap(), eye }
}

fn camera(eye: Eye) -> Value { json!({"id": "camera", "position": eye.at, "rotation": [eye.pitch, 0, 0], "components": {"camera": {"fov": FOV}}}) }
fn fixed(id: &str, shape: &str, at: [f32; 3], size: [f32; 3], color: &str) -> Value {
    json!({"id": id, "static": true, "position": at, "components": {"mesh": {"shape": shape, "size": size, "color": color}}})
}
fn loose(id: &str, shape: &str, at: [f32; 3], size: f32) -> Value { json!({"id": id, "position": at, "components": {"mesh": {"shape": shape, "size": [size, size, size], "color": "#ffffff"}}}) }
fn shaded(id: &str, at: [f32; 3]) -> Value {
    json!({"id": id, "position": at, "components": {"mesh": {"shape": "sphere", "size": [1, 1, 1]}, "shader": {"path": "shaders/plain.wgsl"}}})
}
/// A floor and a wall of 4 m in the middle of it, along Z.
fn yard() -> Vec<Value> { vec![camera(ABOVE), fixed("floor", "plane", [0.0; 3], [26.0, 1.0, 22.0], "#b0b0b0"), fixed("wall", "box", [0.0, 2.0, 0.0], [0.4, 4.0, 16.0], "#b0b0b0")] }

/// Morning: the sun comes from +X at 45 degrees, and the shade of the wall covers 4 m of floor on the other side.
#[test]
fn what_moves_gets_the_sun_and_the_shade_of_its_place() {
    let mut objects = yard();
    objects.extend([
        json!({"id": "sun", "rotation": [-45, 90, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
        fixed("carpet", "plane", [8.0, 0.02, 5.0], [5.0, 1.0, 5.0], "#ff0000"),
        loose("in_shade", "sphere", [-1.5, 0.8, 5.0], 1.0), loose("in_sun", "sphere", [3.0, 0.8, 5.0], 1.0), loose("on_carpet", "sphere", [8.0, 1.0, 5.0], 1.0),
        shaded("shader_in_shade", [-1.5, 0.8, -5.0]), shaded("shader_in_sun", [3.0, 0.8, -5.0]),
        loose("over_sun", "box", [5.0, 2.0, -2.0], 1.2), loose("over_shade", "box", [-1.4, 1.0, -2.0], 0.8),
    ]);
    let root = project("yard", json!({"sky": "color"}), objects);
    let old = without_grid(&root);
    assert_eq!((warnings(&root), warnings(&old)), (vec![], vec!["lightmap_no_grid"]));
    let up = [0.5, 0.7, 0.5];
    let check = |p: &Photo, name: &str, grid: bool| {
        for (what, shade, sun) in [("ball", [-1.5, 0.8, 5.0], [3.0, 0.8, 5.0]), ("ball with a shader of the project", [-1.5, 0.8, -5.0], [3.0, 0.8, -5.0])] {
            let (shade, sun) = (p.ball(shade, up).element_sum(), p.ball(sun, up).element_sum());
            assert!(if grid { shade < sun * 0.5 && shade > sun * 0.02 } else { shade > sun * 0.8 }, "{name}: {what} in the shade {shade}, in the sun {sun}");
        }
        let red = p.ball([8.0, 1.0, 5.0], [-0.8, 0.0, 0.6]);
        assert!(if grid { red.x > red.y * 1.25 } else { red.x < red.y * 1.1 }, "{name}: ball over a red floor, its side: {red:?}");
    };
    for q in ["low", "medium", "high"] {
        let p = photo(&root, q, ABOVE, "yard");
        check(&p, q, true);
        let (under, open) = (p.lum([3.0, 0.0, -2.0]), p.lum([3.0, 0.0, 2.0]));
        assert!(under < open * 0.5, "{q}: baked floor under a moving box {under}, next to it {open}");
        let (twice, once) = (p.lum([-2.4, 0.0, -2.0]), p.lum([-2.4, 0.0, 2.0]));
        assert!((twice / once - 1.0).abs() < 0.15, "{q}: a moving box in the baked shade makes it darker: {twice} instead of {once}");
    }
    let p = photo(&old, "medium", ABOVE, "yard_old");
    check(&p, "without the grid", false);
    let (under, open) = (p.lum([3.0, 0.0, -2.0]), p.lum([3.0, 0.0, 2.0]));
    assert!(under > open * 0.95, "without the grid: baked floor under a moving box {under}, next to it {open}");
    for r in [root, old] { let _ = std::fs::remove_dir_all(r); }
}

/// Contact shadows (`visual.contact_shadows`) take the sun out of the baked floor as any other shadow does. The shadow of the sun ends
/// after 2 m here, so what is left is theirs.
#[test]
fn a_contact_shadow_falls_on_a_baked_floor() {
    let thin = |id: &str, at: [f32; 3], still: bool| json!({"id": id, "static": still, "position": at, "components": {"mesh": {"shape": "box", "size": [0.1, 1, 1.6], "color": "#b0b0b0"}}});
    let scene = |visual: Value| {
        let mut objects = yard();
        objects[0]["components"]["visual"] = visual;
        objects.extend([
            json!({"id": "sun", "rotation": [-45, 90, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
            thin("moves_in_sun", [3.0, 0.5, -2.0], false), thin("moves_in_shade", [-1.4, 0.5, -2.0], false), thin("baked", [6.0, 0.5, -2.0], true),
        ]);
        objects
    };
    let root = project("contact", json!({"sky": "color", "shadow_distance": 2}), scene(json!({"contact_shadows": 0.6})));
    let with = photo(&root, "high", ABOVE, "contact");
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "shadow_distance": 2}, "objects": scene(json!({}))}).to_string()).unwrap();
    let without = photo(&root, "high", ABOVE, "contact_off");
    let part = |place: [f32; 3]| with.lum(place) / without.lum(place);
    let open = part([4.5, 0.0, 2.0]);
    assert!((open - 1.0).abs() < 0.02, "far from everything the floor has {open} of its light");
    // As dark as the baked shade, all along the thing: from here its side is at a low angle, which once gave stripes.
    let shade = without.lum([5.5, 0.0, -2.0]) / without.lum([4.5, 0.0, 2.0]);
    for z in [-2.5, -2.25, -2.0, -1.75, -1.5] {
        let under = part([2.78, 0.0, z]);
        assert!((under - shade).abs() < 0.12, "baked floor next to a thin thing that moves, z = {z}: {under} of its light, in the baked shade {shade}");
    }
    for (what, place) in [("in the baked shade of the wall", [-1.65, 0.0, -2.0]), ("in the shade of a baked thing", [5.5, 0.0, -2.0])] {
        let kept = part(place);
        assert!((0.85..1.02).contains(&kept), "the floor {what} got darker once more: {kept} of its light");
    }
    // At the foot of a baked thing the baked shade lets some light in, and the contact shadow closes that: as dark as the shade, no more.
    let foot = with.lum([5.8, 0.0, -2.0]) / without.lum([4.5, 0.0, 2.0]);
    assert!(foot > shade * 0.85 && foot < 0.5, "the floor at the foot of a baked thing has {foot} of the light, in its shade {shade}");
    let _ = std::fs::remove_dir_all(root);
}

/// Night: a lamp and a spot, both baked, on one side of the wall.
#[test]
fn the_wall_holds_the_light_of_the_lamps() {
    let mut objects = yard();
    objects.extend([
        json!({"id": "lamp", "position": [2.0, 1.5, -3.0], "components": {"light": {"kind": "point", "intensity": 400000, "range": 14, "shadows": true, "baked": true}}}),
        json!({"id": "spot", "position": [5.0, 2.5, 4.0], "rotation": [-25, 90, 0], "components": {"light": {"kind": "spot", "intensity": 400000, "range": 14, "angle": 70, "shadows": true, "baked": true}}}),
        loose("behind_lamp", "sphere", [-1.5, 0.8, -3.0], 1.0), loose("by_lamp", "sphere", [4.5, 0.8, -5.0], 1.0),
        loose("behind_spot", "sphere", [-1.5, 0.8, 4.0], 1.0), loose("by_spot", "sphere", [1.5, 0.8, 5.0], 1.0),
        loose("in_front_of_lamp", "box", [3.2, 0.6, -1.8], 0.6), loose("in_front_of_spot", "box", [3.0, 0.9, 3.4], 0.5),
    ]);
    let root = project("night", json!({"sky": "color", "sky_color": "#000000", "ambient_brightness": 30}), objects);
    let old = without_grid(&root);
    let pairs = |p: &Photo| [([-1.5, 0.8, -3.0], [4.5, 0.8, -5.0]), ([-1.5, 0.8, 4.0], [1.5, 0.8, 5.0])].map(|(hid, lit)| (p.ball(hid, [0.5, 0.5, 0.5]).element_sum(), p.ball(lit, [0.0, 0.7, 0.7]).element_sum()));
    // Where the light that passes over the box hits the floor, and the same place on the other side of the lamp.
    let floor = |p: &Photo| [([4.2, 0.0, -0.8], [4.2, 0.0, -5.2]), ([1.2, 0.0, 2.85], [1.2, 0.0, 5.15])].map(|(under, open)| (p.lum(under), p.lum(open)));
    for q in ["medium", "high"] {
        let p = photo(&root, q, ABOVE, "night");
        for (hid, lit) in pairs(&p) { assert!(hid < lit * 0.3, "{q}: ball behind the wall {hid}, ball by the lamp {lit}"); }
        for (under, open) in floor(&p) { assert!(under < open * 0.6, "{q}: baked floor behind a moving box {under}, on the other side {open}"); }
    }
    let p = photo(&old, "medium", ABOVE, "night_old");
    assert!(pairs(&p).iter().any(|(hid, lit)| *hid > lit * 0.5), "without the grid the light of the lamps goes through the wall: {:?}", pairs(&p));
    for (under, open) in floor(&p) { assert!(under > open * 0.8, "without the grid: baked floor behind a moving box {under}, on the other side {open}"); }
    for r in [root, old] { let _ = std::fs::remove_dir_all(r); }
}

/// Metal in the open shines as without the bake: not darker, and the light of the sky does not come twice. In the shade of the wall,
/// where the sun does not get in, the ball leaves no mark on the floor: the place is as light as in the same scene without the ball.
#[test]
fn metal_in_the_open_shines_as_before() {
    let metal = |id: &str, at: [f32; 3]| json!({"id": id, "position": at, "components": {"mesh": {"shape": "sphere", "size": [1, 1, 1], "color": "#f0f0f0", "metallic": 1, "roughness": 0.15}}});
    let mut objects = yard();
    objects.extend([
        json!({"id": "sun", "rotation": [-45, 90, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
        metal("in_sun", [5.0, 1.0, 5.0]), metal("in_shade", [-1.6, 1.0, 5.0]),
    ]);
    // Where it shows the sky above, and where it shows the floor in the sun.
    let look = |p: &Photo| [[-0.21, 0.95, 0.25], [0.1, 0.09, 0.99]].map(|n| p.ball([5.0, 1.0, 5.0], n).element_sum());
    for (sky_light, ambient) in [(0, 500), (1, 80)] {
        let name = format!("metal{sky_light}");
        let root = project(&name, json!({"sky": "gradient", "sky_color": "#4080d8", "horizon_color": "#c8d8e8", "ambient_brightness": ambient, "sky_light": sky_light}), objects.clone());
        let (old, alone) = (without_grid(&root), without(&root, "in_shade"));
        assert_eq!(warnings(&alone), warnings(&root), "the scene without the ball has the same baked light");
        for q in ["low", "medium", "high"] {
            let p = photo(&root, q, ABOVE, &name);
            let (now, before) = (look(&p), look(&photo(&old, q, ABOVE, &format!("{name}_old"))));
            // On low there is no picture of the sky: the side of the ball shows the floor in the sun, that was not there before.
            let far = if q == "low" { [0.25, 0.9] } else { [0.12, 0.12] };
            assert!((0..2).all(|i| (now[i] / before[i] - 1.0).abs() < far[i]), "{q}, sky_light {sky_light}: metal in the open, its top and its side, with the grid {now:?}, without it {before:?}");
            let (beside, empty) = (p.lum([-2.6, 0.0, 5.0]), photo(&alone, q, ABOVE, &format!("{name}_alone")).lum([-2.6, 0.0, 5.0]));
            assert!((beside / empty - 1.0).abs() < 0.015, "{q}, sky_light {sky_light}: baked shade beside the ball {beside}, the same place without the ball {empty}");
        }
        for r in [root, old, alone] { let _ = std::fs::remove_dir_all(r); }
    }
}

/// A stain on a baked floor shows, with the light of its place. Without the grid it shows too: before, there was none.
#[test]
fn a_decal_shows_on_a_baked_floor() {
    let mark = |id: &str, at: [f32; 3]| json!({"id": id, "position": at, "components": {"decal": {"image": "textures/stain.png", "size": [2, 1, 2]}}});
    let mut objects = yard();
    objects.extend([
        json!({"id": "sun", "rotation": [-45, 90, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
        mark("in_sun", [5.0, 0.0, 2.0]), mark("in_shade", [-1.6, 0.0, 2.0]),
    ]);
    let root = project("decal", json!({"sky": "color"}), objects);
    let old = without_grid(&root);
    for (root, grid) in [(&root, true), (&old, false)] {
        std::fs::create_dir_all(root.join("textures")).unwrap();
        std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/light/textures/decals/stain.png"), root.join("textures/stain.png")).unwrap();
        let p = photo(root, "medium", ABOVE, if grid { "decal" } else { "decal_old" });
        let (stain, floor) = (p.lum([5.0, 0.0, 2.0]), p.lum([7.5, 0.0, 2.0]));
        assert!(stain < floor * 0.6, "grid {grid}: stain in the sun {stain}, floor beside it {floor}");
        if !grid { continue; }
        let (dark, shade) = (p.lum([-1.6, 0.0, 2.0]), p.lum([-1.6, 0.0, 5.0]));
        assert!(dark < shade * 0.6 && dark < stain * 0.5, "stain in the shade {dark}, floor beside it {shade}, stain in the sun {stain}");
    }
    for r in [root, old] { let _ = std::fs::remove_dir_all(r); }
}

/// As dark as a photo gets: 5 steps of 255.
const DARK: f32 = 0.02;
/// Where one looks at the back wall of the room from.
const INSIDE: Eye = Eye { at: [0.0, 1.5, 3.2], pitch: 0.0 };
/// A closed room of 8 x 8 x 3 m, made of boxes, under the sun and a blue sky.
fn room(name: &str, objects: Vec<Value>) -> PathBuf {
    let wall = |id: &str, at: [f32; 3], size: [f32; 3]| fixed(id, "box", at, size, "#c0c0c0");
    let mut all = vec![
        camera(INSIDE), json!({"id": "sun", "rotation": [-50, 30, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
        wall("floor", [0.0, -0.25, 0.0], [9.0, 0.5, 9.0]), wall("ceiling", [0.0, 3.25, 0.0], [9.0, 0.5, 9.0]),
        wall("left", [-4.25, 1.5, 0.0], [0.5, 3.0, 9.0]), wall("right", [4.25, 1.5, 0.0], [0.5, 3.0, 9.0]), wall("back", [0.0, 1.5, -4.25], [8.0, 3.0, 0.5]), wall("front", [0.0, 1.5, 4.25], [8.0, 3.0, 0.5]),
    ];
    all.extend(objects);
    project(name, json!({"sky": "gradient", "sky_color": "#3060ff", "horizon_color": "#80a0ff", "ambient_brightness": 1500}), all)
}

/// Nothing of the sky gets into a closed room, and with no lamp all of it is dark: the walls, the floor, the matte ball and the mirror.
/// Without the grid, the balls take the sky and the sun that do not get in.
#[test]
fn a_closed_room_does_not_shine_with_the_sky() {
    let root = room("room", vec![
        loose("matte", "sphere", [0.8, 1.5, 0.0], 1.0),
        json!({"id": "mirror", "position": [-0.8, 1.5, 0.0], "components": {"mesh": {"shape": "sphere", "size": [1, 1, 1], "color": "#ffffff", "metallic": 1, "roughness": 0.1}}}),
    ]);
    let old = without_grid(&root);
    let look = |p: &Photo| [[0.8, 1.5, 0.0], [-0.8, 1.5, 0.0]].map(|c| p.ball(c, [0.0, 0.4, 0.9]));
    let [matte, mirror] = look(&photo(&old, "medium", INSIDE, "room_old"));
    assert!(matte.min_element() > 0.8 && mirror.z - mirror.x > 0.1, "without the grid the sun and the sky get in: {matte} {mirror}");
    for q in ["low", "medium", "high"] {
        let p = photo(&root, q, INSIDE, "room");
        // Where the line from the sun through each ball gets to the floor, and a place where nothing is in between.
        let (wall, floor, balls) = (p.lum([-2.5, 1.5, -4.0]), [0.17, -1.43, 2.2].map(|x| p.lum([x, 0.0, -1.1])), look(&p));
        assert!(wall < DARK && floor.iter().all(|f| *f < DARK) && balls.iter().all(|b| b.max_element() < DARK), "{q}: wall {wall}, floor {floor:?}, balls {balls:?}");
    }
    for r in [root, old] { let _ = std::fs::remove_dir_all(r); }
}

/// A polished floor, with the sun right where its mirror image would be seen from the camera: not in a closed room, as dark as the rest.
#[test]
fn a_polished_floor_does_not_shine_with_a_sun_that_does_not_get_in() {
    let root = room("polished", vec![
        json!({"id": "low_sun", "rotation": [-25, 180, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}),
        json!({"id": "polished", "static": true, "position": [0, 0.01, 0], "components": {"mesh": {"shape": "box", "size": [4, 0.02, 1.6], "color": "#c0c0c0", "roughness": 0.1}}}),
    ]);
    let old = without_grid(&root);
    // Where the sun shows, and the same floor to the side.
    let look = |p: &Photo| (p.lum([0.0, 0.02, 0.0]), p.lum([1.5, 0.02, 0.0]));
    let (shine, beside) = look(&photo(&old, "medium", INSIDE, "polished_old"));
    assert!(shine > beside * 2.0, "without the grid the sun shows on the floor: {shine}, beside it {beside}");
    for q in ["low", "medium", "high"] {
        let (shine, beside) = look(&photo(&root, q, INSIDE, "polished"));
        assert!(shine < DARK && beside < DARK, "{q}: where the sun would show {shine}, beside it {beside}");
    }
    for r in [root, old] { let _ = std::fs::remove_dir_all(r); }
}

/// The walls are boxes, and the 6 faces of a box share one square of the image: the light of the faces that are outside, in the sun,
/// does not show at the edges of the ones that are inside, dark as their middle. Nor does the sky outside show in the shine of the
/// floor and of the walls where they meet: there they take the points of the light grid that are inside the wall.
#[test]
fn the_inside_of_a_wall_has_no_light_of_the_outside() {
    let root = room("edges", vec![]);
    let p = photo(&root, "medium", INSIDE, "edges");
    let middle = p.lum([-1.0, 1.5, -4.0]);
    let edges = [[-3.9, 1.5, -4.0], [3.9, 1.5, -4.0], [0.0, 0.1, -4.0], [0.0, 2.9, -4.0], [-4.0, 1.5, -3.7], [4.0, 1.5, -3.7], [1.0, 0.0, -3.6], [1.0, 3.0, -3.6]];
    let seen: Vec<String> = edges.iter().map(|e| format!("{e:?} {:.3}", p.lum(*e))).collect();
    assert!(middle < DARK && edges.iter().all(|e| p.lum(*e) < DARK), "middle of the wall {middle:.3}, edges {seen:#?}");
    // Blue that the rest of the room does not have: the sky outside, in the shine of the floor and of the ceiling by the walls.
    let blue = [[-3.9, 0.0, -2.0], [-3.9, 0.0, -3.0], [-3.9, 3.0, -2.0], [1.0, 0.0, -3.9]].map(|c| { let c = p.at(c); c.z - c.x.max(c.y) });
    assert!(blue.iter().all(|b| *b < 0.001), "the sky shows where the walls meet the floor and the ceiling: {blue:?}");
    let _ = std::fs::remove_dir_all(&root);
}

/// What the game has in its scene: one grid, that goes away with the scene; and, only with it, baked floors that take shadows.
#[test]
fn the_grid_comes_and_goes_with_the_scene() {
    let mut objects = yard();
    objects.push(json!({"id": "sun", "rotation": [-45, 90, 0], "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": true, "baked": true}}}));
    let root = project("life", json!({}), objects);
    let old = without_grid(&root);
    for (root, want) in [(&root, 1), (&old, 0)] {
        let got: Arc<Mutex<(usize, usize, usize)>> = Default::default();
        let g = got.clone();
        let plan: RunPlan = serde_json::from_value(json!({"frames": 10, "screenshots": [8]})).unwrap();
        forja_runtime::auto::run_with(root, plan, &root.join("out"), move |app| {
            app.insert_resource(forja_runtime::auto::Hook(Box::new(move |w| {
                let grids = w.query::<&IrradianceVolume>().iter(w).count();
                let plain = w.query_filtered::<(), (With<Lightmap>, With<NotShadowReceiver>)>().iter(w).count();
                forja_runtime::open_scene(w, "main");
                *g.lock().unwrap() = (grids, plain, w.query::<&IrradianceVolume>().iter(w).count());
            })));
        });
        assert_eq!(*got.lock().unwrap(), (want, 2 - want * 2, 0), "grids, baked objects that take no shadow, and grids after the scene left");
    }
    for r in [root, old] { let _ = std::fs::remove_dir_all(r); }
}
