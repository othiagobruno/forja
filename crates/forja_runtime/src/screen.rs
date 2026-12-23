//! Telas do jogo: imagem em 9 fatias, painel, lista com rolagem, campo de texto, abas, grupos que se escondem
//! com os filhos e animacao de itens no tempo real (anda com o jogo em pausa). Texto, botao, joystick e barra
//! moram em fx.rs; todos usam o mesmo layout (fx::layout) e o mesmo toque (input.rs pega o que esta por cima).
//!
//! Custo: parado, quase nada (`still.rs`). A lista monta so as linhas visiveis e so troca as que entram e saem.
use crate::{core::*, fx::{self, OwnedBy, UiBox}, input::{Input, Phase}, *};
use bevy::color::Alpha as _;
use bevy::input::{ButtonState, keyboard::{Key, KeyboardInput}};
use bevy::sprite::{BorderRect, TextureSlicer};
use bevy::ui::{ComputedNode, ComputedStackIndex, UiGlobalTransform, UiSystems, widget::NodeImageMode};
use std::collections::BTreeMap;

/// Area de dentro de um panel, image ou linha de lista: os filhos de tela contam o anchor a partir dela. Em pontos.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct Inner { pub size: [f32; 2], pub pad: f32 }
/// Cantos redondos em pontos (o layout multiplica pelo tamanho da tela).
#[derive(Component)]
pub(crate) struct Round(pub f32);
/// Corta o que esta dentro ao retangulo dele (panel.clip e lista): o desenho e o toque.
#[derive(Component)]
pub(crate) struct Clip;
/// 9 fatias: pontos de tela por pixel da imagem nos cantos.
#[derive(Component)]
pub(crate) struct Slice(pub f32);

/// O que um toque acha num item de tela.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Hit {
    /// Botao ou joystick: a acao dele.
    Action(String),
    /// Painel que segura o toque.
    Block,
    List(Entity),
    /// Linha de lista: a lista, o numero do item e a acao do botao tocado dentro dela.
    Row(Entity, usize, Option<String>),
    Field(Entity),
    Tab(Entity, usize),
}
/// Item que responde ao toque; o numero e uma margem a mais, em pontos (o joystick pega um pouco fora).
#[derive(Component, Clone)]
pub(crate) struct Touchable(pub Hit, pub f32);

/// Onde cada item tocavel esta na tela (pixels logicos), lido do layout do quadro anterior.
#[derive(Resource, Default)]
pub struct Hits { pub(crate) ready: bool, list: Vec<(Rect, u32, Hit, Option<Tilt>)>,
    /// Joysticks that show: action, middle and radius of the drawing
    sticks: Vec<(String, Vec2, f32)> }
/// Item girado: o dedo volta para o espaco do item (pontos, centro em 0) e confere a caixa de verdade, nao a de fora.
#[derive(Clone, Copy)]
struct Tilt { back: bevy::math::Affine2, half: Vec2 }
impl Hits {
    /// O item de cima neste ponto.
    pub(crate) fn pick(&self, p: Vec2) -> Option<&Hit> {
        self.list.iter().filter(|(r, _, _, t)| r.contains(p) && t.is_none_or(|t| t.back.transform_point2(p).abs().cmple(t.half).all()))
            .max_by_key(|(_, s, ..)| *s).map(|(_, _, h, _)| h)
    }
    /// Middle and radius of the joystick with this action, as it is drawn.
    pub(crate) fn stick(&self, action: &str) -> Option<(Vec2, f32)> { self.sticks.iter().find(|(a, ..)| a == action).map(|(_, c, r)| (*c, *r)) }
}

#[derive(Component)]
pub(crate) struct ListView {
    def: core::List, data: Option<Vec<serde_json::Value>>, scroll: f32, vel: f32, held: bool,
    /// Linhas visiveis por item, e as guardadas (escondidas) para a proxima que entrar.
    rows: BTreeMap<usize, Entity>, spare: Vec<Entity>, track: Entity, thumb: Option<Entity>,
    dirty: bool, tapped: Option<usize>,
    /// Rolagem e quantidade da ultima montagem: igual = nada a fazer neste quadro.
    shown: Option<(f32, usize)>,
}
impl ListView {
    fn count(&self, edit: bool) -> usize { self.data.as_ref().map_or(if edit { 3 } else { 0 }, Vec::len) }
    /// Eixo que rola: 1 = para baixo, 0 = para o lado.
    fn axis(&self) -> usize { if self.def.direction == core::ListDirection::Horizontal { 0 } else { 1 } }
}
/// Texto do molde com "{campo}": a linha reaproveitada troca so isto.
#[derive(Component)]
struct Bind(String);
/// Caminho de imagem do molde com "{campo}".
#[derive(Component)]
pub(crate) struct PathBind(pub String);
/// Alca da barra de rolagem da lista (list.scrollbar).
#[derive(Component)]
pub(crate) struct Thumb;
#[derive(Component)]
pub(crate) struct Field { def: core::TextField, text: String, label: Entity, done: bool }
#[derive(Component)]
pub(crate) struct TabRow { def: core::Tabs, open: usize, heads: Vec<Entity>, shown: Option<usize> }
/// Campo de texto com o teclado.
#[derive(Resource, Default)]
pub(crate) struct Focus(pub Option<Entity>);

/// Transparencia do item e de tudo dentro dele (ui_to com alpha).
#[derive(Component)]
pub(crate) struct Alpha(pub f32);
/// Alfa de cada cor do no por si so (todo no de tela tem fundo, mesmo transparente), e o que o `fade_to` e o `ui_to` pedem por cima.
#[derive(Component, Clone, Copy)]
pub(crate) struct BaseAlpha { bg: f32, text: Option<f32>, image: Option<f32>, shadow: Option<f32>, pub fade: f32, pub ui: f32 }
/// Animacao de item de tela (ui_to), no tempo real.
#[derive(Component)]
pub(crate) struct Anim { to: Look, from: Option<Look>, secs: f32, curve: tween::Curve, t: f32, id: String }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look { pub offset: Option<Vec2>, pub alpha: Option<f32>, pub scale: Option<f32>, pub size: Option<Vec2>, pub rotation: Option<f32> }
/// Giro do item de tela, em graus em volta do centro: positivo = anti-horario, como o Unity.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) struct Turn(pub f32);
/// panel ou image que estica ate as bordas do pai ou da tela (`stretch`); o layout (fx.rs) faz a conta.
#[derive(Component, Clone, Copy)]
pub(crate) struct Spread(pub core::Stretch);
/// Escala do item de tela (ui_to com scale), em volta do centro.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) struct Zoom(pub f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<Hits>().init_resource::<Focus>()
        // After the scripts, which also run in this group while the world is stopped, and before the layout: what a script makes, shows or
        // hides in this frame is in its place in this same frame.
        .add_systems(Update, ((nest, hide).chain().after(script::run).before(fx::layout), (touch, typing, soft_keyboard.run_if(resource_changed::<Focus>), lift_for_keyboard, lists.run_if(lists_moved), fields, tabs, animate.run_if(any_with_component::<Anim>), fade.run_if(alpha_changed)).chain()))
        .add_systems(FixedUpdate, forget.after(script::run))
        // Pausa do mundo (set_time_scale(0)): fisica, animacoes e passos fixos param, mas as telas e os scripts
        // seguem, uma vez por quadro e com dt 0, para a tela de pausa responder.
        .add_systems(Update, (script::snapshot, script::run, forget).chain().after(tabs).run_if(running).run_if(world_paused))
        .add_systems(PostUpdate, pose.run_if(posed).before(UiSystems::Layout))
        .add_systems(PostUpdate, collect.after(UiSystems::Layout).after(UiSystems::Stack).after(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate));
}

/// Algum item de tela girado ou com escala do ui_to.
#[allow(clippy::type_complexity)] // sistema do Bevy
fn posed(q: Query<(), Or<(With<Turn>, With<Zoom>)>>) -> bool { !q.is_empty() }
fn world_paused(t: Res<Time<Virtual>>) -> bool { t.relative_speed() == 0.0 }
fn alpha_changed(q: Query<(), Changed<Alpha>>) -> bool { !q.is_empty() }
/// A lista so remonta quando rolou, mudou de itens ou a tela mudou de tamanho.
fn lists_moved(q: Query<&ListView>, screen: Res<Screen>, edit: Option<Res<EditMode>>) -> bool {
    screen.is_changed() || q.iter().any(|l| l.dirty || l.vel != 0.0 || l.shown != Some((l.scroll, l.count(edit.is_some()))))
}

fn abs() -> Node { Node { position_type: PositionType::Absolute, ..default() } }
fn full() -> Node { Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..abs() } }
/// Filho de tela que ocupa o pai todo: onde os filhos de um painel ou imagem moram.
fn inner(world: &mut World, n: Entity, size: [f32; 2], pad: f32) { world.spawn((full(), Inner { size, pad }, ChildOf(n))); }

