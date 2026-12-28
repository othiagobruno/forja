//! Fewer draws for the screens: panels, images and texts that look the same to the graphics card go together in one draw.
//!
//! Bevy draws the items of a screen from back to front and starts a new draw each time the image changes. A screen with a
//! hundred small images and texts between them asks for more than a hundred draws, what a weak phone feels the most. Here,
//! before Bevy groups them:
//! - **One sheet:** small images (up to `SMALL` points) are copied, once each, into one shared image, on the card. Items read their piece of it.
//! - **Order:** an item joins an earlier group when nothing between the two covers it, so the picture is the same.
//!
//! The items change only between the sort and the grouping, and go back right after: Bevy keeps them from one frame to the next.
//! Left out, with their own draw: large images, images with their own filter or smaller versions, camera views, HDR.
use crate::*;
use bevy::{
    core_pipeline::FullscreenShader,
    math::Affine2,
    platform::collections::HashSet,
    render::{
        Render, RenderApp, RenderSystems,
        render_asset::RenderAssets,
        render_phase::{DrawFunctionId, ViewSortedRenderPhases, sort_phase_system},
        render_resource::{
            BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState, ColorWrites, CommandEncoderDescriptor,
            Extent3d, FragmentState, LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, SamplerId,
            ShaderStages, StoreOp, TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages, TextureViewDescriptor,
            binding_types::texture_2d,
        },
        renderer::{RenderDevice, RenderQueue},
        sync_world::MainEntity,
        texture::{DefaultImageSampler, GpuImage},
    },
    shader::Shader,
    sprite_render::SpriteAssetEvents,
    ui_render::{ExtractedUiItem, ExtractedUiNode, ExtractedUiNodes, TransparentUi, ui_texture_slice_pipeline::{ExtractedUiTextureSlice, ExtractedUiTextureSlices}},
};

const SHADER: Handle<Shader> = bevy::asset::uuid_handle!("6f0d2a57-1c3e-4b86-9d41-e7a85b20c913");
/// The sheet, as an image of the render world.
const SHEET: AssetId<Image> = AssetId::Uuid { uuid: bevy::asset::uuid::Uuid::from_u128(0x2b91c6e4_70af_4d15_8e3a_54d0f7b8126c) };
/// Side of the sheet, in points: 4 MB, made only when a screen shows `FEW` different small images.
const SIDE: u32 = 1024;
/// Largest side of an image that goes to the sheet.
const SMALL: u32 = 256;
/// With fewer different images than this, the sheet would not pay for its memory.
const FEW: usize = 8;
/// How many groups an item looks back for one to join.
const BACK: usize = 48;

pub fn plugin(app: &mut App) {
    // `FORJA_UI_BATCH=0`: as Bevy does it, to compare.
    if std::env::var("FORJA_UI_BATCH").is_ok_and(|v| v == "0") { return; }
    if let Some(mut s) = app.world_mut().get_resource_mut::<Assets<Shader>>() { let _ = s.insert(SHADER.id(), Shader::from_wesl(include_str!("ui_batch.wesl"), "forja/ui_batch.wesl")); }
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    // Not among the systems of `Prepare`: those work at the same time and read the images, and would wait for this one.
    render.init_resource::<Sheet>().init_resource::<Moved>().add_systems(Render, (
        join.in_set(RenderSystems::PhaseSort).after(sort_phase_system::<TransparentUi>),
        copy.in_set(RenderSystems::PrepareResources).run_if(|s: Res<Sheet>| !s.fresh.is_empty()),
        give_back.in_set(RenderSystems::Cleanup),
    ));
}

#[derive(Resource, Default)]
struct Sheet { format: Option<TextureFormat>, pipeline: Option<(CachedRenderPipelineId, BindGroupLayoutDescriptor)>, places: HashMap<AssetId<Image>, URect>, room: Room, fresh: Vec<AssetId<Image>> }

/// Free room of the sheet: rows of the same height, and the places that images left.
#[derive(Default)]
struct Room { rows: Vec<Row>, left: Vec<URect> }
struct Row { y: u32, height: u32, x: u32 }
impl Room {
    /// Place for an image, without the edge around it.
    fn take(&mut self, size: UVec2) -> Option<URect> {
        if let Some(i) = self.left.iter().position(|r| r.size().cmpge(size).all()) {
            let r = self.left.swap_remove(i);
            return Some(URect { min: r.min, max: r.min + size });
        }
        let need = size + 2;
        // A row up to a quarter taller than the image serves; otherwise a new one.
        let fits = |r: &Row| r.height >= need.y && r.height <= need.y + need.y / 4 + 2 && r.x + need.x <= SIDE;
        let i = self.rows.iter().position(fits).or_else(|| {
            let y = self.rows.last().map_or(0, |r| r.y + r.height);
            (y + need.y <= SIDE && need.x <= SIDE).then(|| { self.rows.push(Row { y, height: need.y, x: 0 }); self.rows.len() - 1 })
        })?;
        let r = &mut self.rows[i];
        let min = UVec2::new(r.x + 1, r.y + 1);
        r.x += need.x;
        Some(URect { min, max: min + size })
    }
}

