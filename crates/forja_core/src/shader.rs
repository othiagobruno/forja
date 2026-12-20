//! Shader do projeto (peca 5, docs/EFFECTS.md): um arquivo `.wgsl` da pasta do projeto vira o material do objeto.
//! O arquivo escreve so a funcao `surface`; a Forja poe em volta a entrada (posicao, normal, uv, tempo, luz do
//! sol), os parametros declarados no comeco e a saida com nevoa e tonemapping. Parametro e uma linha de comentario:
//!
//! ```text
//! // @param velocidade float = 1 0..4 Velocidade das ondas
//! // @param fundo color = #0b3a5c Cor da agua funda
//! // @param centro vec3 = 0 1 0
//! // @blend
//! fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(p.fundo.rgb, 1.0); }
//! ```
//!
//! Textura e um parametro do tipo `texture` (ate 4 por arquivo, padrao `white` ou um caminho):
//! `// @param pedra texture = textures/pedra.png` gera `tex_pedra(uv)` e `tex_pedra_level(uv, nivel)` para ler
//! a imagem (repete nas bordas). Imagem de dados (relevo, mascara, normal map, ruido) leva `linear` antes do `=`:
//! `// @param height texture linear = textures/height.png` entrega o numero gravado no arquivo, sem a conversao de cor.
//! `s.shadow` e a sombra do sol (1 = no sol, 0 = na sombra), e `forja_light` ja usa.
//! U5: `forja_light` also adds the lamps and spotlights with their shadows (`forja_lamps`), and `forja_reflect`
//! gives what the surroundings reflect in a direction (reflection probe, sky cube or ambient).
//!
//! `fn displace(v: Point, p: Params) -> vec3<f32>` is optional: it moves each point of the mesh, in meters (wind, waves,
//! flag). The shadow, the depth and the light follow it; `@reach 2` says how far it can go (empty = 1 m).
//!
//! `@additive` (or `@blend additive`) adds the color x alpha to what is behind (neon, glow, halo); the component's
//! `blend` field overrides the file.
//! `@cutout` (or `@blend cutout`) makes a hole where `surface` returns an alpha below 0.5 and draws the rest solid (leaf,
//! fence, grate); the shadow and the depth get the same holes.
//! `@blend` deixa o objeto transparente (o alfa da cor mistura com o que esta atras), `@double_sided` desenha os
//! dois lados (esfera de ceu vista por dentro) e `@no_shadow` tira a sombra (nao faz nem recebe). Nao depende do motor: o
//! runtime monta o shader de verdade com [`compose`]. A checagem com o compilador (naga) fica na feature
//! `shader_check` (editor e CLI); sem ela [`check`] so le o cabecalho.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use crate::material::CUT;

/// Final do nome dos arquivos de shader.
pub const EXT: &str = "wgsl";
/// Pasta dos shaders no projeto.
pub const DIR: &str = "shaders";
/// Quantos parametros cabem (cada um ocupa um vec4 no uniform). Depois deles vem um vec4 da Forja: a qualidade.
pub const MAX_PARAMS: usize = 16;
/// Place of the engine's vec4 in the uniform (x = quality: 0 low, 1 medium, 2 high; y = one bit for each texture that the card
/// reads as a color (sRGB), which `texture linear` takes back to the number of the file: every PNG with 8 bits per color, and not
/// one with 16 that holds only numbers (image_bits.rs in the runtime); z = fade, 1 - alpha, from `set_fade` in the runtime: 0 = as
/// the file draws it).
pub const EXTRA: usize = MAX_PARAMS;
/// Place of the scene's wind in the uniform (xyz, m/s), after the engine's vec4.
pub const WIND: usize = MAX_PARAMS + 1;
/// Inputs of the vertex step in a mesh that holds many copies (`scatter`): the place of the copy and its size, and its turn.
/// Bevy uses up to 7 in the color, the depth and the shadow.
pub const PLACE_AT: u32 = 10;
pub const TURN_AT: u32 = 11;
/// How many vec4 the uniform has.
pub const VALUES: usize = MAX_PARAMS + 2;
/// `@reach` of a file that does not say it, in meters.
pub const REACH: f32 = 1.0;
/// Quantas texturas cabem num arquivo (fora do uniform: cada uma e uma imagem e um jeito de ler).
pub const MAX_TEXTURES: usize = 4;

/// Component: the object draws with a project shader instead of the material.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CustomShader {
    /// Project .wgsl file (shaders/water.wgsl). It writes fn surface(s: Surface, p: Params) -> vec4<f32>
    pub path: String,
    /// Values of the file's parameters (// @param lines), by name. Missing = the file's default.
    /// Number, #rrggbb color, [x, y, z] list or image path (texture). In scripts: set_shader_param(id, name, value)
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    #[schemars(with = "std::collections::BTreeMap<String, Value>")]
    pub params: Map<String, Value>,
    /// How the color mixes with what is behind; empty = as the file says (// @blend, // @additive, // @cutout). additive
    /// adds color x alpha (neon, glow, halo); cutout makes holes where alpha is below 0.5, in the shadow too (leaf, fence)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<crate::material::Blend>,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Float, Color, Vec2, Vec3, Vec4, Texture }
impl Kind {
    fn parse(s: &str) -> Option<Kind> {
        Some(match s { "float" | "f32" => Kind::Float, "color" => Kind::Color, "vec2" => Kind::Vec2, "vec3" => Kind::Vec3, "vec4" => Kind::Vec4, "texture" => Kind::Texture, _ => return None })
    }
    /// Quantos numeros o valor tem (textura: nenhum, ela nao vai no uniform).
    pub fn count(self) -> usize { match self { Kind::Float => 1, Kind::Vec2 => 2, Kind::Vec3 => 3, Kind::Color | Kind::Vec4 => 4, Kind::Texture => 0 } }
    fn wgsl(self) -> &'static str { match self { Kind::Float => "f32", Kind::Vec2 => "vec2<f32>", Kind::Vec3 => "vec3<f32>", Kind::Color | Kind::Vec4 | Kind::Texture => "vec4<f32>" } }
    fn swizzle(self) -> &'static str { match self { Kind::Float => ".x", Kind::Vec2 => ".xy", Kind::Vec3 => ".xyz", Kind::Color | Kind::Vec4 | Kind::Texture => "" } }
}

/// Exemplos neutros que o editor copia para a pasta `shaders/` do projeto. Nenhum vem embutido no jogo.
#[cfg(feature = "library")]
pub const LIBRARY: &[(&str, &str)] = &[
    ("pulse", include_str!("../library/shaders/pulse.wgsl")),
    ("water", include_str!("../library/shaders/water.wgsl")),
    ("sky", include_str!("../library/shaders/sky.wgsl")),
    ("reflection", include_str!("../library/shaders/reflection.wgsl")),
    ("sparkle_paint", include_str!("../library/shaders/sparkle_paint.wgsl")),
    ("see_through", include_str!("../library/shaders/see_through.wgsl")),
    ("textured", include_str!("../library/shaders/textured.wgsl")),
    ("wind", include_str!("../library/shaders/wind.wgsl")),
    ("waves", include_str!("../library/shaders/waves.wgsl")),
    ("toon", include_str!("../library/shaders/toon.wgsl")),
    ("triplanar", include_str!("../library/shaders/triplanar.wgsl")),
];
/// Primeira linha de comentario do exemplo: o que ele faz.
#[cfg(feature = "library")]
pub fn about(text: &str) -> &str { text.lines().next().and_then(|l| l.strip_prefix("//")).map_or("", str::trim) }
/// Copia o exemplo `name` para `shaders/<name>.wgsl` se ainda nao existe (o do projeto nunca e trocado).
/// Devolve o caminho no projeto.
#[cfg(feature = "library")]
pub fn install(root: &std::path::Path, name: &str) -> Result<String, String> {
    let (_, text) = LIBRARY.iter().find(|(n, _)| *n == name).ok_or_else(|| format!("example '{name}' doesn't exist"))?;
    let rel = format!("{DIR}/{name}.{EXT}");
    let file = root.join(&rel);
    if !file.exists() { crate::ops::write(&file, text)?; }
    Ok(rel)
}

/// Um parametro declarado no arquivo.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Param {
    pub name: String,
    pub kind: Kind,
    /// Padrao como valor da cena: numero, "#rrggbb" ou lista.
    pub default: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<f32>,
    /// Texto de ajuda do fim da linha.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub help: String,
    /// Textura de dados (`texture linear`): o shader recebe o valor gravado no arquivo, nao a cor convertida.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub linear: bool,
}

