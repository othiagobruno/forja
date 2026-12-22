//! Estilos e temas de tela (docs/SCREEN_KIT.md). O formato e a biblioteca moram em forja_core::style; aqui eles
//! viram fundo, borda, cantos, sombra, imagem de 9 fatias e texto dos itens de tela.
//!
//! LEVE: nada roda por quadro. Um item so e pintado quando o estilo dele, o estado (tocado, desligado,
//! escolhido), o tema ou o tamanho da tela mudam.
//!
//! Para um item novo de tela usar estilo: ponha `Styled::new(nome)` na entidade da caixa (a que tem Node) e
//! `StyledText` no texto filho. Aba ativa, item escolhido e campo com foco ligam `selected`.
use crate::{core::style::{Book, Paint, States}, input::Input, *};
use bevy::asset::{LoadedFolder, RenderAssetUsages};
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use std::collections::HashMap;

/// Item de tela que usa um estilo.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Styled { pub name: String, pub pressed: bool, pub disabled: bool, pub selected: bool }
impl Styled {
    pub fn new(name: impl Into<String>) -> Self { Self { name: name.into(), ..default() } }
    fn states(&self) -> States { States { pressed: self.pressed, disabled: self.disabled, selected: self.selected } }
}
/// Texto filho de um item com estilo: recebe a cor, o tamanho e a fonte do estilo.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct StyledText;
/// The color that a script gave to the item (`set_color`, `color_to`), from 0 to 1: it goes over the one of the style until `set_style`.
#[derive(Component, Clone, Copy)]
pub(crate) struct Dye(pub Vec4);
/// A imagem do item veio do estilo (sai quando o estilo deixa de ter imagem).
#[derive(Component)]
pub(crate) struct FromStyle;

/// Estilos que valem agora (biblioteca + styles/ do projeto) e o tema atual.
#[derive(Resource, Clone, Debug)]
pub struct Styles {
    pub book: Book,
    pub theme: Option<String>,
    /// Arquivos de styles/ que vieram no pacote (sem pasta no disco): a imagem da biblioteca so vale quando o
    /// projeto nao tem a dele
    pub packed: Option<std::collections::HashSet<String>>,
}

/// Arquivo de styles/ lido do pacote (celular): o texto, lido de verdade no `Book`.
#[derive(Asset, TypePath)]
struct StyleText(String);
macro_rules! text_loader {
    ($name:ident, $ext:literal) => {
        #[derive(Default, TypePath)]
        struct $name;
        impl bevy::asset::AssetLoader for $name {
            type Asset = StyleText;
            type Settings = ();
            type Error = std::io::Error;
            async fn load(&self, r: &mut dyn bevy::asset::io::Reader, _: &(), _: &mut bevy::asset::LoadContext<'_>) -> Result<StyleText, Self::Error> {
                let mut b = vec![];
                r.read_to_end(&mut b).await?;
                String::from_utf8(b).map(StyleText).map_err(std::io::Error::other)
            }
            fn extensions(&self) -> &[&str] { &[$ext] }
        }
    };
}
text_loader!(StyleLoader, "style.json");
text_loader!(ThemeLoader, "theme.json");
/// The pack's styles/ folder on its way, with the theme that the game already asked for.
#[derive(Resource)]
struct Pending { folder: Handle<LoadedFolder>, theme: Option<String> }
/// Erros de estilo para o Console, cada um uma vez.
#[derive(Resource, Default)]
struct Errors { new: Vec<String>, seen: std::collections::HashSet<String> }

pub fn plugin(app: &mut App) {
    app.init_asset::<StyleText>().init_asset_loader::<StyleLoader>().init_asset_loader::<ThemeLoader>().init_resource::<Errors>()
        .add_systems(Update, (
            forget.run_if(resource_exists_and_changed::<DiskRoot>),
            start.run_if(not(resource_exists::<Styles>)).run_if(not(resource_exists::<Pending>)).run_if(any_with_component::<Styled>),
            land.run_if(resource_exists::<Pending>),
            press,
            paint.after(press),
            report.run_if(|e: Res<Errors>| !e.new.is_empty()),
        ).chain().before(fx::layout));
}

