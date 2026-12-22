//! Estilos e temas de tela (docs/SCREEN_KIT.md). Regra do AGENTS.md: biblioteca e DADO, nao codigo.
//!
//! Um estilo e um arquivo `styles/<nome>.style.json` do projeto com a aparencia de um item de tela (fundo, borda,
//! cantos, sombra, imagem de 9 fatias, cor e tamanho do texto) e dos estados dele (tocado, desligado,
//! escolhido). O item usa o estilo pelo nome: `"button": {"action": "jogar", "style": "button_primary"}`.
//!
//! Um tema e um arquivo `styles/<nome>.theme.json` com cores com nome. Um estilo escreve `"$primary"` no lugar de
//! uma cor e o tema diz qual e: trocar o tema (`set_theme("dark")`) repinta a tela toda sem refazer nada.
//!
//! A biblioteca (`library/styles/`, nomes genericos) e o que o editor e o MCP copiam para o projeto, junto com a
//! imagem, so se ainda nao existirem. Enquanto o projeto nao tem a copia, o estilo vem dela. A copia do projeto
//! vale mais e nunca e trocada.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Pasta dos estilos e temas no projeto.
pub const DIR: &str = "styles";
/// Final dos arquivos de estilo: `styles/button_primary.style.json`.
pub const EXT: &str = "style.json";
/// Final dos arquivos de tema: `styles/light.theme.json`.
pub const THEME_EXT: &str = "theme.json";
/// Pasta das imagens que vem da biblioteca.
pub const IMAGES: &str = "styles/images";

/// Shadow under the item. Sizes in points (screen = 390 on the short side).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Shadow {
    /// #rrggbbaa or a theme $color
    pub color: String,
    pub x: f32,
    /// Positive is down
    pub y: f32,
    /// How much the shadow spreads softly
    pub blur: f32,
    /// How much the shadow goes past the item's size
    pub spread: f32,
}
impl Default for Shadow {
    fn default() -> Self { Self { color: "#00000040".into(), x: 0.0, y: 3.0, blur: 8.0, spread: 0.0 } }
}

/// Style file. All fields are optional. With a style, the style rules: what it doesn't say stays off
/// (no background, no border, no shadow); text color and size, if the style doesn't say, stay the item's own.
/// `pressed`, `disabled` and `selected` have the same look fields and only change what they write.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Style {
    /// Name on the screen per language: {"pt": "Botão principal", "en": "Primary button"}
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    /// Items the style was made for (button, bar, text, panel...). Only helps the gallery filter;
    /// any item accepts any style
    #[serde(rename = "for", skip_serializing_if = "Vec::is_empty")]
    pub for_items: Vec<String>,
    /// Background color: #rrggbb, #rrggbbaa or a theme $color
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_color: Option<String>,
    /// Border thickness, in points
    #[serde(skip_serializing_if = "Option::is_none")]
    pub border_width: Option<f32>,
    /// Corner radius, in points. Half the height (or more) makes a pill
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<Shadow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
    /// Text size, in points
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f32>,
    /// Project font (.ttf or .otf). Without this, the default font
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Background image (.png), stretched as 9-slice by the `slices` sizes. Goes on top of the background color
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Color that tints the image (multiplies): a light image takes any theme color
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_color: Option<String>,
    /// Image slices, in image pixels: [top, right, bottom, left]. Corners don't stretch
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slices: Option<[f32; 4]>,
    /// Fill color: the full part of a bar, the scroll handle of a list
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// Color of the sample text in an empty field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder_color: Option<String>,
    /// Space inside a text (badge, label), in points: [sides, top and bottom]. On a panel, its padding is used
    #[serde(skip_serializing_if = "Option::is_none")]
    pub padding: Option<[f32; 2]>,
    /// 0 to 1: the whole item, with text and image
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    /// Item size: 1 = normal (0.96 when pressed gives a light push-in)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
    /// What changes while the finger is on it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pressed: Option<Box<Style>>,
    /// What changes when the item is turned off (doesn't respond to touch)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<Box<Style>>,
    /// What changes when the item is selected (active tab, checked list item)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<Box<Style>>,
}