/// What the items of this frame were before going to the sheet.
#[derive(Resource, Default)]
struct Moved { nodes: Vec<(Entity, MainEntity, AssetId<Image>, Rect, Option<Vec2>)>, slices: Vec<(Entity, MainEntity, AssetId<Image>, Option<Rect>)> }

/// The image can be copied to the sheet and looks the same there.
fn fits(g: &GpuImage, plain: SamplerId, sheet: Option<TextureFormat>) -> bool {
    let d = &g.texture_descriptor;
    let kind = matches!(d.format.remove_srgb_suffix(), TextureFormat::Rgba8Unorm | TextureFormat::Bgra8Unorm) || (d.format.is_compressed() && !matches!(d.format, TextureFormat::Bc6hRgbFloat | TextureFormat::Bc6hRgbUfloat));
    kind && d.dimension == TextureDimension::D2 && d.size.depth_or_array_layers == 1 && d.mip_level_count == 1 && d.sample_count == 1
        && d.size.width.max(d.size.height) <= SMALL && g.sampler.id() == plain && g.texture_view_descriptor.is_none()
        && !d.usage.contains(TextureUsages::RENDER_ATTACHMENT) && sheet.is_none_or(|s| s.is_srgb() == d.format.is_srgb())
}

/// The same piece of the image, read from its place in the sheet: the size of the item stays, since Bevy takes it from the rectangle.
fn node_piece(rect: Rect, scaling: Option<Vec2>, image: Vec2, place: URect) -> Option<(Rect, Vec2)> {
    let size = rect.size();
    let whole = scaling.map_or(rect.max, |s| image * s);
    if size.cmple(Vec2::ZERO).any() || whole.cmple(Vec2::ZERO).any() { return None; }
    let side = SIDE as f32;
    let [a, b] = [rect.min, rect.max].map(|p| (place.min.as_vec2() + p / whole * image) / side);
    let whole = size / (b - a);
    let min = a * whole;
    Some((Rect { min, max: min + size }, whole / side))
}

fn slice_piece(atlas: Option<Rect>, image: Vec2, place: URect) -> Rect {
    let r = atlas.unwrap_or(Rect { min: Vec2::ZERO, max: image });
    let at = place.min.as_vec2();
    Rect { min: r.min + at, max: r.max + at }
}

fn area(t: &Affine2, at: Vec2, size: Vec2) -> Rect {
    let (c, h) = (t.transform_point2(at), (t.matrix2.x_axis.abs() * size.x + t.matrix2.y_axis.abs() * size.y) / 2.0);
    Rect { min: c - h, max: c + h }
}
fn node_area(n: &ExtractedUiNode) -> Rect {
    match &n.item {
        ExtractedUiItem::Node { rect, .. } => area(&n.transform, Vec2::ZERO, rect.size()),
        ExtractedUiItem::Glyphs { glyphs } => glyphs.iter().map(|g| area(&n.transform, g.translation, g.rect.size())).reduce(|a, b| Rect { min: a.min.min(b.min), max: a.max.max(b.max) }).unwrap_or(Rect { min: Vec2::ZERO, max: Vec2::ZERO }),
    }
}
fn slice_area(s: &ExtractedUiTextureSlice) -> Rect { area(&s.transform, Vec2::ZERO, s.rect.size()) }

/// An item as the grouping sees it. Without `look`, nothing is known about it: it stays alone and nothing passes over it.
#[derive(Clone, Copy)]
struct Piece { look: Option<(DrawFunctionId, CachedRenderPipelineId, AssetId<Image>)>, area: Rect }

fn over(a: &Rect, b: &Rect) -> bool { a.min.cmplt(b.max).all() && b.min.cmplt(a.max).all() }