/// Outro projeto aberto no editor: le os estilos de novo.
fn forget(mut c: Commands) { c.remove_resource::<Styles>(); c.remove_resource::<Pending>(); }

/// Primeiro item com estilo: le styles/ do disco (editor e `forja run`) ou comeca a ler do pacote.
fn start(world: &mut World) {
    if let Some(root) = world.get_resource::<DiskRoot>().map(|d| d.0.clone()) { reload(world, &root); }
    else { let folder = world.resource::<AssetServer>().load_folder(core::style::DIR); world.insert_resource(Pending { folder, theme: None }); }
}
/// The styles on their way, if they did not land yet. The first call of the game starts the reading.
fn arriving(world: &mut World) -> Option<Mut<'_, Pending>> {
    if !world.contains_resource::<Styles>() && !world.contains_resource::<Pending>() { start(world); }
    world.get_resource_mut::<Pending>()
}
/// Le styles/ do disco de novo (arquivo salvo com o jogo rodando). O tema atual continua, se ainda existir.
pub fn reload(world: &mut World, root: &std::path::Path) {
    let (book, bad) = Book::load(root);
    set_book(world, book, bad, None);
}
fn set_book(world: &mut World, book: Book, bad: Vec<String>, packed: Option<std::collections::HashSet<String>>) {
    let now = world.get_resource::<Styles>().and_then(|s| s.theme.clone()).filter(|t| book.themes.contains_key(t));
    let theme = now.or_else(|| book.start_theme().map(str::to_string));
    world.resource_mut::<Errors>().new.extend(bad);
    world.insert_resource(Styles { book, theme, packed });
}
fn land(world: &mut World) {
    let server = world.resource::<AssetServer>().clone();
    if !crate::settled(&server, world.resource::<Pending>().folder.id()) { return; }
    let Some(Pending { folder: h, theme }) = world.remove_resource::<Pending>() else { return };
    // Sem pasta styles/ no pacote: so a biblioteca.
    let handles = world.resource::<Assets<LoadedFolder>>().get(&h).map(|f| f.handles.clone()).unwrap_or_default();
    // A pasta traz tambem as imagens (styles/images/): so os .json viram estilo e tema.
    let packed = handles.iter().filter_map(|u| Some(u.path()?.path().to_string_lossy().replace('\\', "/"))).collect();
    let files: Vec<(String, String)> = handles.iter().filter_map(|u| {
        let name = u.path()?.path().file_name()?.to_string_lossy().to_string();
        Some((name, world.resource::<Assets<StyleText>>().get(u.id().try_typed::<StyleText>().ok()?)?.0.clone()))
    }).collect();
    let (book, bad) = Book::with_files(files);
    set_book(world, book, bad, Some(packed));
    if let Some(t) = theme && let Err(m) = set_theme(world, &t) { world.resource_mut::<Errors>().new.push(m); }
}
fn report(world: &mut World) {
    let new = std::mem::take(&mut world.resource_mut::<Errors>().new);
    for e in new { if world.resource_mut::<Errors>().seen.insert(e.clone()) { script::error(world, e); } }
}