impl Style {
    pub fn parse(text: &str) -> Result<Self, String> {
        let s: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        for (state, inner) in s.states() {
            if !inner.names.is_empty() || !inner.for_items.is_empty() { return Err(format!("{state}: names and for only work in the style, not in a state; move them up")); }
            if inner.states().next().is_some() { return Err(format!("{state}: a state inside a state doesn't work; move it up one level")); }
        }
        if let Some(s) = s.slices && s.iter().any(|v| *v < 0.0) { return Err("slices: sizes can't be negative; use 0 or more".into()); }
        Ok(s)
    }
    fn states(&self) -> impl Iterator<Item = (&'static str, &Style)> {
        [("pressed", &self.pressed), ("disabled", &self.disabled), ("selected", &self.selected)].into_iter().filter_map(|(n, s)| s.as_deref().map(|s| (n, s)))
    }
    /// Nome na tela no idioma pedido; sem ele, pt, en ou a chave.
    pub fn title(&self, key: &str, lang: &str) -> String {
        [lang, "pt", "en"].iter().find_map(|l| self.names.get(*l)).cloned().unwrap_or_else(|| key.to_string())
    }
    /// Este estilo com o que o estado muda por cima.
    fn with(&self, o: &Style) -> Style {
        macro_rules! pick { ($($f:ident),*) => { Style { $($f: o.$f.clone().or_else(|| self.$f.clone()),)* names: self.names.clone(), for_items: self.for_items.clone(), pressed: None, disabled: None, selected: None } } }
        pick!(background, border_color, border_width, radius, shadow, text_color, font_size, font, image, image_color, slices, fill, placeholder_color, padding, opacity, scale)
    }
    /// Cores escritas no estilo e nos estados, com o campo onde estao.
    fn colors(&self) -> Vec<(String, &str)> {
        fn add<'a>(v: &mut Vec<(String, &'a str)>, pre: &str, s: &'a Style) {
            for (f, c) in [("background", &s.background), ("border_color", &s.border_color), ("text_color", &s.text_color), ("image_color", &s.image_color), ("fill", &s.fill), ("placeholder_color", &s.placeholder_color)] {
                if let Some(c) = c { v.push((format!("{pre}{f}"), c.as_str())); }
            }
            if let Some(sh) = &s.shadow { v.push((format!("{pre}shadow.color"), sh.color.as_str())); }
        }
        let mut v = vec![];
        add(&mut v, "", self);
        for (n, s) in self.states() { add(&mut v, &format!("{n}."), s); }
        v
    }
    /// Arquivos que o estilo usa (imagem e fonte), dele e dos estados.
    pub fn files(&self) -> Vec<&str> {
        let mut v: Vec<&str> = [&self.image, &self.font].into_iter().flatten().map(String::as_str).collect();
        for (_, s) in self.states() { v.extend([&s.image, &s.font].into_iter().flatten().map(String::as_str)); }
        v
    }
}

/// Theme file: named colors, which styles use with `$name`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Theme {
    /// Name on the screen per language: {"pt": "Claro", "en": "Light"}
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    /// The game starts with this theme (only one should have it). With none, the first by name is used
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub default: bool,
    /// Color name -> #rrggbb or #rrggbbaa: {"primary": "#2f6feb", "text": "#1d1f24"}
    pub colors: BTreeMap<String, String>,
}
impl Theme {
    pub fn parse(text: &str) -> Result<Self, String> {
        let t: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        for (k, c) in &t.colors { if crate::parse_color(c).is_none() { return Err(format!("colors.{k}: color '{c}' is not valid (use #rrggbb or #rrggbbaa)")); } }
        Ok(t)
    }
    pub fn title(&self, key: &str, lang: &str) -> String {
        [lang, "pt", "en"].iter().find_map(|l| self.names.get(*l)).cloned().unwrap_or_else(|| key.to_string())
    }
}

macro_rules! lib { ($dir:literal, $ext:literal; $($n:literal),* $(,)?) => { &[$(($n, include_str!(concat!("../library/styles/", $n, ".", $ext)))),*] } }
const LIB_STYLES: &[(&str, &str)] = lib!("styles", "style.json"; "button_primary", "button_secondary", "button_danger", "button_ghost", "button_round",
    "panel", "card", "bar", "badge", "text_field", "tab", "title", "label", "button_framed", "panel_framed", "field_framed");
