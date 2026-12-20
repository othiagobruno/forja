//! Letter sheets of screen texts. Bevy makes a sheet of 512 x 512 for every font, weight and size: 1 MB of common memory
//! and 1 MB on the video card, even for one word. Here the letters move to the smallest sheet that holds them, in the
//! same frame, before the big one goes to the video card.
use crate::*;
use bevy::{asset::{AssetEventSystems, RenderAssetUsages}, render::render_resource::TextureDimension,
    text::{FontAtlas, FontAtlasSet, FontSmoothing, GlyphCacheKey, TextLayoutInfo}};
use std::collections::{HashMap, HashSet};

/// Sheets to try, smallest first.
const SIZES: [UVec2; 5] = [UVec2::new(128, 128), UVec2::new(256, 128), UVec2::new(256, 256), UVec2::new(512, 256), UVec2::new(512, 512)];
/// Room for the letters that come later: numbers that change, other texts of the same size.
const ROOM: u32 = 3; // halves: 3 = one and a half times what the letters take today
/// Space between letters, as Bevy does.
const GAP: u32 = 2;
/// Sheets that no text uses stay for the next time, up to this many bytes. A window that changes size asks for new
/// letters at every step, and Bevy never lets any of them go.
const SPARE: usize = 2 * 1024 * 1024;

pub fn plugin(app: &mut App) {
    app.add_systems(PostUpdate, fit.after(bevy::ui::UiSystems::PostLayout).after(bevy::sprite::update_text2d_layout).before(AssetEventSystems)
        .run_if(|s: Option<Res<FontAtlasSet>>| s.is_some_and(|s| s.is_changed())));
}

/// One letter and where it is now.
struct Letter { key: GlyphCacheKey, from: (AssetId<Image>, [u32; 2]), image: Image, offset: Vec2, mask: bool }
/// Old place of a letter (sheet and corner) and the new one.
type Moved = HashMap<(AssetId<Image>, [u32; 2]), (AssetId<Image>, Rect)>;

fn fit(mut set: ResMut<FontAtlasSet>, images: Option<ResMut<Assets<Image>>>, mut texts: Query<&mut TextLayoutInfo>, mut seen: Local<usize>) {
    let Some(mut images) = images else { return };
    let set = set.bypass_change_detection();
    let mut moved = Moved::new();
    for (key, sheets) in set.iter_mut() {
        if let Some(s) = smaller(sheets, key.font_smoothing, &mut images, &mut moved) { *sheets = vec![s]; }
    }
    if !moved.is_empty() {
        for mut t in &mut texts {
            for g in &mut t.bypass_change_detection().glyphs {
                let i = &mut g.atlas_info;
                if let Some((sheet, rect)) = moved.get(&(i.texture, [i.rect.min.x as u32, i.rect.min.y as u32])) { (i.texture, i.rect) = (*sheet, *rect); }
            }
        }
    }
    // Only a new size makes the total grow.
    if set.len() > *seen {
        let used: HashSet<AssetId<Image>> = texts.iter().flat_map(|t| t.glyphs.iter().map(|g| g.atlas_info.texture)).collect();
        let idle = |v: &Vec<FontAtlas>| !v.iter().any(|s| used.contains(&s.texture.id()));
        let spare: usize = set.values().filter(|v| idle(v)).flatten().map(|s| (s.texture_atlas.size.x * s.texture_atlas.size.y * 4) as usize).sum();
        if spare > SPARE { set.retain(|_, v| !idle(v)); }
    }
    *seen = set.len();
}

