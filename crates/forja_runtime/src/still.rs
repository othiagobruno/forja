//! A screen that did not change costs almost nothing.
//!
//! In every frame Bevy UI goes through every item of every open screen: its size and place (layout), who is in front of whom
//! (stack) and which one is under the pointer (focus). Here the first two run only in a frame where something that they read
//! changed. The last one runs only when an item asks for its answer: the touches of the engine have a way of their own (`input.rs`).
use crate::*;
use bevy::{
    ecs::lifecycle::RemovedComponents,
    text::{EmSize, RemSize},
    ui::{ComputedStackIndex, ComputedUiRenderTargetInfo, ContentSize, FixedNode, IgnoreScroll, LayoutConfig, RelativeCursorPosition, ScrollPosition, UiSystems},
};

#[allow(deprecated)] // `Interaction` goes away in the next Bevy; until then a game piece may use it
pub fn plugin(app: &mut App) {
    app.configure_sets(PreUpdate, UiSystems::Focus.run_if(any_with_component::<Interaction>.or_else(any_with_component::<RelativeCursorPosition>)))
        .configure_sets(PostUpdate, (UiSystems::Layout.run_if(sizes_changed), UiSystems::Stack.run_if(order_changed)));
}

/// An item came, went, or changed parent.
type Tree = Or<(Added<Node>, Changed<Children>, Changed<ChildOf>)>;
/// What tells the size of an item.
type Size = Or<(Changed<Node>, Changed<ContentSize>, Changed<EmSize>, Changed<ComputedUiRenderTargetInfo>, Changed<LayoutConfig>, Changed<Outline>, Added<FixedNode>)>;
/// What moves an item without a change of its size.
type Moved = Or<(Changed<UiTransform>, Changed<ScrollPosition>, Changed<IgnoreScroll>)>;

/// Everything that `ui_layout_system` reads.
#[allow(clippy::type_complexity)] // a system of Bevy
fn sizes_changed(items: Query<(), (With<Node>, Or<(Tree, Size, Moved)>)>, nodes: Query<(), With<Node>>, rem: Option<Res<RemSize>>, mut tree: TreeLost,
    mut lost: (RemovedComponents<FixedNode>, RemovedComponents<LayoutConfig>, RemovedComponents<Outline>, RemovedComponents<ScrollPosition>, RemovedComponents<IgnoreScroll>)) -> bool {
    // Each one reads its whole list, or what is left of it would count again in the next frame
    let lost = lost.0.read().count() + lost.1.read().count() + lost.2.read().count() + lost.3.read().count() + lost.4.read().count();
    tree.any(&nodes) | (lost > 0) | rem.is_some_and(|r| r.is_changed()) | !items.is_empty()
}
/// Everything that `ui_stack_system` reads.
#[allow(clippy::type_complexity)] // a system of Bevy
fn order_changed(items: Query<(), (With<Node>, Or<(Tree, Changed<ZIndex>, Changed<GlobalZIndex>, Added<ComputedStackIndex>)>)>, nodes: Query<(), With<Node>>,
    mut tree: TreeLost, mut lost: (RemovedComponents<ZIndex>, RemovedComponents<GlobalZIndex>)) -> bool {
    let lost = lost.0.read().count() + lost.1.read().count();
    tree.any(&nodes) | (lost > 0) | !items.is_empty()
}