/// Nos de tela dos componentes novos (o fx::nodes chama). Devolve os de cima em `out`.
pub(crate) fn nodes(world: &mut World, c: &Components, out: &mut Vec<Entity>) {
    if let Some(i) = &c.image {
        let gamma = world.contains_resource::<crate::ui_blend::UiGamma>();
        let image = if i.path.is_empty() || i.path.contains('{') { Handle::default() } else { crate::ui_blend::load(world.resource::<AssetServer>(), i.path.clone(), gamma) };
        let image_mode = match i.slice {
            // O layout acerta max_corner_scale pelo tamanho da tela (Slice): canto = pixels x slice_scale x k.
            Some([t, r, b, l]) => NodeImageMode::Sliced(TextureSlicer { border: BorderRect { min_inset: Vec2::new(l, t), max_inset: Vec2::new(r, b) }, max_corner_scale: i.slice_scale, ..default() }),
            None => NodeImageMode::Stretch,
        };
        let n = world.spawn((abs(), ImageNode { image, color: spawn::color(&i.color), image_mode, ..default() }, UiBox(i.anchor, i.offset, i.size))).id();
        if i.slice.is_some() { world.entity_mut(n).insert(Slice(i.slice_scale)); }
        if i.path.contains('{') { world.entity_mut(n).insert(PathBind(i.path.clone())); }
        if let Some(st) = &i.style { world.entity_mut(n).insert(crate::style::Styled::new(st)); }
        inner(world, n, i.size, 0.0);
        if i.rotation != 0.0 { world.entity_mut(n).insert(Turn(i.rotation)); }
        if let Some(s) = i.stretch { world.entity_mut(n).insert(Spread(s)); }
        out.push(n);
    }
    if let Some(p) = &c.panel {
        let n = world.spawn((abs(), BackgroundColor(spawn::color(&p.color)), UiBox(p.anchor, p.offset, p.size), Round(p.radius))).id();
        if p.block { world.entity_mut(n).insert(Touchable(Hit::Block, 0.0)); }
        if p.layer != 0 { world.entity_mut(n).insert(GlobalZIndex(p.layer)); }
        if p.clip { world.entity_mut(n).insert((Node { overflow: Overflow::clip(), ..abs() }, Clip)); }
        if let Some(st) = &p.style { world.entity_mut(n).insert(crate::style::Styled::new(st)); }
        inner(world, n, p.size, p.padding);
        if p.rotation != 0.0 { world.entity_mut(n).insert(Turn(p.rotation)); }
        if let Some(s) = p.stretch { world.entity_mut(n).insert(Spread(s)); }
        out.push(n);
    }
    if let Some(l) = &c.list {
        let track = world.spawn(full()).id();
        let n = world.spawn((Node { overflow: Overflow::clip(), ..abs() }, BackgroundColor(spawn::color(&l.color)), UiBox(l.anchor, l.offset, l.size), Clip)).add_child(track).id();
        if let Some(st) = &l.style { world.entity_mut(n).insert(crate::style::Styled::new(st)); }
        let thumb = l.scrollbar.then(|| world.spawn((Node { position_type: PositionType::Absolute, border_radius: BorderRadius::all(px(3)), display: Display::None, ..default() },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.45)), Thumb, ChildOf(n))).id());
        world.entity_mut(n).insert((Touchable(Hit::List(n), 0.0), ListView { def: l.clone(), data: None, scroll: 0.0, vel: 0.0, held: false, rows: default(), spare: vec![], track, thumb, dirty: false, tapped: None, shown: None }));
        out.push(n);
    }
    if let Some(f) = &c.text_field {
        let label = world.spawn((bevy::prelude::Text::new(""), TextColor(spawn::color(&f.text_color)), fx::font(f.font_size), fx::TextLabel { size: f.font_size })).id();
        let node = Node { align_items: AlignItems::Center, padding: UiRect::horizontal(px(12)), overflow: Overflow::clip(), ..abs() };
        let n = world.spawn((node, BackgroundColor(spawn::color(&f.color)), UiBox(f.anchor, f.offset, f.size), Round(10.0))).add_child(label).id();
        let text: String = f.text.chars().take(f.max_length as usize).collect();
        world.entity_mut(n).insert((Touchable(Hit::Field(n), 0.0), Field { def: f.clone(), text, label, done: false }));
        // Com estilo, o estilo pinta (selected = campo aberto); sem, as cores do componente.
        if let Some(st) = &f.style { world.entity_mut(n).insert(crate::style::Styled::new(st)); world.entity_mut(label).insert(crate::style::StyledText); }
        out.push(n);
    }
    if let Some(t) = &c.tabs {
        let node = Node { flex_direction: FlexDirection::Row, padding: UiRect::all(px(4)), column_gap: px(4), ..abs() };
        let n = world.spawn((node, BackgroundColor(spawn::color(&t.color)), UiBox(t.anchor, t.offset, t.size), Round(12.0))).id();
        let heads = t.labels.iter().enumerate().map(|(i, l)| {
            let label = world.spawn((bevy::prelude::Text::new(l.clone()), fx::font(18.0), fx::TextLabel { size: 18.0 })).id();
            let head = Node { flex_grow: 1.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(px(10)), ..default() };
            let h = world.spawn((head, BackgroundColor(Color::NONE), Touchable(Hit::Tab(n, i), 0.0), ChildOf(n))).add_child(label).id();
            // Com estilo, cada aba usa o estilo (selected = aberta).
            if let Some(st) = &t.style { world.entity_mut(h).insert(crate::style::Styled { selected: i == t.open as usize, ..crate::style::Styled::new(st) }); world.entity_mut(label).insert(crate::style::StyledText); }
            h
        }).collect();
        world.entity_mut(n).insert(TabRow { def: t.clone(), open: t.open as usize, heads, shown: None });
        out.push(n);
    }
}

/// Item de tela de um filho de panel ou image vai para dentro do pai: anda, some e fica transparente junto.
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // sistema do Bevy
fn nest(mut cmds: Commands, parts: Query<(Entity, &OwnedBy), (Without<ChildOf>, With<Node>)>, new_parts: Query<(), Added<OwnedBy>>, new_inner: Query<(), Added<Inner>>,
    objs: Query<Option<&ChildOf>, With<Obj>>, owns: Query<&fx::Owns>, kids: Query<&Children>, inners: Query<(), With<Inner>>) {
    if new_parts.is_empty() && new_inner.is_empty() { return; }
    for (p, own) in &parts {
        let mut e = own.0;
        while let Ok(Some(up)) = objs.get(e) {
            e = up.parent();
            let room = owns.get(e).ok().and_then(|o| o.iter().find_map(|x| kids.get(x).ok()?.iter().find(|k| inners.contains(*k))));
            if let Some(room) = room { cmds.entity(p).try_insert(ChildOf(room)); break; }
        }
    }
}

/// set_visible num grupo esconde a tela dos filhos tambem (a tela nao fica dentro do objeto 3D).
/// Tela fechada nao custa: o item de cima escondido guarda o `Node` (o Bevy UI anda pela arvore a partir das raizes
/// com Node a cada quadro: layout, pilha, recorte) e o item de dentro de outro sai do layout (`Display::None`).
/// Mostrar de novo devolve o Node no mesmo quadro, antes do layout: nada aparece fora do lugar.
/// Always after `nest`: an item hidden in the frame where it is born was put away as one from the top, went inside of its panel after
/// that, and never came back.
#[allow(clippy::type_complexity)] // sistema do Bevy
fn hide(mut parts: Query<(Entity, &OwnedBy, &mut Visibility, Option<&mut Node>, Has<ChildOf>, Option<&Folded>), (Or<(With<Node>, With<Stowed>)>, Without<Obj>)>,
    objs: Query<(Option<&Visibility>, Option<&ChildOf>), With<Obj>>, changed: Query<(), (With<Obj>, Changed<Visibility>)>, added: Query<(), Added<OwnedBy>>,
    stowed: Query<(), With<Stowed>>, mut cmds: Commands) {
    if changed.is_empty() && added.is_empty() { return; }
    for (p, own, mut vis, node, nested, folded) in &mut parts {
        let (mut e, mut hidden) = (own.0, false);
        while let Ok((v, up)) = objs.get(e) {
            if v == Some(&Visibility::Hidden) { hidden = true; break; }
            let Some(up) = up else { break };
            e = up.parent();
        }
        let want = if hidden { Visibility::Hidden } else { Visibility::Inherited };
        if *vis != want { *vis = want; }
        match (hidden, node, nested) {
            // Raiz escondida: o Node dela e de tudo dentro vai para a gaveta.
            (true, Some(_), false) => { cmds.queue(move |w: &mut World| stow(w, p, true)); }
            // Raiz mostrada: os Nodes voltam e o layout da tela refaz a conta dela.
            (false, None, false) => if stowed.contains(p) { cmds.queue(move |w: &mut World| stow(w, p, false)); },
            // Item dentro de outro: so sai do layout, guardando como era.
            (true, Some(mut n), true) => if folded.is_none() { cmds.entity(p).try_insert(Folded(n.display)); n.display = Display::None; },
            (false, Some(mut n), _) => if let Some(f) = folded { n.display = f.0; cmds.entity(p).try_remove::<Folded>(); },
            _ => {}
        }
    }
}
/// Guarda (ou devolve) o Node de um item de cima e de tudo dentro dele. Sem Node, o Bevy UI nao anda por eles.
fn stow(w: &mut World, root: Entity, away: bool) {
    let mut todo = vec![root];
    while let Some(x) = todo.pop() {
        todo.extend(w.get::<Children>(x).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default());
        let Ok(mut e) = w.get_entity_mut(x) else { continue };
        if away { if let Some(n) = e.take::<Node>() { e.insert(Stowed(n)); } }
        else if let Some(Stowed(n)) = e.take::<Stowed>() {
            e.insert(n);
            // O layout perdeu a medida do conteudo (texto, imagem) quando o Node saiu: mede de novo neste quadro.
            if let Some(mut t) = e.get_mut::<bevy::prelude::Text>() { t.set_changed(); }
            if let Some(mut f) = e.get_mut::<TextFont>() { f.set_changed(); }
            if let Some(mut i) = e.get_mut::<ImageNode>() { i.set_changed(); }
            if let Some(mut c) = e.get_mut::<bevy::ui::ContentSize>() { c.set_changed(); }
        }
    }
    // Itens de dentro que fecharam junto com a tela (no mesmo passo do hide) voltam a aparecer, menos os que tem
    // um objeto escondido no caminho.
    if !away {
        let mut todo = vec![root];
        while let Some(x) = todo.pop() {
            todo.extend(w.get::<Children>(x).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default());
            let Some(f) = w.get::<Folded>(x).map(|f| f.0) else { continue };
            if w.get::<OwnedBy>(x).is_some_and(|o| obj_hidden(w, o.0)) { continue; }
            w.entity_mut(x).remove::<Folded>();
            if let Some(mut n) = w.get_mut::<Node>(x) { n.display = f; }
        }
    }
    // De volta: o layout da tela refaz a conta da raiz (e dos filhos, pelo Node novo).
    if !away && let Ok(mut e) = w.get_entity_mut(root) {
        if let Some(mut b) = e.get_mut::<fx::UiBox>() { b.set_changed(); } else if let Some(mut b) = e.get_mut::<fx::TextBox>() { b.set_changed(); }
    }
}
/// O objeto (ou um pai dele) esta escondido por set_visible.
fn obj_hidden(w: &World, mut e: Entity) -> bool {
    while w.get::<Obj>(e).is_some() {
        if w.get::<Visibility>(e) == Some(&Visibility::Hidden) { return true; }
        match w.get::<ChildOf>(e) { Some(p) => e = p.parent(), None => return false }
    }
    false
}
/// Node guardado de um item de uma tela fechada (hide).
#[derive(Component)]
pub(crate) struct Stowed(Node);
/// Como o item de dentro era mostrado antes de a tela fechar (hide).
#[derive(Component)]
pub(crate) struct Folded(Display);