const LIB_THEMES: &[(&str, &str)] = lib!("styles", "theme.json"; "light", "dark");

/// Nomes dos estilos da biblioteca, na ordem da galeria.
pub fn library_names() -> Vec<&'static str> { LIB_STYLES.iter().map(|(n, _)| *n).collect() }
/// Nomes dos temas da biblioteca.
pub fn library_theme_names() -> Vec<&'static str> { LIB_THEMES.iter().map(|(n, _)| *n).collect() }
/// Texto do arquivo de estilo da biblioteca, para copiar para styles/.
pub fn library_file(name: &str) -> Option<&'static str> { LIB_STYLES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t) }
/// Texto do arquivo de tema da biblioteca.
pub fn library_theme_file(name: &str) -> Option<&'static str> { LIB_THEMES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t) }
/// Imagem da biblioteca (PNG) pelo caminho que o estilo escreve (`styles/images/<nome>.png`). Pequenas: vao em
/// todo lugar, para o estilo da biblioteca funcionar antes de ser copiado.
pub fn library_image(path: &str) -> Option<&'static [u8]> {
    macro_rules! img { ($($n:literal),*) => { match path.strip_prefix("styles/images/").and_then(|f| f.strip_suffix(".png")) { $(Some($n) => Some(&include_bytes!(concat!("../library/styles/images/", $n, ".png"))[..]),)* _ => None } } }
    img!("panel_frame", "button_frame", "field_frame")
}

pub fn project_file(root: &Path, name: &str) -> PathBuf { root.join(DIR).join(format!("{name}.{EXT}")) }
pub fn project_theme_file(root: &Path, name: &str) -> PathBuf { root.join(DIR).join(format!("{name}.{THEME_EXT}")) }

/// Estilos e temas que valem: os da biblioteca com os do projeto por cima.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub styles: BTreeMap<String, Style>,
    pub themes: BTreeMap<String, Theme>,
    /// Quais vieram do projeto (o resto e da biblioteca)
    pub own: std::collections::BTreeSet<String>,
}

/// Estados de um item, que mudam a aparencia.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct States { pub pressed: bool, pub disabled: bool, pub selected: bool }

/// Aparencia pronta para desenhar: cores em RGBA de 0 a 1, medidas em pontos.
#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub background: Option<[f32; 4]>,
    pub border_color: Option<[f32; 4]>,
    pub border_width: f32,
    pub radius: Option<f32>,
    /// cor, [x, y, blur, spread]
    pub shadow: Option<([f32; 4], [f32; 4])>,
    pub text_color: Option<[f32; 4]>,
    pub font_size: Option<f32>,
    pub font: Option<String>,
    pub image: Option<String>,
    pub image_color: [f32; 4],
    pub slices: [f32; 4],
    pub fill: Option<[f32; 4]>,
    pub placeholder_color: Option<[f32; 4]>,
    pub padding: Option<[f32; 2]>,
    pub opacity: f32,
    pub scale: f32,
}