/// The letters of one font and size in a smaller sheet, or `None` when they are already in the smallest one.
fn smaller(sheets: &[FontAtlas], smoothing: FontSmoothing, images: &mut Assets<Image>, moved: &mut Moved) -> Option<FontAtlas> {
    let now: u32 = sheets.iter().map(|s| s.texture_atlas.size.element_product()).sum();
    if now <= SIZES[0].element_product() { return None; }
    let area: u32 = sheets.iter().flat_map(|s| &s.texture_atlas.textures).map(|r| (r.width() + GAP) * (r.height() + GAP)).sum();
    let mut sizes = SIZES.into_iter().filter(|s| s.element_product() < now && s.element_product() * 2 >= area * ROOM).peekable();
    sizes.peek()?;
    let mut letters: Vec<Letter> = vec![];
    for s in sheets {
        let image = images.get(&s.texture)?;
        for (key, at) in &s.glyph_to_atlas_index {
            let r = *s.texture_atlas.textures.get(at.glyph_index)?;
            letters.push(Letter { key: *key, from: (s.texture.id(), r.min.to_array()), image: cut(image, r)?, offset: at.offset, mask: at.is_alpha_mask });
        }
    }
    // Tall ones first: they waste less space.
    letters.sort_by_key(|l| std::cmp::Reverse((l.image.height(), l.image.width(), l.key.glyph_id)));
    let sheet = sizes.find_map(|size| {
        let mut sheet = FontAtlas::new(images, size, smoothing);
        if letters.iter().all(|l| sheet.add_glyph(images, l.key, &l.image, l.offset, l.mask).is_ok()) { return Some(sheet); }
        images.remove(&sheet.texture);
        None
    })?;
    for l in &letters {
        if let Some(at) = sheet.get_glyph_index(l.key) { moved.insert(l.from, (sheet.texture.id(), sheet.texture_atlas.textures[at.glyph_index].as_rect())); }
    }
    // Gone now, so that they never reach the video card.
    for s in sheets { images.remove(&s.texture); }
    Some(sheet)
}