/// Retangulo do no na tela, em pixels logicos.
fn rect_of(n: &ComputedNode, t: &UiGlobalTransform) -> Rect {
    let h = n.size * 0.5;
    let r = Rect::from_corners(t.transform_point2(-h) * n.inverse_scale_factor, t.transform_point2(h) * n.inverse_scale_factor);
    if !turned(t) { return r; }
    // Girado: a caixa de fora pega os 4 cantos.
    r.union_point(t.transform_point2(Vec2::new(h.x, -h.y)) * n.inverse_scale_factor).union_point(t.transform_point2(Vec2::new(-h.x, h.y)) * n.inverse_scale_factor)
}
/// O no (ou um pai) esta girado.
fn turned(t: &UiGlobalTransform) -> bool { t.matrix2.x_axis.y.abs() > 1e-5 || t.matrix2.y_axis.x.abs() > 1e-5 }

#[allow(clippy::type_complexity, clippy::too_many_arguments)] // sistema do Bevy
fn collect(mut hits: ResMut<Hits>, screen: Res<Screen>, q: Query<(Entity, &Touchable, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, &ComputedStackIndex)>,
    clips: Query<(&ComputedNode, &UiGlobalTransform), With<Clip>>, ups: Query<&ChildOf, With<Node>>,
    moved: Query<(), (With<Touchable>, Or<(Changed<Touchable>, Changed<ComputedNode>, Changed<UiGlobalTransform>, Changed<InheritedVisibility>, Changed<ComputedStackIndex>)>)>,
    lists_moved: Query<(), (With<Clip>, Or<(Changed<ComputedNode>, Changed<UiGlobalTransform>)>)>, mut gone: RemovedComponents<Touchable>) {
    // Tela parada: os retangulos de ontem valem.
    if moved.is_empty() && lists_moved.is_empty() && gone.read().count() == 0 { return; }
    let k = screen.0.min_element() / UI_SHORT_SIDE;
    hits.list.clear();
    hits.sticks.clear();
    hits.ready = false;
    for (e, t, n, g, vis, s) in &q {
        if n.size == Vec2::ZERO { continue; }
        hits.ready = true;
        if !vis.get() { continue; }
        // Only the joystick has a margin.
        if t.1 > 0.0 && let Hit::Action(a) = &t.0 { hits.sticks.push((a.clone(), g.translation * n.inverse_scale_factor, n.size.x * 0.5 * g.matrix2.x_axis.length() * n.inverse_scale_factor)); }
        let mut r = rect_of(n, g).inflate(t.1 * k);
        // Girado: guarda a volta do ponto (pontos da tela -> pontos do item) e a meia caixa com a folga do dedo.
        let tilt = turned(g).then(|| g.inverse()).filter(|b| b.is_finite())
            .map(|b| Tilt { back: bevy::math::Affine2::from_scale(Vec2::splat(n.inverse_scale_factor)) * b * bevy::math::Affine2::from_scale(Vec2::splat(1.0 / n.inverse_scale_factor)), half: n.size * 0.5 * n.inverse_scale_factor + t.1 * k });
        // Dentro de lista ou painel que corta, so pega dentro dele (a parte cortada nao existe para o dedo).
        let mut up = e;
        while let Ok(p) = ups.get(up) {
            up = p.parent();
            if let Ok((cn, cg)) = clips.get(up) { r = r.intersect(rect_of(cn, cg)); }
        }
        if !r.is_empty() { hits.list.push((r, s.0, t.0.clone(), tilt)); }
    }
}

/// Arrastar a lista, tocar numa linha, abrir uma aba e escolher o campo de texto.
#[derive(Clone, Copy)]
struct Drag { list: Entity, start: Vec2, last: Vec2, at: f32, moved: bool }
/// Toques que arrastam uma lista, com a linha (e o botao dela) onde comecaram.
type Drags = BTreeMap<u64, (Drag, Option<(usize, Option<String>)>)>;
#[allow(clippy::too_many_arguments)] // sistema do Bevy
fn touch(mut inp: ResMut<Input>, time: Res<Time<Real>>, screen: Res<Screen>, hits: Res<Hits>, mut focus: ResMut<Focus>, mut lists: Query<&mut ListView>, mut tabs: Query<&mut TabRow>,
    mut drags: Local<Drags>) {
    let k = (screen.0.min_element() / UI_SHORT_SIDE).max(1e-3);
    if !inp.wheel.is_empty() {
        // Roda do mouse: rola a lista embaixo do ponteiro (pontos; positivo = desce).
        for (pos, dy) in std::mem::take(&mut inp.wheel) {
            let l = match hits.pick(pos) { Some(Hit::List(l)) | Some(Hit::Row(l, ..)) => *l, _ => continue };
            // Lista de lado rola com a roda tambem.
            if let Ok(mut lv) = lists.get_mut(l) { lv.scroll += dy; lv.vel = 0.0; }
        }
    }
    let typing = focus.0.is_some();
    if inp.ui.is_empty() { if inp.typing != typing { inp.typing = typing; } return; }
    let now = time.elapsed_secs();
    for ev in std::mem::take(&mut inp.ui) {
        match ev.phase {
            Phase::Start => {
                let f = match &ev.hit { Some(Hit::Field(n)) => Some(*n), _ => None };
                if focus.0 != f { focus.0 = f; }
                let (list, pick) = match ev.hit {
                    Some(Hit::Tab(n, i)) => { if let Ok(mut t) = tabs.get_mut(n) { t.open = i; } continue }
                    Some(Hit::List(l)) => (l, None),
                    Some(Hit::Row(l, i, a)) => (l, Some((i, a))),
                    _ => continue,
                };
                if let Ok(mut lv) = lists.get_mut(list) { lv.vel = 0.0; lv.held = true; }
                drags.insert(ev.id, (Drag { list, start: ev.pos, last: ev.pos, at: now, moved: false }, pick));
            }
            Phase::Move => if let Some((d, _)) = drags.get_mut(&ev.id) {
                // Passou de 8 pontos: e rolagem, nao toque.
                if (ev.pos - d.start).length() > 8.0 * k { d.moved = true; }
                if d.moved && let Ok(mut lv) = lists.get_mut(d.list) {
                    let a = lv.axis();
                    let dy = (ev.pos[a] - d.last[a]) / k;
                    lv.scroll -= dy;
                    let dt = (now - d.at).max(1.0 / 240.0);
                    lv.vel = lv.vel * 0.3 + (-dy / dt) * 0.7;
                }
                (d.last, d.at) = (ev.pos, now);
            },
            Phase::End => if let Some((d, pick)) = drags.remove(&ev.id) && let Ok(mut lv) = lists.get_mut(d.list) {
                lv.held = false;
                // Parou o dedo antes de soltar: sem inercia.
                if !d.moved || now - d.at > 0.1 { lv.vel = 0.0; }
                if !d.moved && let Some((i, a)) = pick {
                    lv.tapped = Some(i);
                    if let Some(a) = a { inp.just.insert(a); }
                }
            },
        }
    }
    let typing = focus.0.is_some();
    if inp.typing != typing { inp.typing = typing; }
}