/// Items that left a screen. The same lists carry every object of the scene: only who is (or was) an item counts.
#[derive(bevy::ecs::system::SystemParam)]
struct TreeLost<'w, 's> { nodes: RemovedComponents<'w, 's, Node>, children: RemovedComponents<'w, 's, Children>, parent: RemovedComponents<'w, 's, ChildOf> }
impl TreeLost<'_, '_> {
    fn any(&mut self, items: &Query<(), With<Node>>) -> bool {
        (self.nodes.read().count() > 0) | (self.children.read().filter(|e| items.contains(*e)).count() > 0) | (self.parent.read().filter(|e| items.contains(*e)).count() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        camera::{ComputedCameraValues, RenderTargetInfo},
        ui::{CalculatedClip, ComputedNode, UiGlobalTransform, UiStack},
    };

    #[derive(Resource, Default)]
    struct Ran { layout: usize, stack: usize }
    #[derive(Component)]
    struct Away(Node);

    /// Bevy UI without a window and without the card.
    fn app(rest: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin, bevy::input::InputPlugin, bevy::input_focus::InputFocusPlugin, bevy::image::ImagePlugin::default(), bevy::image::TextureAtlasPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin))
            .init_resource::<Ran>()
            .add_systems(PostUpdate, ((|mut r: ResMut<Ran>| r.layout += 1).in_set(UiSystems::Layout), (|mut r: ResMut<Ran>| r.stack += 1).in_set(UiSystems::Stack)));
        if rest { plugin(&mut app); }
        app.world_mut().spawn((Camera2d, Camera { computed: target(800, 600), ..default() }));
        app
    }
    fn target(w: u32, h: u32) -> ComputedCameraValues {
        ComputedCameraValues { target_info: Some(RenderTargetInfo { physical_size: UVec2::new(w, h), scale_factor: 1.0 }), ..default() }
    }
    fn seen(w: &mut World) -> Vec<(Entity, ComputedNode, UiGlobalTransform, u32, Option<CalculatedClip>)> {
        let mut all: Vec<_> = w.query::<(Entity, &ComputedNode, &UiGlobalTransform, &ComputedStackIndex, Option<&CalculatedClip>)>().iter(w).map(|(e, n, t, i, c)| (e, *n, *t, i.0, c.cloned())).collect();
        all.sort_by_key(|x| x.0);
        all
    }
    /// One change in the screens. The same number gives the same change in both apps.
    fn change(w: &mut World, seed: &mut u32) -> &'static str {
        let mut dice = |n: usize| { *seed ^= *seed << 13; *seed ^= *seed >> 17; *seed ^= *seed << 5; *seed as usize % n };
        let mut items: Vec<Entity> = w.query_filtered::<Entity, With<Node>>().iter(w).collect();
        items.sort();
        let kind = dice(24);
        if items.len() < 4 || kind < 3 {
            let size = [10.0 + dice(200) as f32, 10.0 + dice(90) as f32];
            let node = Node { width: px(size[0]), height: if dice(3) == 0 { Val::Auto } else { px(size[1]) }, overflow: if dice(4) == 0 { Overflow::scroll_y() } else { default() }, ..default() };
            let e = w.spawn(node).id();
            if dice(2) == 0 { w.entity_mut(e).insert(Text::new("some words")); }
            if items.len() > 2 && dice(4) > 0 { let up = items[dice(items.len())]; w.entity_mut(e).insert(ChildOf(up)); }
            return "a new item";
        }
        let e = items[dice(items.len())];
        let n = dice(200) as f32;
        match kind {
            3 => { w.entity_mut(e).despawn(); "an item left" }
            4 => { w.get_mut::<Node>(e).unwrap().width = px(10.0 + n); "size" }
            5 => { w.get_mut::<UiTransform>(e).unwrap().translation = Val2::px(n, 5.0); "place" }
            6 => { w.get_mut::<ZIndex>(e).unwrap().0 = n as i32 - 100; "order" }
            7 => { w.entity_mut(e).insert(GlobalZIndex(n as i32 - 100)); "order over all" }
            8 => { w.entity_mut(e).remove::<GlobalZIndex>(); "no order over all" }
            9 => {
                let up = items[dice(items.len())];
                let mut above = Some(up);
                while let Some(x) = above { if x == e { return "nothing"; } above = w.get::<ChildOf>(x).map(|c| c.parent()); }
                w.entity_mut(e).insert(ChildOf(up)); "another parent"
            }
            10 => { w.entity_mut(e).remove::<ChildOf>(); "no parent" }
            11 => { let node = w.entity_mut(e).take::<Node>().unwrap(); w.entity_mut(e).insert(Away(node)); "put away" }
            12 => {
                let mut away: Vec<Entity> = w.query_filtered::<Entity, With<Away>>().iter(w).collect();
                away.sort();
                let Some(e) = away.first().copied() else { return "nothing" };
                let Away(node) = w.entity_mut(e).take::<Away>().unwrap();
                w.entity_mut(e).insert(node); "back"
            }
            13 => { if let Some(mut t) = w.get_mut::<Text>(e) { t.0 = format!("{n} points"); } "text" }
            14 => { if let Some(mut f) = w.get_mut::<TextFont>(e) { f.font_size = FontSize::Px(8.0 + n / 10.0); } "letter size" }
            15 => { w.entity_mut(e).insert(Outline::new(px(n / 50.0), px(1), Color::WHITE)); "outline" }
            16 => { w.entity_mut(e).remove::<Outline>(); "no outline" }
            17 => { w.get_mut::<ScrollPosition>(e).unwrap().0.y = n; "scroll" }
            18 => { w.query::<&mut Camera>().single_mut(w).unwrap().computed = target(700 + n as u32, 600); "screen" }
            19 => { w.resource_mut::<UiScale>().0 = 1.0 + n / 200.0; "scale of everything" }
            20 => { w.entity_mut(e).insert(FixedNode); "fixed" }
            21 => { w.entity_mut(e).remove::<FixedNode>(); "not fixed" }
            22 => { w.get_mut::<Node>(e).unwrap().display = if dice(2) == 0 { Display::None } else { Display::Flex }; "closed or open" }
            _ => { w.entity_mut(e).insert(LayoutConfig { use_rounding: dice(2) == 0 }); "rounding" }
        }
    }

    /// Two apps with the same changes, one that always goes through everything: after each frame, the same screens.
    #[test]
    fn screens_at_rest_are_the_same_screens() {
        let (mut all, mut rest) = (app(false), app(true));
        let (mut a, mut b) = (77u32, 77u32);
        let mut last = vec![];
        for frame in 0..1500 {
            if frame % 3 != 2 {
                let done = change(all.world_mut(), &mut a);
                assert_eq!(change(rest.world_mut(), &mut b), done);
                last.push(done);
            }
            all.update();
            rest.update();
            assert_eq!(seen(all.world_mut()), seen(rest.world_mut()), "frame {frame}, after {:?}", &last[last.len().saturating_sub(3)..]);
            assert_eq!(all.world().resource::<UiStack>().uinodes, rest.world().resource::<UiStack>().uinodes, "frame {frame}");
        }
        let (all, rest) = (all.world().resource::<Ran>(), rest.world().resource::<Ran>());
        assert_eq!((all.layout, all.stack), (1500, 1500));
        assert!(rest.layout < 1100 && rest.stack < 700, "{} {}", rest.layout, rest.stack);
    }

    /// Nothing changed: nothing runs. Objects of the scene that leave do not count.
    #[test]
    fn a_screen_at_rest_does_not_run() {
        let mut app = app(true);
        let panel = app.world_mut().spawn(Node { width: px(100), height: px(100), ..default() }).id();
        app.world_mut().spawn((Text::new("words"), ChildOf(panel)));
        for _ in 0..5 { app.update(); }
        let ran = |app: &App| { let r = app.world().resource::<Ran>(); (r.layout, r.stack) };
        let before = ran(&app);
        for _ in 0..5 {
            let thing = app.world_mut().spawn(Transform::default()).with_child(Transform::default()).id();
            app.update();
            app.world_mut().entity_mut(thing).despawn();
            app.update();
        }
        assert_eq!(ran(&app), before);
        app.world_mut().get_mut::<Node>(panel).unwrap().width = px(50);
        app.update();
        assert_eq!(ran(&app), (before.0 + 1, before.1), "a size is not an order");
    }
}