/// New order of the items, from back to front. Items that cover each other keep theirs.
fn order(pieces: &[Piece]) -> Vec<usize> {
    struct Group { look: Option<(DrawFunctionId, CachedRenderPipelineId, AssetId<Image>)>, all: Rect, items: Vec<usize> }
    let plain = AssetId::<Image>::default();
    let mut groups: Vec<Group> = Vec::new();
    for (i, p) in pieces.iter().enumerate() {
        let mut home = None;
        if let Some((draw, pipe, image)) = p.look {
            for (g, group) in groups.iter().enumerate().rev().take(BACK) {
                let Some((d, l, im)) = group.look else { break };
                // An item without an image goes with any other: Bevy draws both with the image of the group.
                if d == draw && l == pipe && (im == image || im == plain || image == plain) { home = Some(g); }
                if over(&group.all, &p.area) && group.items.iter().any(|&o| over(&pieces[o].area, &p.area)) { break; }
            }
        }
        match home {
            Some(g) => {
                let g = &mut groups[g];
                if let (Some(l), Some(n)) = (&mut g.look, p.look) && l.2 == plain { l.2 = n.2; }
                g.all = Rect { min: g.all.min.min(p.area.min), max: g.all.max.max(p.area.max) };
                g.items.push(i);
            }
            None => groups.push(Group { look: p.look, all: p.area, items: vec![i] }),
        }
    }
    groups.into_iter().flat_map(|g| g.items).collect()
}

#[allow(clippy::too_many_arguments)]
fn join(mut phases: ResMut<ViewSortedRenderPhases<TransparentUi>>, mut nodes: ResMut<ExtractedUiNodes>, mut slices: ResMut<ExtractedUiTextureSlices>,
    images: Res<RenderAssets<GpuImage>>, mut sheet: ResMut<Sheet>, mut moved: ResMut<Moved>, events: Res<SpriteAssetEvents>, plain: Res<DefaultImageSampler>, mut seen: Local<HashSet<AssetId<Image>>>) {
    let sheet = &mut *sheet;
    for e in &events.images {
        if let AssetEvent::Modified { id } | AssetEvent::Removed { id } = e && let Some(p) = sheet.places.remove(id) { sheet.room.left.push(p); }
    }
    if phases.values().all(|p| p.items.is_empty()) { return; }
    sheet.fresh.clear();
    seen.clear();
    for phase in phases.values_mut() {
        if phase.items.len() < 2 { continue; }
        let mut pieces = Vec::with_capacity(phase.items.len());
        for item in phase.items.values() {
            let (e, m) = item.entity;
            let mut piece = Piece { look: None, area: Rect { min: Vec2::ZERO, max: Vec2::ZERO } };
            if let Some(n) = nodes.uinodes.get_mut(&m).and_then(|x| x.1.get_mut(&e)) {
                piece.area = node_area(n);
                if matches!(n.item, ExtractedUiItem::Node { .. }) { sheet.ask(n.image, &images, &plain, &mut seen); }
                if let (Some(place), ExtractedUiItem::Node { rect, atlas_scaling, .. }) = (sheet.places.get(&n.image), &mut n.item)
                    && let Some((r, s)) = node_piece(*rect, *atlas_scaling, place.size().as_vec2(), *place) {
                    moved.nodes.push((e, m, n.image, *rect, *atlas_scaling));
                    (n.image, *rect, *atlas_scaling) = (SHEET, r, Some(s));
                }
                piece.look = Some((item.draw_function, item.pipeline, n.image));
            } else if let Some(s) = slices.slices.get_mut(&m).and_then(|x| x.1.get_mut(&e)) {
                piece.area = slice_area(s);
                sheet.ask(s.image, &images, &plain, &mut seen);
                if let Some(place) = sheet.places.get(&s.image) {
                    moved.slices.push((e, m, s.image, s.atlas_rect));
                    (s.image, s.atlas_rect) = (SHEET, Some(slice_piece(s.atlas_rect, place.size().as_vec2(), *place)));
                }
                piece.look = Some((item.draw_function, item.pipeline, s.image));
            }
            pieces.push(piece);
        }
        let new = order(&pieces);
        if new.iter().enumerate().all(|(i, o)| i == *o) { continue; }
        let mut old: Vec<_> = phase.items.drain(..).map(Some).collect();
        phase.items.extend(new.into_iter().filter_map(|i| old[i].take()));
    }
}

impl Sheet {
    /// A small image that is not in the sheet yet goes to it in this frame, and the next one reads it from there.
    fn ask(&mut self, id: AssetId<Image>, images: &RenderAssets<GpuImage>, plain: &DefaultImageSampler, seen: &mut HashSet<AssetId<Image>>) {
        if id == AssetId::default() || self.places.contains_key(&id) || !seen.insert(id) { return; }
        if images.get(id).is_some_and(|g| fits(g, plain.id(), self.format)) { self.fresh.push(id); }
    }
}