/// Letras do teclado (e do roteiro do run) no campo aberto. "\n" confirma; "\u{8}" apaga.
fn typing(mut inp: ResMut<Input>, mut keys: MessageReader<KeyboardInput>, mut focus: ResMut<Focus>, mut fields: Query<&mut Field>) {
    // Teclado do celular (device.rs): chega o texto inteiro do campo, nao letra por letra.
    if let Some((text, how)) = crate::device::take_typed() && let Some(f) = focus.0 && let Ok(mut fl) = fields.get_mut(f) {
        phone_text(&mut inp, &mut focus, &mut fl, &text, how);
    }
    if inp.typed.is_empty() && keys.is_empty() { return; }
    let mut typed = std::mem::take(&mut inp.typed);
    for k in keys.read().filter(|k| k.state == ButtonState::Pressed) {
        match &k.logical_key {
            Key::Character(s) => typed.push_str(s),
            Key::Space => typed.push(' '),
            Key::Backspace => typed.push('\u{8}'),
            Key::Enter => typed.push('\n'),
            _ => {}
        }
    }
    let Some(f) = focus.0 else { return };
    let Ok(mut fl) = fields.get_mut(f) else { focus.0 = None; return };
    for ch in typed.chars() {
        match ch {
            '\u{8}' => { fl.text.pop(); }
            '\n' | '\r' => { fl.done = true; focus.0 = None; inp.typing = false; break; }
            c if !accepts(&fl.def, c) => {}
            c => if fl.text.chars().count() < fl.def.max_length as usize { fl.text.push(c); },
        }
    }
}

/// Texto inteiro vindo do teclado do celular no campo aberto: cortado no maximo e filtrado como ao digitar;
/// Concluir confirma (field_done) e fecha; Voltar fecha sem confirmar.
fn phone_text(inp: &mut Input, focus: &mut Focus, fl: &mut Field, text: &str, how: crate::device::Typed) {
    let t: String = text.chars().filter(|c| accepts(&fl.def, *c)).take(fl.def.max_length as usize).collect();
    if fl.text != t { fl.text = t; }
    if how != crate::device::Typed::Typing { fl.done = how == crate::device::Typed::Done; focus.0 = None; inp.typing = false; }
}

/// Letra que o campo aceita: nada de controle; no teclado de numeros, so algarismos (tambem ao colar).
fn accepts(def: &core::TextField, c: char) -> bool { !c.is_control() && (def.keyboard != core::Keyboard::Number || c.is_ascii_digit()) }

/// Celular: abrir um campo abre o teclado do aparelho com o texto dele; fechar (Enter, tocar fora) esconde.
/// So roda quando o campo aberto muda; no computador `keyboard` nao faz nada.
fn soft_keyboard(focus: Res<Focus>, fields: Query<&Field>, mut open: Local<Option<Entity>>) {
    if *open == focus.0 { return; }
    *open = focus.0;
    match focus.0.and_then(|e| fields.get(e).ok()) {
        Some(f) => crate::device::keyboard(Some((&f.text, &f.def))),
        None => crate::device::keyboard(None),
    }
}

/// Itens de tela de cima (sem pai): o que sobe junto quando o teclado cobre o campo.
type ScreenRoot = (Or<(With<UiBox>, With<fx::TextBox>)>, Without<ChildOf>);
/// Celular: o teclado cobriu o campo aberto -> a tela toda sobe ate o campo aparecer com uma folga, e desce quando
/// o teclado fecha. Teclado fechado e tela no lugar: so le um atomico.
fn lift_for_keyboard(focus: Res<Focus>, screen: Res<Screen>, fields: Query<(&ComputedNode, &UiGlobalTransform), With<Field>>,
    mut roots: Query<&mut UiTransform, ScreenRoot>, mut lift: Local<f32>) {
    let kb = crate::device::keyboard_height();
    if kb <= 0.0 && *lift == 0.0 { return; }
    let want = match focus.0.and_then(|e| fields.get(e).ok()) {
        Some((n, t)) if kb > 0.0 => keyboard_lift(screen.0.y, kb, (t.translation.y + n.size.y * 0.5) * n.inverse_scale_factor + *lift),
        _ => 0.0,
    };
    *lift = want;
    let y = Val::Px(-want);
    // O estilo (style.rs) troca o UiTransform inteiro ao mudar: confere todo quadro enquanto a tela esta subida.
    for mut u in &mut roots { if u.translation.y != y { u.translation.y = y; } }
}
/// Quanto a tela sobe (pontos) para a base do campo ficar 16 pontos acima do teclado; nunca mais que o teclado.
fn keyboard_lift(screen_h: f32, kb: f32, field_bottom: f32) -> f32 {
    let top_of_keys = screen_h * (1.0 - kb);
    (field_bottom + 16.0 - top_of_keys).clamp(0.0, screen_h * kb)
}

/// What the field draws: the text, or one dot for each letter of a password.
fn shown(f: &Field) -> std::borrow::Cow<'_, str> {
    if f.def.password { "\u{2022}".repeat(f.text.chars().count()).into() } else { f.text.as_str().into() }
}
/// Texto do campo, com o apagado quando vazio e o cursor piscando quando aberto.
fn fields(q: Query<(Entity, &Field)>, focus: Res<Focus>, time: Res<Time<Real>>, mut labels: Query<(&mut bevy::prelude::Text, &mut TextColor, Has<crate::style::StyledText>)>, mut styled: Query<&mut crate::style::Styled>, changed: Query<(), Changed<Field>>) {
    // Parado e sem campo aberto: nada muda.
    if focus.0.is_none() && !focus.is_changed() && changed.is_empty() { return; }
    let blink = (time.elapsed_secs() * 2.0) as i64 % 2 == 0;
    for (e, f) in &q {
        let open = focus.0 == Some(e);
        let (want, col) = if f.text.is_empty() && !open { (f.def.placeholder.clone(), spawn::color(&f.def.text_color).with_alpha(0.45)) }
            else { (format!("{}{}", shown(f), if open && blink { "|" } else { "" }), spawn::color(&f.def.text_color)) };
        if let Ok(mut s) = styled.get_mut(e) && s.selected != open { s.selected = open; }
        let Ok((mut t, mut c, by_style)) = labels.get_mut(f.label) else { continue };
        if t.0 != want { t.0 = want; }
        if !by_style && c.0 != col { c.0 = col; }
    }
}

/// Aba aberta: pinta a fileira e mostra so a pagina dela.
fn tabs(mut q: Query<&mut TabRow>, mut faces: Query<(&mut BackgroundColor, Option<&mut crate::style::Styled>)>, ix: Res<Index>, mut cmds: Commands) {
    for mut t in q.iter_mut().filter(|t| t.is_changed() || t.shown.is_none()) {
        let open = t.open.min(t.def.labels.len().max(t.def.pages.len()).saturating_sub(1));
        if t.open != open { t.open = open; }
        if t.shown == Some(open) { continue; }
        for (i, h) in t.heads.iter().enumerate() {
            let want = if i == open { spawn::color(&t.def.selected_color) } else { Color::NONE };
            match faces.get_mut(*h) {
                Ok((_, Some(mut s))) => if s.selected != (i == open) { s.selected = i == open; },
                Ok((mut b, None)) => if b.0 != want { b.0 = want; },
                Err(_) => {}
            }
        }
        // As paginas podem nascer depois das abas: tenta de novo ate achar todas.
        let pages: Vec<Option<Entity>> = t.def.pages.iter().map(|p| ix.0.get(p).copied()).collect();
        for (i, p) in pages.iter().enumerate() {
            if let Some(p) = p { cmds.entity(*p).try_insert(if i == open { Visibility::Inherited } else { Visibility::Hidden }); }
        }
        if pages.iter().all(Option::is_some) { t.shown = Some(open); }
    }
}

