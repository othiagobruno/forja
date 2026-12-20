//! `blend: "cutout"`: where the image is transparent there is a hole, in the picture, in the depth and in the shadow. The
//! proof is an image with a hole in the middle next to the same frame built with four solid pieces.
//! To look at the photos: FORJA_FOTOS=/some/folder scripts/queue.sh cargo test -p forja_runtime --test all cutout::
use bevy::{asset::RenderAssetUsages, image::{CompressedImageFormats, Image, ImageSampler, ImageType}, prelude::*, render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use forja_core::{RunPlan, ops};
use serde_json::{Value, json};
use std::path::PathBuf;

const SCREEN: [u32; 2] = [480, 270];
const PAINT: &str = "#c8783c";
/// The file's alpha is the hole, for any object that asks to be cut out.
const SHADER: &str = "// @param image texture = white Image\n// @param tint color = #ffffff Color\n\
    fn surface(s: Surface, p: Params) -> vec4<f32> {\n    let c = tex_image(s.uv);\n    return vec4(forja_light(s, c.rgb * p.tint.rgb, 0.1), c.a);\n}\n";

/// Seen from above, over a floor, with a low sun: the shadow falls beside the frame and through its hole.
fn photo(name: &str, quality: &str, pieces: Vec<Value>) -> Image {
    let root = std::env::temp_dir().join(format!("forja-cutout-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    ops::create_project(&root, "Cutout", "com.test.cutout").unwrap();
    ops::write(&root.join("shaders/sheet.wgsl"), SHADER).unwrap();
    // 64 pixels, solid in the 16 nearest to each side. The hidden color is the same, so the edge has no other tint.
    let solid = |i: u32| !(16..48).contains(&i);
    let pixels: Vec<u8> = (0..64 * 64).flat_map(|i| [0xc8, 0x78, 0x3c, if solid(i % 64) || solid(i / 64) { 255 } else { 0 }]).collect();
    let image = Image::new(Extent3d { width: 64, height: 64, depth_or_array_layers: 1 }, TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
    std::fs::create_dir_all(root.join("images")).unwrap();
    image.try_into_dynamic().unwrap().save(root.join("images/frame.png")).unwrap();
    let mut objects = vec![
        json!({"id": "camera", "position": [0, 8, 0], "rotation": [-90, 0, 0], "components": {"camera": {"fov": 45}}}),
        json!({"id": "sun", "rotation": [-45, 0, 0], "components": {"light": {"kind": "directional", "intensity": 9000, "shadows": true}}}),
        json!({"id": "floor", "components": {"mesh": {"shape": "plane", "size": [60, 1, 60], "color": "#b0b0b0"}}}),
        json!({"id": "group", "position": [0, 2, 0], "rotation": [0, 10, 0]}),
    ];
    for (i, mut p) in pieces.into_iter().enumerate() {
        (p["id"], p["parent"]) = (json!(format!("piece{i}")), json!("group"));
        objects.push(p);
    }
    ops::write(&root.join("scenes/main.scene.json"), &json!({"settings": {"sky": "color", "sky_color": "#406080"}, "objects": objects}).to_string()).unwrap();
    let out = root.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let plan: RunPlan = serde_json::from_value(json!({"frames": 14, "screen": SCREEN, "quality": quality, "screenshots": [12]})).unwrap();
    forja_runtime::auto::run(&root, plan, &out);
    let bytes = std::fs::read(out.join("frame_00012.png")).unwrap_or_else(|e| panic!("{name}: no photo ({e})"));
    if let Some(keep) = std::env::var_os("FORJA_FOTOS") { let _ = std::fs::write(PathBuf::from(keep).join(format!("cutout_{name}.png")), &bytes); }
    let report: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(report["errors"], json!([]), "{name}");
    Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap()
}

/// The four sides of the frame, each with the components `draw` gives for its size in meters.
fn sides(draw: impl Fn([f32; 3]) -> Value) -> Vec<Value> {
    [([0.0, -1.125], [3.0, 0.75]), ([0.0, 1.125], [3.0, 0.75]), ([-1.125, 0.0], [0.75, 1.5]), ([1.125, 0.0], [0.75, 1.5])]
        .map(|([x, z], [w, d])| json!({"position": [x, 0, z], "components": draw([w, 1.0, d])})).into()
}
/// The 10 by 10 pixel square that differs the most between two photos, in one color channel (0 to 255).
fn apart(a: &Image, b: &Image) -> (f32, UVec2) {
    let mean = |i: &Image, at: UVec2| (0..100).map(|k| i.get_color_at(at.x + k % 10, at.y + k / 10).unwrap().to_srgba().to_vec3()).sum::<Vec3>() * 2.55;
    (0..SCREEN[0] / 10 * (SCREEN[1] / 10)).map(|k| UVec2::new(k % (SCREEN[0] / 10), k / (SCREEN[0] / 10)) * 10)
        .map(|at| ((mean(a, at) - mean(b, at)).abs().max_element(), at)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
}
/// Pixels of the sides of the hole that mix the two colors beside them: a smooth edge has them, one in steps does not.
fn smooth(i: &Image) -> usize {
    let at = |x: u32, y: u32| i.get_color_at(x, y).unwrap().to_srgba().blue * 255.0;
    let mixed = |x, y| { let (l, m, r) = (at(x - 1, y), at(x, y), at(x + 1, y)); (l - r).abs() > 40.0 && m > l.min(r) + 10.0 && m < l.max(r) - 10.0 };
    (95..175).flat_map(|y| (190..290).map(move |x| (x, y))).filter(|&(x, y)| mixed(x, y)).count()
}

/// High quality draws the depth first and has 4 samples in each pixel; medium has neither. Both draw the shadow.
#[test]
fn the_hole_is_in_the_picture_and_in_the_shadow() {
    let sheet = |c: Value| vec![json!({"components": c})];
    let material = |blend: &str| sheet(json!({"mesh": {"shape": "plane", "size": [3, 1, 3], "texture": "images/frame.png"}, "materials": {"*": {"blend": blend}}}));
    let shader = |blend: &str| sheet(json!({"mesh": {"shape": "plane", "size": [3, 1, 3]}, "shader": {"path": "shaders/sheet.wgsl", "blend": blend, "params": {"image": "images/frame.png"}}}));
    let painted = sides(|size| json!({"mesh": {"shape": "plane", "size": size, "color": PAINT}}));
    let shaded = sides(|size| json!({"mesh": {"shape": "plane", "size": size}, "shader": {"path": "shaders/sheet.wgsl", "params": {"tint": PAINT}}}));
    for quality in ["high", "medium"] {
        for (kind, built, whole, cut) in [("material", painted.clone(), material("normal"), material("cutout")), ("shader", shaded.clone(), shader("normal"), shader("cutout"))] {
            let take = |case: &str, pieces| photo(&format!("{quality}_{kind}_{case}"), quality, pieces);
            let (built, whole, cut) = (take("built", built), take("whole", whole), take("cut", cut));
            let (far, near) = (apart(&built, &whole).0, apart(&built, &cut));
            eprintln!("{quality} {kind}: without the cut {far}, with it {near:?}, mixed pixels {} and {}", smooth(&built), smooth(&cut));
            assert!(far > 40.0, "{quality} {kind}: without the cut the hole is closed ({far})");
            // The smooth edge goes half a pixel beyond the hole: up to 5% of the square for each side of the hole in it, and a
            // corner has two.
            assert!(near.0 < far * 0.105, "{quality} {kind}: the square at {} changed {}", near.1, near.0);
            if quality == "high" { assert!(smooth(&cut) * 2 > smooth(&built), "{kind}: {} mixed pixels, {} in the pieces", smooth(&cut), smooth(&built)); }
        }
    }
}