/// The piece `r` of a sheet.
fn cut(sheet: &Image, r: URect) -> Option<Image> {
    let (data, row) = (sheet.data.as_ref()?, sheet.width() as usize * 4);
    let mut out = Vec::with_capacity((r.width() * r.height() * 4) as usize);
    for y in r.min.y as usize..r.max.y as usize { out.extend_from_slice(data.get(y * row + r.min.x as usize * 4..y * row + r.max.x as usize * 4)?); }
    Some(Image::new(bevy::render::render_resource::Extent3d { width: r.width(), height: r.height(), depth_or_array_layers: 1 },
        TextureDimension::D2, out, sheet.texture_descriptor.format, RenderAssetUsages::MAIN_WORLD))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{ecs::system::RunSystemOnce, render::render_resource::{Extent3d, TextureFormat}, text::{FontAtlasKey, FontHinting, GlyphAtlasInfo, PositionedGlyph}};

    fn key(size: f32) -> FontAtlasKey {
        FontAtlasKey { id: 1, index: 0, font_size_bits: size.to_bits(), variations_hash: 0, hinting: FontHinting::Disabled, font_smoothing: FontSmoothing::AntiAliased }
    }
    /// A letter whose points say which letter it is.
    fn picture(n: u16, w: u32, h: u32) -> Image {
        let data = (0..w * h).flat_map(|i| [255, 255, n as u8, (i % 251) as u8]).collect();
        Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::MAIN_WORLD)
    }
    /// Puts the letters `ids` in the sheets of `size` the way Bevy does: in one that has room, or in a new one of 512.
    fn write(w: &mut World, size: f32, ids: std::ops::Range<u16>, (lw, lh): (u32, u32)) -> Entity {
        w.resource_scope(|w, mut set: Mut<FontAtlasSet>| {
            let mut images = w.resource_mut::<Assets<Image>>();
            let sheets = set.entry(key(size)).or_default();
            let mut glyphs = vec![];
            for n in ids {
                let k = GlyphCacheKey { glyph_id: n };
                if !sheets.iter().any(|s| s.has_glyph(k)) {
                    let (img, at) = (picture(n, lw, lh), Vec2::new(n as f32, 1.0));
                    if !sheets.iter_mut().any(|s| s.add_glyph(&mut images, k, &img, at, true).is_ok()) {
                        let mut s = FontAtlas::new(&mut images, UVec2::splat(512), FontSmoothing::AntiAliased);
                        s.add_glyph(&mut images, k, &img, at, true).unwrap();
                        sheets.push(s);
                    }
                }
                let (s, at) = sheets.iter().find_map(|s| s.get_glyph_index(k).map(|a| (s, a))).unwrap();
                glyphs.push(PositionedGlyph { position: Vec2::ZERO, section_index: 0, line_index: 0,
                    atlas_info: GlyphAtlasInfo { texture: s.texture.id(), rect: s.texture_atlas.textures[at.glyph_index].as_rect(), offset: at.offset, is_alpha_mask: true } });
            }
            w.spawn(TextLayoutInfo { glyphs, ..default() }).id()
        })
    }
    fn sizes(w: &World, size: f32) -> Vec<[u32; 2]> { w.resource::<FontAtlasSet>()[&key(size)].iter().map(|s| s.texture_atlas.size.to_array()).collect() }
    /// Every letter of the text still shows its own points.
    fn check(w: &World, text: Entity, ids: std::ops::Range<u16>, (lw, lh): (u32, u32)) {
        let t = w.get::<TextLayoutInfo>(text).unwrap();
        assert_eq!(t.glyphs.len(), ids.len());
        for (g, n) in t.glyphs.iter().zip(ids) {
            let sheet = w.resource::<Assets<Image>>().get(g.atlas_info.texture).expect("the sheet of the text exists");
            let r = g.atlas_info.rect.as_urect();
            assert_eq!(r.size().to_array(), [lw, lh]);
            assert_eq!(cut(sheet, r).unwrap().data, picture(n, lw, lh).data, "letter {n}");
        }
    }
    fn world() -> World {
        let mut w = World::new();
        w.init_resource::<FontAtlasSet>();
        w.init_resource::<Assets<Image>>();
        w
    }

    #[test]
    fn letters_move_to_the_smallest_sheet_and_texts_follow() {
        let mut w = world();
        let (few, number) = (write(&mut w, 20.0, 1..21, (12, 16)), write(&mut w, 20.0, 5..9, (12, 16)));
        assert_eq!(sizes(&w, 20.0), [[512, 512]], "what Bevy makes");
        w.run_system_once(fit).unwrap();
        assert_eq!(sizes(&w, 20.0), [[128, 128]]);
        assert_eq!(w.resource::<Assets<Image>>().len(), 1, "the big sheet is gone");
        check(&w, few, 1..21, (12, 16));
        check(&w, number, 5..9, (12, 16));
        w.run_system_once(fit).unwrap();
        assert_eq!(sizes(&w, 20.0), [[128, 128]], "nothing left to do");

        // More letters than the small sheet holds: Bevy opens another one of 512 and both become one.
        let more = write(&mut w, 20.0, 21..120, (12, 16));
        assert_eq!(sizes(&w, 20.0), [[128, 128], [512, 512]]);
        w.run_system_once(fit).unwrap();
        assert_eq!(sizes(&w, 20.0), [[256, 256]]);
        assert_eq!(w.resource::<Assets<Image>>().len(), 1);
        check(&w, few, 1..21, (12, 16));
        check(&w, more, 21..120, (12, 16));
    }

    /// Many big letters stay where Bevy put them, and nothing is copied again and again.
    #[test]
    fn a_full_sheet_stays() {
        let mut w = world();
        let big = write(&mut w, 60.0, 1..120, (36, 44));
        let before = sizes(&w, 60.0);
        w.run_system_once(fit).unwrap();
        assert_eq!(sizes(&w, 60.0), before);
        check(&w, big, 1..120, (36, 44));
    }

    /// Sizes nobody uses anymore leave when they add up to too much.
    #[test]
    fn sizes_out_of_use_leave() {
        let mut app = App::new();
        app.init_resource::<FontAtlasSet>().init_resource::<Assets<Image>>().add_systems(Update, fit);
        for n in 0..60u16 {
            let text = write(app.world_mut(), 100.0 + n as f32, 0..40, (30, 40));
            app.update();
            check(app.world(), text, 0..40, (30, 40));
            app.world_mut().entity_mut(text).despawn();
        }
        let bytes = app.world().resource::<FontAtlasSet>().total_bytes(app.world().resource::<Assets<Image>>()) as usize;
        assert!(bytes <= SPARE + 512 * 512 * 4, "{bytes}");
        let kept = write(app.world_mut(), 20.0, 1..5, (12, 16));
        app.update();
        check(app.world(), kept, 1..5, (12, 16));
    }
}
