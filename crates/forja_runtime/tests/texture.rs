//! Peca 17: a textura ASTC em KTX2 com o .meta que o `forja build` grava (forja_core::texture) chega ao Bevy como
//! textura comprimida, no mesmo caminho do PNG. Confere o formato do .meta e do KTX2 contra o leitor do Bevy.
use bevy::{asset::LoadState, image::{CompressedImageFormats, ImageLoader}, prelude::*, render::render_resource::{AstcBlock, AstcChannel, TextureFormat}};

#[test]
fn ktx2_astc_carrega_no_lugar_do_png() {
    let dir = std::env::temp_dir().join(format!("forja-textura-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("images")).unwrap();
    // .astc de 13 x 7 pixels em blocos 6x6 (3 x 2 blocos), como o astcenc grava.
    let mut astc = vec![0x13, 0xAB, 0xA1, 0x5C, 6, 6, 1, 13, 0, 0, 7, 0, 0, 1, 0, 0];
    astc.extend(std::iter::repeat_n(0xFC, 6 * 16));
    std::fs::write(dir.join("images/cor.png"), forja_core::texture::ktx2_from_astc(&astc, true).unwrap()).unwrap();
    std::fs::write(dir.join("images/cor.png.meta"), forja_core::texture::meta(true)).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() }))
        .init_asset::<Image>().register_asset_loader(ImageLoader::new(CompressedImageFormats::ASTC_LDR));
    let h: Handle<Image> = app.world().resource::<AssetServer>().load("images/cor.png");
    for _ in 0..500 {
        app.update();
        let s = app.world().resource::<AssetServer>().load_state(h.id());
        if let LoadState::Failed(e) = &s { panic!("nao carregou: {e}"); }
        if s.is_loaded() { break; }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let images = app.world().resource::<Assets<Image>>();
    let img = images.get(&h).expect("carregou");
    assert_eq!(img.texture_descriptor.format, TextureFormat::Astc { block: AstcBlock::B6x6, channel: AstcChannel::UnormSrgb });
    assert_eq!((img.width(), img.height()), (13, 7));
    assert_eq!(img.data.as_ref().map(|d| d.len()), Some(96));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Mipmaps do build do celular: o KTX2 com a cadeia inteira chega ao Bevy com todos os niveis, o maior primeiro.
#[test]
fn ktx2_astc_with_mips_loads_every_level() {
    let dir = std::env::temp_dir().join(format!("forja-textura-mips-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("images")).unwrap();
    let astc = |w: u8, h: u8, fill: u8| { let mut b = vec![0x13, 0xAB, 0xA1, 0x5C, 4, 4, 1, w, 0, 0, h, 0, 0, 1, 0, 0]; b.extend(std::iter::repeat_n(fill, (w as usize).div_ceil(4) * (h as usize).div_ceil(4) * 16)); b };
    let lv = [astc(16, 8, 1), astc(8, 4, 2), astc(4, 2, 3), astc(2, 1, 4), astc(1, 1, 5)];
    let refs: Vec<&[u8]> = lv.iter().map(Vec::as_slice).collect();
    std::fs::write(dir.join("images/rua.png"), forja_core::texture::ktx2_from_levels(&refs, true).unwrap()).unwrap();
    std::fs::write(dir.join("images/rua.png.meta"), forja_core::texture::meta(true)).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() }))
        .init_asset::<Image>().register_asset_loader(ImageLoader::new(CompressedImageFormats::ASTC_LDR));
    let h: Handle<Image> = app.world().resource::<AssetServer>().load("images/rua.png");
    for _ in 0..500 {
        app.update();
        let s = app.world().resource::<AssetServer>().load_state(h.id());
        if let LoadState::Failed(e) = &s { panic!("nao carregou: {e}"); }
        if s.is_loaded() { break; }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let img = app.world().resource::<Assets<Image>>().get(&h).expect("carregou");
    assert_eq!(img.texture_descriptor.format, TextureFormat::Astc { block: AstcBlock::B4x4, channel: AstcChannel::UnormSrgb });
    assert_eq!((img.width(), img.height(), img.texture_descriptor.mip_level_count), (16, 8, 5));
    let d = img.data.as_ref().unwrap();
    assert_eq!(d.len(), 128 + 32 + 16 * 3);
    assert!(d[..128].iter().all(|b| *b == 1) && d[128..160].iter().all(|b| *b == 2) && d[d.len() - 16..].iter().all(|b| *b == 5), "niveis na ordem");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Opening a scene reads each image once. The scene loads its images before the objects exist; found out only then that
/// one repeats (`texture_tile`), has smaller versions (3D) or hard pixels (`pixel_art`), it was read and decoded again,
/// up to 3 times.
#[test]
fn opening_a_scene_reads_each_image_once() {
    use bevy::{asset::{AssetEventSystems, RenderAssetUsages}, render::render_resource::{Extent3d, TextureDimension}};
    use std::{collections::BTreeMap, sync::{Arc, Mutex}};
    let root = std::env::temp_dir().join(format!("forja-read-once-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    forja_core::ops::create_project(&root, "Read once", "com.test.readonce").unwrap();
    std::fs::create_dir_all(root.join("images")).unwrap();
    let img = Image::new(Extent3d { width: 4, height: 4, depth_or_array_layers: 1 }, TextureDimension::D2, vec![200; 64], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
    for n in ["wall", "floor", "hero", "blocks"] { img.clone().try_into_dynamic().unwrap().save(root.join(format!("images/{n}.png"))).unwrap(); }
    let scene = serde_json::json!({"objects": [
        {"id": "camera", "position": [0, 2, 8], "components": {"camera": {}}},
        {"id": "wall", "components": {"mesh": {"shape": "box", "texture": "images/wall.png"}}},
        {"id": "floor", "components": {"mesh": {"shape": "plane", "size": [20, 1, 20], "texture": "images/floor.png", "texture_tile": 2}}},
        {"id": "hero", "components": {"sprite": {"image": "images/hero.png", "pixel_art": true}}},
        {"id": "blocks", "components": {"tilemap": {"image": "images/blocks.png", "pixel_art": true, "map": ["11"]}}},
    ]});
    forja_core::ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    let seen: Arc<Mutex<BTreeMap<String, u32>>> = Arc::default();
    let count = seen.clone();
    let plan = forja_core::RunPlan { frames: 30, ..Default::default() };
    forja_runtime::auto::run_with(&root, plan, &root.join("out"), move |app| {
        app.add_systems(PostUpdate, (move |mut ev: MessageReader<AssetEvent<Image>>, server: Res<AssetServer>| {
            for e in ev.read() {
                if let AssetEvent::Added { id } | AssetEvent::Modified { id } = e && let Some(p) = server.get_path(*id) { *count.lock().unwrap().entry(p.to_string()).or_default() += 1; }
            }
        }).after(AssetEventSystems));
    });
    let r = std::fs::read_to_string(root.join("out/report.json")).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let want: BTreeMap<String, u32> = ["blocks", "floor", "hero", "wall"].map(|n| (format!("images/{n}.png"), 1)).into();
    assert_eq!(*seen.lock().unwrap(), want, "{r}");
}

/// Two models as the phone build writes them (forja_cli::textures): the images are KTX2 files next to the models, with
/// every level, and the color is the same file for both. It is in memory once. The color is read as sRGB and the normal
/// map as plain values, as the material asks; the engine leaves the levels alone and adds the angled filter.
#[test]
fn models_with_astc_images_next_to_them_share_every_level() {
    use bevy::image::{CompressedImageFormatSupport, ImageAddressMode, ImageSampler};
    use forja_core::texture::{Packing, ktx2, level_sizes};
    use serde_json::json;
    use std::{collections::BTreeMap, sync::{Arc, Mutex}};
    let root = std::env::temp_dir().join(format!("forja-astc-model-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    forja_core::ops::create_project(&root, "Astc model", "com.test.astcmodel").unwrap();
    std::fs::create_dir_all(root.join("models")).unwrap();
    let image = |side: usize, block: usize, srgb: bool| {
        let levels: Vec<Vec<u8>> = level_sizes(side, side).map(|(w, h)| vec![0xFC; w.div_ceil(block) * h.div_ceil(block) * 16]).collect();
        ktx2(Packing::Astc(block as u32, block as u32), (side as u32, side as u32), &levels.iter().map(Vec::as_slice).collect::<Vec<_>>(), srgb).unwrap()
    };
    std::fs::write(root.join("models/aa-llcc.ktx2"), image(16, 8, true)).unwrap();
    std::fs::write(root.join("models/bb-llcc.ktx2"), image(8, 4, false)).unwrap();
    let corners: Vec<u8> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0].iter().flat_map(|v| v.to_le_bytes()).collect();
    let model = |normal: bool| {
        let mut j = json!({"asset": {"version": "2.0"}, "buffers": [{"byteLength": corners.len()}], "bufferViews": [{"buffer": 0, "byteLength": corners.len()}],
            "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0]}],
            "samplers": [{"magFilter": 9729, "minFilter": 9729, "wrapS": 33071, "wrapT": 33071}],
            "images": [{"uri": "aa-llcc.ktx2"}], "textures": [{"source": 0, "sampler": 0}],
            "materials": [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}],
            "meshes": [{"primitives": [{"attributes": {"POSITION": 0}, "material": 0}]}], "nodes": [{"mesh": 0}], "scenes": [{"nodes": [0]}], "scene": 0});
        if normal {
            j["images"].as_array_mut().unwrap().push(json!({"uri": "bb-llcc.ktx2"}));
            j["textures"].as_array_mut().unwrap().push(json!({"source": 1, "sampler": 0}));
            j["materials"][0]["normalTexture"] = json!({"index": 1});
        }
        let mut j = j.to_string().into_bytes();
        j.resize(j.len().next_multiple_of(4), b' ');
        let mut glb = b"glTF".to_vec();
        for v in [2, 28 + j.len() + corners.len(), j.len()] { glb.extend((v as u32).to_le_bytes()); }
        glb.extend([b"JSON".to_vec(), j, (corners.len() as u32).to_le_bytes().to_vec(), b"BIN\0".to_vec(), corners.clone()].concat());
        glb
    };
    for (name, normal) in [("lamp", true), ("pole", false)] { std::fs::write(root.join(format!("models/{name}.glb")), model(normal)).unwrap(); }
    let scene = json!({"objects": [{"id": "camera", "position": [0, 2, 8], "components": {"camera": {}}},
        {"id": "lamp", "components": {"model": {"path": "models/lamp.glb"}}}, {"id": "pole", "components": {"model": {"path": "models/pole.glb"}}}]});
    forja_core::ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    // Path -> format, levels, angled filter, edge, and how many images in memory.
    type Seen = BTreeMap<String, (TextureFormat, u32, u16, ImageAddressMode, usize)>;
    let seen: Arc<Mutex<Seen>> = Arc::default();
    let found = seen.clone();
    let plan = forja_core::RunPlan { frames: 30, ..Default::default() };
    forja_runtime::auto::run_with(&root, plan, &root.join("out"), move |app| {
        // The video card of a phone: without a window nobody says which formats it reads.
        app.insert_resource(CompressedImageFormatSupport(CompressedImageFormats::ASTC_LDR));
        app.add_systems(Last, move |images: Res<Assets<Image>>, server: Res<AssetServer>| {
            let mut now = Seen::new();
            for (id, i) in images.iter() {
                let (Some(p), ImageSampler::Descriptor(s)) = (server.get_path(id), &i.sampler) else { continue };
                let d = &i.texture_descriptor;
                now.entry(p.to_string()).or_insert((d.format, d.mip_level_count, s.anisotropy_clamp, s.address_mode_u, 0)).4 += 1;
            }
            *found.lock().unwrap() = now;
        });
    });
    let r = std::fs::read_to_string(root.join("out/report.json")).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let want: Seen = [
        ("models/aa-llcc.ktx2".into(), (TextureFormat::Astc { block: AstcBlock::B8x8, channel: AstcChannel::UnormSrgb }, 5, 8, ImageAddressMode::ClampToEdge, 1)),
        ("models/bb-llcc.ktx2".into(), (TextureFormat::Astc { block: AstcBlock::B4x4, channel: AstcChannel::Unorm }, 4, 8, ImageAddressMode::ClampToEdge, 1)),
    ].into();
    assert_eq!(*seen.lock().unwrap(), want, "{r}");
}

/// Somebody paints an image again while the game is open. All of its levels change, so what is far away shows the new picture too.
#[test]
fn an_image_that_changes_is_new_near_and_far() {
    use bevy::{asset::RenderAssetUsages, image::ImageSampler, render::render_resource::{Extent3d, TextureDimension}};
    let root = std::env::temp_dir().join(format!("forja-repaint-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    forja_core::ops::create_project(&root, "Repaint", "com.test.repaint").unwrap();
    std::fs::create_dir_all(root.join("images")).unwrap();
    let paint = |root: &std::path::Path, color: [u8; 4]| {
        let i = Image::new_fill(Extent3d { width: 64, height: 64, depth_or_array_layers: 1 }, TextureDimension::D2, &color, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::all());
        i.try_into_dynamic().unwrap().save(root.join("images/wall.png")).unwrap();
    };
    paint(&root, [255, 0, 0, 255]);
    // The box on the left takes 100 pixels and reads the first level; the one on the right is 10 pixels wide and reads a small one.
    let wall = |id: &str, position: [f32; 3]| serde_json::json!({"id": id, "position": position, "components": {"mesh": {"shape": "box", "size": [2, 2, 0.1], "texture": "images/wall.png"}}});
    let scene = serde_json::json!({"settings": {"sky": "color", "sky_color": "#808080"}, "objects": [{"id": "camera", "position": [0, 0, 4], "components": {"camera": {}}},
        {"id": "sun", "components": {"light": {"kind": "directional", "intensity": 8000, "shadows": false}}}, wall("near", [-1.5, 0.0, 0.0]), wall("far", [20.0, 0.0, -50.0])]});
    forja_core::ops::write(&root.join("scenes/main.scene.json"), &scene.to_string()).unwrap();
    let plan: forja_core::RunPlan = serde_json::from_value(serde_json::json!({"frames": 62, "screen": [320, 180], "quality": "high", "screenshots": [5, 60]})).unwrap();
    let folder = root.clone();
    forja_runtime::auto::run_with(&root, plan, &root.join("out"), move |app| {
        app.add_systems(Update, move |mut n: Local<u32>, flow: Res<forja_runtime::Flow>, server: Res<AssetServer>| {
            if !matches!(*flow, forja_runtime::Flow::Running) { return; }
            *n += 1;
            if *n == 10 { paint(&folder, [0, 255, 0, 255]); server.reload("images/wall.png"); }
            // Time for the file to arrive.
            if (10..50).contains(&*n) { std::thread::sleep(std::time::Duration::from_millis(5)); }
        });
    });
    let color = |frame: u32| {
        let bytes = std::fs::read(root.join(format!("out/frame_{frame:05}.png"))).unwrap();
        let i = Image::from_buffer(&bytes, bevy::image::ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::all()).unwrap();
        // The middle of each box. The sky is gray.
        let of = |x: u32| { let c = i.get_color_at(x, 90).unwrap().to_srgba(); if c.red > c.green + 0.2 { "red" } else if c.green > c.red + 0.2 { "green" } else { "gray" } };
        let far = (200..316).find(|x| of(*x) != "gray").map_or("nothing", |x| of(x + 3));
        (of(90), far)
    };
    let seen = (color(5), color(60));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(seen, (("red", "red"), ("green", "green")));
}