/// O que o cabecalho do arquivo declara.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Header {
    pub params: Vec<Param>,
    /// Transparente: o alfa mistura com o que esta atras.
    pub blend: bool,
    /// Desenha os dois lados (esfera de ceu vista por dentro, folha fina).
    pub double_sided: bool,
    /// Nao faz nem recebe sombra (ceu em volta da cena, vidro).
    pub no_shadow: bool,
    /// Additive (`// @additive` or `// @blend additive`): adds color x alpha to what is behind (neon, glow, halo).
    pub additive: bool,
    /// Cutout (`// @cutout` or `// @blend cutout`): a hole where alpha is below 0.5, solid in the rest.
    pub cutout: bool,
    /// The file has `displace`: it moves the points of the mesh.
    pub moves: bool,
    /// How far `displace` can take a point, in meters (`// @reach 2`); 0 in a file that moves nothing.
    pub reach: f32,
    /// The file reads the color of the points (`s.color`).
    pub colors: bool,
}
impl Header {
    /// Parametros que vao no uniform (sem as texturas), na ordem: o indice e a posicao no uniform.
    pub fn uniforms(&self) -> impl Iterator<Item = &Param> { self.params.iter().filter(|p| p.kind != Kind::Texture) }
    /// Parametros de textura, na ordem: o indice e a imagem do material (0 a 3).
    pub fn textures(&self) -> impl Iterator<Item = &Param> { self.params.iter().filter(|p| p.kind == Kind::Texture) }
    /// Onde o parametro fica: no uniform ou na lista de texturas.
    pub fn slot(&self, name: &str) -> Option<(Kind, usize)> {
        let p = self.params.iter().find(|p| p.name == name)?;
        let i = if p.kind == Kind::Texture { self.textures().position(|x| x.name == name) } else { self.uniforms().position(|x| x.name == name) };
        Some((p.kind, i?))
    }
}

/// Erro com linha e coluna do arquivo do usuario (1 = primeira).
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Error { pub line: u32, pub column: u32, pub message: String }
impl Error {
    fn at(line: usize, message: impl Into<String>) -> Error { Error { line: line as u32, column: 1, message: message.into() } }
    /// `shaders/agua.wgsl:12:5: mensagem`
    pub fn show(&self, path: &str) -> String { format!("{path}:{}:{}: {}", self.line, self.column, self.message) }
}

fn ident(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_') && c.all(|x| x.is_ascii_alphanumeric() || x == '_') && !s.starts_with("__")
}

/// Le as linhas `// @param` e `// @blend` do arquivo.
pub fn header(src: &str) -> Result<Header, Error> {
    let mut h = Header { moves: moves(src), colors: reads_color(src), ..Header::default() };
    if h.moves { h.reach = REACH; }
    for (i, line) in src.lines().enumerate() {
        let Some(rest) = line.trim().strip_prefix("//").map(str::trim) else { continue };
        match rest { "@blend" => { h.blend = true; continue; } "@additive" | "@blend additive" => { h.additive = true; continue; } "@cutout" | "@blend cutout" => { h.cutout = true; continue; } "@double_sided" => { h.double_sided = true; continue; } "@no_shadow" => { h.no_shadow = true; continue; } _ => {} }
        let n = i + 1;
        if let Some(r) = rest.strip_prefix("@reach") {
            let r = r.split_whitespace().next().and_then(|r| r.parse::<f32>().ok()).filter(|r| r.is_finite() && *r >= 0.0);
            let r = r.ok_or_else(|| Error::at(n, "@reach needs how far displace can move a point, in meters. Write: // @reach 2"))?;
            if h.moves { h.reach = r; }
            continue;
        }
        let Some(rest) = rest.strip_prefix("@param") else { continue };
        let bad = |m: &str| Error::at(n, format!("{m}. Write: // @param name float = 1 0..4 Help text"));
        let mut words = rest.split_whitespace();
        let name = words.next().ok_or_else(|| bad("the parameter name is missing"))?.trim_end_matches(':').to_string();
        if !ident(&name) { return Err(bad(&format!("name '{name}' is not valid: use letters, numbers and _"))); }
        if h.params.iter().any(|p| p.name == name) { return Err(Error::at(n, format!("the parameter '{name}' appears twice; change one of the names"))); }
        let kind_word = words.next().ok_or_else(|| bad("the type is missing (float, color, vec2, vec3 or vec4)"))?;
        let kind = Kind::parse(kind_word).ok_or_else(|| bad(&format!("type '{kind_word}' doesn't exist; use float, color, vec2, vec3, vec4 or texture")))?;
        let mut next = words.next();
        let linear = next == Some("linear");
        if linear {
            if kind != Kind::Texture { return Err(bad("'linear' only works with texture (data image)")); }
            next = words.next();
        }
        if next != Some("=") { return Err(bad("the '=' with the default value is missing")); }
        let default = if kind == Kind::Texture {
            Value::from(words.next().ok_or_else(|| bad("the default texture is missing (white or textures/file.png)"))?)
        } else if kind == Kind::Color {
            let c = words.next().ok_or_else(|| bad("the default color is missing (#rrggbb)"))?;
            if crate::parse_color(c).is_none() { return Err(bad(&format!("color '{c}' is not valid; use #rrggbb"))); }
            Value::from(c)
        } else {
            let mut v = vec![];
            for _ in 0..kind.count() {
                let w = words.next().ok_or_else(|| bad(&format!("{kind_word} needs {} number(s) in the default", kind.count())))?;
                v.push(w.trim_end_matches(',').parse::<f32>().map_err(|_| bad(&format!("'{w}' is not a number")))?);
            }
            if kind == Kind::Float { Value::from(v[0]) } else { Value::from(v) }
        };
        let mut words: Vec<&str> = words.collect();
        let (mut min, mut max) = (None, None);
        if let Some((a, b)) = words.first().and_then(|w| w.split_once("..")) {
            let (a, b) = (a.parse::<f32>().map_err(|_| bad("range is not valid; use 0..4"))?, b.parse::<f32>().map_err(|_| bad("range is not valid; use 0..4"))?);
            if a >= b { return Err(bad("range has the minimum above the maximum; use min..max")); }
            (min, max) = (Some(a), Some(b));
            words.remove(0);
        }
        h.params.push(Param { name, kind, default, min, max, help: words.join(" "), linear });
        if h.uniforms().count() > MAX_PARAMS { return Err(Error::at(n, format!("more than {MAX_PARAMS} parameters; combine some into a vec4"))); }
        if h.textures().count() > MAX_TEXTURES { return Err(Error::at(n, format!("more than {MAX_TEXTURES} textures in the same shader; use fewer"))); }
    }
    Ok(h)
}

/// sRGB (0 a 1) para linear, que e o que o shader usa.
fn linear(c: f32) -> f32 { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }

/// Um valor da cena (ou do script) para os 4 numeros do uniform. Cor vira linear.
pub fn pack(kind: Kind, v: &Value) -> Result<[f32; 4], String> {
    match (kind, v) {
        (Kind::Color, Value::String(s)) => {
            let c = crate::parse_color(s).ok_or_else(|| format!("color '{s}' is not valid; use #rrggbb"))?;
            Ok([linear(c[0]), linear(c[1]), linear(c[2]), c[3]])
        }
        (Kind::Float, Value::Number(n)) => Ok([n.as_f64().unwrap_or(0.0) as f32, 0.0, 0.0, 0.0]),
        (Kind::Float, Value::Bool(b)) => Ok([if *b { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]),
        (k, Value::Array(a)) if k != Kind::Float && (a.len() == k.count() || (k == Kind::Color && a.len() == 3)) => {
            let mut out = [0.0, 0.0, 0.0, 1.0];
            for (i, x) in a.iter().enumerate() { out[i] = x.as_f64().ok_or_else(|| format!("'{x}' is not a number"))? as f32; }
            Ok(out)
        }
        (Kind::Texture, _) => Err("a texture doesn't go in the uniform".into()),
        (Kind::Float, _) => Err(format!("expected a number, got {v}")),
        (Kind::Color, _) => Err(format!("expected a #rrggbb color, got {v}")),
        (k, _) => Err(format!("expected a list of {} numbers, got {v}", k.count())),
    }
}

/// Todos os valores do uniform: os da cena por cima dos padroes do arquivo. Nome que o arquivo nao declara e erro.
pub fn values(h: &Header, params: &Map<String, Value>) -> Result<[[f32; 4]; MAX_PARAMS], String> {
    let mut out = [[0.0; 4]; MAX_PARAMS];
    for (i, p) in h.uniforms().enumerate() {
        let v = params.get(&p.name).unwrap_or(&p.default);
        out[i] = pack(p.kind, v).map_err(|e| format!("parameter '{}': {e}", p.name))?;
    }
    textures(h, params)?;
    if let Some(k) = params.keys().find(|k| !h.params.iter().any(|p| &p.name == *k)) {
        let names: Vec<&str> = h.params.iter().map(|p| p.name.as_str()).collect();
        return Err(format!("the shader has no parameter '{k}' (it has: {})", if names.is_empty() { "none".into() } else { names.join(", ") }));
    }
    Ok(out)
}

/// Imagem de cada textura do arquivo, na ordem: None = branca (`white` ou vazio).
pub fn textures(h: &Header, params: &Map<String, Value>) -> Result<Vec<Option<String>>, String> {
    h.textures().map(|p| match params.get(&p.name).unwrap_or(&p.default) {
        Value::String(s) if s.is_empty() || s == "white" => Ok(None),
        Value::String(s) => Ok(Some(s.replace('\\', "/"))),
        v => Err(format!("parameter '{}': expected an image path (textures/x.png) or \"white\", got {v}", p.name)),
    }).collect()
}

/// Para quem monta o shader: GPU (o Bevy) ou so a checagem. `Vertex` is the step that moves the points (`displace`), and
/// `Depth` the one that opens the holes of a cutout in the depth and in the shadow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target { Gpu, Check, Vertex, Depth }

/// Parte comum: entrada, parametros e ajudas. Os nomes `forja_*` sao da Forja.
const COMMON: &str = "\
struct Surface {
    position: vec3<f32>,
    normal: vec3<f32>,
    uv: vec2<f32>,
    view: vec3<f32>,
    camera: vec3<f32>,
    time: f32,
    sun_dir: vec3<f32>,
    sun_color: vec3<f32>,
    ambient: vec3<f32>,
    screen: vec2<f32>,
    quality: f32,
    shadow: f32,
    color: vec4<f32>,
}
fn forja_hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(123.34, 456.21));
    let r = q + dot(q, q + 45.32);
    return fract(r.x * r.y);
}
fn forja_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = forja_hash(i);
    let b = forja_hash(i + vec2<f32>(1.0, 0.0));
    let c = forja_hash(i + vec2<f32>(0.0, 1.0));
    let d = forja_hash(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}