/// Troca o tema. Erro explica e sugere o nome parecido.
pub fn set_theme(world: &mut World, name: &str) -> Result<(), String> {
    if let Some(mut p) = arriving(world) { p.theme = Some(name.into()); return Ok(()); }
    let Some(mut s) = world.get_resource_mut::<Styles>() else { return Ok(()) };
    let key = match s.book.find_theme(name) {
        Some((k, _)) => k.to_string(),
        None => return Err(match s.book.closest_theme(name) { Some(c) => format!("set_theme: theme '{name}' doesn't exist; did you mean '{c}'?"), None => format!("set_theme: theme '{name}' doesn't exist; use {}", s.book.themes.keys().cloned().collect::<Vec<_>>().join(", ")) }),
    };
    if s.theme.as_deref() != Some(&key) { s.theme = Some(key); }
    Ok(())
}
/// Nome do estilo de verdade (aceita o nome na tela), ou o erro com sugestao. While the pack's styles are on their way
/// the name stays as typed: `paint` paints the item, or shows the error, when they land.
pub fn check_style(world: &mut World, name: &str) -> Result<String, String> {
    if arriving(world).is_some() { return Ok(name.into()); }
    let Some(book) = world.get_resource::<Styles>().map(|s| &s.book) else { return Ok(name.into()) };
    if let Some((k, _)) = book.find(name) { return Ok(k.to_string()); }
    let disk = world.get_resource::<DiskRoot>().map(|d| Book::load(&d.0).0);
    if let Some((k, _)) = disk.as_ref().and_then(|b| b.find(name)) { return Ok(k.to_string()); }
    Err(match book.closest(name) { Some(c) => format!("style '{name}' doesn't exist; did you mean '{c}'?"), None => format!("style '{name}' isn't in styles/ or in the library") })
}

/// Botao com estilo: o dedo em cima liga `pressed`. So muda quando muda.
fn press(inp: Res<Input>, mut q: Query<(&fx::ButtonFace, &mut Styled)>) {
    for (f, mut s) in &mut q { let down = inp.held.contains(&f.0); if s.pressed != down { s.pressed = down; } }
}

