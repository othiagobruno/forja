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