fn forja_as_data(c: vec4<f32>, i: u32) -> vec4<f32> {
    if ((u32(forja_values[16].y) >> i) & 1u) == 0u { return c; }
    let lo = c.rgb * 12.92;
    let hi = 1.055 * pow(c.rgb, vec3<f32>(1.0 / 2.4)) - 0.055;
    return vec4<f32>(select(hi, lo, c.rgb <= vec3<f32>(0.0031308)), c.a);
}
fn forja_light(s: Surface, albedo: vec3<f32>, shine: f32) -> vec3<f32> {
    let n = normalize(s.normal);
    let d = max(dot(n, s.sun_dir), 0.0);
    let h = normalize(s.sun_dir + s.view);
    let sp = pow(max(dot(n, h), 0.0), mix(8.0, 256.0, shine)) * shine;
    let sun = albedo * (s.sun_color * d * s.shadow / 3.14159 + s.ambient) + s.sun_color * sp * s.shadow * 0.1;
    return sun + forja_lamps(s, albedo, vec3<f32>(shine * 0.1), shine);
}
fn forja_lit(s: Surface, base: vec3<f32>, metal: f32, gloss: f32) -> vec3<f32> {
    let n = normalize(s.normal);
    let m = clamp(metal, 0.0, 1.0);
    let g = clamp(gloss, 0.0, 1.0);
    let diffuse = base * (1.0 - m);
    let spec = mix(vec3<f32>(0.04), base, m);
    let d = max(dot(n, s.sun_dir), 0.0);
    let h = normalize(s.sun_dir + s.view);
    let sp = pow(max(dot(n, h), 0.0), mix(8.0, 256.0, g));
    let sun = (diffuse / 3.14159 + spec * sp) * s.sun_color * d * s.shadow;
    let f = spec + (vec3<f32>(1.0) - spec) * pow(1.0 - max(dot(n, s.view), 0.0), 5.0) * g;
    return sun + diffuse * s.ambient + forja_lamps(s, diffuse, spec, g) + forja_reflect(s, reflect(-s.view, n), g) * f * mix(0.2, 1.0, g);
}
";

/// Lamps and spotlights (U5): the lights that touch the pixel (Bevy's clusters), each with its own shadow, already
/// with the exposure. `diffuse` is the matte color, `spec` the shine color (0.04 for plastic, the base color for metal),
/// `gloss` 0 = rough, 1 = mirror. `forja_reflect` is what the surroundings reflect in a direction: the nearest
/// reflection probe, else the camera's sky cube, else the ambient color. Without lamps in the pixel the loop does not
/// run (one read of the cluster); without a cube the reflection is the ambient color. `forja_sky` is the light of the
/// sky (or of the reflection probe) that reaches the surface; the scene turns it on with `settings.sky_light`, and the
/// engine says so with a negative alpha in the ambient color (runtime/envmap.rs).
/// In a scene with baked light, `forja_seen` is how much of the baked lamps arrives here (`place_gpu`).
fn lamps_gpu(shadow: bool) -> String {
    let (point, spot, baked) = if shadow {
        ("if (flags & POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u { sh = fetch_point_shadow(id, wp, n, s.screen); }",
         "if (flags & POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u { sh = fetch_spot_shadow(id, wp, n, (*l).shadow_map_near_z, s.screen); }",
         "@if(IRRADIANCE_VOLUME) { if (flags & POINT_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT) == 0u { sh = sh * forja_seen; } }")
    } else { ("", "", "") };
    format!("\
fn forja_cluster(s: Surface) -> ClusterableObjectIndexRanges {{
    let view_z = dot(vec4<f32>(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), vec4<f32>(s.position, 1.0));
    return unpack_clusterable_object_index_ranges(view_fragment_cluster_index(s.screen, view_z, view.clip_from_view[3].w == 1.0));
}}
fn forja_lamps(s: Surface, diffuse: vec3<f32>, spec: vec3<f32>, gloss: f32) -> vec3<f32> {{
    let r = forja_cluster(s);
    let n = normalize(s.normal);
    let wp = vec4<f32>(s.position, 1.0);
    let power = mix(8.0, 256.0, gloss);
    var c = vec3<f32>(0.0);
    for (var i = r.first_point_light_index_offset; i < r.first_rect_light_index_offset; i = i + 1u) {{
        let id = get_clusterable_object_id(i);
        let l = &clustered_lights.data[id];
        let flags = (*l).flags;
        let to_light = (*l).position_radius.xyz - s.position;
        let d2 = max(dot(to_light, to_light), 0.0001);
        let dir = to_light * inverseSqrt(d2);
        let f = d2 * (*l).color_inverse_square_range.w;
        let range = saturate(1.0 - f * f);
        var k = range * range / d2;
        let nl = dot(n, dir);
        if nl <= 0.0 || k <= 0.0 {{ continue; }}
        var sh = 1.0;
        if i >= r.first_spot_light_index_offset {{
            var sd = vec3<f32>((*l).light_custom_data.x, 0.0, (*l).light_custom_data.y);
            sd.y = sqrt(max(0.0, 1.0 - sd.x * sd.x - sd.z * sd.z));
            if (flags & POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE) != 0u {{ sd.y = -sd.y; }}
            let a = saturate(dot(-sd, dir) * (*l).light_custom_data.z + (*l).light_custom_data.w);
            k = k * a * a;
            if k <= 0.0 {{ continue; }}
            {spot}
        }} else {{
            {point}
        }}
        {baked}
        let h = normalize(dir + s.view);
        let sp = pow(max(dot(n, h), 0.0), power);
        c += (diffuse * nl / 3.14159 + spec * sp) * (*l).color_inverse_square_range.rgb * k * sh;
    }}
    return c * view.exposure;
}}
fn forja_sky(s: Surface) -> vec3<f32> {{
    @if(ENVIRONMENT_MAP) {{
        if lights.ambient_color.a < 0.0 {{
            var r = forja_cluster(s);
            let layer = LayerLightingInput(s.normal, s.normal, 1.0, 1.0, 1.0);
            return compute_radiances(layer, &r, s.position, false).irradiance * view.exposure;
        }}
    }}
    return vec3<f32>(0.0);
}}
fn forja_reflect(s: Surface, dir: vec3<f32>, gloss: f32) -> vec3<f32> {{
    @if(ENVIRONMENT_MAP) {{
        var r = forja_cluster(s);
        let rough = 1.0 - saturate(gloss);
        let n = normalize(s.normal);
        let layer = LayerLightingInput(n, normalize(dir), max(dot(n, s.view), 0.0001), rough, rough * rough);
        return compute_radiances(layer, &r, s.position, false).radiance * view.exposure;
    }}
    @else {{ return s.ambient; }}
}}
")
}

