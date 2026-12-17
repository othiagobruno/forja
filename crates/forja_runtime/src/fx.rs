//! Camera que segue, som e interface. As particulas moram em particles.rs.
use crate::{core::*, input::Input, *};

#[derive(Component)]
pub struct Follow { pub target: String, pub speed: f32, pub offset: Option<Vec3> }
#[derive(Component)]
pub struct TextLabel { pub(crate) size: f32 }
#[derive(Component)]
pub(crate) struct TextBox(pub(crate) [f32; 2]);
#[derive(Component)]
pub(crate) struct UiBox(pub Anchor, pub [f32; 2], pub [f32; 2]);
#[derive(Component)]
pub(crate) struct Knob(String);
#[derive(Component)]
pub(crate) struct ButtonFace(pub(crate) String, pub(crate) Color);
#[derive(Component)]
pub struct BarFill(pub f32);

/// Nunito, licenca OFL: tem todos os acentos do portugues.
const FONT: &[u8] = include_bytes!("../assets/Nunito.ttf");
pub(crate) fn font(size: f32) -> TextFont { TextFont { font_size: FontSize::Px(size), weight: FontWeight(800), ..default() } }

/// Respiro lateral dos textos, em pontos.
const SIDE: f32 = 16.0;

pub fn plugin(app: &mut App) {
    let _ = app.world_mut().resource_mut::<Assets<Font>>().insert(AssetId::default(), Font::from_bytes(FONT.to_vec()));
    app.add_systems(Update, (layout.run_if(layout_dirty), controls))
        .add_systems(PostUpdate, (follow.before(TransformSystems::Propagate), words.before(bevy::ui::UiSystems::Prepare)));
}

/// Texto de tela que veio de `@chave`: guarda a chave e o que mostra, para trocar na hora quando o idioma muda.
#[derive(Component)]
pub struct Keyed { pub key: String, pub vars: serde_json::Map<String, serde_json::Value>, pub shown: String }

/// Texto da chave com os valores (`{n}`) no idioma atual.
pub(crate) fn keyed_text(s: &crate::script::Shared, key: &str, vars: &serde_json::Map<String, serde_json::Value>) -> String {
    core::lang::key_of(key).map_or_else(|| key.to_string(), |k| s.langs.text(&s.lang, k, vars))
}

/// `@chave` em qualquer texto de tela (texto, botao, campo, abas, lista, set_text) vira o texto do idioma atual.
/// Troca de idioma (ou arquivo de idioma salvo) redesenha so os textos com chave. Sem chave na tela: nada roda.
#[allow(clippy::type_complexity)] // sistema do Bevy
fn words(scripts: Option<Res<crate::script::Scripts>>, mut q: ParamSet<(Query<(Entity, &mut bevy::ui::widget::Text, Option<&mut Keyed>), Changed<bevy::ui::widget::Text>>, Query<(&mut bevy::ui::widget::Text, &mut Keyed)>)>, keyed: Query<(), With<Keyed>>, mut seen: Local<u64>, mut cmds: Commands) {
    let Some(sc) = scripts else { return };
    if keyed.is_empty() && !q.p0().iter().any(|(_, t, _)| core::lang::key_of(&t.0).is_some()) { return; }
    let s = sc.shared.lock().unwrap();
    if s.lang_gen != *seen {
        *seen = s.lang_gen;
        for (mut t, mut k) in &mut q.p1() {
            // Trocado por fora no mesmo quadro (set_text com outro texto): quem decide e o laco de baixo.
            if t.0 != k.shown { continue; }
            let now = keyed_text(&s, &k.key, &k.vars);
            if t.0 != now { t.0 = now.clone(); }
            k.shown = now;
        }
    }
    for (e, mut t, k) in &mut q.p0() {
        if k.as_ref().is_some_and(|k| k.shown == t.0) { continue; }
        if core::lang::key_of(&t.0).is_some() {
            let key = std::mem::take(&mut t.0);
            t.0 = s.text(&key);
            let shown = t.0.clone();
            match k { Some(mut k) => { k.key = key; k.vars.clear(); k.shown = shown; } None => { cmds.entity(e).insert(Keyed { key, vars: Default::default(), shown }); } }
        } else if k.is_some() {
            cmds.entity(e).remove::<Keyed>();
        }
    }
}

/// Para o relatorio do run: cada texto de tela com chave, o objeto dono e o que aparece agora.
pub fn keys(world: &mut World) -> Vec<serde_json::Value> {
    let mut out: Vec<(String, String, String)> = vec![];
    let mut q = world.query::<(Entity, &Keyed)>();
    for (e, k) in q.iter(world) {
        let mut x = e;
        let id = loop {
            if let Some(o) = world.get::<OwnedBy>(x) { break world.get::<Obj>(o.0).map(|o| o.def.id.clone()).unwrap_or_default(); }
            match world.get::<ChildOf>(x) { Some(p) => x = p.parent(), None => break String::new() }
        };
        out.push((id, k.key.clone(), k.shown.clone()));
    }
    out.sort();
    out.into_iter().map(|(id, key, shown)| serde_json::json!({"id": id, "key": key, "shown": shown})).collect()
}