/// Linhas visiveis da lista. Rolando, so a posicao das linhas muda; a linha que sai guarda os nos e volta como
/// a proxima que entra, trocando so os textos e imagens com "{campo}" (Bind e PathBind).
fn lists(world: &mut World) {
    let views: Vec<Entity> = world.query_filtered::<Entity, With<ListView>>().iter(world).collect();
    let k = world.resource::<Screen>().0.min_element() / UI_SHORT_SIDE;
    let dt = world.resource::<Time<Real>>().delta_secs();
    let edit = world.contains_resource::<EditMode>();
    for l in views {
        let Some(mut lv) = world.get_mut::<ListView>(l) else { continue };
        let n = lv.count(edit);
        let cols = lv.def.columns.clamp(1, 4) as usize;
        let cell = Vec2::from(lv.def.item_size) + lv.def.spacing;
        let lines = n.div_ceil(cols);
        // a = eixo que rola, b = o outro (colunas na vertical, fileiras na horizontal).
        let a = lv.axis();
        let max = (lines as f32 * cell[a] - lv.def.spacing - lv.def.size[a]).max(0.0);
        // Inercia: a lista continua depois do dedo e para devagar.
        if !lv.held && lv.vel != 0.0 {
            lv.scroll += lv.vel * dt;
            lv.vel *= (-4.0 * dt).exp();
            if lv.vel.abs() < 5.0 { lv.vel = 0.0; }
        }
        let s = lv.scroll.clamp(0.0, max);
        if s != lv.scroll { lv.scroll = s; lv.vel = 0.0; }
        lv.shown = Some((s, n));
        let first = (s / cell[a]).floor() as usize * cols;
        let last = ((((s + lv.def.size[a]) / cell[a]).floor() as usize + 1) * cols).min(n);
        let dirty = std::mem::take(&mut lv.dirty);
        // Quem saiu da vista vai para a reserva; com itens novos, todas as linhas se refazem os textos.
        let out: Vec<usize> = lv.rows.keys().copied().filter(|i| dirty || *i < first || *i >= last).collect();
        for i in out { if let Some(e) = lv.rows.remove(&i) { lv.spare.push(e); } }
        let need: Vec<usize> = (first..last).filter(|i| !lv.rows.contains_key(i)).collect();
        let (def, track, data, thumb) = (lv.def.clone(), lv.track, lv.data.clone(), lv.thumb);
        for i in need {
            let item = data.as_ref().and_then(|d| d.get(i)).cloned().unwrap_or(serde_json::Value::Null);
            let reuse = world.get_mut::<ListView>(l).and_then(|mut v| v.spare.pop());
            let row = match reuse { Some(r) => r, None => build_row(world, l, track, &def) };
            bind(world, row, l, i, &item);
            if let Some(mut lv) = world.get_mut::<ListView>(l) { lv.rows.insert(i, row); }
        }
        let (rows, spare): (Vec<(usize, Entity)>, Vec<Entity>) = world.get::<ListView>(l).map(|v| (v.rows.iter().map(|(i, e)| (*i, *e)).collect(), v.spare.clone())).unwrap_or_default();
        for e in spare { if let Some(mut nd) = world.get_mut::<Node>(e) && nd.display != Display::None { nd.display = Display::None; } }
        for (i, e) in rows {
            let mut at = Vec2::ZERO;
            at[a] = (i / cols) as f32 * cell[a] - s;
            at[1 - a] = (i % cols) as f32 * cell[1 - a];
            let at = at * k;
            let want = (px(at.x), px(at.y), px(def.item_size[0] * k), px(def.item_size[1] * k), Display::Flex);
            if let Some(mut nd) = world.get_mut::<Node>(e) && (nd.left, nd.top, nd.width, nd.height, nd.display) != want { (nd.left, nd.top, nd.width, nd.height, nd.display) = want; }
        }
        // Barra de rolagem: alca do tamanho da parte vista, so quando ha o que rolar (na direita, ou embaixo de lado).
        if let Some(t) = thumb && let Some(mut nd) = world.get_mut::<Node>(t) {
            let view = def.size[a];
            let total = (max + view).max(1.0);
            let h = (view * view / total).max(24.0).min(view);
            let at = if max > 0.0 { s / max * (view - h) } else { 0.0 };
            let show = if max > 0.0 { Display::Flex } else { Display::None };
            let want = if a == 1 { (px(at * k), Val::Auto, px(3.0 * k), Val::Auto, px(4.0 * k), px(h * k), show) }
                else { (Val::Auto, px(at * k), Val::Auto, px(3.0 * k), px(h * k), px(4.0 * k), show) };
            if (nd.top, nd.left, nd.right, nd.bottom, nd.width, nd.height, nd.display) != want { (nd.top, nd.left, nd.right, nd.bottom, nd.width, nd.height, nd.display) = want; }
        }
    }
}

/// Monta uma linha a partir do molde e dos filhos dele, com os textos "{campo}" ainda sem valor (bind preenche).
fn build_row(world: &mut World, list: Entity, track: Entity, def: &core::List) -> Entity {
    let r = world.spawn((abs(), Inner { size: def.item_size, pad: 0.0 }, Touchable(Hit::Row(list, 0, None), 0.0), ChildOf(track))).id();
    let Some(scene) = world.resource::<Current>().scene.clone() else { return r };
    // Na ordem da cena (fila, nao pilha): o filho de baixo na lista fica na frente, como fora da lista.
    let mut todo = std::collections::VecDeque::from([(def.item.clone(), r)]);
    while let Some((id, parent)) = todo.pop_front() {
        let Some(o) = scene.objects.iter().find(|o| o.id == id) else { continue };
        let mut tops = vec![];
        fx::nodes(world, &o.components, &mut tops);
        fx::sort_parts(world, &mut tops);
        let mut room = parent;
        for t in tops {
            world.entity_mut(t).insert(ChildOf(parent));
            // Dentro da linha, botao vira toque na linha (com a acao) e painel nao segura a rolagem.
            let mut stack = vec![t];
            while let Some(x) = stack.pop() {
                if let Some(h) = world.get::<Touchable>(x).map(|h| h.0.clone()) {
                    let new = match h { Hit::Action(a) => Hit::Row(list, 0, Some(a)), Hit::Block => Hit::Row(list, 0, None), other => other };
                    world.entity_mut(x).insert(Touchable(new, 0.0));
                }
                if let Some(t) = world.get::<bevy::prelude::Text>(x).filter(|t| t.0.contains('{')).map(|t| t.0.clone()) { world.entity_mut(x).insert(Bind(t)); }
                if world.get::<Inner>(x).is_some() { room = x; }
                stack.extend(world.get::<Children>(x).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default());
            }
        }
        for k in scene.objects.iter().filter(|k| k.parent.as_deref() == Some(&o.id)) { todo.push_back((k.id.clone(), room)); }
    }
    r
}

/// Poe o item `i` na linha: numero nos toques e "{campo}" nos textos e imagens.
fn bind(world: &mut World, row: Entity, list: Entity, i: usize, item: &serde_json::Value) {
    let mut stack = vec![row];
    while let Some(x) = stack.pop() {
        if let Some(Touchable(Hit::Row(l, j, a), g)) = world.get::<Touchable>(x).cloned() && (l, j) != (list, i) { world.entity_mut(x).insert(Touchable(Hit::Row(l, i, a), g)); }
        if let Some(b) = world.get::<Bind>(x).map(|b| fill_str(&b.0, item, i)) && let Some(mut t) = world.get_mut::<bevy::prelude::Text>(x) && t.0 != b { t.0 = b; }
        if let Some(p) = world.get::<PathBind>(x).map(|b| fill_str(&b.0, item, i)) {
            let gamma = world.contains_resource::<crate::ui_blend::UiGamma>();
            let h = if p.contains('{') || p.is_empty() { Handle::default() } else { crate::ui_blend::load(world.resource::<AssetServer>(), p, gamma) };
            if let Some(mut img) = world.get_mut::<ImageNode>(x) && img.image != h { img.image = h; }
        }
        stack.extend(world.get::<Children>(x).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default());
    }
}

/// Troca "{campo}" pelo valor do item e "{index}" pelo numero da linha.
fn fill_str(s: &str, item: &serde_json::Value, i: usize) -> String {
    if !s.contains('{') { return s.to_string(); }
    let show = |x: &serde_json::Value| match x { serde_json::Value::String(t) => t.clone(), serde_json::Value::Number(n) if n.as_f64().is_some_and(|f| f.fract() == 0.0) => format!("{}", n.as_f64().unwrap_or(0.0) as i64), other => other.to_string() };
    let mut s = s.replace("{index}", &i.to_string());
    match item {
        serde_json::Value::Object(m) => for (k, x) in m { s = s.replace(&format!("{{{k}}}"), &show(x)); },
        serde_json::Value::Null => {}
        other => s = s.replace("{item}", &show(other)),
    }
    s
}

/// Toque de lista e confirmacao de campo valem por um passo do script.
fn forget(mut lists: Query<&mut ListView>, mut fields: Query<&mut Field>) {
    for mut l in &mut lists { if l.tapped.is_some() { l.tapped = None; } }
    for mut f in &mut fields { if f.done { f.done = false; } }
}

fn animate(world: &mut World) {
    let dt = world.resource::<Time<Real>>().delta_secs();
    let list: Vec<Entity> = world.query_filtered::<Entity, With<Anim>>().iter(world).collect();
    let mut ended = vec![];
    for e in list {
        let now = look(world, e);
        let Some(mut a) = world.get_mut::<Anim>(e) else { continue };
        let from = *a.from.get_or_insert(now);
        a.t += dt;
        let done = a.t >= a.secs;
        let k = a.curve.at(if a.secs > 0.0 { (a.t / a.secs).min(1.0) } else { 1.0 });
        let (to, id) = (a.to, a.id.clone());
        if done { world.entity_mut(e).remove::<Anim>(); if !ended.contains(&id) { ended.push(id); } }
        if let (Some(f), Some(t)) = (from.offset, to.offset) {
            let o = (f + (t - f) * k).to_array();
            if let Some(mut b) = world.get_mut::<UiBox>(e) { b.1 = o; } else if let Some(mut b) = world.get_mut::<fx::TextBox>(e) { b.off = o; }
        }
        if let (Some(f), Some(t)) = (from.size, to.size) { resize(world, e, (f + (t - f) * k).to_array()); }
        if let (Some(f), Some(t)) = (from.alpha, to.alpha) { world.entity_mut(e).insert(Alpha((f + (t - f) * k).clamp(0.0, 1.0))); }
        if let (Some(f), Some(t)) = (from.rotation, to.rotation) { world.entity_mut(e).insert(Turn(f + (t - f) * k)); }
        if let (Some(f), Some(t)) = (from.scale, to.scale) { world.entity_mut(e).insert(Zoom(f + (t - f) * k)); }
    }
    for id in ended { script::with(world, |s| s.tween_ended.push((id, Some("ui".into())))); }
}

/// Como o item esta agora.
fn look(world: &World, e: Entity) -> Look {
    let offset = world.get::<UiBox>(e).map(|b| b.1).or(world.get::<fx::TextBox>(e).map(|b| b.off)).map(Vec2::from);
    let size = world.get::<UiBox>(e).map(|b| b.2).or(world.get::<fx::TextBox>(e).and_then(|b| b.size)).map(Vec2::from);
    Look { offset, alpha: Some(world.get::<Alpha>(e).map_or(1.0, |a| a.0)), scale: Some(world.get::<Zoom>(e).map_or(1.0, |z| z.0)), size, rotation: Some(world.get::<Turn>(e).map_or(0.0, |t| t.0)) }
}