/// In a scene with baked light: the light and the shade of this place, from the light grid (runtime/light_grid.wesl).
fn place_gpu(shadow: bool) -> String {
    let seen = if shadow { "
            if (lights.directional_lights[0].flags & DIRECTIONAL_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT) == 0u { s.shadow = s.shadow * mix(1.0, here.sun, here.weight); }
            forja_seen = mix(1.0, here.lamps, here.weight);" } else { "" };
    format!("
    @if(IRRADIANCE_VOLUME) {{
        let here = forja_place(s.position, s.normal);
        if here.weight > 0.0 {{{seen}
            s.ambient = mix(s.ambient, here.light * view.exposure, here.weight);
        }}
    }}")
}

/// Nomes que o shader de verdade importa do motor: no `Check` viram declaracoes vazias, e o arquivo que usar o
/// mesmo nome da erro na checagem, nao so na placa.
const CHECK_STUBS: &str = "\
struct VertexOutput { x: f32 }
var<private> view: f32;
var<private> globals: f32;
var<private> lights: f32;
var<private> fog: f32;
fn tone_mapping() {}
fn apply_fog() {}
fn fetch_directional_shadow() {}
fn fetch_point_shadow() {}
fn fetch_spot_shadow() {}
fn view_fragment_cluster_index() {}
fn unpack_clusterable_object_index_ranges() {}
fn get_clusterable_object_id() {}
fn compute_radiances() {}
fn forja_sky() {}
fn forja_place() {}
var<private> forja_seen: f32;
struct ClusterableObjectIndexRanges { x: f32 }
struct LayerLightingInput { x: f32 }
var<private> clustered_lights: f32;
const DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT: u32 = 1u;
const POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT: u32 = 1u;
const POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE: u32 = 2u;
const DIRECTIONAL_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT: u32 = 1u;
const POINT_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT: u32 = 1u;
fn forja_lamps(s: Surface, diffuse: vec3<f32>, spec: vec3<f32>, gloss: f32) -> vec3<f32> { return vec3<f32>(0.0); }
fn forja_reflect(s: Surface, dir: vec3<f32>, gloss: f32) -> vec3<f32> { return s.ambient; }
";

const GPU_HEAD: &str = "\
import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{view, globals, lights};
import bevy_pbr::render::mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT;
import bevy_pbr::render::shadows::{fetch_directional_shadow, fetch_point_shadow, fetch_spot_shadow};
import bevy_pbr::render::mesh_view_bindings::clustered_lights;
import bevy_pbr::render::mesh_view_types::{POINT_LIGHT_FLAGS_SHADOWS_ENABLED_BIT, POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE};
import bevy_pbr::render::clustered_forward::{ClusterableObjectIndexRanges, view_fragment_cluster_index, unpack_clusterable_object_index_ranges, get_clusterable_object_id};
@if(ENVIRONMENT_MAP) import bevy_pbr::render::pbr_lighting::LayerLightingInput;
@if(ENVIRONMENT_MAP) import bevy_pbr::light_probe::environment_map::compute_radiances;
@if(IRRADIANCE_VOLUME) import bevy_pbr::render::mesh_view_types::{DIRECTIONAL_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT, POINT_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT};
@if(IRRADIANCE_VOLUME) import forja_runtime::light_grid::place as forja_place;
@if(DISTANCE_FOG) import bevy_pbr::render::mesh_view_bindings::fog;
@if(DISTANCE_FOG) import bevy_pbr::render::pbr_functions::apply_fog;
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;
@if(VISIBILITY_RANGE_DITHER) import bevy_pbr::render::pbr_functions::visibility_range_dither;
@if(IRRADIANCE_VOLUME) var<private> forja_seen: f32 = 1.0;
";

/// Head of the vertex step (files with `displace`). The same text serves the color pass and, with PREPASS_PIPELINE, the
/// depth and shadow passes. The names from the engine get a `forja_` prefix: none can meet a name of the file.
const VERTEX_HEAD: &str = "\
@if(PREPASS_PIPELINE) import bevy_pbr::prepass::io::{Vertex as ForjaVertex, decompress_vertex as forja_vertex};
@if(!PREPASS_PIPELINE) import bevy_pbr::render::forward_io::{Vertex as ForjaVertex, decompress_vertex as forja_vertex};
import bevy_pbr::render::mesh_functions as forja_mesh;
import bevy_pbr::render::skinning as forja_skin;
import bevy_pbr::render::view_transformations::position_world_to_clip as forja_clip;
import bevy_render::globals::Globals as ForjaGlobals;
@if(FORJA_NORMAL_PACKED) import bevy_render::utils::decompress_vertex_normal as forja_unpack_normal;
@if(MORPH_TARGETS) import bevy_pbr::render::mesh_bindings::mesh as forja_meshes;
@if(MORPH_TARGETS) import bevy_pbr::render::morph as forja_morph;
@if(PREPASS_PIPELINE) @group(0) @binding(1) var<uniform> forja_globals: ForjaGlobals;
@if(!PREPASS_PIPELINE) @group(0) @binding(11) var<uniform> forja_globals: ForjaGlobals;
";

/// Head of the depth and shadow passes of a cutout: all they need from the file is where the holes are.
const DEPTH_HEAD: &str = "\
import bevy_pbr::prepass::io::VertexOutput as ForjaMoved;
import bevy_render::globals::Globals as ForjaGlobals;
import bevy_render::view::View as ForjaView;
@if(VISIBILITY_RANGE_DITHER) import bevy_pbr::render::pbr_functions::visibility_range_dither;
@group(0) @binding(0) var<uniform> forja_view: ForjaView;
@group(0) @binding(1) var<uniform> forja_globals: ForjaGlobals;
";

/// What the vertex step sends on: Bevy's own `VertexOutput` of each pass, with the position marked `@invariant`. High quality
/// draws the depth first and then the color only where the depth is the same: without the mark the card may round the two
/// steps in different ways, and the object gets holes.
const MOVED: &str = "\
@if(PREPASS_PIPELINE) struct ForjaMoved {
    @invariant @builtin(position) position: vec4<f32>,
    @if(VERTEX_UVS_A) @location(0) uv: vec2<f32>,
    @if(VERTEX_UVS_B) @location(1) uv_b: vec2<f32>,
    @if(NORMAL_PREPASS_OR_DEFERRED_PREPASS) @location(2) world_normal: vec3<f32>,
    @if(NORMAL_PREPASS_OR_DEFERRED_PREPASS && VERTEX_TANGENTS) @location(3) world_tangent: vec4<f32>,
    @location(4) world_position: vec4<f32>,
    @if(MOTION_VECTOR_PREPASS) @location(5) previous_world_position: vec4<f32>,
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION) @location(6) unclipped_depth: f32,
    @if(VERTEX_OUTPUT_INSTANCE_INDEX) @location(7) @interpolate(flat) instance_index: u32,
    @if(VERTEX_COLORS) @location(8) color: vec4<f32>,
    @if(VISIBILITY_RANGE_DITHER) @location(9) @interpolate(flat) visibility_range_dither: i32,
}
@if(!PREPASS_PIPELINE) struct ForjaMoved {
    @invariant @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @if(VERTEX_UVS_A) @location(2) uv: vec2<f32>,
    @if(VERTEX_UVS_B) @location(3) uv_b: vec2<f32>,
    @if(VERTEX_TANGENTS) @location(4) world_tangent: vec4<f32>,
    @if(VERTEX_COLORS) @location(5) color: vec4<f32>,
    @if(VERTEX_OUTPUT_INSTANCE_INDEX) @location(6) @interpolate(flat) instance_index: u32,
    @if(VISIBILITY_RANGE_DITHER) @location(7) @interpolate(flat) visibility_range_dither: i32,
}
";

/// What `displace` receives: one point of the mesh, where the object (and its bones) put it.
const POINT: &str = "\
struct Point {
    position: vec3<f32>,
    normal: vec3<f32>,
    uv: vec2<f32>,
    color: vec4<f32>,
    local: vec3<f32>,
    origin: vec3<f32>,
    wind: vec3<f32>,
    time: f32,
}
";