/// Filhos que recebem `fill`: parte cheia da barra e alca da rolagem da lista.
type Fills = Or<(With<fx::BarFill>, With<crate::screen::Thumb>)>;
type Look<'a> = (Option<&'a mut Node>, Option<&'a mut BackgroundColor>, Option<&'a mut TextColor>, Option<&'a mut TextFont>, Option<&'a mut fx::TextLabel>, Option<&'a mut TextShadow>, Option<&'a FromStyle>, Has<ImageNode>);
#[allow(clippy::too_many_arguments)]
fn paint(styles: Option<Res<Styles>>, screen: Res<Screen>, root: Option<Res<DiskRoot>>, server: Res<AssetServer>, mut images: ResMut<Assets<Image>>, mut lib: Local<HashMap<String, Handle<Image>>>,
    mut errors: ResMut<Errors>, gamma: Option<Res<crate::ui_blend::UiGamma>>, items: Query<(Entity, Ref<Styled>, Option<&Children>)>, texts: Query<(), With<StyledText>>, fills: Query<(), Fills>, dyes: Query<&Dye>, mut looks: Query<Look>, mut c: Commands) {
    let Some(st) = styles else { return };
    let all = st.is_changed() || screen.is_changed();
    let k = if screen.0.min_element() > 0.0 { screen.0.min_element() / core::UI_SHORT_SIDE } else { 1.0 };
    let pt = |v: f32| Val::Px(v * k);
    for (e, s, kids) in &items {
        if !all && !s.is_changed() { continue; }
        let p = match st.book.paint(&s.name, st.theme.as_deref(), s.states()) { Ok(p) => p, Err(m) => { errors.new.push(m); continue } };
        let a = |c: [f32; 4]| Color::srgba(c[0], c[1], c[2], c[3] * p.opacity);
        let Ok((node, bg, tc, tf, label, tsh, from, picture)) = looks.get_mut(e) else { continue };
        let is_text = tc.is_some();
        let dye = |x: Entity| dyes.get(x).ok().map(|d| d.0.to_array());
        if let Some(mut n) = node {
            if let Some(r) = p.radius { n.border_radius = BorderRadius::all(pt(r)); }
            n.border = UiRect::all(pt(p.border_width));
            // Respiro so no texto (selo, rotulo): numa caixa com filhos, quem arruma o lado de dentro e o item (padding do panel).
            if is_text && let Some([x, y]) = p.padding { n.padding = UiRect::axes(pt(x), pt(y)); }
        }
        // Com estilo, o estilo manda: sem background, o item fica sem fundo (a cor do componente nao aparece).
        // The color of a script is for the picture, the item's or the style's, and without a picture for the background.
        let own = dye(e).filter(|_| !is_text && p.image.is_none() && (!picture || from.is_some()));
        let fill = own.or(p.background).map_or(Color::NONE, a);
        match bg { Some(mut b) => if b.0 != fill { b.0 = fill; }, None => if fill != Color::NONE { c.entity(e).try_insert(BackgroundColor(fill)); } }
        c.entity(e).try_insert((BorderColor::all(p.border_color.map_or(Color::NONE, a)), UiTransform { scale: Vec2::splat(p.scale), ..default() }));
        match p.shadow {
            Some((col, [x, y, blur, spread])) if !is_text || p.background.is_some() => { c.entity(e).try_insert(BoxShadow(vec![ShadowStyle { color: a(col), x_offset: pt(x), y_offset: pt(y), blur_radius: pt(blur), spread_radius: pt(spread) }])); }
            _ => { c.entity(e).try_remove::<BoxShadow>(); }
        }
        // Texto solto: a sombra do estilo vira sombra das letras; sem sombra no estilo, as letras ficam limpas.
        if let Some(mut sh) = tsh { match p.shadow { Some((col, [x, y, ..])) if p.background.is_none() => { sh.color = a(col); sh.offset = Vec2::new(x, y) * k; } _ => sh.color = Color::NONE } }
        match &p.image {
            Some(path) => if let Some(h) = image(path, root.as_deref(), st.packed.as_ref(), &server, &mut images, &mut lib, &mut errors, gamma.is_some()) {
                let [t, r, b, l] = p.slices;
                let mode = if p.slices == [0.0; 4] { NodeImageMode::Stretch } else { NodeImageMode::Sliced(TextureSlicer { border: BorderRect { min_inset: Vec2::new(l, t), max_inset: Vec2::new(r, b) }, center_scale_mode: SliceScaleMode::Stretch, sides_scale_mode: SliceScaleMode::Stretch, max_corner_scale: k }) };
                c.entity(e).try_insert((ImageNode { image: h, color: a(dye(e).unwrap_or(p.image_color)), image_mode: mode, visual_box: VisualBox::BorderBox, ..default() }, FromStyle));
            },
            None => if from.is_some() { c.entity(e).try_remove::<(ImageNode, FromStyle)>(); },
        }
        let text = |x: Entity, looks: &mut Query<Look>| if let Ok((_, _, tc, tf, label, ..)) = looks.get_mut(x) { set_text(&p, &a, dye(x), tc, tf, label, &server); };
        if is_text { let _ = (tf, label); text(e, &mut looks); }
        for x in kids.into_iter().flatten() {
            if texts.contains(*x) { text(*x, &mut looks); }
            if fills.contains(*x) && let Ok((n, bg, ..)) = looks.get_mut(*x) {
                if let (Some(mut b), Some(f)) = (bg, dye(*x).or(p.fill)) { b.0 = a(f); }
                if let (Some(mut n), Some(r)) = (n, p.radius) { n.border_radius = BorderRadius::all(pt(r)); }
            }
        }
    }
}
fn set_text(p: &Paint, a: &dyn Fn([f32; 4]) -> Color, own: Option<[f32; 4]>, tc: Option<Mut<TextColor>>, tf: Option<Mut<TextFont>>, label: Option<Mut<fx::TextLabel>>, server: &AssetServer) {
    if let (Some(mut t), Some(col)) = (tc, own.or(p.text_color)) { t.0 = a(col); }
    if let (Some(mut l), Some(sz)) = (label, p.font_size) && l.size != sz { l.size = sz; }
    if let (Some(mut f), Some(path)) = (tf, &p.font) { f.font = server.load::<Font>(path.clone()).into(); }
}
/// Imagem do estilo: do projeto, ou da biblioteca enquanto o projeto nao tem a copia.
#[allow(clippy::too_many_arguments)]
fn image(path: &str, root: Option<&DiskRoot>, packed: Option<&std::collections::HashSet<String>>, server: &AssetServer, images: &mut Assets<Image>, lib: &mut HashMap<String, Handle<Image>>, errors: &mut Errors, gamma: bool) -> Option<Handle<Image>> {
    // No disco, olha o arquivo; no pacote, a lista de styles/ que veio (fora de styles/ nao da para saber: carrega).
    let in_project = match (root, packed) { (Some(r), _) => r.0.join(path).is_file(), (None, Some(p)) => !path.starts_with("styles/") || p.contains(path), (None, None) => true };
    // ui_blend gamma: sem a conversao sRGB (ui_blend.rs).
    if in_project { return Some(crate::ui_blend::load(server, path.to_string(), gamma)); }
    if let Some(h) = lib.get(path) { return Some(h.clone()); }
    let Some(bytes) = core::style::library_image(path) else { errors.new.push(format!("style: image '{path}' isn't in the project")); return None };
    let img = Image::from_buffer(bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, !gamma, ImageSampler::linear(), RenderAssetUsages::RENDER_WORLD).ok()?;
    let h = images.add(img);
    lib.insert(path.to_string(), h.clone());
    Some(h)
}

