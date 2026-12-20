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