/// The vertex step: Bevy's own (position, bones, blend shapes, normal, uv), plus what `displace` returns. The normal
/// comes from two more points, 5 cm to each side, so the light follows a wave; the depth and shadow passes skip it.
///
/// With `FORJA_COPY` the mesh holds many copies of one shape (`scatter`): each point comes in the shape's own space, with the
/// place, the size and the turn of its copy, so `displace` sees each copy as an object of its own.
fn vertex_step(params: &str) -> String {
    format!("\
@if(FORJA_COPY) fn forja_turned(turn: vec4<f32>, v: vec3<f32>) -> vec3<f32> {{ return v + 2.0 * cross(turn.xyz, cross(turn.xyz, v) + turn.w * v); }}
fn forja_beside(at: Point, side: vec3<f32>, to_local: mat4x4<f32>, p: Params) -> vec3<f32> {{
    var b = at;
    b.position += side;
    b.local += (to_local * vec4<f32>(side, 0.0)).xyz;
    return side + displace(b, p);
}}
@vertex
fn vertex(raw: ForjaVertex,
    @if(FORJA_NORMAL && !FORJA_NORMAL_PACKED) @location(3) own_normal: vec3<f32>,
    @if(FORJA_NORMAL && FORJA_NORMAL_PACKED) @location(3) own_normal: vec2<f32>,
    @if(FORJA_COPY) @location({PLACE_AT}) copy_place: vec4<f32>,
    @if(FORJA_COPY) @location({TURN_AT}) copy_turn: vec4<f32>,
) -> ForjaMoved {{
    let i = raw.instance_index;
    var v = forja_vertex(raw, i);
    var n = vec3<f32>(0.0);
    @if(VERTEX_NORMALS && (!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS)) {{ n = v.normal; }}
    @if(FORJA_NORMAL && !FORJA_NORMAL_PACKED) {{ n = own_normal; }}
    @if(FORJA_NORMAL && FORJA_NORMAL_PACKED) {{ n = forja_unpack_normal(own_normal); }}
    @if(MORPH_TARGETS) {{
        let shape = forja_meshes[i].morph_descriptor_index;
        let k = v.index - forja_meshes[i].first_vertex_index;
        for (var j = 0u; j < forja_morph::layer_count(shape); j++) {{
            let w = forja_morph::weight_at(j, shape);
            if w == 0.0 {{ continue; }}
            v.position += w * forja_morph::morph_position(k, j, shape);
            n += w * forja_morph::morph_normal(k, j, shape);
        }}
    }}
    let object = forja_mesh::get_world_from_local(i);
    var at: Point;
    at.local = v.position;
    @if(FORJA_COPY) {{
        let turn = normalize(copy_turn);
        v.position = copy_place.xyz + forja_turned(turn, v.position * copy_place.w);
        n = forja_turned(turn, n);
    }}
    @if(SKINNED) {{
        let bones = forja_skin::skin_model(v.joint_indices, v.joint_weights, i);
        at.position = (bones * vec4<f32>(v.position, 1.0)).xyz;
        if dot(n, n) > 0.0 {{ at.normal = forja_skin::skin_normals(bones, n); }}
    }}
    @if(!SKINNED) {{
        at.position = forja_mesh::mesh_position_local_to_world(object, vec4<f32>(v.position, 1.0)).xyz;
        at.normal = forja_mesh::mesh_normal_local_to_world(n, i);
    }}
    @if(VERTEX_UVS_A) {{ at.uv = v.uv; }}
    at.color = vec4<f32>(1.0);
    @if(VERTEX_COLORS) {{ at.color = v.color; }}
    @if(!FORJA_COPY) {{ at.origin = object[3].xyz; }}
    @if(FORJA_COPY) {{ at.origin = (object * vec4<f32>(copy_place.xyz, 1.0)).xyz; }}
    at.wind = forja_values[{WIND}].xyz;
    at.time = forja_globals.time;
    let p = {params};
    let shift = displace(at, p);
    var out: ForjaMoved;
    out.world_position = vec4<f32>(at.position + shift, 1.0);
    out.position = forja_clip(out.world_position.xyz);
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {{
        out.unclipped_depth = out.position.z;
        out.position.z = min(out.position.z, 1.0);
    }}
    @if(VERTEX_UVS_A) {{ out.uv = v.uv; }}
    @if(VERTEX_UVS_B) {{ out.uv_b = v.uv_b; }}
    @if(VERTEX_COLORS) {{ out.color = v.color; }}
    @if(VERTEX_OUTPUT_INSTANCE_INDEX) {{ out.instance_index = i; }}
    @if(VISIBILITY_RANGE_DITHER) {{ out.visibility_range_dither = forja_mesh::get_visibility_range_dither_level(i, object[3]); }}
    @if(!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS) {{
        out.world_normal = at.normal;
        if dot(at.normal, at.normal) > 0.0 {{
            let up = normalize(at.normal);
            let a = normalize(cross(up, select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), abs(up.x) > 0.7))) * 0.05;
            let b = cross(up, a);
            var to_local = forja_mesh::get_local_from_world(i);
            @if(FORJA_COPY) {{
                let back = normalize(vec4<f32>(-copy_turn.xyz, copy_turn.w));
                let one = 1.0 / copy_place.w;
                to_local = mat4x4<f32>(
                    vec4<f32>(forja_turned(back, vec3<f32>(one, 0.0, 0.0)), 0.0),
                    vec4<f32>(forja_turned(back, vec3<f32>(0.0, one, 0.0)), 0.0),
                    vec4<f32>(forja_turned(back, vec3<f32>(0.0, 0.0, one)), 0.0),
                    vec4<f32>(0.0, 0.0, 0.0, 1.0)) * to_local;
            }}
            out.world_normal = normalize(cross(forja_beside(at, a, to_local, p) - shift, forja_beside(at, b, to_local, p) - shift));
        }}
    }}
    return out;
}}
")
}

/// Depth and shadow of a cutout: they only open the holes. There is no light here, and in a shadow `camera` is the lamp.
fn depth_step(params: &str) -> String {
    format!("\
fn forja_hole(in: ForjaMoved) -> bool {{
    @if(VISIBILITY_RANGE_DITHER) {{ visibility_range_dither(in.position, in.visibility_range_dither); }}
    var s: Surface;
    s.position = in.world_position.xyz;
    s.normal = normalize(cross(dpdy(s.position), dpdx(s.position)));
    @if(VERTEX_UVS_A) {{ s.uv = in.uv; }}
    s.camera = forja_view.world_position;
    s.view = normalize(s.camera - s.position);
    s.time = forja_globals.time;
    s.screen = in.position.xy;
    s.quality = forja_values[{EXTRA}].x;
    s.shadow = 1.0;
    s.color = vec4<f32>(1.0);
    @if(VERTEX_COLORS) {{ s.color = in.color; }}
    s.sun_dir = vec3<f32>(0.0, 1.0, 0.0);
    return surface(s, {params}).a < {CUT:?};
}}
@if(!UNCLIPPED_DEPTH_ORTHO_EMULATION) @fragment
fn fragment(in: ForjaMoved) {{ if forja_hole(in) {{ discard; }} }}
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) @fragment
fn fragment(in: ForjaMoved) -> @builtin(frag_depth) f32 {{
    if forja_hole(in) {{ discard; }}
    return in.unclipped_depth;
}}
")
}