impl Book {
    /// So a biblioteca.
    pub fn library() -> Book {
        let mut b = Book::default();
        for (n, t) in LIB_STYLES { b.styles.insert(n.to_string(), Style::parse(t).unwrap_or_else(|e| panic!("biblioteca {n}: {e}"))); }
        for (n, t) in LIB_THEMES { b.themes.insert(n.to_string(), Theme::parse(t).unwrap_or_else(|e| panic!("biblioteca {n}: {e}"))); }
        b
    }
    /// Biblioteca com os arquivos do projeto por cima: (nome do arquivo em styles/, texto). Devolve os erros por arquivo.
    pub fn with_files(files: impl IntoIterator<Item = (String, String)>) -> (Book, Vec<String>) {
        let mut b = Book::library();
        let mut bad = vec![];
        for (file, text) in files {
            if let Some(n) = file.strip_suffix(&format!(".{EXT}")) {
                match Style::parse(&text) { Ok(s) => { b.styles.insert(n.into(), s); b.own.insert(n.into()); } Err(e) => bad.push(format!("{DIR}/{file}: {e}")) }
            } else if let Some(n) = file.strip_suffix(&format!(".{THEME_EXT}")) {
                match Theme::parse(&text) { Ok(t) => { b.themes.insert(n.into(), t); b.own.insert(format!("{n}.theme")); } Err(e) => bad.push(format!("{DIR}/{file}: {e}")) }
            }
        }
        (b, bad)
    }
    /// Le styles/ do projeto (computador).
    pub fn load(root: &Path) -> (Book, Vec<String>) {
        let mut files = vec![];
        if let Ok(rd) = std::fs::read_dir(root.join(DIR)) {
            for f in rd.flatten() {
                let name = f.file_name().to_string_lossy().to_string();
                if !name.ends_with(".json") { continue; }
                if let Ok(t) = std::fs::read_to_string(f.path()) { files.push((name, t)); }
            }
        }
        files.sort();
        Book::with_files(files)
    }
    /// Acha o estilo pelo nome do arquivo ou pelo nome na tela, sem diferenca de maiuscula e acento.
    pub fn find(&self, name: &str) -> Option<(&str, &Style)> {
        let k = crate::visual::fold(name.trim());
        self.styles.iter().find(|(n, _)| crate::visual::fold(n) == k)
            .or_else(|| self.styles.iter().find(|(_, s)| s.names.values().any(|t| crate::visual::fold(t) == k)))
            .map(|(n, s)| (n.as_str(), s))
    }
    pub fn find_theme(&self, name: &str) -> Option<(&str, &Theme)> {
        let k = crate::visual::fold(name.trim());
        self.themes.iter().find(|(n, _)| crate::visual::fold(n) == k)
            .or_else(|| self.themes.iter().find(|(_, t)| t.names.values().any(|x| crate::visual::fold(x) == k)))
            .map(|(n, t)| (n.as_str(), t))
    }
    /// Tema do comeco: o marcado com default (do projeto antes da biblioteca), senao o primeiro.
    pub fn start_theme(&self) -> Option<&str> {
        let own = |n: &&String| self.own.contains(&format!("{n}.theme"));
        self.themes.iter().filter(|(n, t)| t.default && own(n)).map(|(n, _)| n.as_str()).next()
            .or_else(|| self.themes.iter().find(|(n, _)| own(n)).map(|(n, _)| n.as_str()))
            .or_else(|| self.themes.iter().find(|(_, t)| t.default).map(|(n, _)| n.as_str()))
            .or_else(|| self.themes.keys().next().map(String::as_str))
    }
    /// Nome mais parecido (ate 3 letras de diferenca), para "quis dizer ...?".
    pub fn closest(&self, name: &str) -> Option<String> { near(self.styles.iter().map(|(n, s)| (n, &s.names)), name) }
    pub fn closest_theme(&self, name: &str) -> Option<String> { near(self.themes.iter().map(|(n, t)| (n, &t.names)), name) }