/// Transparencia vale para o item e tudo dentro dele.
fn fade(world: &mut World) {
    let changed: Vec<(Entity, f32)> = world.query_filtered::<(Entity, &Alpha), Changed<Alpha>>().iter(world).map(|(e, a)| (e, a.0)).collect();
    for (e, a) in changed {
        let mut stack = vec![e];
        while let Some(x) = stack.pop() {
            see_through(world, x, |b| b.ui = a);
            stack.extend(world.get::<Children>(x).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default());
        }
    }
}
/// Changes what the game asks over the colors of a screen node (`fade_to`, `ui_to`), or the transparency that a color has by itself, and
/// writes the result in the node.
pub(crate) fn see_through(world: &mut World, x: Entity, change: impl FnOnce(&mut BaseAlpha)) {
    let mut b = world.get::<BaseAlpha>(x).copied().unwrap_or_else(|| BaseAlpha { bg: world.get::<BackgroundColor>(x).map_or(0.0, |c| c.0.alpha()), text: world.get::<TextColor>(x).map(|c| c.0.alpha()),
        image: None, shadow: world.get::<TextShadow>(x).map(|c| c.color.alpha()), fade: 1.0, ui: 1.0 });
    // The picture of a style can come after the first call.
    if b.image.is_none() { b.image = world.get::<ImageNode>(x).map(|c| c.color.alpha()); }
    change(&mut b);
    world.entity_mut(x).insert(b);
    let a = b.fade * b.ui;
    if let Some(mut c) = world.get_mut::<BackgroundColor>(x) && b.bg > 0.0 { c.0.set_alpha(b.bg * a); }
    if let (Some(mut c), Some(t)) = (world.get_mut::<TextColor>(x), b.text) { c.0.set_alpha(t * a); }
    if let (Some(mut c), Some(t)) = (world.get_mut::<ImageNode>(x), b.image) { c.color.set_alpha(t * a); }
    if let (Some(mut c), Some(t)) = (world.get_mut::<TextShadow>(x), b.shadow) { c.color.set_alpha(t * a); }
}

/// What has the color of an object on the screen, for `set_color` and `color_to`: its letters (the text, the words of its button). An object
/// without letters, and with nothing to paint in the 3D world: the item in front, which is the picture of an image, the full part of a bar
/// or the background of a panel, a list, a text field or tabs.
fn colored(world: &World, e: Entity) -> Vec<Entity> {
    let tops: Vec<Entity> = world.get::<fx::Owns>(e).map(|o| o.iter().collect()).unwrap_or_default();
    let kid = |t: Entity, is: &dyn Fn(Entity) -> bool| world.get::<Children>(t).and_then(|c| c.iter().find(|x| is(*x)));
    let letters: Vec<Entity> = tops.iter().filter(|t| world.get::<fx::TextBox>(**t).is_some() || world.get::<fx::ButtonFace>(**t).is_some())
        .filter_map(|t| kid(*t, &|x| world.get::<fx::TextLabel>(x).is_some())).collect();
    if !letters.is_empty() || tween::solid(world, e).is_some() { return letters; }
    let boxed = |t: Entity| world.get::<ListView>(t).is_some() || world.get::<Field>(t).is_some() || world.get::<TabRow>(t).is_some() || kid(t, &|x| world.get::<Inner>(x).is_some()).is_some();
    tops.iter().rev().find_map(|t| kid(*t, &|x| world.get::<fx::BarFill>(x).is_some()).or(boxed(*t).then_some(*t))).into_iter().collect()
}
/// Gives the color `c` (sRGB, 0 to 1) to what `colored` finds. The transparency that `fade_to` and `ui_to` gave stays, and the color goes over
/// the one of the style until `set_style`.
pub(crate) fn dye(world: &mut World, e: Entity, c: Vec4) {
    for x in colored(world, e) {
        let picture = world.get::<ImageNode>(x).is_some();
        // The style paints everything except the picture that is the item's own.
        let a = if picture && world.get::<crate::style::FromStyle>(x).is_none() { c.w } else { c.w * crate::style::opacity(world, x) };
        let col = Color::srgba(c.x, c.y, c.z, a);
        let mut n = world.entity_mut(x);
        n.insert(crate::style::Dye(c));
        let letters = if let Some(mut t) = n.get_mut::<TextColor>() { t.0 = col; true } else { false };
        if letters {} else if let Some(mut i) = n.get_mut::<ImageNode>() { i.color = col; } else if let Some(mut b) = n.get_mut::<BackgroundColor>() { b.0 = col; }
        if n.contains::<BaseAlpha>() { see_through(world, x, |b| if letters { b.text = Some(a) } else if picture { b.image = Some(a) } else { b.bg = a }); }
    }
}
/// The color that `colored` has, without the transparency of `fade_to` and `ui_to`.
pub(crate) fn color_of(world: &World, e: Entity) -> Option<Vec4> {
    let x = *colored(world, e).first()?;
    if let Some(d) = world.get::<crate::style::Dye>(x) { return Some(d.0); }
    let b = world.get::<BaseAlpha>(x);
    let (c, a) = match (world.get::<TextColor>(x), world.get::<ImageNode>(x)) {
        (Some(t), _) => (t.0, b.and_then(|b| b.text)),
        (_, Some(i)) => (i.color, b.and_then(|b| b.image)),
        _ => (world.get::<BackgroundColor>(x)?.0, b.map(|b| b.bg)),
    };
    let c = c.to_srgba();
    Some(Vec4::new(c.red, c.green, c.blue, a.unwrap_or(c.alpha)))
}

// ---- Pedidos dos scripts (script.rs registra; aqui fica o que eles fazem) ----

/// Nos de tela de um objeto (os de cima).
fn parts(world: &World, id: &str) -> Vec<Entity> {
    let Some(&e) = world.resource::<Index>().0.get(id) else { return vec![] };
    world.get::<fx::Owns>(e).map(|o| o.iter().collect()).unwrap_or_default()
}
fn part_with<T: Component>(world: &World, id: &str) -> Option<Entity> { parts(world, id).into_iter().find(|p| world.get::<T>(*p).is_some()) }