/// Shader inteiro e a linha (0 = antes da primeira) em que o arquivo do usuario comeca.
pub fn compose(src: &str, h: &Header, target: Target) -> (String, usize) {
    let mut out = String::new();
    out.push_str(match target { Target::Gpu => GPU_HEAD, Target::Check => CHECK_STUBS, Target::Vertex => VERTEX_HEAD, Target::Depth => DEPTH_HEAD });
    // The whole file goes in these steps too: the light, which only the color needs, stays empty there.
    if matches!(target, Target::Vertex | Target::Depth) { out.push_str(CHECK_STUBS); }
    let group = if target == Target::Check { "2" } else { "constants::MATERIAL_BIND_GROUP" };
    out.push_str(&format!("@group({group}) @binding(0) var<uniform> forja_values: array<vec4<f32>, {VALUES}>;\n"));
    out.push_str(COMMON);
    if h.moves { out.push_str(POINT); }
    if target == Target::Gpu { out.push_str(&lamps_gpu(!h.no_shadow)); }
    out.push_str("struct Params {\n");
    if h.uniforms().next().is_none() { out.push_str("    forja_none: f32,\n"); }
    for p in h.uniforms() { out.push_str(&format!("    {}: {},\n", p.name, p.kind.wgsl())); }
    out.push_str("}\n");
    for (i, p) in h.textures().enumerate() {
        let (t, s) = (1 + 2 * i, 2 + 2 * i);
        // With a render scale the camera's bias keeps the detail of the full size; without one it is 0.
        let read = match target {
            Target::Gpu => format!("textureSampleBias(forja_t{i}, forja_s{i}, uv, view.mip_bias)"),
            Target::Depth => format!("textureSampleBias(forja_t{i}, forja_s{i}, uv, forja_view.mip_bias)"),
            _ => format!("textureSample(forja_t{i}, forja_s{i}, uv)"),
        };
        out.push_str(&format!("@group({group}) @binding({t}) var forja_t{i}: texture_2d<f32>;\n@group({group}) @binding({s}) var forja_s{i}: sampler;\n\
            fn tex_{n}(uv: vec2<f32>) -> vec4<f32> {{ return {a}{read}{b}; }}\n\
            fn tex_{n}_level(uv: vec2<f32>, level: f32) -> vec4<f32> {{ return {a}textureSampleLevel(forja_t{i}, forja_s{i}, uv, level){b}; }}\n",
            n = p.name, a = if p.linear { "forja_as_data(" } else { "" }, b = if p.linear { format!(", {i}u)") } else { String::new() }));
    }
    let before = out.lines().count();
    out.push_str(src);
    if !src.ends_with('\n') { out.push('\n'); }
    let args: Vec<String> = if h.uniforms().next().is_none() { vec!["0.0".into()] } else { h.uniforms().enumerate().map(|(i, p)| format!("forja_values[{i}]{}", p.kind.swizzle())).collect() };
    // A sombra do sol so e lida por quem usa (cada leitura sao 4 a 8 amostras da textura de sombra).
    let shadow = if uses_shadow(src) && !h.no_shadow { "
        if (lights.directional_lights[0].flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
            let view_z = dot(vec4<f32>(view.view_from_world[0].z, view.view_from_world[1].z, view.view_from_world[2].z, view.view_from_world[3].z), in.world_position);
            s.shadow = fetch_directional_shadow(0u, in.world_position, s.normal, view_z, in.position.xy);
        }" } else { "" };
    let sky = if uses_ambient(src) { " + forja_sky(s)" } else { "" };
    let place = if uses_shadow(src) || uses_ambient(src) || src.contains("forja_lamps") || src.contains("forja_reflect") { place_gpu(!h.no_shadow) } else { String::new() };
    let params = format!("Params({})", args.join(", "));
    if target == Target::Vertex { out.push_str(MOVED); out.push_str(&vertex_step(&params)); return (out, before); }
    if target == Target::Depth { out.push_str(&depth_step(&params)); return (out, before); }
    if target == Target::Check {
        if h.moves { out.push_str(&format!("@vertex\nfn forja_check_move(@location(0) at: vec3<f32>) -> @builtin(position) vec4<f32> {{\n    var v: Point;\n    v.position = at;\n    return vec4<f32>(displace(v, {params}), 1.0);\n}}\n")); }
        out.push_str(&format!("@fragment\nfn forja_check(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {{\n    var s: Surface;\n    s.screen = pos.xy;\n    return surface(s, {params});\n}}\n"));
        return (out, before);
    }
    out.push_str(&format!("\
@if(FORJA_SMOOTH) var<private> forja_samples: u32;
@if(FORJA_SMOOTH) struct ForjaPixel {{ @location(0) color: vec4<f32>, @builtin(sample_mask) samples: u32 }}
@if(FORJA_SMOOTH) @fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> ForjaPixel {{
    let c = forja_pixel(in, front);
    return ForjaPixel(c, forja_samples);
}}
@if(!FORJA_SMOOTH) @fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {{ return forja_pixel(in, front); }}
fn forja_pixel(in: VertexOutput, front: bool) -> vec4<f32> {{
    @if(VISIBILITY_RANGE_DITHER) {{ visibility_range_dither(in.position, in.visibility_range_dither); }}
    var s: Surface;
    s.position = in.world_position.xyz;
    s.normal = normalize(in.world_normal) * select(-1.0, 1.0, front);
    @if(VERTEX_UVS_A) {{ s.uv = in.uv; }}
    s.camera = view.world_position;
    s.view = normalize(view.world_position - s.position);
    s.time = globals.time;
    s.screen = in.position.xy;
    s.quality = forja_values[16].x;
    s.shadow = 1.0;
    s.color = vec4<f32>(1.0);
    @if(VERTEX_COLORS) {{ s.color = in.color; }}
    if lights.n_directional_lights > 0u {{
        s.sun_dir = lights.directional_lights[0].direction_to_light;
        s.sun_color = lights.directional_lights[0].color.rgb * view.exposure;{shadow}
    }}
    s.ambient = lights.ambient_color.rgb * view.exposure{sky};{place}
    var c = surface(s, {params});
    @if(FORJA_CUTOUT && !FORJA_SMOOTH) {{ if c.a < {CUT:?} {{ discard; }} }}
    @if(FORJA_SMOOTH) {{
        // The edge fades in the pixel just outside it, by keeping part of its 4 samples (other ones in each pixel, so two
        // leaves do not hide the same part). The inside stays whole: it is where the depth pass has the object.
        let part = u32(round(clamp((c.a - {CUT:?}) / clamp(fwidth(c.a), 0.0001, 0.5) + 1.0, 0.0, 1.0) * 4.0));
        if part == 0u {{ discard; }}
        forja_samples = ((((1u << part) - 1u) * 17u) >> ((u32(in.position.x) + 2u * u32(in.position.y)) & 3u)) & 15u;
    }}
    @if(FORJA_CUTOUT) {{ c.a = 1.0; }}
    c.a = c.a * (1.0 - forja_values[16].z);
    @if(DISTANCE_FOG) {{ c = apply_fog(fog, c, s.position, view.world_position, in.position.xy); }}
    @if(TONEMAP_IN_SHADER) {{ c = tone_mapping(c, view.color_grading); }}
    @if(FORJA_ADDITIVE) {{ c = vec4(c.rgb * c.a, 0.0); }}
    return c;
}}
"));
    (out, before)
}

/// Does the file move the points of the mesh? Only a `fn displace` that receives a `Point` counts: an older file can have a
/// helper with the same name.
fn moves(src: &str) -> bool { displace_line(src).is_some() }
/// Line (from 0) of `fn displace(v: Point, ...)`.
fn displace_line(src: &str) -> Option<usize> {
    let code: Vec<&str> = src.lines().map(|l| l.split("//").next().unwrap_or("")).collect();
    code.iter().enumerate().find_map(|(i, l)| {
        let rest = l.split("fn displace").nth(1)?;
        let args = format!("{rest} {}", code[i + 1..].join(" "));
        let args = args.trim_start().strip_prefix('(')?.split(')').next()?;
        args.split([':', ',', ' ']).any(|w| w == "Point").then_some(i)
    })
}

/// Does the file read the color of the points (`s.color`)? `p.color` is one of its own parameters.
fn reads_color(src: &str) -> bool {
    let name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    src.lines().map(|l| l.split("//").next().unwrap_or("")).any(|l| l.match_indices(".color").any(|(i, w)| {
        let from = l[..i].rsplit(|c| !name(c)).next().unwrap_or("");
        !from.is_empty() && from != "p" && !l[i + w.len()..].starts_with(name)
    }))
}

/// O arquivo le a sombra do sol (direto em `s.shadow` ou pela `forja_light`)?
fn uses_shadow(src: &str) -> bool { src.contains("forja_light") || src.contains("forja_lit") || src.contains(".shadow") }
/// The file uses the ambient light (straight from `s.ambient` or through the helpers)?
fn uses_ambient(src: &str) -> bool { src.contains("forja_light") || src.contains("forja_lit") || src.contains(".ambient") }

/// Le o cabecalho e, com a feature `shader_check`, compila o arquivo como a placa compilaria. O erro vem com a
/// linha do arquivo do usuario.
pub fn check(src: &str) -> Result<Header, Error> {
    let h = header(src)?;
    if !src.contains("fn surface") {
        return Err(Error::at(1, "the surface function is missing. Write: fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(1.0, 0.0, 1.0, 1.0); }"));
    }
    #[cfg(feature = "shader_check")]
    compile(src, &h)?;
    Ok(h)
}

#[cfg(feature = "shader_check")]
fn compile(src: &str, h: &Header) -> Result<(), Error> {
    use naga::valid::{Capabilities, ValidationFlags, Validator};
    let (full, before) = compose(src, h, Target::Check);
    let user_lines = src.lines().count().max(1);
    // Linha do shader montado para linha do arquivo; fora dele (na entrada da Forja) vira a linha da surface.
    let surface_line = src.lines().position(|l| l.contains("fn surface")).map_or(1, |i| i + 1);
    let place = |line: u32, col: u32| -> (u32, u32) {
        let l = line as usize;
        if l > before && l <= before + user_lines { ((l - before) as u32, col) } else { (surface_line as u32, 1) }
    };
    let module = naga::front::wgsl::parse_str(&full).map_err(|e| {
        // Marca dentro do arquivo do usuario; das que ha, a ultima e a do trecho errado ("esta expressao..."),
        // a primeira costuma ser o que era esperado.
        let mine = |l: &naga::SourceLocation| (l.line_number as usize) > before && (l.line_number as usize) <= before + user_lines;
        let at = e.labels().map(|(s, _)| s.location(&full)).filter(mine).last().or_else(|| e.location(&full));
        let (line, column) = at.map_or((surface_line as u32, 1), |l| place(l.line_number, l.line_position));
        let extra: Vec<&str> = e.labels().map(|(_, t)| t).filter(|t| !t.is_empty()).collect();
        let msg = if extra.is_empty() { e.message().to_string() } else { format!("{} ({})", e.message(), extra.join("; ")) };
        Error { line, column, message: msg }
    })?;
    Validator::new(ValidationFlags::all(), Capabilities::default()).validate(&module).map_err(|e| {
        let (line, column) = e.location(&full).map_or((surface_line as u32, 1), |l| place(l.line_number, l.line_position));
        let mut msg = e.as_inner().to_string();
        let mut cur: Option<&dyn std::error::Error> = std::error::Error::source(e.as_inner());
        while let Some(s) = cur { msg.push_str(": "); msg.push_str(&s.to_string()); cur = s.source(); }
        if h.moves && msg.contains("forbidden at this stage") {
            let line = displace_line(src).map_or(1, |l| l + 1);
            return Error::at(line, "displace runs for each point of the mesh, where tex_name(uv), dpdx, dpdy and fwidth don't work. Read an image with tex_name_level(uv, 0.0)");
        }
        Error { line, column, message: msg }
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const OK: &str = "// Teste\n// @param velocidade float = 1 0..4 Velocidade das ondas\n// @param fundo color = #0b3a5c\n// @param centro vec3 = 0 1 0\n// @blend\n\
        fn surface(s: Surface, p: Params) -> vec4<f32> {\n    let n = forja_noise(s.uv * 8.0 + s.time * p.velocidade);\n    return vec4(forja_light(s, p.fundo.rgb * n, 0.5), 0.5 + 0.0 * p.centro.x);\n}\n";

    #[test]
    fn cabecalho_vira_parametros() {
        let h = header(OK).unwrap();
        assert!(h.blend);
        assert_eq!(h.params.len(), 3);
        let v = &h.params[0];
        assert_eq!((v.name.as_str(), v.kind, v.min, v.max, v.help.as_str()), ("velocidade", Kind::Float, Some(0.0), Some(4.0), "Velocidade das ondas"));
        assert_eq!(h.params[1].default, json!("#0b3a5c"));
        assert_eq!(h.params[2].default, json!([0.0, 1.0, 0.0]));
        assert!(header("// @param x vec5 = 1").unwrap_err().message.contains("vec5"));
        assert_eq!(header("\n\n// @param 9x float = 1").unwrap_err().line, 3);
        assert!(header("// @param x float = 1\n// @param x float = 2").is_err(), "repetido");
    }

    #[test]
    fn valores_da_cena_por_cima_do_padrao() {
        let h = header(OK).unwrap();
        let mut m = Map::new();
        m.insert("velocidade".into(), json!(2.5));
        m.insert("fundo".into(), json!("#ffffff"));
        let v = values(&h, &m).unwrap();
        assert_eq!(v[0][0], 2.5);
        assert!((v[1][0] - 1.0).abs() < 1e-6, "branco linear = 1");
        assert_eq!(v[2], [0.0, 1.0, 0.0, 1.0]);
        m.insert("sumiu".into(), json!(1));
        assert!(values(&h, &m).unwrap_err().contains("sumiu"));
        m.remove("sumiu");
        m.insert("centro".into(), json!("#fff"));
        assert!(values(&h, &m).is_err(), "vec3 nao aceita texto");
    }

    #[test]
    fn monta_com_o_arquivo_inteiro_e_sabe_a_linha() {
        let h = header(OK).unwrap();
        for t in [Target::Gpu, Target::Check] {
            let (full, before) = compose(OK, &h, t);
            assert_eq!(full.lines().nth(before).unwrap(), "// Teste", "primeira linha do usuario logo depois do comeco");
            assert!(full.contains("velocidade: f32") && full.contains("forja_values[1]"));
        }
        assert!(compose(OK, &h, Target::Gpu).0.contains("@fragment\nfn fragment("));
    }

    /// `// @additive` (or `// @blend additive`): Bevy's Add blends premultiplied, so the color goes out as (rgb x a, 0).
    #[test]
    fn aditivo_no_cabecalho() {
        let add = "// @additive\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(1.0); }\n";
        assert!(header(add).unwrap().additive && header(&add.replace("@additive", "@blend additive")).unwrap().additive);
        assert!(!header(add).unwrap().blend, "additive is not alpha blend");
        assert!(compose(add, &header(add).unwrap(), Target::Gpu).0.contains("@if(FORJA_ADDITIVE) { c = vec4(c.rgb * c.a, 0.0); }"));
    }

    /// `// @cutout`: the holes are where alpha is below 0.5, and the depth and shadow step asks the same file where they are.
    #[test]
    fn a_file_can_cut_holes() {
        let cut = TEX.replace("// @param escala", "// @cutout\n// @param escala").replace("0.2), 1.0)", "0.2), tex_pedra(s.uv).a)");
        let h = header(&cut).unwrap();
        assert!(h.cutout && !h.blend && header(&cut.replace("@cutout", "@blend cutout")).unwrap().cutout);
        #[cfg(feature = "shader_check")]
        check(&cut).unwrap();
        let (color, _) = compose(&cut, &h, Target::Gpu);
        assert!(color.contains("@if(FORJA_CUTOUT && !FORJA_SMOOTH) { if c.a < 0.5 { discard; } }") && color.contains("@builtin(sample_mask)"));
        let (depth, before) = compose(&cut, &h, Target::Depth);
        assert_eq!(depth.lines().nth(before), cut.lines().next(), "the file starts where compose says");
        assert!(depth.contains("return surface(s, Params(forja_values[0].x)).a < 0.5;") && depth.contains("fn tex_pedra("));
        assert!(!depth.contains("fetch_directional_shadow(0u"), "no light there");
        assert!(depth.contains("uv, forja_view.mip_bias)") && color.contains("uv, view.mip_bias)"), "the same image, or the holes would not match");
    }

    /// `s.color` is the color painted on the points of the mesh. A parameter called `color` is something else.
    #[test]
    fn a_file_can_read_the_color_of_the_points() {
        let file = |c: &str| format!("// @param color color = #ffffff\nfn surface(s: Surface, p: Params) -> vec4<f32> {{ return vec4({c}, 1.0); }}\n");
        let each = file("p.color.rgb * s.color.rgb");
        let h = header(&each).unwrap();
        assert!(h.colors && !header(&file("p.color.rgb")).unwrap().colors && !header(&file("p.color.rgb /* */ ); // s.color")).unwrap().colors);
        assert!(!header(&file("vec3(s.colorful)")).unwrap().colors, "another name");
        #[cfg(feature = "shader_check")]
        check(&each).unwrap();
        for t in [Target::Gpu, Target::Depth] { assert!(compose(&each, &h, t).0.contains("@if(VERTEX_COLORS) { s.color = in.color; }"), "{t:?}"); }
    }

    const MOVES: &str = "// @param height float = 0.5 0..3 Height of the waves\n// @param relief texture linear = white\n// @reach 3\n\
        fn wave(x: f32, t: f32) -> f32 { return sin(x + t); }\n\
        fn displace(v: Point, p: Params) -> vec3<f32> {\n    return vec3(0.0, wave(v.position.x + v.origin.z + v.local.y, v.time) * p.height * tex_relief_level(v.uv, 0.0).r, 0.0) + v.wind * v.color.r + v.normal * 0.0;\n}\n\
        fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, vec3(p.height), 0.5), 1.0); }\n";

    /// `displace` is optional; only the one that receives a Point counts, and `@reach` says how far it goes.
    #[test]
    fn a_file_can_move_the_points() {
        let h = header(MOVES).unwrap();
        assert!(h.moves && h.reach == 3.0);
        assert_eq!(header(&MOVES.replace("// @reach 3\n", "")).unwrap().reach, REACH);
        assert!(header(&MOVES.replace("@reach 3", "@reach far")).unwrap_err().message.contains("in meters"));
        assert_eq!(header(&MOVES.replace("@reach 3", "@reach -1")).unwrap_err().line, 3);
        let split = MOVES.replace("fn displace(v: Point, p: Params)", "fn displace(\n    v: Point, // where it is\n    p: Params,\n)");
        assert!(header(&split).unwrap().moves, "arguments on their own lines");
        for old in [OK, "// fn displace(v: Point, p: Params) -> vec3<f32>\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(1.0); }\n",
            "struct Point { x: f32 }\nfn displace(x: vec2<f32>) -> f32 { return x.x; }\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(displace(s.uv)); }\n"] {
            let h = header(old).unwrap();
            assert!(!h.moves && h.reach == 0.0, "{old}");
            assert!(!compose(old, &h, Target::Gpu).0.contains("wind: vec3<f32>"), "an older file keeps its own names");
            #[cfg(feature = "shader_check")]
            check(old).unwrap();
        }
        let (step, before) = compose(MOVES, &h, Target::Vertex);
        assert!(step.contains("let shift = displace(at, p);") && step.contains("let p = Params(forja_values[0].x);") && step.contains("fn tex_relief_level"));
        assert_eq!(step.lines().nth(before), MOVES.lines().next(), "the file starts where compose says");
        assert!(!compose(MOVES, &h, Target::Gpu).0.contains("@vertex"), "the color keeps its own shader");
        assert!(step.contains("@if(FORJA_COPY) @location(10) copy_place: vec4<f32>") && step.contains("@if(FORJA_COPY) @location(11) copy_turn: vec4<f32>"), "many copies in one mesh");
        // Far away, the object mixes with nothing: the same pixels leave the color and the depth.
        for t in [Target::Gpu, Target::Depth] {
            let full = compose(MOVES, &h, t).0;
            assert!(full.contains("@if(VISIBILITY_RANGE_DITHER) import") && full.contains("{ visibility_range_dither(in.position, in.visibility_range_dither); }"), "{t:?}");
        }
    }

    /// The check compiles `displace` too: an error shows its line, and a reading that only exists per pixel says what to use.
    #[cfg(feature = "shader_check")]
    #[test]
    fn displace_is_checked() {
        check(MOVES).unwrap();
        let e = check(&MOVES.replace("wave(v.position.x", "tide(v.position.x")).unwrap_err();
        assert_eq!(e.line, 6, "{e:?}");
        let e = check(&MOVES.replace("tex_relief_level(v.uv, 0.0)", "tex_relief(v.uv)")).unwrap_err();
        assert!(e.line == 5 && e.message.contains("tex_name_level"), "{e:?}");
        let e = check(&MOVES.replace("-> vec3<f32> {\n    return vec3(0.0", "-> f32 {\n    return 0.0; } fn rest(v: Point, p: Params) -> vec3<f32> {\n    return vec3(0.0")).unwrap_err();
        assert!(e.line >= 5, "{e:?}");
    }

    #[cfg(all(feature = "library", feature = "shader_check"))]
    #[test]
    fn exemplos_compilam() {
        for (n, t) in LIBRARY {
            let h = check(t).unwrap_or_else(|e| panic!("{n}: {}", e.show(n)));
            assert!(!about(t).is_empty() && h.params.iter().all(|p| !p.help.is_empty()), "{n}: diga o que o exemplo e cada parametro fazem");
        }
        let h = header(LIBRARY.iter().find(|x| x.0 == "sky").unwrap().1).unwrap();
        assert!(h.double_sided && h.no_shadow && !h.blend);
        assert!(header(LIBRARY.iter().find(|x| x.0 == "see_through").unwrap().1).unwrap().blend);
    }

    /// Fase 2, item 28: textura no parametro (fora do uniform) e sombra do sol so para quem le.
    const TEX: &str = "// @param pedra texture = textures/pedra.png Imagem da pedra\n// @param escala float = 4 Repeticoes\n// @param mancha texture = white\n\
        fn surface(s: Surface, p: Params) -> vec4<f32> {\n    let c = tex_pedra(s.uv * p.escala).rgb * tex_mancha_level(s.uv, 0.0).rgb;\n    return vec4(forja_light(s, c, 0.2), 1.0);\n}\n";

    #[test]
    fn textura_no_parametro() {
        let h = header(TEX).unwrap();
        assert_eq!(h.slot("pedra"), Some((Kind::Texture, 0)));
        assert_eq!(h.slot("escala"), Some((Kind::Float, 0)), "a textura nao ocupa lugar no uniform");
        assert_eq!(h.slot("mancha"), Some((Kind::Texture, 1)));
        let mut m = Map::new();
        assert_eq!(textures(&h, &m).unwrap(), vec![Some("textures/pedra.png".into()), None]);
        assert_eq!(values(&h, &m).unwrap()[0][0], 4.0);
        m.insert("mancha".into(), json!("textures/m.png"));
        assert_eq!(textures(&h, &m).unwrap()[1].as_deref(), Some("textures/m.png"));
        m.insert("pedra".into(), json!(3));
        assert!(values(&h, &m).unwrap_err().contains("an image path"));
        let (full, _) = compose(TEX, &h, Target::Gpu);
        assert!(full.contains("@binding(1) var forja_t0") && full.contains("@binding(4) var forja_s1") && full.contains("fn tex_pedra("));
        assert!(!full.contains("pedra: vec4"), "textura fora do Params");
        assert!(full.contains("fetch_directional_shadow(0u"), "forja_light le a sombra");
        let sem = "fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(1.0); }\n";
        assert!(!compose(sem, &header(sem).unwrap(), Target::Gpu).0.contains("fetch_directional_shadow(0u"), "quem nao usa nao paga");
        // Imagem de dados: o valor do arquivo, sem a conversao de cor.
        let dados = "// @param height texture linear = textures/height.png Altura\n// @param cor texture = white\nfn surface(s: Surface, p: Params) -> vec4<f32> { return tex_height(s.uv) * tex_cor(s.uv); }\n";
        let hd = header(dados).unwrap();
        assert!(hd.params[0].linear && !hd.params[1].linear);
        assert_eq!(hd.params[0].default, json!("textures/height.png"));
        let full = compose(dados, &hd, Target::Gpu).0;
        assert!(full.contains("fn tex_height(uv: vec2<f32>) -> vec4<f32> { return forja_as_data(textureSampleBias(forja_t0, forja_s0, uv, view.mip_bias), 0u)"), "{full}");
        assert!(full.contains("fn tex_cor(uv: vec2<f32>) -> vec4<f32> { return textureSampleBias(forja_t1"));
        assert!(header("// @param x float linear = 1").unwrap_err().message.contains("only works with texture"));
        let cinco: String = (0..5).map(|i| format!("// @param t{i} texture = white\n")).collect();
        assert!(header(&cinco).unwrap_err().message.contains("textures"));
        let sem_sombra = format!("// @no_shadow\n{TEX}");
        assert!(!compose(&sem_sombra, &header(&sem_sombra).unwrap(), Target::Gpu).0.contains("fetch_directional_shadow(0u"), "@no_shadow nao recebe");
    }

    #[cfg(feature = "shader_check")]
    #[test]
    fn textura_e_sombra_compilam() {
        assert!(check(TEX).is_ok(), "{:?}", check(TEX));
        let e = check(&TEX.replace("tex_pedra(", "tex_pedro(")).unwrap_err();
        assert_eq!(e.line, 5, "{e:?}");
        assert!(check("fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(s.shadow); }\n").is_ok());
        let dados = "// @param height texture linear = white Altura\nfn surface(s: Surface, p: Params) -> vec4<f32> { return tex_height_level(s.uv, 0.0); }\n";
        assert!(check(dados).is_ok(), "{:?}", check(dados));
    }

    /// U5/U6: the engine's lamp, reflection and PBR helpers compile in any file, and forja_lit reads the sun shadow.
    #[cfg(feature = "shader_check")]
    #[test]
    fn lampadas_reflexo_e_lit_compilam() {
        let f = "fn surface(s: Surface, p: Params) -> vec4<f32> {\n    let a = forja_lamps(s, vec3(1.0), vec3(0.04), 0.5) + forja_reflect(s, reflect(-s.view, s.normal), 0.9);\n    return vec4(a + forja_lit(s, vec3(0.8), 1.0, 0.7), 1.0);\n}\n";
        assert!(check(f).is_ok(), "{:?}", check(f));
        let gpu = compose(f, &header(f).unwrap(), Target::Gpu).0;
        assert!(gpu.contains("fetch_directional_shadow(0u") && gpu.contains("fetch_point_shadow(id") && gpu.contains("fetch_spot_shadow(id"));
        let sem = format!("// @no_shadow\n{f}");
        assert!(!compose(&sem, &header(&sem).unwrap(), Target::Gpu).0.contains("fetch_point_shadow(id"), "@no_shadow: lamps without shadow");
    }

    /// The light of the place in a scene with baked light: only a file that uses some light reads it (3 reads of an image per pixel).
    #[test]
    fn only_a_file_with_light_reads_the_light_grid() {
        let gpu = |body: &str| { let f = format!("{body}\n"); compose(&f, &header(&f).unwrap(), Target::Gpu).0 };
        let file = |c: &str| format!("fn surface(s: Surface, p: Params) -> vec4<f32> {{ return vec4({c}, 1.0); }}");
        for c in ["vec3(s.shadow)", "s.ambient", "forja_light(s, vec3(1.0), 0.0)", "forja_lit(s, vec3(1.0), 0.0, 0.5)", "forja_lamps(s, vec3(1.0), vec3(0.0), 0.5)", "forja_reflect(s, s.normal, 0.5)"] {
            assert!(gpu(&file(c)).contains("= forja_place(s.position, s.normal)"), "{c}");
        }
        assert!(!gpu(&file("s.normal")).contains("= forja_place("), "a file without light pays for the grid");
        let flat = gpu(&format!("// @no_shadow\n{}", file("s.ambient * s.shadow")));
        assert!(flat.contains("s.ambient = mix(s.ambient, here.light") && !flat.contains("here.sun"), "@no_shadow: the light of the place without its shade");
    }

    #[test]
    fn sem_surface_e_erro_claro() {
        assert!(check("fn outra() {}").unwrap_err().message.contains("fn surface"));
    }

    #[cfg(feature = "shader_check")]
    #[test]
    fn erro_do_compilador_na_linha_do_arquivo() {
        assert!(check(OK).is_ok(), "{:?}", check(OK));
        let bad = OK.replace("let n = forja_noise", "let n = nao_existe");
        let e = check(&bad).unwrap_err();
        assert_eq!(e.line, 7, "{e:?}");
        assert!(e.message.contains("nao_existe"), "{e:?}");
        let e = check("fn surface(s: Surface, p: Params) -> vec4<f32> {\n    return vec3(1.0);\n}\n").unwrap_err();
        assert_eq!(e.line, 2, "{e:?}");
        // Nome do motor repetido: na placa seria redefinicao; aqui ja aparece.
        let e = check("fn view() {}\nfn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(1.0); }\n").unwrap_err();
        assert_eq!(e.line, 1, "{e:?}");
    }
}