/// Troca o estilo dos itens de tela de um objeto (`set_style`). What is inside of its panel, image or list are other objects, with their
/// own styles.
pub fn set_style(world: &mut World, e: Entity, name: &str) {
    let items = owned(world, e, false);
    let mut new = false;
    for x in &items { if let Some(mut s) = world.get_mut::<Styled>(*x) && s.name != name { s.name = name.to_string(); new = true; } }
    // The new style brings its own colors.
    if new { for x in items { world.entity_mut(x).remove::<Dye>(); } }
}
/// How much the style lets the colors of an item show now (`opacity`). 1 without a style.
pub(crate) fn opacity(world: &World, x: Entity) -> f32 {
    let styled = world.get::<Styled>(x).or_else(|| world.get::<Styled>(world.get::<ChildOf>(x)?.parent()));
    let (Some(s), Some(all)) = (styled, world.get_resource::<Styles>()) else { return 1.0 };
    all.book.opacity(&s.name, s.states())
}
/// Liga ou desliga os botoes de um objeto (`set_enabled`): desligado nao responde ao toque e usa `disabled`.
pub fn set_enabled(world: &mut World, e: Entity, on: bool) {
    if world.get::<Obj>(e).is_some_and(|o| o.def.components.button.as_ref().is_some_and(|b| b.disabled == on))
        && let Some(mut o) = world.get_mut::<Obj>(e) && let Some(b) = o.def.components.button.as_mut() { b.disabled = !on; }
    for x in owned(world, e, true) { if let Some(mut s) = world.get_mut::<Styled>(x) && s.disabled == on { s.disabled = !on; } }
}
/// Entidades de tela de um objeto, com os filhos delas. `inside`: also what is inside of its panel, image or list.
fn owned(world: &World, e: Entity, inside: bool) -> Vec<Entity> {
    let mut out = vec![];
    let mut stack: Vec<Entity> = world.get::<fx::Owns>(e).map(|o| o.iter().collect()).unwrap_or_default();
    while let Some(x) = stack.pop() {
        if !inside && world.get::<crate::screen::Inner>(x).is_some() { continue; }
        out.push(x);
        if let Some(c) = world.get::<Children>(x) { stack.extend(c.iter()); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(hex: &str) -> Color { let c = core::parse_color(hex).unwrap(); Color::srgba(c[0], c[1], c[2], c[3]) }
    fn app() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Image>().init_asset::<Font>()
            .insert_resource(Screen(Vec2::new(390.0, 844.0))).init_resource::<Input>().init_resource::<Errors>()
            .insert_resource(Styles { book: Book::library(), theme: Some("light".into()), packed: None })
            .add_systems(Update, (press, paint).chain());
        let label = app.world_mut().spawn((Text::new("Ok"), TextColor(Color::BLACK), TextFont::default(), fx::TextLabel { size: 10.0 }, StyledText)).id();
        let b = app.world_mut().spawn((Node::default(), BackgroundColor(Color::BLACK), fx::ButtonFace("ok".into(), Color::BLACK), Styled::new("button_secondary"))).add_child(label).id();
        app.update();
        (app, b, label)
    }
    fn bg(app: &App, e: Entity) -> Color { app.world().get::<BackgroundColor>(e).unwrap().0 }

    #[test]
    fn pinta_pelo_tema_e_pelo_estado() {
        let (mut app, b, label) = app();
        let light = &Book::library().themes["light"].colors;
        assert_eq!(bg(&app, b), rgb(&light["secondary"]));
        assert_eq!(app.world().get::<TextColor>(label).unwrap().0, rgb(&light["on_secondary"]), "texto do botao com a cor do estilo");
        assert_eq!(app.world().get::<fx::TextLabel>(label).unwrap().size, 20.0, "tamanho do texto do estilo");
        app.world_mut().resource_mut::<Input>().held.insert("ok".into());
        app.update();
        assert_eq!(bg(&app, b), rgb(&light["secondary_pressed"]), "tocado");
        app.world_mut().resource_mut::<Input>().held.clear();
        app.world_mut().resource_mut::<Styles>().theme = Some("dark".into());
        app.update();
        assert_eq!(bg(&app, b), rgb(&Book::library().themes["dark"].colors["secondary"]), "o tema troca sem refazer o botao");
        app.world_mut().get_mut::<Styled>(b).unwrap().disabled = true;
        app.update();
        assert_eq!(bg(&app, b), rgb(&Book::library().themes["dark"].colors["disabled"]), "desligado");
    }
    #[test]
    fn fill_pinta_a_barra_e_a_alca_da_rolagem() {
        let (mut app, _, _) = app();
        let alca = app.world_mut().spawn((Node::default(), BackgroundColor(Color::BLACK), crate::screen::Thumb)).id();
        let enche = app.world_mut().spawn((Node::default(), BackgroundColor(Color::BLACK), fx::BarFill(0.5))).id();
        app.world_mut().spawn((Node::default(), BackgroundColor(Color::BLACK), Styled::new("bar"))).add_children(&[alca, enche]);
        app.update();
        let accent = rgb(&Book::library().themes["light"].colors["accent"]);
        assert_eq!((bg(&app, alca), bg(&app, enche)), (accent, accent));
    }
    #[test]
    fn parado_nao_repinta() {
        let (mut app, b, _) = app();
        app.world_mut().get_mut::<BackgroundColor>(b).unwrap().0 = Color::WHITE;
        for _ in 0..3 { app.update(); }
        assert_eq!(bg(&app, b), Color::WHITE, "sem mudanca de estilo, tema, estado ou tela, nada e pintado de novo");
    }
    /// The styles of a pack land a few frames after the game starts: what the game asks for in between waits for them.
    #[test]
    fn what_the_game_asks_before_the_styles_land_waits_for_them() {
        let dir = std::env::temp_dir().join(format!("forja-style-late-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("styles")).unwrap();
        std::fs::write(dir.join("styles/mine.style.json"), r##"{"background": "$back"}"##).unwrap();
        std::fs::write(dir.join("styles/night.theme.json"), r##"{"colors": {"back": "#112233"}}"##).unwrap();
        std::fs::write(dir.join("styles/noon.theme.json"), r##"{"default": true, "colors": {"back": "#ddeeff"}}"##).unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin { file_path: dir.to_string_lossy().into(), ..default() })).init_asset::<Image>().init_asset::<Font>()
            .init_asset::<StyleText>().init_asset_loader::<StyleLoader>().init_asset_loader::<ThemeLoader>()
            .insert_resource(Screen(Vec2::new(390.0, 844.0))).init_resource::<Input>().init_resource::<Errors>()
            .add_systems(Update, (land.run_if(resource_exists::<Pending>), paint).chain());
        let w = app.world_mut();
        let [b, _] = ["mine", "mine_typo"].map(|n| {
            let name = check_style(w, n).expect("still on their way: not an error");
            w.spawn((Node::default(), BackgroundColor(Color::BLACK), Styled { name, ..default() })).id()
        });
        set_theme(w, "night").expect("the theme waits too");
        for _ in 0..2000 { app.update(); if app.world().contains_resource::<Styles>() { break; } std::thread::sleep(std::time::Duration::from_millis(2)); }
        app.update();
        assert_eq!(bg(&app, b), rgb("#112233"), "the style and the theme asked for at the start");
        let e = app.world().resource::<Errors>().new.clone();
        assert!(e.len() == 1 && e[0].contains("mine_typo"), "only the name that does not exist: {e:?}");
        assert!(check_style(app.world_mut(), "mine_typo").is_err() && set_theme(app.world_mut(), "nigth").is_err(), "after they land the error comes at once");
        let _ = std::fs::remove_dir_all(&dir);
    }
    /// `set_style` changes the object itself. What is inside of its panel or of its list are other objects, with their own styles.
    #[test]
    fn set_style_leaves_what_is_inside_alone() {
        use serde_json::json;
        let script = r#"fn on_update(dt) { let n = get_var("n", 0) + 1; set_var("n", n); if n == 1 { set_list("rows", [1, 2]); } if n == 10 { set_style("box", "card"); set_style("rows", "bar"); set_style("pages", "button_ghost"); } }"#;
        let got = crate::screen::tests::seen("set-style", json!([
            {"id": "box", "components": {"panel": {"size": [300, 200], "style": "panel"}, "script": {"path": "scripts/t.rhai"}}},
            {"id": "note", "parent": "box", "components": {"panel": {"size": [100, 40], "style": "badge"}}},
            {"id": "words", "parent": "note", "components": {"text": {"text": "Hi", "style": "label"}}},
            {"id": "go", "parent": "box", "components": {"button": {"label": "Go", "action": "go", "style": "button_primary"}}},
            {"id": "row", "active": false, "components": {"panel": {"size": [280, 40], "style": "badge"}}},
            {"id": "rows", "components": {"list": {"item": "row", "size": [300, 200], "item_size": [280, 40], "style": "panel"}}},
            {"id": "pages", "components": {"tabs": {"labels": ["A", "B"], "style": "tab"}}},
        ]), &[("scripts/t.rhai", script.as_bytes())], |w| {
            // The styles of the object, from the item on top to what is inside.
            ["box", "note", "words", "go", "rows", "pages"].map(|id| {
                let (mut names, mut todo) = (vec![], std::collections::VecDeque::from_iter(w.get::<fx::Owns>(w.resource::<Index>().0[id]).unwrap().iter()));
                while let Some(x) = todo.pop_front() {
                    names.extend(w.get::<Styled>(x).map(|s| s.name.clone()));
                    // The objects inside of the box have their own line.
                    todo.extend(w.get::<Children>(x).into_iter().flat_map(|c| c.iter()).filter(|c| w.get::<fx::OwnedBy>(*c).is_none()));
                }
                (id, names.join(" "))
            })
        });
        assert_eq!(got.map(|(id, n)| format!("{id}: {n}")), ["box: card", "note: badge", "words: label", "go: button_primary", "rows: bar badge badge", "pages: button_ghost button_ghost"]);
    }
    #[test]
    fn estilo_que_nao_existe_vai_para_o_console_uma_vez() {
        let (mut app, b, _) = app();
        app.world_mut().get_mut::<Styled>(b).unwrap().name = "buton_primary".into();
        app.update();
        let e = &app.world().resource::<Errors>().new;
        assert!(e.len() == 1 && e[0].contains("did you mean 'button_primary'"), "{e:?}");
    }
}