/// O objeto tem este componente de tela? Para o erro sair na linha do script.
pub fn has(world: &World, id: &str, comp: &str) -> bool {
    let Some(o) = world.resource::<Index>().0.get(id).and_then(|e| world.get::<Obj>(*e)) else { return false };
    let c = &o.def.components;
    match comp {
        "list" => c.list.is_some(), "text_field" => c.text_field.is_some(), "tabs" => c.tabs.is_some(),
        "image" => c.image.is_some(),
        "panel, image, button or text" => c.panel.is_some() || c.image.is_some() || c.button.is_some() || c.text.is_some(),
        "panel, image, button, bar, list or text" => c.panel.is_some() || c.image.is_some() || c.button.is_some() || c.bar.is_some() || c.list.is_some() || c.text.is_some(),
        _ => false,
    }
}
pub fn set_list(world: &mut World, id: &str, items: Vec<serde_json::Value>) {
    if let Some(p) = part_with::<ListView>(world, id) && let Some(mut l) = world.get_mut::<ListView>(p) { l.data = Some(items); l.dirty = true; }
}
pub fn scroll_to(world: &mut World, id: &str, i: usize) {
    if let Some(p) = part_with::<ListView>(world, id) && let Some(mut l) = world.get_mut::<ListView>(p) {
        let a = l.axis();
        l.scroll = (i / l.def.columns.clamp(1, 4) as usize) as f32 * (l.def.item_size[a] + l.def.spacing);
        l.vel = 0.0;
    }
}
/// Item tocado neste passo, ou -1.
pub fn tapped(world: &World, id: &str) -> i64 { part_with::<ListView>(world, id).and_then(|p| world.get::<ListView>(p)?.tapped).map_or(-1, |i| i as i64) }
pub fn field_text(world: &World, id: &str) -> String { part_with::<Field>(world, id).and_then(|p| world.get::<Field>(p).map(|f| f.text.clone())).unwrap_or_default() }
pub fn field_done(world: &World, id: &str) -> bool { part_with::<Field>(world, id).and_then(|p| world.get::<Field>(p).map(|f| f.done)).unwrap_or(false) }
pub fn set_field_text(world: &mut World, id: &str, t: &str) {
    if let Some(p) = part_with::<Field>(world, id) && let Some(mut f) = world.get_mut::<Field>(p) { f.text = t.chars().take(f.def.max_length as usize).collect(); }
}
pub fn tab(world: &World, id: &str) -> i64 { part_with::<TabRow>(world, id).and_then(|p| world.get::<TabRow>(p).map(|t| t.open as i64)).unwrap_or(-1) }
pub fn set_tab(world: &mut World, id: &str, i: usize) {
    if let Some(p) = part_with::<TabRow>(world, id) && let Some(mut t) = world.get_mut::<TabRow>(p) { t.open = i; }
}
/// Novo tamanho de um no de tela, em pontos: a caixa, a area de dentro (filhos de panel e image) e a vista da lista.
/// Texto ganha caixa (como `width`). Mesmo tamanho: nada muda.
fn resize(world: &mut World, e: Entity, size: [f32; 2]) {
    let size = size.map(|v| v.max(0.0));
    if let Some(mut b) = world.get_mut::<UiBox>(e) && b.2 != size { b.2 = size; }
    if let Some(mut b) = world.get_mut::<fx::TextBox>(e) && b.size != Some(size) {
        // Texto sem caixa ganha uma: as letras passam a medir dela, sem o respiro da tela.
        if b.size.is_none() { b.size = Some(size); fx::box_text(world, e); } else { b.size = Some(size); }
    }
    if let Some(mut l) = world.get_mut::<ListView>(e) && l.def.size != size { l.def.size = size; l.shown = None; }
    let kids: Vec<Entity> = world.get::<Children>(e).map(|c| c.iter().collect()).unwrap_or_default();
    for c in kids { if let Some(mut i) = world.get_mut::<Inner>(c) && i.size != size { i.size = size; } }
}
/// set_size: o tamanho dos itens de tela do objeto (panel, image, button, bar, list, text), em pontos.
pub fn set_size(world: &mut World, id: &str, size: [f32; 2]) {
    for p in parts(world, id) { resize(world, p, size); }
}
/// set_image: troca a imagem do item `image` do objeto (fora de lista; na lista, use "{campo}" no path).
pub fn set_image(world: &mut World, id: &str, path: &str) {
    let gamma = world.contains_resource::<crate::ui_blend::UiGamma>();
    let h = if path.is_empty() { Handle::default() } else { crate::ui_blend::load(world.resource::<AssetServer>(), path.to_string(), gamma) };
    let Some(p) = parts(world, id).into_iter().find(|p| world.get::<ImageNode>(*p).is_some() && world.get::<fx::UiBox>(*p).is_some() && world.get::<fx::ButtonFace>(*p).is_none()) else { return };
    world.entity_mut(p).remove::<PathBind>();
    if let Some(mut img) = world.get_mut::<ImageNode>(p) && img.image != h { img.image = h; }
    // O objeto guarda o caminho novo (relatorio e uma copia do objeto mostram a imagem de agora).
    let e = world.resource::<Index>().0.get(id).copied();
    if let Some(e) = e && world.get::<Obj>(e).is_some_and(|o| o.def.components.image.as_ref().is_some_and(|i| i.path != path))
        && let Some(mut o) = world.get_mut::<Obj>(e) && let Some(i) = o.def.components.image.as_mut() { i.path = path.to_string(); }
}
/// set_rotation de item de tela: graus, positivo = anti-horario.
pub fn set_rotation(world: &mut World, id: &str, deg: f32) {
    for p in parts(world, id) { world.entity_mut(p).insert(Turn(deg)); }
}
/// Aplica o giro e a escala do ui_to no UiTransform (o estilo troca o UiTransform inteiro, entao confere todo quadro;
/// so escreve quando muda). Texto sem caixa ocupa a tela toda: gira e cresce a linha em volta do centro dela, nao da
/// tela, e as copias do contorno andam junto (o canto delas gira e cresce), para sombra e contorno seguirem o texto.
#[allow(clippy::type_complexity)] // sistema do Bevy
fn pose(items: Query<(Entity, Option<&Turn>, Option<&Zoom>, Option<&fx::TextBox>, Option<&Children>), Or<(With<Turn>, With<Zoom>)>>,
    labels: Query<Option<&fx::Inked>, With<fx::TextLabel>>, inks: Query<(&fx::Ink, &Children)>, screen: Res<Screen>, mut tf: Query<&mut UiTransform>) {
    let k = screen.0.min_element() / UI_SHORT_SIDE;
    let mut set = |e: Entity, rot: Rot2, s: f32, at: Option<Val2>| if let Ok(mut u) = tf.get_mut(e) {
        let s = Vec2::splat(s);
        if u.rotation != rot { u.rotation = rot; }
        if u.scale != s { u.scale = s; }
        if let Some(at) = at && u.translation != at { u.translation = at; }
    };
    for (e, t, z, tb, kids) in &items {
        let (rot, s) = (Rot2::degrees(-t.map_or(0.0, |t| t.0)), z.map_or(1.0, |z| z.0));
        let free = tb.is_some_and(|b| b.size.is_none());
        if free { set(e, Rot2::IDENTITY, 1.0, None) } else { set(e, rot, s, None) }
        if tb.is_none() { continue; }
        let (r, sc) = if free { (rot, s) } else { (Rot2::IDENTITY, 1.0) };
        for c in kids.into_iter().flatten() {
            if let Ok(ink) = labels.get(*c) {
                set(*c, r, sc, None);
                for x in ink.into_iter().flat_map(|i| i.0.iter()) { set(*x, r, sc, None); }
            } else if let Ok((d, _)) = inks.get(*c) {
                // Copia do contorno: o canto (d) gira e cresce com o texto.
                let v = (r * d.0 * sc - d.0) * k;
                set(*c, Rot2::IDENTITY, 1.0, Some(Val2::new(Val::Px(v.x), Val::Px(v.y))));
            }
        }
    }
}
/// ui_to: leva os itens de tela do objeto ate `to` em `secs`, no tempo real.
pub fn animate_to(world: &mut World, id: &str, to: Look, secs: f32, curve: tween::Curve) {
    for p in parts(world, id) {
        world.entity_mut(p).insert(Anim { to, from: None, secs: secs.max(0.0), curve, t: 0.0, id: id.to_string() });
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    /// Plays a second of a scene and gives what `look` sees in the world at the end.
    pub(crate) fn seen<T: Send + 'static>(name: &str, objects: serde_json::Value, files: &[(&str, &[u8])], look: impl Fn(&mut World) -> T + Send + Sync + 'static) -> T {
        let root = std::env::temp_dir().join(format!("forja-screen-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        core::ops::create_project(&root, "Screen", "com.test.screen").unwrap();
        let mut s = core::ops::load_scene(&root, "main").unwrap();
        core::ops::upsert(&mut s, objects.as_array().unwrap()).unwrap();
        core::ops::save_scene(&root, "main", &s).unwrap();
        for (path, bytes) in files {
            let p = root.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, bytes).unwrap();
        }
        let got = std::sync::Arc::new(std::sync::Mutex::new(None));
        let g = got.clone();
        let ok = auto::run_with(&root, core::RunPlan { frames: 60, ..default() }, &root.join("out"), move |app| { app.insert_resource(auto::Hook(Box::new(move |w| *g.lock().unwrap() = Some(look(w))))); });
        assert!(ok, "{}", std::fs::read_to_string(root.join("out/report.json")).unwrap_or_default());
        let _ = std::fs::remove_dir_all(&root);
        got.lock().unwrap().take().expect("the run got to its end")
    }
    fn hex(c: Color) -> String { let c = c.to_srgba(); tween::hex(Vec4::new(c.red, c.green, c.blue, c.alpha)) }
    /// The color of the background, of the picture, of the letters and of the full part of the bar of an object: the ones it has.
    fn colors(w: &World, id: &str) -> [String; 4] {
        let tops = parts(w, id);
        let kids: Vec<Entity> = tops.iter().flat_map(|t| w.get::<Children>(*t).into_iter().flat_map(|c| c.iter())).collect();
        let of = |list: &[Entity], f: &dyn Fn(Entity) -> Option<Color>| list.iter().find_map(|x| f(*x)).map(hex).unwrap_or_default();
        [of(&tops, &|x| w.get::<BackgroundColor>(x).map(|c| c.0)), of(&tops, &|x| w.get::<ImageNode>(x).map(|c| c.color)),
            of(&kids, &|x| w.get::<fx::TextLabel>(x).and(w.get::<TextColor>(x)).map(|c| c.0)), of(&kids, &|x| w.get::<fx::BarFill>(x).and(w.get::<BackgroundColor>(x)).map(|c| c.0))]
    }
    fn picture() -> &'static [u8] { core::style::library_image("styles/images/panel_frame.png").unwrap() }

    /// `set_color` paints every item that has a color, and only the object itself: what is inside of a panel is another object.
    #[test]
    fn set_color_paints_every_item_with_a_color() {
        let script = r##"fn on_start() { for id in ["box", "photo", "gauge", "rows", "name", "pages", "word", "go", "both", "lamp", "card"] { set_color(id, "#ff0000"); } }"##;
        let got = seen("set-color", json!([
            {"id": "box", "components": {"panel": {"size": [300, 200], "color": "#102030"}, "script": {"path": "scripts/t.rhai"}}},
            {"id": "inside", "parent": "box", "components": {"panel": {"size": [100, 40], "color": "#405060"}}},
            {"id": "photo", "components": {"image": {"path": "images/a.png", "size": [100, 100]}}},
            {"id": "gauge", "components": {"bar": {"value": 0.5}}},
            {"id": "row", "active": false, "components": {"panel": {"size": [280, 40]}}},
            {"id": "rows", "components": {"list": {"item": "row"}}},
            {"id": "name", "components": {"text_field": {}}},
            {"id": "pages", "components": {"tabs": {"labels": ["A", "B"]}}},
            {"id": "word", "components": {"text": {"text": "Hi"}}},
            {"id": "go", "components": {"button": {"label": "Go", "action": "go", "color": "#112233"}}},
            {"id": "both", "components": {"panel": {"size": [100, 40], "color": "#102030"}, "text": {"text": "Hi"}}},
            {"id": "lamp", "components": {"light": {"kind": "point", "intensity": 1000}}},
            {"id": "card", "components": {"sprite": {"image": "images/a.png"}}},
        ]), &[("scripts/t.rhai", script.as_bytes()), ("images/a.png", picture())], |w| {
            let screen = ["box", "inside", "photo", "gauge", "rows", "name", "pages", "word", "go", "both"].map(|id| (id, colors(w, id)));
            let solid = |id: &str| w.resource::<Index>().0[id];
            let lamp = hex(w.get::<PointLight>(solid("lamp")).unwrap().color);
            let card = w.resource::<Assets<StandardMaterial>>().get(&w.get::<MeshMaterial3d<StandardMaterial>>(solid("card")).unwrap().0).map(|m| hex(m.base_color));
            (screen, lamp, card)
        });
        let of = |id: &str| got.0.iter().find(|x| x.0 == id).unwrap().1.clone();
        let red = "#ff0000";
        for id in ["box", "rows", "name", "pages"] { assert_eq!(of(id)[0], red, "the background of '{id}'"); }
        assert_eq!(of("inside")[0], "#405060", "the panel inside of the painted one is another object");
        assert_eq!(of("photo")[1], red, "the picture");
        assert_eq!(of("gauge")[3], red, "the full part of the bar");
        assert_eq!(of("word")[2], red, "the text");
        assert_eq!((of("go")[2].as_str(), of("go")[0].as_str()), (red, "#112233"), "the words of a button, not its face");
        assert_eq!((of("both")[2].as_str(), of("both")[0].as_str()), (red, "#102030"), "a panel with a text of its own: the text, or nobody could read it");
        assert_eq!((got.1.as_str(), got.2.as_deref()), (red, Some(red)), "the light and the sprite, as color_to does");
    }

    /// The color of a script keeps the transparency of the item and goes over its style, until another style.
    #[test]
    fn a_color_from_a_script_keeps_the_transparency_and_stays_over_the_style() {
        let script = r##"
            fn on_start() { fade_to("faded", 0.5, 0.0); for id in ["ghost", "back"] { ui_to(id, #{alpha: 0.5}, 0.0); } }
            fn on_update(dt) {
                let n = get_var("n", 0) + 1; set_var("n", n);
                if n == 10 {
                    for id in ["faded", "ghost", "back", "flat", "framed", "again", "clear"] { set_color(id, "#ff0000"); }
                    color_to("slow", "#ff0000", 0.4, "linear");
                }
                if n == 22 { set_var("half", color("slow")); }
                if n == 30 { set_theme("night"); set_style("again", "other"); ui_to("back", #{alpha: 1.0}, 0.0); set_color("clear", "#00ff0040"); }
                if n == 40 { fade_to("again", 0.5, 0.0); }
                if n == 58 { set_var("read", ["faded", "ghost", "flat", "framed", "clear", "slow"].map(|id| color(id))); }
            }"##;
        let panel = |id: &str, style: &str| json!({"id": id, "components": {"panel": {"size": [100, 40], "color": "#102030", "style": style}}});
        let photo = |id: &str| json!({"id": id, "components": {"image": {"path": "images/a.png", "size": [100, 100]}}});
        let (got, half, read) = seen("keep-color", json!([
            {"id": "faded", "components": {"panel": {"size": [100, 40], "color": "#102030"}, "script": {"path": "scripts/t.rhai"}}},
            photo("ghost"), photo("back"), photo("clear"), panel("flat", "flat"), panel("framed", "framed"), panel("again", "flat"), panel("slow", "flat"),
        ]), &[
            ("scripts/t.rhai", script.as_bytes()), ("images/a.png", picture()), ("styles/images/panel_frame.png", picture()),
            ("styles/flat.style.json", br##"{"background": "#0000ff"}"##), ("styles/other.style.json", br##"{"background": "#00ffff"}"##),
            ("styles/framed.style.json", br##"{"image": "styles/images/panel_frame.png", "slices": [32, 32, 32, 32], "image_color": "#ffffff"}"##),
            ("styles/day.theme.json", br##"{"default": true, "colors": {}}"##), ("styles/night.theme.json", br##"{"colors": {}}"##),
        ], |w| {
            let got = ["faded", "ghost", "back", "clear", "flat", "framed", "again", "slow"].map(|id| (id, colors(w, id)));
            let var = |k: &str| script::with(w, |s| s.vars.get(k).cloned());
            (got, format!("{:?}", var("half")), format!("{:?}", var("read")))
        });
        let of = |id: &str, i: usize| got.iter().find(|x| x.0 == id).unwrap().1[i].clone();
        assert_eq!(of("faded", 0), "#ff000080", "half faded by fade_to: the new color too");
        assert_eq!(of("ghost", 1), "#ff000080", "half transparent by ui_to: the new color too");
        assert_eq!(of("back", 1), "#ff0000", "and it comes back whole, in the new color");
        assert_eq!(of("clear", 1), "#00ff0040", "a color with a transparency of its own");
        assert_eq!(of("flat", 0), "#ff0000", "another theme paints the item again: the color of the script stays");
        assert_eq!((of("framed", 1).as_str(), of("framed", 0).as_str()), ("#ff0000", "#00000000"), "a style with a picture: the picture gets the color, with no background behind");
        assert_eq!(of("again", 0), "#00ffff80", "another style takes over, and fade_to does not bring the old color back");
        assert_eq!(of("slow", 0), "#ff0000");
        assert!(half.contains("#80007f") || half.contains("#7f0080") || half.contains("#800080"), "color_to leaves from the color that is on the screen, the one of the style: {half}");
        assert_eq!(read.matches("#ff0000").count(), 5, "color() gives the color asked for, without the transparency of fade_to and ui_to: {read}");
        assert!(read.contains("#00ff0040"), "{read}");
    }

    #[test]
    fn item_da_lista_troca_os_campos() {
        let item = serde_json::json!({"nome": "Espada", "preco": 30, "icone": "espada"});
        assert_eq!(fill_str("{nome} - {preco}", &item, 4), "Espada - 30");
        assert_eq!(fill_str("icones/{icone}.png", &item, 4), "icones/espada.png");
        assert_eq!(fill_str("#{index}", &item, 4), "#4");
        assert_eq!(fill_str("{item}", &serde_json::json!("ola"), 0), "ola");
    }

    #[test]
    fn item_dentro_do_painel_conta_da_area_de_dentro() {
        // Painel 300 x 200 com margem 12: um filho 100 x 40 no canto de baixo a direita.
        let r = core::ui_rect_in(Anchor::BottomRight, [0.0, 0.0], [100.0, 40.0], [300.0, 200.0], 12.0);
        assert_eq!(r, [188.0, 148.0, 100.0, 40.0]);
        let c = core::ui_rect_in(Anchor::Center, [0.0, 10.0], [100.0, 40.0], [300.0, 200.0], 12.0);
        assert_eq!(c, [100.0, 90.0, 100.0, 40.0]);
    }

    /// Item 23: o teclado do celular manda o texto inteiro; cortado no maximo; Concluir confirma e fecha.
    #[test]
    fn teclado_do_celular_escreve_no_campo() {
        use crate::device::Typed;
        let def: core::TextField = serde_json::from_value(serde_json::json!({"max_length": 5})).unwrap();
        let mut fl = Field { def, text: String::new(), label: Entity::PLACEHOLDER, done: false };
        let (mut inp, mut focus) = (Input { typing: true, ..Default::default() }, Focus(Some(Entity::PLACEHOLDER)));
        phone_text(&mut inp, &mut focus, &mut fl, "Joã", Typed::Typing);
        assert_eq!(fl.text, "Joã");
        assert!(focus.0.is_some(), "digitando: o campo continua aberto");
        phone_text(&mut inp, &mut focus, &mut fl, "Joãozinho\n", Typed::Done);
        assert_eq!((fl.text.as_str(), fl.done, focus.0, inp.typing), ("Joãoz", true, None, false));
        // Voltar fecha sem confirmar e guarda o texto; campo de numeros filtra o que foi colado.
        fl.done = false;
        focus.0 = Some(Entity::PLACEHOLDER);
        phone_text(&mut inp, &mut focus, &mut fl, "Ana", Typed::Closed);
        assert_eq!((fl.text.as_str(), fl.done, focus.0), ("Ana", false, None));
        fl.def.keyboard = core::Keyboard::Number;
        phone_text(&mut inp, &mut focus, &mut fl, "1a2-3", Typed::Typing);
        assert_eq!(fl.text, "123");
        assert_eq!(shown(&fl), "123");
        fl.def.password = true;
        fl.text = "çã3".into();
        assert_eq!(shown(&fl), "\u{2022}\u{2022}\u{2022}", "one dot for each letter, not for each byte");
    }

    #[test]
    fn teclado_sobe_a_tela_so_o_preciso() {
        // Tela de 800, teclado de 40%: as teclas comecam em 480.
        assert_eq!(keyboard_lift(800.0, 0.4, 300.0), 0.0, "campo acima do teclado: nao sobe");
        assert!((keyboard_lift(800.0, 0.4, 700.0) - 236.0).abs() < 0.01, "campo embaixo: sobe ate 16 acima das teclas");
        assert!((keyboard_lift(800.0, 0.4, 2000.0) - 320.0).abs() < 0.01, "nunca mais que o teclado");
        assert_eq!(keyboard_lift(800.0, 0.0, 700.0), 0.0);
    }

    #[test]
    fn toque_pega_o_item_de_cima() {
        let mut h = Hits::default();
        let e = Entity::PLACEHOLDER;
        h.list.push((Rect::new(0.0, 0.0, 100.0, 100.0), 1, Hit::Action("pular".into()), None));
        h.list.push((Rect::new(0.0, 0.0, 300.0, 300.0), 5, Hit::Block, None));
        h.list.push((Rect::new(10.0, 10.0, 50.0, 50.0), 9, Hit::Row(e, 2, Some("comprar".into())), None));
        assert_eq!(h.pick(Vec2::new(20.0, 20.0)), Some(&Hit::Row(e, 2, Some("comprar".into()))), "botao da linha por cima do painel");
        assert_eq!(h.pick(Vec2::new(80.0, 80.0)), Some(&Hit::Block), "painel por cima segura o toque no botao de tras");
        assert_eq!(h.pick(Vec2::new(400.0, 400.0)), None);
    }
}