    /// Aparencia do estilo neste tema e nestes estados. Erro explica o que falta (estilo, tema ou cor).
    pub fn paint(&self, style: &str, theme: Option<&str>, st: States) -> Result<Paint, String> {
        let Some((_, s)) = self.find(style) else { return Err(self.missing(style)) };
        let t = match theme { Some(n) => Some(self.find_theme(n).ok_or_else(|| self.missing_theme(n))?.1), None => None };
        let mut look = s.clone();
        for (on, o) in [(st.selected, &s.selected), (st.pressed, &s.pressed), (st.disabled, &s.disabled)] {
            if on && let Some(o) = o { look = look.with(o); }
        }
        let col = |c: &Option<String>| -> Result<Option<[f32; 4]>, String> { c.as_deref().map(|c| color(c, t)).transpose() };
        Ok(Paint {
            background: col(&look.background)?, border_color: col(&look.border_color)?, border_width: look.border_width.unwrap_or(0.0).max(0.0),
            radius: look.radius.map(|r| r.max(0.0)),
            shadow: look.shadow.as_ref().map(|sh| color(&sh.color, t).map(|c| (c, [sh.x, sh.y, sh.blur.max(0.0), sh.spread]))).transpose()?,
            text_color: col(&look.text_color)?, font_size: look.font_size.filter(|f| *f > 0.0), font: look.font.clone(), image: look.image.clone(),
            image_color: col(&look.image_color)?.unwrap_or([1.0; 4]), slices: look.slices.unwrap_or([0.0; 4]), fill: col(&look.fill)?,
            placeholder_color: col(&look.placeholder_color)?, padding: look.padding, opacity: look.opacity.unwrap_or(1.0).clamp(0.0, 1.0), scale: look.scale.unwrap_or(1.0).max(0.0),
        })
    }
    /// How much a style lets its colors show in this state: the `opacity` that `paint` gives.
    pub fn opacity(&self, style: &str, st: States) -> f32 {
        let Some((_, s)) = self.find(style) else { return 1.0 };
        let state = |on: bool, o: &Option<Box<Style>>| o.as_ref().filter(|_| on).and_then(|o| o.opacity);
        state(st.disabled, &s.disabled).or(state(st.pressed, &s.pressed)).or(state(st.selected, &s.selected)).or(s.opacity).unwrap_or(1.0).clamp(0.0, 1.0)
    }
    /// Problemas de um estilo em todos os temas: cores que nao existem ou estao erradas. (campo, mensagem)
    pub fn check(&self, style: &str) -> Vec<String> {
        let Some((key, s)) = self.find(style) else { return vec![self.missing(style)] };
        let mut out = vec![];
        for (field, c) in s.colors() {
            if let Some(var) = c.strip_prefix('$') {
                for (tn, t) in &self.themes {
                    if !t.colors.contains_key(var) {
                        let none = BTreeMap::new();
                        let hint = near(t.colors.keys().map(|k| (k, &none)), var).map(|n| format!("; did you mean '${n}'?")).unwrap_or_default();
                        out.push(format!("style '{key}', {field}: the theme '{tn}' has no color '${var}'{hint}"));
                    }
                }
            } else if crate::parse_color(c).is_none() { out.push(format!("style '{key}', {field}: color '{c}' is not valid (use #rrggbb, #rrggbbaa or a theme $color)")); }
        }
        out
    }
    fn missing(&self, n: &str) -> String {
        match self.closest(n) { Some(c) => format!("style '{n}' doesn't exist; did you mean '{c}'?"), None => format!("style '{n}' doesn't exist in styles/ or in the library") }
    }
    fn missing_theme(&self, n: &str) -> String {
        match self.closest_theme(n) { Some(c) => format!("theme '{n}' doesn't exist; did you mean '{c}'?"), None => format!("theme '{n}' doesn't exist; use {}", self.themes.keys().cloned().collect::<Vec<_>>().join(", ")) }
    }
}

fn near<'a>(all: impl Iterator<Item = (&'a String, &'a BTreeMap<String, String>)>, name: &str) -> Option<String> {
    let k = crate::visual::fold(name);
    all.flat_map(|(n, names)| { let mut c: Vec<(String, String)> = names.values().map(|t| (crate::visual::fold(t), n.clone())).collect(); c.push((crate::visual::fold(n), n.clone())); c })
        .map(|(cand, n)| (crate::rhai_lex::distance(&cand, &k), n))
        .filter(|(d, _)| *d <= 3).min_by_key(|(d, _)| *d).map(|(_, n)| n)
}

/// Cor escrita (#rrggbb, #rrggbbaa ou $nome do tema) em RGBA.
fn color(c: &str, theme: Option<&Theme>) -> Result<[f32; 4], String> {
    if let Some(var) = c.strip_prefix('$') {
        let Some(t) = theme else { return Err(format!("the color '{c}' needs a theme (styles/<name>.theme.json)")) };
        let Some(v) = t.colors.get(var) else { return Err(format!("the theme has no color '{c}'")) };
        return crate::parse_color(v).ok_or_else(|| format!("color '{v}' in '{c}' is not valid"));
    }
    crate::parse_color(c).ok_or_else(|| format!("color '{c}' is not valid (use #rrggbb, #rrggbbaa or a theme $color)"))
}

/// O que `install` copiou para o projeto.
#[derive(Serialize, Debug, Default, PartialEq)]
pub struct Installed {
    pub name: String,
    /// Arquivos criados agora (vazio quando o projeto ja tinha tudo)
    pub created: Vec<String>,
}

