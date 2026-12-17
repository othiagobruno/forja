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
fn apply(mut s: ResMut<Sharp>, mut images: ResMut<Assets<Image>>, server: Res<AssetServer>) {
    if s.0.is_empty() { return; }
    s.0.retain(|h| match images.get_mut(h) {
        Some(mut i) => { i.sampler = ImageSampler::nearest(); false }
        None => !server.load_state(h.id()).is_failed(),
    });
}
