//! 2D: pixels nitidos.
use crate::*;
use bevy::image::ImageSampler;

/// Imagens pedidas com pixel_art que ainda nao terminaram de carregar.
#[derive(Resource, Default)]
struct Sharp(Vec<Handle<Image>>);

pub fn plugin(app: &mut App) { app.init_resource::<Sharp>().add_systems(Update, apply); }
pub fn sharpen(world: &mut World, path: &str) {
    let h = world.resource::<AssetServer>().load::<Image>(path.to_string());
    if let Some(mut s) = world.get_resource_mut::<Sharp>() { s.0.push(h); }
}
fn apply(mut s: ResMut<Sharp>, mut images: ResMut<Assets<Image>>, mut mats: ResMut<Assets<StandardMaterial>>, server: Res<AssetServer>) {
    if s.0.is_empty() { return; }
    s.0.retain(|h| match images.get_mut(h) {
        Some(mut i) => {
            i.sampler = ImageSampler::nearest();
            // O material guarda a textura antiga na placa de video ate ser tocado.
            let users: Vec<_> = mats.iter().filter(|(_, m)| m.base_color_texture.as_ref() == Some(h)).map(|(id, _)| id).collect();
            for id in users { if let Some(mut m) = mats.get_mut(id) { m.base_color_texture = Some(h.clone()); } }
            false
        }
        None => !server.load_state(h.id()).is_failed(),
    });
}