/// Garante que o estilo (ou tema) esta no projeto: copia o arquivo da biblioteca para styles/ e a imagem dele
/// para styles/images/, so o que ainda nao existe. Copiar um estilo que usa cores do tema traz os temas da
/// biblioteca que o projeto ainda nao tem (sem eles o estilo nao teria cor).
pub fn install(root: &Path, name: &str) -> Result<Installed, String> {
    let (book, _) = Book::load(root);
    let mut out = Installed::default();
    let put = |rel: String, bytes: &[u8], out: &mut Installed| -> Result<(), String> {
        let dest = crate::ops::inside(root, &rel)?;
        if dest.exists() { return Ok(()); }
        if let Some(d) = dest.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        std::fs::write(&dest, bytes).map_err(|e| e.to_string())?;
        out.created.push(rel);
        Ok(())
    };
    if let Some((key, _)) = book.find_theme(name).filter(|_| book.find(name).is_none()) {
        out.name = key.into();
        if let Some(t) = library_theme_file(key) { put(format!("{DIR}/{key}.{THEME_EXT}"), t.as_bytes(), &mut out)?; }
        return Ok(out);
    }
    let Some((key, s)) = book.find(name) else { return Err(book.missing(name)) };
    out.name = key.into();
    if let Some(t) = library_file(key) { put(format!("{DIR}/{key}.{EXT}"), t.as_bytes(), &mut out)?; }
    for f in s.files() {
        if root.join(f).exists() { continue; }
        let Some(bytes) = library_image(f) else { return Err(format!("the style '{key}' uses '{f}', which is not in the project")) };
        put(f.to_string(), bytes, &mut out)?;
    }
    if s.colors().iter().any(|(_, c)| c.starts_with('$')) {
        let has_own = book.own.iter().any(|n| n.ends_with(".theme"));
        if !has_own { for t in library_theme_names() { put(format!("{DIR}/{t}.{THEME_EXT}"), library_theme_file(t).unwrap_or_default().as_bytes(), &mut out)?; } }
    }
    Ok(out)
}

/// Confere os estilos pedidos numa edicao de cena (`"button": {"style": "button_primary"}` em qualquer item de
/// tela) e copia da biblioteca so o que falta. Um nome errado recusa a edicao inteira antes de copiar qualquer
/// arquivo. Devolve os arquivos criados.
pub fn install_used(root: &Path, patches: &[serde_json::Value]) -> Result<Vec<String>, String> {
    let (book, _) = Book::load(root);
    let mut want = vec![];
    for p in patches {
        let id = p["id"].as_str().unwrap_or("");
        for (comp, c) in p["components"].as_object().into_iter().flatten() {
            let Some(n) = c.get("style").and_then(serde_json::Value::as_str) else { continue };
            if book.find(n).is_none() { return Err(format!("object '{id}', {comp}.style: {}", book.missing(n))); }
            want.push(n.to_string());
        }
    }
    let mut created = vec![];
    for n in want { created.extend(install(root, &n)?.created); }
    Ok(created)
}