fn follow(mut cams: Query<(&mut Follow, &mut Transform)>, targets: Query<&Transform, Without<Follow>>, edit: Option<Res<EditMode>>, ix: Res<Index>, time: Res<Time<Virtual>>) {
    if edit.is_some() { return; }
    for (mut f, mut t) in &mut cams {
        let Some(g) = ix.0.get(&f.target).and_then(|e| targets.get(*e).ok()) else { continue };
        let off = *f.offset.get_or_insert(t.translation - g.translation);
        let k = 1.0 - (-f.speed * time.delta_secs()).exp();
        t.translation = t.translation.lerp(g.translation + off, k);
    }
}

pub fn ui(world: &mut World, e: Entity, c: &Components) {
    // A interface fica em entidades proprias, presas ao objeto por OwnedBy, para nao herdar a posicao 3D.
    let mut tops = vec![];
    nodes(world, c, &mut tops);
    for t in tops { world.entity_mut(t).insert(OwnedBy(e)); }
}
/// Nos de tela dos componentes, sem dono: o objeto (ui) ou uma linha de lista (screen.rs) prende os de cima.
pub(crate) fn nodes(world: &mut World, c: &Components, out: &mut Vec<Entity>) {
    let abs = || Node { position_type: PositionType::Absolute, ..default() };
    let round = |n: Node, r: f32| Node { border_radius: BorderRadius::all(Val::Percent(r)), ..n };
    if let Some(t) = &c.text {
        let f = t.anchor.fraction();
        let pick = |v: f32| if v == 0.0 { (JustifyContent::FlexStart, AlignItems::FlexStart) } else if v == 0.5 { (JustifyContent::Center, AlignItems::Center) } else { (JustifyContent::FlexEnd, AlignItems::FlexEnd) };
        let label = world.spawn((bevy::prelude::Text::new(t.text.clone()), TextColor(spawn::color(&t.color)), font(t.size),
            TextShadow { offset: Vec2::splat(1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.45) }, TextLayout::justify(if f[0] == 0.0 { Justify::Left } else if f[0] == 0.5 { Justify::Center } else { Justify::Right }), TextLabel { size: t.size })).id();
        if let Some(s) = &t.style { world.entity_mut(label).insert((crate::style::Styled::new(s), crate::style::StyledText)); }
        out.push(world.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: pick(f[0]).0, align_items: pick(f[1]).1, ..abs() }, TextBox(t.offset))).add_child(label).id());
    }
    if let Some(b) = &c.button {
        let col = spawn::color(&b.color);
        let label = world.spawn((bevy::prelude::Text::new(b.label.clone()), font(20.0), TextLabel { size: 20.0 })).id();
        let n = Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() };
        let square = (b.size[0] - b.size[1]).abs() < 1.0;
        let n = if square { round(n, 50.0) } else { Node { border_radius: BorderRadius::all(px(18)), ..n } };
        let face = world.spawn((n, BackgroundColor(col), UiBox(b.anchor, b.offset, b.size), ButtonFace(b.action.clone(), col), crate::screen::Touchable(if b.disabled { crate::screen::Hit::Block } else { crate::screen::Hit::Action(b.action.clone()) }, 0.0))).add_child(label).id();
        out.push(face);
        if let Some(s) = &b.style { world.entity_mut(face).insert(crate::style::Styled { disabled: b.disabled, ..crate::style::Styled::new(s) }); world.entity_mut(label).insert(crate::style::StyledText); }
    }
    if let Some(j) = &c.joystick {
        let knob = world.spawn((round(Node { width: Val::Percent(44.0), height: Val::Percent(44.0), ..abs() }, 50.0), BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.75)), Knob(j.action.clone()))).id();
        // O dedo pega 16 pontos fora do circulo.
        out.push(world.spawn((round(abs(), 50.0), BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.28)), UiBox(j.anchor, j.offset, [j.size; 2]), crate::screen::Touchable(crate::screen::Hit::Action(j.action.clone()), 16.0))).add_child(knob).id());
    }
    if let Some(b) = &c.bar {
        let fill = world.spawn((round(Node { height: Val::Percent(100.0), ..default() }, 50.0), BackgroundColor(spawn::color(&b.color)), BarFill(b.value))).id();
        let track = world.spawn((round(abs(), 50.0), BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.4)), UiBox(b.anchor, b.offset, b.size))).add_child(fill).id();
        out.push(track);
        if let Some(s) = &b.style { world.entity_mut(track).insert(crate::style::Styled::new(s)); }
    }
    crate::screen::nodes(world, c, out);
}
/// Liga um elemento de interface ao seu objeto; some junto com ele.
#[derive(Component, Clone)]
#[relationship(relationship_target = Owns)]
pub struct OwnedBy(pub Entity);
#[derive(Component)]
#[relationship_target(relationship = OwnedBy, linked_spawn)]
pub struct Owns(Vec<Entity>);