/// Bevy keeps the items for the next frame: they get their own image back.
fn give_back(mut moved: ResMut<Moved>, mut nodes: ResMut<ExtractedUiNodes>, mut slices: ResMut<ExtractedUiTextureSlices>) {
    for (e, m, image, r, s) in moved.nodes.drain(..) {
        if let Some(n) = nodes.uinodes.get_mut(&m).and_then(|x| x.1.get_mut(&e)) {
            n.image = image;
            if let ExtractedUiItem::Node { rect, atlas_scaling, .. } = &mut n.item { (*rect, *atlas_scaling) = (r, s); }
        }
    }
    for (e, m, image, r) in moved.slices.drain(..) {
        if let Some(s) = slices.slices.get_mut(&m).and_then(|x| x.1.get_mut(&e)) { (s.image, s.atlas_rect) = (image, r); }
    }
}

/// Copies images to the sheet on the card. Until the shader is ready, they keep their own draws.
fn copy(mut sheet: ResMut<Sheet>, mut images: ResMut<RenderAssets<GpuImage>>, plain: Res<DefaultImageSampler>, cache: Res<PipelineCache>, fullscreen: Res<FullscreenShader>, device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    let sheet = &mut *sheet;
    let fresh = std::mem::take(&mut sheet.fresh);
    if sheet.format.is_none() && fresh.len() < FEW { return; }
    let Some(first) = images.get(fresh[0]) else { return };
    let format = *sheet.format.get_or_insert(if first.texture_descriptor.format.is_srgb() { TextureFormat::Rgba8UnormSrgb } else { TextureFormat::Rgba8Unorm });
    let (id, layout) = sheet.pipeline.get_or_insert_with(|| {
        let layout = BindGroupLayoutDescriptor::new("forja_ui_sheet_layout", &BindGroupLayoutEntries::single(ShaderStages::FRAGMENT, texture_2d(TextureSampleType::Float { filterable: false })));
        (cache.queue_render_pipeline(RenderPipelineDescriptor {
            label: Some("forja_ui_sheet".into()),
            layout: vec![layout.clone()],
            vertex: fullscreen.to_vertex_state(),
            fragment: Some(FragmentState { shader: SHADER, entry_point: Some("place".into()), targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })], ..default() }),
            ..default()
        }), layout)
    });
    let Some(pipeline) = cache.get_render_pipeline(*id) else { return };
    let new = images.get(SHEET).is_none();
    if new {
        let descriptor = TextureDescriptor {
            label: Some("forja_ui_sheet"), size: Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
            dimension: TextureDimension::D2, format, usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT, view_formats: &[][..],
        };
        let texture = device.create_texture(&descriptor);
        let texture_view = texture.create_view(&TextureViewDescriptor::default());
        images.insert(SHEET, GpuImage { texture, texture_view, sampler: (***plain).clone(), texture_descriptor: descriptor, texture_view_descriptor: None, had_data: false });
    }
    let Some(target) = images.get(SHEET) else { return };
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor { label: Some("forja_ui_sheet") });
    {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("forja_ui_sheet"),
            color_attachments: &[Some(RenderPassColorAttachment { view: &target.texture_view, depth_slice: None, resolve_target: None,
                ops: Operations { load: if new { LoadOp::Clear(Default::default()) } else { LoadOp::Load }, store: StoreOp::Store } })],
            depth_stencil_attachment: None, timestamp_writes: None, occlusion_query_set: None, multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        for id in &fresh {
            let Some(g) = images.get(*id).filter(|g| fits(g, plain.id(), Some(format))) else { continue };
            let Some(place) = sheet.room.take(g.size_2d()) else { continue };
            let (at, size) = ((place.min - 1).as_vec2(), (place.size() + 2).as_vec2());
            let group = device.create_bind_group("forja_ui_sheet", &cache.get_bind_group_layout(layout), &BindGroupEntries::single(&g.texture_view));
            pass.set_viewport(at.x, at.y, size.x, size.y, 0.0, 1.0);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
            sheet.places.insert(*id, place);
        }
    }
    queue.submit([encoder.finish()]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(image: u128, x: f32, y: f32, w: f32) -> Piece {
        let image = if image == 0 { AssetId::default() } else { AssetId::Uuid { uuid: bevy::asset::uuid::Uuid::from_u128(image) } };
        Piece { look: Some((DrawFunctionId(0), CachedRenderPipelineId::INVALID, image)), area: Rect { min: Vec2::new(x, y), max: Vec2::new(x + w, y + 10.0) } }
    }

    /// Four buttons, each a box with a text over it: two draws, and each text still comes after its box.
    #[test]
    fn boxes_go_together_and_texts_stay_over_them() {
        let p: Vec<Piece> = (0..4).flat_map(|i| [piece(7, i as f32 * 20.0, 0.0, 10.0), piece(8, i as f32 * 20.0 + 2.0, 2.0, 5.0)]).collect();
        assert_eq!(order(&p), [0, 2, 4, 6, 1, 3, 5, 7]);
    }

    /// A box that covers an earlier text cannot go under it, nor pass an item that nobody knows.
    #[test]
    fn what_covers_keeps_its_order() {
        assert_eq!(order(&[piece(7, 0.0, 0.0, 10.0), piece(8, 2.0, 0.0, 5.0), piece(7, 4.0, 0.0, 10.0)]), [0, 1, 2]);
        let wall = Piece { look: None, area: Rect { min: Vec2::ZERO, max: Vec2::ZERO } };
        assert_eq!(order(&[piece(7, 0.0, 0.0, 10.0), wall, piece(8, 50.0, 0.0, 5.0), piece(7, 90.0, 0.0, 10.0)]), [0, 1, 2, 3]);
    }

    /// In any mix, two items that cover each other never change places, and none is lost.
    #[test]
    fn no_pair_that_covers_changes_places() {
        let mut n = 12345u32;
        let mut next = |m: u32| { n = n.wrapping_mul(1103515245).wrapping_add(12345); (n >> 16) % m };
        for _ in 0..50 {
            let p: Vec<Piece> = (0..120).map(|_| piece(next(6) as u128, next(300) as f32, next(100) as f32, 5.0 + next(60) as f32)).collect();
            let o = order(&p);
            let mut at = vec![usize::MAX; p.len()];
            for (i, x) in o.iter().enumerate() { at[*x] = i; }
            assert!(!at.contains(&usize::MAX));
            for a in 0..p.len() { for b in a + 1..p.len() { if over(&p[a].area, &p[b].area) { assert!(at[a] < at[b], "{a} {b}"); } } }
        }
    }

    /// The item reads the same points of the image, and keeps its size on the screen.
    #[test]
    fn a_piece_reads_the_same_points() {
        let place = URect { min: UVec2::new(301, 517), max: UVec2::new(301 + 40, 517 + 20) };
        let image = Vec2::new(40.0, 20.0);
        for (rect, scaling) in [(Rect { min: Vec2::ZERO, max: Vec2::new(90.0, 33.0) }, None), (Rect { min: Vec2::new(20.0, 6.0), max: Vec2::new(60.0, 30.0) }, Some(Vec2::new(2.0, 3.0)))] {
            let (r, s) = node_piece(rect, scaling, image, place).unwrap();
            assert!((r.size() - rect.size()).abs().max_element() < 0.01);
            let whole = scaling.map_or(rect.max, |s| image * s);
            for (new, old) in [(r.min, rect.min), (r.max, rect.max)] {
                let point = new / (s * SIDE as f32) * SIDE as f32 - place.min.as_vec2();
                assert!((point - old / whole * image).abs().max_element() < 0.01, "{point}");
            }
        }
        assert_eq!(slice_piece(None, image, place), Rect { min: Vec2::new(301.0, 517.0), max: Vec2::new(341.0, 537.0) });
    }

    /// Images never share points, edge included, and a place that was left serves again.
    #[test]
    fn places_do_not_touch() {
        let mut room = Room::default();
        let sizes: Vec<UVec2> = (0..160).map(|i| UVec2::new(15 + i * 37 % 110, 15 + i * 53 % 90)).collect();
        let places: Vec<URect> = sizes.iter().filter_map(|s| room.take(*s)).collect();
        assert!(places.len() > 120, "{}", places.len());
        for (i, a) in places.iter().enumerate() {
            assert!(a.min.cmpge(UVec2::ONE).all() && a.max.cmplt(UVec2::splat(SIDE)).all());
            for b in &places[i + 1..] { assert!(a.max.x + 2 <= b.min.x || b.max.x + 2 <= a.min.x || a.max.y + 2 <= b.min.y || b.max.y + 2 <= a.min.y); }
        }
        room.left.push(places[0]);
        assert_eq!(room.take(places[0].size()).unwrap().min, places[0].min);
    }
}