/// Nomes de estilo usados numa cena (objeto, componente, estilo): o campo `style` de qualquer item de tela.
pub fn scene_styles(scene: &crate::Scene) -> Vec<(String, String, String)> {
    let mut v = vec![];
    for o in &scene.objects {
        let Ok(serde_json::Value::Object(m)) = serde_json::to_value(&o.components) else { continue };
        for (k, c) in m {
            if let Some(s) = c.get("style").and_then(serde_json::Value::as_str) { v.push((o.id.clone(), k, s.to_string())); }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!("forja-style-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    #[test]
    fn biblioteca_le_toda_e_pinta_nos_dois_temas() {
        let b = Book::library();
        assert_eq!(b.styles.len(), library_names().len());
        for n in library_names() {
            assert!(b.check(n).is_empty(), "{n}: {:?}", b.check(n));
            for t in library_theme_names() { b.paint(n, Some(t), States::default()).unwrap(); }
        }
        assert_eq!(b.start_theme(), Some("light"));
        let claro = b.paint("button_primary", Some("light"), States::default()).unwrap();
        let escuro = b.paint("panel", Some("dark"), States::default()).unwrap();
        assert!(claro.background.is_some() && escuro.background.is_some());
    }
    #[test]
    fn estado_muda_so_o_que_escreve() {
        let (b, bad) = Book::with_files([
            ("x.style.json".to_string(), r##"{"background": "#ff0000", "radius": 8, "text_color": "#ffffff", "pressed": {"background": "#880000", "scale": 0.96}, "disabled": {"opacity": 0.4}}"##.to_string()),
        ]);
        assert!(bad.is_empty(), "{bad:?}");
        let p = b.paint("x", None, States { pressed: true, ..Default::default() }).unwrap();
        assert_eq!((p.background, p.radius, p.scale, p.text_color), (Some([0.53333336, 0.0, 0.0, 1.0]), Some(8.0), 0.96, Some([1.0; 4])));
        let d = b.paint("x", None, States { pressed: true, disabled: true, ..Default::default() }).unwrap();
        assert_eq!((d.opacity, d.scale), (0.4, 0.96));
    }
    #[test]
    fn cor_do_tema_muda_com_o_tema() {
        let b = Book::library();
        let claro = b.paint("panel", Some("light"), States::default()).unwrap();
        let escuro = b.paint("panel", Some("dark"), States::default()).unwrap();
        assert_ne!(claro.background, escuro.background, "o painel muda de cor com o tema");
        assert!(b.paint("panel", None, States::default()).unwrap_err().contains("needs a theme"));
    }
    #[test]
    fn erro_explica_e_sugere() {
        let b = Book::library();
        assert!(b.paint("buton_primary", Some("light"), States::default()).unwrap_err().contains("did you mean 'button_primary'"));
        assert!(b.paint("button_primary", Some("drak"), States::default()).unwrap_err().contains("did you mean 'dark'"));
        assert_eq!(b.find("Botão principal").unwrap().0, "button_primary", "acha pelo nome na tela");
        let (b, _) = Book::with_files([("y.style.json".to_string(), r#"{"background": "$primay"}"#.to_string())]);
        let e = b.check("y");
        assert!(e.iter().any(|m| m.contains("'$primay'") && m.contains("did you mean '$primary'")), "{e:?}");
        assert!(Style::parse(r##"{"backgrund": "#fff"}"##).is_err(), "campo errado da erro");
        assert!(Style::parse(r#"{"pressed": {"pressed": {}}}"#).unwrap_err().contains("a state inside a state"));
        assert!(Theme::parse(r#"{"colors": {"a": "azul"}}"#).unwrap_err().contains("colors.a"));
    }
    #[test]
    fn projeto_vale_mais_e_instalar_copia_so_o_que_falta() {
        let d = tmp();
        let r = install(&d, "button_primary").unwrap();
        assert_eq!(r.name, "button_primary");
        assert!(r.created.contains(&"styles/button_primary.style.json".to_string()));
        assert!(r.created.contains(&"styles/light.theme.json".to_string()) && r.created.contains(&"styles/dark.theme.json".to_string()), "{:?}", r.created);
        std::fs::write(project_file(&d, "button_primary"), r##"{"background": "#00ff00"}"##).unwrap();
        assert_eq!(install(&d, "button_primary").unwrap().created, Vec::<String>::new(), "a copia do projeto nunca e trocada");
        let (b, bad) = Book::load(&d);
        assert!(bad.is_empty());
        assert_eq!(b.paint("button_primary", Some("light"), States::default()).unwrap().background, Some([0.0, 1.0, 0.0, 1.0]));
        assert_eq!(install(&d, "dark").unwrap().created, Vec::<String>::new(), "tema ja copiado");
        assert!(install(&d, "nada_disso").is_err());
        let r = install(&d, "button_framed").unwrap();
        assert!(r.created.contains(&"styles/images/button_frame.png".to_string()), "{:?}", r.created);
        assert_eq!(std::fs::read(d.join("styles/images/button_frame.png")).unwrap(), library_image("styles/images/button_frame.png").unwrap());
        std::fs::remove_dir_all(d).ok();
    }
    #[test]
    fn tema_do_projeto_comeca_antes_do_da_biblioteca() {
        let (b, _) = Book::with_files([("noite.theme.json".to_string(), r##"{"colors": {"primary": "#000000"}}"##.to_string())]);
        assert_eq!(b.start_theme(), Some("noite"));
        let (b, _) = Book::with_files([("a.theme.json".to_string(), r##"{"colors": {}}"##.to_string()), ("b.theme.json".to_string(), r##"{"default": true, "colors": {}}"##.to_string())]);
        assert_eq!(b.start_theme(), Some("b"));
    }
}
