//! Who cuts what the camera sees in boxes, so that each pixel only counts the lamps near it.
//!
//! Bevy makes up to 4096 boxes per camera and leaves the work to the video card, with five small passes in every frame, also in a
//! scene with no lamp at all. It pays from dozens of lamps on: before that, giving the orders takes longer than the work. Here:
//!
//! - nothing to put in the boxes: one box for the whole picture;
//! - few lamps (and reflection areas): the processor makes the boxes, and fewer of them;
//! - many: the video card, as before, where it can (Android and the browser always use the processor).
//!
//! The picture is the same: a pixel counts a lamp only where its light gets to, and no box loses one that gets there.
//! `FORJA_X_LAMP_GRID=card` goes back to Bevy's way, only to measure the difference.

use bevy::camera::visibility::VisibilitySystems;
use bevy::light::cluster::{ClusterConfig, ClusterZConfig, ClusterableObjects, Clusters, GlobalClusterGpuSettings, GlobalClusterSettings};
use bevy::light::{ClusteredDecal, LightProbe, RectLight, SimulationLightSystems};
use bevy::prelude::*;

/// From how many lamps on the video card does it, and up to how many the processor takes it back.
const MANY: usize = 24;
const FEW: usize = 16;

pub fn plugin(app: &mut App) {
    if std::env::var("FORJA_X_LAMP_GRID").is_ok_and(|v| v == "card") { return; }
    app.add_systems(PostUpdate, choose.after(VisibilitySystems::CheckVisibility).before(SimulationLightSystems::AssignLightsToClusters));
}

type Lamps = Or<(With<PointLight>, With<SpotLight>, With<RectLight>, With<LightProbe>, With<ClusteredDecal>)>;

/// The boxes for this many lamps.
fn boxes(lamps: usize) -> ClusterConfig {
    match lamps {
        0 => ClusterConfig::Single,
        1..MANY => ClusterConfig::FixedZ { total: 1024, z_slices: 16, z_config: ClusterZConfig::default(), dynamic_resizing: true },
        _ => ClusterConfig::default(),
    }
}
/// Two that make the same boxes.
fn same(a: &ClusterConfig, b: &ClusterConfig) -> bool {
    match (a, b) {
        (ClusterConfig::FixedZ { total: a, .. }, ClusterConfig::FixedZ { total: b, .. }) => a == b,
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

/// `card`: what Bevy found out about the video card when the game opened.
fn choose(mut cmd: Commands, lamps: Query<&ViewVisibility, Lamps>, settings: Option<ResMut<GlobalClusterSettings>>, mut card: Local<Option<GlobalClusterGpuSettings>>,
    mut views: Query<(Entity, &mut Clusters, Option<&mut ClusterConfig>)>) {
    let Some(mut settings) = settings else { return };
    let n = lamps.iter().filter(|v| v.get()).count();
    if let Some(c) = settings.gpu_clustering { *card = Some(c); }
    let by_card = settings.gpu_clustering.is_some();
    let want = card.is_some() && n >= if by_card { FEW + 1 } else { MANY };
    if want != by_card { settings.gpu_clustering = if want { *card } else { None }; }
    for (e, mut clusters, config) in &mut views {
        // Bevy only takes the list back from the card for a camera that draws: the others would complain in every frame.
        if !want && matches!(clusters.clusterable_objects, ClusterableObjects::Gpu) { clusters.clusterable_objects = ClusterableObjects::Cpu(vec![]); }
        let new = if want { ClusterConfig::default() } else { boxes(n) };
        match config {
            Some(mut c) => if !same(&c, &new) { *c = new; },
            None => { cmd.entity(e).try_insert(new); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(card: bool) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(PostUpdate, choose);
        app.insert_resource(GlobalClusterSettings {
            supports_storage_buffers: true, clustered_decals_are_usable: false, max_uniform_buffer_clusterable_objects: 204, view_cluster_bindings_max_indices: 16384,
            gpu_clustering: card.then_some(GlobalClusterGpuSettings { initial_z_slice_list_capacity: 1024, initial_index_list_capacity: 1024 }),
        });
        let camera = app.world_mut().spawn(Clusters { clusterable_objects: if card { ClusterableObjects::Gpu } else { ClusterableObjects::Cpu(vec![]) }, ..default() }).id();
        (app, camera)
    }
    /// Puts lamps until there are `n` that show, and says who makes the boxes and how many there are at most.
    fn with(app: &mut App, camera: Entity, n: usize) -> (bool, u32) {
        let w = app.world_mut();
        let mut all: Vec<Entity> = w.query_filtered::<Entity, With<PointLight>>().iter(w).collect();
        while all.len() < n { all.push(w.spawn((PointLight::default(), ViewVisibility::VISIBLE)).id()); }
        for e in all.drain(n..) { w.despawn(e); }
        // One that does not show does not count.
        w.spawn((SpotLight::default(), ViewVisibility::HIDDEN));
        app.update();
        let w = app.world();
        let by_card = w.resource::<GlobalClusterSettings>().gpu_clustering.is_some();
        let clusters = w.get::<Clusters>(camera).unwrap();
        if !by_card { assert!(matches!(clusters.clusterable_objects, ClusterableObjects::Cpu(_)), "the processor needs its own list"); }
        (by_card, match w.get::<ClusterConfig>(camera).unwrap() { ClusterConfig::Single => 1, ClusterConfig::FixedZ { total, .. } => *total, _ => 0 })
    }

    #[test]
    fn few_lamps_are_for_the_processor() {
        let (mut app, c) = world(true);
        let got: Vec<_> = [0, 1, 16, 23, 24, 100, 17, 16, 23, 0].into_iter().map(|n| with(&mut app, c, n)).collect();
        assert_eq!(got, [(false, 1), (false, 1024), (false, 1024), (false, 1024), (true, 4096), (true, 4096), (true, 4096), (false, 1024), (false, 1024), (false, 1)]);
    }
    #[test]
    fn without_the_card_it_is_always_the_processor() {
        let (mut app, c) = world(false);
        assert_eq!([0, 5, 60].map(|n| with(&mut app, c, n)), [(false, 1), (false, 1024), (false, 4096)]);
        // A game without a video card at all has no boxes to make.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(PostUpdate, choose);
        app.world_mut().spawn(PointLight::default());
        app.update();
    }
}
