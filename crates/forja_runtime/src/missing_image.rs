//! A texture that did not load (an image next to a model that is not in the project): the materials that use it
//! drop it and draw with their color. Before, the model stayed invisible, because its material waited for the image.
//! Nothing runs while no image has failed.
use bevy::{asset::AssetLoadFailedEvent, prelude::*};
use std::collections::HashSet;

#[derive(Resource, Default)]
struct Failed { images: HashSet<AssetId<Image>>, seen: usize }

pub fn plugin(app: &mut App) {
    app.init_resource::<Failed>().add_systems(Update, (note, drop_failed.run_if(|f: Res<Failed>| !f.images.is_empty())).chain());
}

fn note(mut ev: MessageReader<AssetLoadFailedEvent<Image>>, mut f: ResMut<Failed>) {
    for e in ev.read() { f.images.insert(e.id); }
}

/// Every texture slot of the material.
fn slots(m: &mut StandardMaterial) -> [&mut Option<Handle<Image>>; 6] {
    [&mut m.base_color_texture, &mut m.emissive_texture, &mut m.metallic_roughness_texture, &mut m.normal_map_texture, &mut m.occlusion_texture, &mut m.depth_map]
}

/// A new failed image: all materials are looked at once. After that, only the materials that appear.
fn drop_failed(mut f: ResMut<Failed>, mut mats: ResMut<Assets<StandardMaterial>>, mut ev: MessageReader<AssetEvent<StandardMaterial>>) {
    let all = f.images.len() != f.seen;
    f.seen = f.images.len();
    let added: Vec<AssetId<StandardMaterial>> = ev.read().filter_map(|e| match e { AssetEvent::Added { id } | AssetEvent::Modified { id } => Some(*id), _ => None }).collect();
    let uses = |m: &StandardMaterial| [&m.base_color_texture, &m.emissive_texture, &m.metallic_roughness_texture, &m.normal_map_texture, &m.occlusion_texture, &m.depth_map]
        .iter().any(|s| s.as_ref().is_some_and(|h| f.images.contains(&h.id())));
    let bad: Vec<AssetId<StandardMaterial>> = if all { mats.iter().filter(|(_, m)| uses(m)).map(|(id, _)| id).collect() }
        else { added.into_iter().filter(|id| mats.get(*id).is_some_and(uses)).collect() };
    for id in bad {
        let Some(mut m) = mats.get_mut(id) else { continue };
        for s in slots(&mut *m) { if s.as_ref().is_some_and(|h| f.images.contains(&h.id())) { *s = None; } }
    }
}