/// O layout so refaz as contas quando a tela muda de tamanho ou um item nasce, anda ou troca de pai.
#[allow(clippy::type_complexity)] // sistema do Bevy
fn layout_dirty(screen: Res<Screen>, boxes: Query<(), Or<(Changed<UiBox>, Changed<TextBox>, Added<TextLabel>, Added<crate::screen::Slice>, Added<crate::screen::Round>)>>,
    moved: Query<(), (With<Node>, Or<(Changed<ChildOf>, Changed<crate::screen::Inner>)>)>) -> bool {
    screen.is_changed() || !boxes.is_empty() || !moved.is_empty()
}
#[allow(clippy::type_complexity)] // sistema do Bevy
pub(crate) fn layout(screen: Res<Screen>, mut boxes: Query<(&UiBox, &mut Node, Option<&ChildOf>, Option<&crate::screen::Round>), Without<TextBox>>,
    mut texts: Query<(&TextBox, &mut Node, Option<&ChildOf>), Without<UiBox>>, mut fonts: Query<(&TextLabel, &mut TextFont)>,
    inner: Query<&crate::screen::Inner>, mut slices: Query<(&crate::screen::Slice, &mut ImageNode)>) {
    if screen.0.min_element() <= 0.0 { return; }
    let s = [screen.0.x, screen.0.y];
    let k = screen.0.min_element() / UI_SHORT_SIDE;
    // Item dentro de panel, image ou linha de lista conta da area de dentro do pai (ui_rect_in), sem area segura.
    let room = |up: Option<&ChildOf>| up.and_then(|p| inner.get(p.parent()).ok());
    for (b, mut n, up, round) in &mut boxes {
        let r = match room(up) { Some(i) => ui_rect_in(b.0, b.1, b.2, i.size, i.pad).map(|v| v * k), None => ui_rect(b.0, b.1, b.2, s) };
        let want = (px(r[0]), px(r[1]), px(r[2]), px(r[3]));
        if (n.left, n.top, n.width, n.height) != want { (n.left, n.top, n.width, n.height) = want; }
        if let Some(rd) = round { let want = BorderRadius::all(px(rd.0 * k)); if n.border_radius != want { n.border_radius = want; } }
    }
    let i = safe_insets(s);
    for (t, mut n, up) in &mut texts {
        let pad = match room(up) { Some(r) => UiRect::all(px(r.pad * k)), None => UiRect { top: px(i[0]), right: px(i[1] + SIDE * k), bottom: px(i[2]), left: px(i[3] + SIDE * k) } };
        let want = (px(t.0[0] * k), px(t.0[1] * k), pad);
        if (n.left, n.top, n.padding) != want { (n.left, n.top, n.padding) = want; }
    }
    for (l, mut f) in &mut fonts { let want = FontSize::Px(l.size * k); if f.font_size != want { f.font_size = want; } }
    // 9 fatias: canto = pixels da imagem x slice_scale x k (o Bevy limita pelo tamanho do item).
    for (sl, mut img) in &mut slices {
        if let bevy::ui::widget::NodeImageMode::Sliced(t) = &img.image_mode && t.max_corner_scale != sl.0 * k
            && let bevy::ui::widget::NodeImageMode::Sliced(t) = &mut img.image_mode { t.max_corner_scale = sl.0 * k; }
    }
}
fn controls(inp: Res<Input>, mut knobs: Query<(&Knob, &mut Node), Without<BarFill>>, mut faces: Query<(&ButtonFace, &mut BackgroundColor), Without<crate::style::Styled>>, mut bars: Query<(&BarFill, &mut Node), Without<Knob>>) {
    for (k, mut n) in &mut knobs {
        let v = inp.axes.get(&k.0).copied().unwrap_or_default();
        (n.left, n.top) = (Val::Percent(28.0 + v.x * 28.0), Val::Percent(28.0 - v.y * 28.0));
    }
    for (f, mut c) in &mut faces { let want = if inp.held.contains(&f.0) { f.1.lighter(0.18) } else { f.1 }; if c.0 != want { c.0 = want; } }
    for (b, mut n) in &mut bars { let want = Val::Percent(b.0.clamp(0.0, 1.0) * 100.0); if n.width != want { n.width = want; } }
}
