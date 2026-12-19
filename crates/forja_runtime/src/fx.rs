//! Camera que segue, som e interface. As particulas moram em particles.rs.
use crate::{core::*, input::Input, *};

#[derive(Component)]
pub struct Follow { pub target: String, pub speed: f32, pub offset: Option<Vec3> }
#[derive(Component)]
pub struct TextLabel { pub(crate) size: f32 }
/// Caixa de um texto de tela: deslocamento e, com `width`, a caixa [largura, altura] (altura 0 = a altura toda) que o
/// anchor posiciona como uma imagem. Em pontos.
#[derive(Component)]
pub(crate) struct TextBox { pub(crate) off: [f32; 2], pub(crate) size: Option<[f32; 2]>, pub(crate) anchor: Anchor }
/// Sombra do texto em pontos (o layout multiplica pelo tamanho da tela).
#[derive(Component)]
pub(crate) struct ShadowAt(pub [f32; 2]);
/// Copia do texto atras dele, para o contorno (como o Outline do Unity): o canto para onde ela anda, em pontos.
#[derive(Component)]
pub(crate) struct Ink(pub Vec2);
/// Texto com contorno: as copias que seguem o texto e o tamanho dele.
#[derive(Component)]
pub(crate) struct Inked(pub(crate) Vec<Entity>);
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
        .add_systems(PostUpdate, (follow.before(TransformSystems::Propagate), (words, ink).chain().before(bevy::ui::UiSystems::Prepare)));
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
            match k { Some(mut k) => { k.key = key; k.vars.clear(); k.shown = shown; } None => { cmds.entity(e).try_insert(Keyed { key, vars: Default::default(), shown }); } }
        } else if k.is_some() {
            cmds.entity(e).try_remove::<Keyed>();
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
    if tops.is_empty() { return; }
    // Ordem de desenho = ordem da cena, como os irmaos no Unity (o de baixo na lista fica na frente). Sem isto o Bevy
    // desenha irmaos de tipos diferentes na ordem em que os guarda. Itens do mesmo objeto: fundo antes, texto por cima.
    let rank = rank(world, e);
    sort_parts(world, &mut tops);
    for (i, t) in tops.into_iter().enumerate() { world.entity_mut(t).insert((OwnedBy(e), ZIndex(rank.saturating_mul(8).saturating_add(i as i32)))); }
}
/// Posicao do objeto na cena (ordem de desenho dos itens de tela). Objeto criado pelo script: depois de todos.
#[derive(Resource, Default)]
struct Ranks { scene: usize, of: HashMap<String, i32>, next: i32 }
fn rank(world: &mut World, e: Entity) -> i32 {
    let id = world.get::<Obj>(e).map(|o| o.def.id.clone()).unwrap_or_default();
    let scene = world.get_resource::<Current>().and_then(|c| c.scene.clone());
    let mut r = world.get_resource_or_insert_with(Ranks::default);
    let key = scene.as_ref().map_or(0, |s| std::sync::Arc::as_ptr(s) as usize);
    if r.scene != key {
        r.scene = key;
        r.of = scene.iter().flat_map(|s| s.objects.iter()).enumerate().map(|(i, o)| (o.id.clone(), i as i32)).collect();
        r.next = r.of.len() as i32;
    }
    if let Some(&i) = r.of.get(&id) { return i; }
    r.next += 1;
    r.next
}
/// Itens de tela de um objeto do fundo para a frente: painel, lista, imagem, barra, campo e abas, controle, botao, texto.
pub(crate) fn sort_parts(world: &World, tops: &mut [Entity]) {
    let kind = |t: &Entity| {
        let t = *t;
        let kid = |f: &dyn Fn(Entity) -> bool| world.get::<Children>(t).is_some_and(|c| c.iter().any(f));
        if world.get::<TextBox>(t).is_some() { 7 } else if world.get::<ButtonFace>(t).is_some() { 6 }
        else if world.get::<crate::screen::Field>(t).is_some() || world.get::<crate::screen::TabRow>(t).is_some() { 4 }
        else if world.get::<crate::screen::ListView>(t).is_some() { 1 }
        else if kid(&|x| world.get::<BarFill>(x).is_some()) { 3 } else if kid(&|x| world.get::<Knob>(x).is_some()) { 5 }
        else if world.get::<ImageNode>(t).is_some() { 2 } else { 0 }
    };
    tops.sort_by_key(kind);
}
/// Nos de tela dos componentes, sem dono: o objeto (ui) ou uma linha de lista (screen.rs) prende os de cima.
pub(crate) fn nodes(world: &mut World, c: &Components, out: &mut Vec<Entity>) {
    let abs = || Node { position_type: PositionType::Absolute, ..default() };
    let round = |n: Node, r: f32| Node { border_radius: BorderRadius::all(Val::Percent(r)), ..n };
    if let Some(t) = &c.text {
        let f = t.anchor.fraction();
        let fx = t.align.map_or(f[0], |a| match a { TextAlign::Left => 0.0, TextAlign::Center => 0.5, TextAlign::Right => 1.0 });
        let fy = t.valign.map_or(f[1], |v| match v { TextValign::Top => 0.0, TextValign::Middle => 0.5, TextValign::Bottom => 1.0 });
        let pick = |v: f32| if v == 0.0 { (JustifyContent::FlexStart, AlignItems::FlexStart) } else if v == 0.5 { (JustifyContent::Center, AlignItems::Center) } else { (JustifyContent::FlexEnd, AlignItems::FlexEnd) };
        let justify = TextLayout::justify(if fx == 0.0 { Justify::Left } else if fx == 0.5 { Justify::Center } else { Justify::Right });
        // Com width, a caixa tem o tamanho pedido e o texto quebra dentro dela; sem, o texto fica do tamanho dele.
        let boxed = t.width > 0.0;
        let line = (t.line_spacing != 1.0).then(|| bevy::text::LineHeight::RelativeToFont(1.2 * t.line_spacing.max(0.1)));
        let leaf = || if boxed { Node { width: Val::Percent(100.0), ..default() } } else { Node::default() };
        let label = world.spawn((bevy::prelude::Text::new(t.text.clone()), TextColor(spawn::color(&t.color)), font(t.size), justify, TextLabel { size: t.size }, leaf())).id();
        if let Some(l) = line { world.entity_mut(label).insert(l); }
        if let Some(sh) = &t.shadow { world.entity_mut(label).insert((TextShadow { offset: Vec2::from(sh.offset), color: spawn::color(&sh.color) }, ShadowAt(sh.offset))); }
        if let Some(s) = &t.style { world.entity_mut(label).insert((crate::style::Styled::new(s), crate::style::StyledText)); }
        let (jc, ai) = (if boxed { JustifyContent::FlexStart } else { pick(f[0]).0 }, pick(fy).1);
        let full = Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: jc, align_items: ai, ..abs() };
        let size = boxed.then_some([t.width, t.height]);
        let n = world.spawn((full.clone(), TextBox { off: t.offset, size, anchor: t.anchor })).id();
        // Contorno: 4 copias na cor do contorno, uma em cada canto, desenhadas antes (atras) do texto.
        if let Some(o) = t.outline.as_ref().filter(|o| o.width > 0.0) {
            let copies: Vec<Entity> = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].iter().map(|&(x, y)| {
                let c = world.spawn((bevy::prelude::Text::new(""), TextColor(spawn::color(&o.color)), font(t.size), justify, leaf())).id();
                if let Some(l) = line { world.entity_mut(c).insert(l); }
                world.spawn((full.clone(), Ink(Vec2::new(x, y) * o.width), ChildOf(n))).add_child(c);
                c
            }).collect();
            world.entity_mut(label).insert(Inked(copies));
        }
        world.entity_mut(n).add_child(label);
        if t.rotation != 0.0 { world.entity_mut(n).insert(crate::screen::Turn(t.rotation)); }
        out.push(n);
    }
    if let Some(b) = &c.button {
        let col = spawn::color(&b.color);
        let label = world.spawn((bevy::prelude::Text::new(b.label.clone()), font(20.0), TextLabel { size: 20.0 })).id();
        let n = Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..abs() };
        let square = (b.size[0] - b.size[1]).abs() < 1.0;
        let n = if square { round(n, 50.0) } else { Node { border_radius: BorderRadius::all(px(18)), ..n } };
        let face = world.spawn((n, BackgroundColor(col), UiBox(b.anchor, b.offset, b.size), ButtonFace(b.action.clone(), col), crate::screen::Touchable(if b.disabled { crate::screen::Hit::Block } else { crate::screen::Hit::Action(b.action.clone()) }, 0.0))).add_child(label).id();
        if b.rotation != 0.0 { world.entity_mut(face).insert(crate::screen::Turn(b.rotation)); }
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
fn layout_dirty(screen: Res<Screen>, boxes: Query<(), Or<(Changed<UiBox>, Changed<TextBox>, Added<TextLabel>, Added<ShadowAt>, Added<crate::screen::Slice>, Added<crate::screen::Round>, Added<crate::screen::Spread>)>>,
    moved: Query<(), (With<Node>, Or<(Changed<ChildOf>, Changed<crate::screen::Inner>)>)>) -> bool {
    screen.is_changed() || !boxes.is_empty() || !moved.is_empty()
}
#[allow(clippy::type_complexity, clippy::too_many_arguments)] // sistema do Bevy
pub(crate) fn layout(screen: Res<Screen>, mut boxes: Query<(&UiBox, &mut Node, Option<&ChildOf>, Option<&crate::screen::Round>, Option<&crate::screen::Spread>), Without<TextBox>>,
    mut texts: Query<(&TextBox, &mut Node, Option<&ChildOf>, Option<&Children>), Without<UiBox>>, mut fonts: Query<(&TextLabel, &mut TextFont)>,
    mut inks: Query<(&Ink, &mut Node), (Without<TextBox>, Without<UiBox>)>, mut shadows: Query<(&ShadowAt, &mut TextShadow), Without<crate::style::StyledText>>,
    mut inner: Query<&mut crate::screen::Inner>, mut slices: Query<(&crate::screen::Slice, &mut ImageNode)>,
    spread: Query<(Entity, &UiBox, &crate::screen::Spread, Option<&ChildOf>, Option<&Children>)>, ups: Query<&ChildOf>) {
    if screen.0.min_element() <= 0.0 { return; }
    let s = [screen.0.x, screen.0.y];
    let k = screen.0.min_element() / UI_SHORT_SIDE;
    // Item dentro de panel, image ou linha de lista conta da area de dentro do pai (ui_rect_in), sem area segura.
    // stretch: o que estica tem a area de dentro (Inner) do tamanho novo. De fora para dentro, para o filho que
    // tambem estica (ou ancora a direita) contar do tamanho certo no mesmo quadro.
    if !spread.is_empty() {
        let depth = |mut e: Entity| { let mut d = 0; while let Ok(p) = ups.get(e) { e = p.parent(); d += 1; } d };
        let mut order: Vec<(u32, Entity)> = spread.iter().map(|(e, ..)| (depth(e), e)).collect();
        order.sort_unstable();
        for (_, e) in order {
            let Ok((_, b, st, up, kids)) = spread.get(e) else { continue };
            let room = up.and_then(|p| inner.get(p.parent()).ok()).map(|i| (i.size, i.pad));
            let r = place(b, Some(st.0), room, s, k);
            let size = [r[2] / k, r[3] / k];
            for c in kids.into_iter().flatten() { if let Ok(mut i) = inner.get_mut(*c) && i.size != size { i.size = size; } }
        }
    }
    let room = |up: Option<&ChildOf>| up.and_then(|p| inner.get(p.parent()).ok()).map(|i| (i.size, i.pad));
    for (b, mut n, up, round, st) in &mut boxes {
        let r = place(b, st.map(|x| x.0), room(up), s, k);
        let want = (px(r[0]), px(r[1]), px(r[2]), px(r[3]));
        if (n.left, n.top, n.width, n.height) != want { (n.left, n.top, n.width, n.height) = want; }
        if let Some(rd) = round { let want = BorderRadius::all(px(rd.0 * k)); if n.border_radius != want { n.border_radius = want; } }
    }
    let i = safe_insets(s);
    for (t, mut n, up, kids) in &mut texts {
        let inside = up.and_then(|p| inner.get(p.parent()).ok());
        let (want, pad) = match t.size {
            // Sem caixa: a tela (ou o painel) toda, com 16 pontos de respiro nos lados da tela.
            None => {
                let pad = match inside { Some(r) => UiRect::all(px(r.pad * k)), None => UiRect { top: px(i[0]), right: px(i[1] + SIDE * k), bottom: px(i[2]), left: px(i[3] + SIDE * k) } };
                ((px(t.off[0] * k), px(t.off[1] * k), Val::Percent(100.0), Val::Percent(100.0)), pad)
            }
            // Caixa: posta pelo anchor como uma imagem; altura 0 = a altura toda, com o texto alinhado nela.
            Some([w, h]) => {
                let reg = match inside { Some(r) => [r.pad * k, r.pad * k, (r.size[0] - 2.0 * r.pad).max(0.0) * k, (r.size[1] - 2.0 * r.pad).max(0.0) * k], None => [i[3], i[0], s[0] - i[1] - i[3], s[1] - i[0] - i[2]] };
                let f = t.anchor.fraction();
                let (w, h) = (w.max(0.0) * k, h.max(0.0) * k);
                let left = reg[0] + f[0] * (reg[2] - w) + t.off[0] * k;
                let (top, tall) = if h > 0.0 { (reg[1] + f[1] * (reg[3] - h) + t.off[1] * k, h) } else { (reg[1] + t.off[1] * k, reg[3]) };
                ((px(left), px(top), px(w), px(tall)), UiRect::ZERO)
            }
        };
        if (n.left, n.top, n.width, n.height, n.padding) != (want.0, want.1, want.2, want.3, pad) { (n.left, n.top, n.width, n.height, n.padding) = (want.0, want.1, want.2, want.3, pad); }
        // Copias do contorno: mesma margem, um pouco para o canto delas.
        for c in kids.into_iter().flatten() {
            if let Ok((d, mut cn)) = inks.get_mut(*c) {
                let want = (px(d.0.x * k), px(d.0.y * k), pad);
                if (cn.left, cn.top, cn.padding) != want { (cn.left, cn.top, cn.padding) = want; }
            }
        }
    }
    // Letra em pixels inteiros: cada tamanho diferente vira uma folha de letras de 512 x 512 (1 MB) na RAM e na placa, e
    // com a escala da tela quebrada cada texto pedia a sua (109 folhas, 109 MB, numa tela com 112 textos).
    for (l, mut f) in &mut fonts { let want = FontSize::Px((l.size * k).round().max(1.0)); if f.font_size != want { f.font_size = want; } }
    for (a, mut sh) in &mut shadows { let want = Vec2::from(a.0) * k; if sh.offset != want { sh.offset = want; } }
    // 9 fatias: canto = pixels da imagem x slice_scale x k (o Bevy limita pelo tamanho do item).
    for (sl, mut img) in &mut slices {
        if let bevy::ui::widget::NodeImageMode::Sliced(t) = &img.image_mode && t.max_corner_scale != sl.0 * k
            && let bevy::ui::widget::NodeImageMode::Sliced(t) = &mut img.image_mode { t.max_corner_scale = sl.0 * k; }
    }
}
/// Retangulo de um item de tela em pixels: pelo anchor, na area de dentro do pai (`room` = tamanho e margem, em
/// pontos) ou na tela; com stretch, esticado ate as bordas do pai (ou da tela inteira) com o offset de margem.
fn place(b: &UiBox, st: Option<core::Stretch>, room: Option<([f32; 2], f32)>, s: [f32; 2], k: f32) -> [f32; 4] {
    match room {
        Some((size, pad)) => {
            let r = ui_rect_in(b.0, b.1, b.2, size, pad);
            let r = st.map_or(r, |st| ui_stretch(r, st, [pad, pad, (size[0] - 2.0 * pad).max(0.0), (size[1] - 2.0 * pad).max(0.0)], b.1));
            r.map(|v| v * k)
        }
        None => {
            let r = ui_rect(b.0, b.1, b.2, s);
            st.map_or(r, |st| ui_stretch(r, st, [0.0, 0.0, s[0], s[1]], [b.1[0] * k, b.1[1] * k]))
        }
    }
}
/// Texto que ganhou caixa (set_size): a linha ocupa a largura dela e quebra ali.
pub(crate) fn box_text(world: &mut World, n: Entity) {
    if let Some(mut nd) = world.get_mut::<Node>(n) { nd.justify_content = JustifyContent::FlexStart; }
    let mut todo: Vec<Entity> = world.get::<Children>(n).map(|c| c.iter().collect()).unwrap_or_default();
    while let Some(x) = todo.pop() {
        if world.get::<Ink>(x).is_some() && let Some(mut nd) = world.get_mut::<Node>(x) { nd.justify_content = JustifyContent::FlexStart; }
        if world.get::<bevy::prelude::Text>(x).is_some() && let Some(mut nd) = world.get_mut::<Node>(x) { nd.width = Val::Percent(100.0); }
        todo.extend(world.get::<Children>(x).map(|c| c.iter().collect::<Vec<_>>()).unwrap_or_default());
    }
}
/// Contorno: as copias seguem o texto (set_text, idioma) e o tamanho da letra. So roda quando um texto com contorno muda.
#[allow(clippy::type_complexity)] // sistema do Bevy
fn ink(labels: Query<(&bevy::prelude::Text, &TextFont, &Inked), Or<(Changed<bevy::prelude::Text>, Changed<TextFont>)>>, mut copies: Query<(&mut bevy::prelude::Text, &mut TextFont), Without<Inked>>) {
    for (t, f, ink) in &labels {
        for c in &ink.0 {
            let Ok((mut ct, mut cf)) = copies.get_mut(*c) else { continue };
            if ct.0 != t.0 { ct.0 = t.0.clone(); }
            if cf.font_size != f.font_size { cf.font_size = f.font_size; }
        }
    }
}
/// Controle (bolinha), cor do botao apertado e parte cheia da barra. So escreve o que muda (Node mudado refaz o
/// layout); os botoes so sao conferidos quando o conjunto de acoes apertadas muda ou nasce botao.
#[allow(clippy::type_complexity)] // sistema do Bevy
fn controls(inp: Res<Input>, mut knobs: Query<(&Knob, &mut Node), Without<BarFill>>, mut faces: Query<(&ButtonFace, &mut BackgroundColor), Without<crate::style::Styled>>,
    new_faces: Query<(), Added<ButtonFace>>, mut bars: Query<(&BarFill, &mut Node), (Without<Knob>, Changed<BarFill>)>, mut held: Local<std::collections::BTreeSet<String>>) {
    for (k, mut n) in &mut knobs {
        let v = inp.axes.get(&k.0).copied().unwrap_or_default();
        let want = (Val::Percent(28.0 + v.x * 28.0), Val::Percent(28.0 - v.y * 28.0));
        if (n.left, n.top) != want { (n.left, n.top) = want; }
    }
    if inp.held != *held || !new_faces.is_empty() {
        held.clone_from(&inp.held);
        for (f, mut c) in &mut faces { let want = if inp.held.contains(&f.0) { f.1.lighter(0.18) } else { f.1 }; if c.0 != want { c.0 = want; } }
    }
    for (b, mut n) in &mut bars { let want = Val::Percent(b.0.clamp(0.0, 1.0) * 100.0); if n.width != want { n.width = want; } }
}
