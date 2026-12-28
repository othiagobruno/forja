//! Luz, ceu e visual da camera (docs/EFFECTS.md): a descricao que vai na cena e as contas que nao
//! dependem do motor (hora do dia, cores do ceu, piscar, estilos prontos). O runtime e o editor usam.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Scene sky type.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Sky {
    /// A single color (sky_color)
    #[default]
    Color,
    /// Gradient from sky_color (top) to horizon_color; follows the sun's time of day
    Gradient,
    /// Real sky computed from the sunlight. High quality only; on medium and low it becomes a gradient
    Atmosphere,
}

/// How the light flickers.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Flicker {
    #[default]
    None,
    /// Irregular flicker, like fire
    Torch,
    /// Rises and falls slowly
    Pulse,
    /// Faulty lamp: goes dark now and then
    Broken,
    /// Beacon (police light): two quick flashes per cycle. Two lights with flicker_offset 0 and 0.5 take turns
    Siren,
}

/// Effects quality level. On phones the default is low or medium, by the device.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    /// No glow, blur, vignette or lamp shadows; smaller sun shadow
    Low,
    /// Glow, vignette and simple blur; gradient sky
    Medium,
    /// Everything, with atmosphere and lens blur
    #[default]
    High,
}
impl Quality {
    /// Aceita o nome do esquema ou em portugues: baixa, media, alta.
    pub fn from_name(s: &str) -> Option<Self> {
        match fold(s).as_str() {
            "low" | "baixa" | "baixo" => Some(Self::Low),
            "medium" | "media" | "medio" => Some(Self::Medium),
            "high" | "alta" | "alto" => Some(Self::High),
            _ => None,
        }
    }
    pub fn name(self) -> &'static str { match self { Self::Low => "low", Self::Medium => "medium", Self::High => "high" } }
}

/// Ready-made visual style. Fields filled in the component override the style.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VisualPreset {
    /// Neutral base: only the fields you change
    #[default]
    Proprio,
    Dia,
    PorDoSol,
    /// Low golden sun, before sunset: good for action scenes
    FimDeTarde,
    Noite,
    Retro,
}
impl VisualPreset {
    pub const ALL: [Self; 6] = [Self::Proprio, Self::Dia, Self::PorDoSol, Self::FimDeTarde, Self::Noite, Self::Retro];
    /// Aceita "pôr do sol", "por_do_sol", "Pôr do Sol", "retrô"...
    pub fn from_name(s: &str) -> Option<Self> {
        match fold(s).replace([' ', '-'], "_").as_str() {
            "proprio" | "do_meu_jeito" | "neutro" => Some(Self::Proprio),
            "dia" | "day" => Some(Self::Dia),
            "por_do_sol" | "sunset" => Some(Self::PorDoSol),
            "fim_de_tarde" | "entardecer" | "golden_hour" | "tarde" => Some(Self::FimDeTarde),
            "noite" | "night" => Some(Self::Noite),
            "retro" => Some(Self::Retro),
            _ => None,
        }
    }
    /// Hora do sol que combina com o estilo (para `set_visual` mudar o clima inteiro).
    pub fn hour(self) -> Option<f32> {
        match self { Self::Dia => Some(13.0), Self::PorDoSol => Some(17.6), Self::FimDeTarde => Some(16.9), Self::Noite => Some(23.0), Self::Retro => Some(16.0), Self::Proprio => None }
    }
    /// Valores do estilo.
    pub fn look(self) -> Look {
        let n = Look::NEUTRAL;
        match self {
            Self::Proprio => n,
            Self::Dia => Look { tonemapping: Tonemap::Film, bloom_intensity: 0.04, saturation: 1.1, contrast: 1.08, temperature: 0.05, vignette: 0.15, ..n },
            Self::PorDoSol => Look { tonemapping: Tonemap::Film, exposure: 0.5, bloom_intensity: 0.2, saturation: 1.1, contrast: 1.03, temperature: 0.3,
                vignette: 0.35, ..n },
            Self::FimDeTarde => Look { tonemapping: Tonemap::Film, exposure: 0.25, bloom_intensity: 0.15, saturation: 1.12, contrast: 1.05, temperature: 0.2,
                vignette: 0.3, ..n },
            Self::Noite => Look { tonemapping: Tonemap::Aces, exposure: 1.2, bloom_intensity: 0.3, saturation: 0.85, contrast: 1.0, temperature: -0.25,
                vignette: 0.45, ..n },
            Self::Retro => Look { tonemapping: Tonemap::Reinhard, exposure: 0.2, bloom_intensity: 0.12, saturation: 0.7, contrast: 1.06, temperature: 0.25,
                vignette: 0.6, chromatic_aberration: 0.5, ..n },
        }
    }
}

/// How strong colors are softened to fit the screen.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Tonemap {
    /// True to the colors (Khronos PBR Neutral). Default
    #[default]
    Neutral,
    /// Cinema, high contrast, orange and blue
    Aces,
    /// Soft and realistic, slightly washed-out colors
    Agx,
    /// Modern game, neutral (TonyMcMapface)
    Film,
    /// Blender's Filmic
    Blender,
    /// Old style, strong colors blow out
    Reinhard,
    /// No softening
    None,
}

/// Smoothing of jagged edges (antialiasing). Empty = by quality: off on low, FXAA on medium (phones too), MSAA 4x on
/// high (FXAA on Android, where MSAA crashes some devices).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Antialias {
    /// No smoothing: sharpest and cheapest, edges shimmer
    Off,
    /// Fast blur of the edges after the image is done (cheap, a little soft)
    Fxaa,
    /// Edge search after the image is done (sharper than FXAA, costs a bit more)
    Smaa,
    /// 4 samples per pixel on the edges of objects (best edges; heavy on phones; FXAA on Android)
    Msaa,
    /// Adds the last frames to each new one: smooth edges, thin lines, leaves and shiny bumps that do not blink. Lighter than
    /// MSAA, and the best picture with `render_scale` below 1 (FXAA on low and in the browser)
    Taa,
}

impl Antialias {
    /// What each quality uses when the camera does not choose.
    pub fn for_quality(q: Quality, android: bool) -> Self {
        match q {
            Quality::Low => Self::Off,
            Quality::Medium => Self::Fxaa,
            Quality::High => if android { Self::Fxaa } else { Self::Msaa },
        }
    }
}

/// Camera look profile: color, glow and image finish. Goes on the same object as the camera.
/// Empty field = the style's value (preset).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Visual {
    pub preset: VisualPreset,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tonemapping: Option<Tonemap>,
    /// Exposure in stops: +1 = twice as bright, -1 = half
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exposure: Option<f32>,
    /// Glow around what is very bright (bloom), from 0 to 1. 0 = off
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bloom_intensity: Option<f32>,
    /// How bright something must be to spread light. 0 = everything spreads a little; 1 = only what shines strongly
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bloom_threshold: Option<f32>,
    /// 1 = normal, 0 = black and white
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saturation: Option<f32>,
    /// 1 = normal
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contrast: Option<f32>,
    /// From -1 (cold, blue) to 1 (warm, orange)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    /// Dark edges, from 0 to 1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vignette: Option<f32>,
    /// Colored edge of an old lens, from 0 to 1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chromatic_aberration: Option<f32>,
    /// Blur of what is far from the focus, from 0 to 1. 0 = off
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth_of_field: Option<f32>,
    /// Focus distance in meters, from the camera
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus_distance: Option<f32>,
    /// Quality cap for this camera. Empty = the device's quality
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<Quality>,
    /// Smoothing of jagged edges: fxaa, smaa, msaa, taa or off. Empty = by quality (off on low, fxaa on medium, msaa on high)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub antialias: Option<Antialias>,
    /// Light sharpening of the finished image (CAS), from 0 to 1. 0 = off. Brings back detail softened by FXAA or a
    /// reduced resolution
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sharpen: Option<f32>,
    /// Part of the screen's resolution the 3D is drawn at, from 0.25 to 1; the image is enlarged with clean edges and
    /// the screens (UI) stay sharp. Lower = lighter for the graphics card: 0.75 draws 56% of the pixels.
    /// Empty = 1, full. set_render_scale in a script changes it on one device
    #[serde(skip_serializing_if = "Option::is_none")]
    pub render_scale: Option<f32>,
    /// Lowest render_scale the game goes down to by itself when the graphics card can't keep 60 frames per second, from 0.25
    /// to 1. It comes back up when there is room. Empty = 0.6 on phones, and on a computer it never changes by itself. 1 = never
    /// changes by itself
    #[serde(skip_serializing_if = "Option::is_none")]
    pub render_scale_min: Option<f32>,
    /// Soft shade in corners and where things touch (ambient occlusion), from 0 to 1. 0 or empty = off. Medium and high
    /// quality only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ambient_occlusion: Option<f32>,
    /// How far the shade of ambient_occlusion reaches, in meters. Empty = 0.5
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ambient_occlusion_radius: Option<f32>,
    /// Thin shadows where things touch (contact shadows), too small for the shadow of the lights: a pebble, a cable, a shoe on
    /// the floor. How far each one reaches, in meters: 0.3 works for most scenes; 0 or empty = off. For every light with
    /// shadows. High quality only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_shadows: Option<f32>,
    /// What moves fast leaves a trail, as on a real camera (motion blur), from 0 to 1: how long the shutter stays open.
    /// 0 or empty = off; 0.5 = like a film; 1 = twice as long. Medium and high quality only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motion_blur: Option<f32>,
    /// The picture gets used to the light of the place, as eyes do (auto exposure), from 0 to 1: how much of the difference
    /// between a dark and a bright place is taken back. 0 or empty = off; 0.5 = natural; 1 = every place looks equally
    /// bright. exposure is added on top. Medium and high quality only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_exposure: Option<f32>,
    /// The most that auto_exposure makes the picture brighter or darker, in stops (1 = twice the light or half of it).
    /// Empty = 3
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_exposure_limit: Option<f32>,
    /// How long auto_exposure takes to get used to a brighter place, in seconds; a darker one takes twice that. 0 = at once.
    /// Empty = 1
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_exposure_seconds: Option<f32>,
}

/// Valores finais de um visual, ja com o estilo aplicado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub tonemapping: Tonemap,
    pub exposure: f32,
    pub bloom_intensity: f32,
    pub bloom_threshold: f32,
    pub saturation: f32,
    pub contrast: f32,
    pub temperature: f32,
    pub vignette: f32,
    pub chromatic_aberration: f32,
    pub depth_of_field: f32,
    pub focus_distance: f32,
}
impl Look {
    pub const NEUTRAL: Look = Look { tonemapping: Tonemap::Neutral, exposure: 0.0, bloom_intensity: 0.0, bloom_threshold: 0.0, saturation: 1.0,
        contrast: 1.0, temperature: 0.0, vignette: 0.0, chromatic_aberration: 0.0, depth_of_field: 0.0, focus_distance: 10.0 };
}
impl Visual {
    pub fn look(&self) -> Look {
        let b = self.preset.look();
        let c = |v: Option<f32>, d: f32, lo: f32, hi: f32| v.unwrap_or(d).clamp(lo, hi);
        Look {
            tonemapping: self.tonemapping.unwrap_or(b.tonemapping),
            exposure: c(self.exposure, b.exposure, -8.0, 8.0),
            bloom_intensity: c(self.bloom_intensity, b.bloom_intensity, 0.0, 1.0),
            bloom_threshold: c(self.bloom_threshold, b.bloom_threshold, 0.0, 1.0),
            saturation: c(self.saturation, b.saturation, 0.0, 3.0),
            contrast: c(self.contrast, b.contrast, 0.0, 3.0),
            temperature: c(self.temperature, b.temperature, -1.0, 1.0),
            vignette: c(self.vignette, b.vignette, 0.0, 1.0),
            chromatic_aberration: c(self.chromatic_aberration, b.chromatic_aberration, 0.0, 1.0),
            depth_of_field: c(self.depth_of_field, b.depth_of_field, 0.0, 1.0),
            focus_distance: c(self.focus_distance, b.focus_distance, 0.1, 10_000.0),
        }
    }
    /// Algum campo mudado por cima do estilo: o editor mostra "Do meu jeito".
    pub fn customized(&self) -> bool {
        let Self { preset: _, quality: _, antialias: _, sharpen: _, render_scale: _, render_scale_min: _, ambient_occlusion: _, ambient_occlusion_radius: _, contact_shadows: _, motion_blur: _,
            auto_exposure: _, auto_exposure_limit: _, auto_exposure_seconds: _, tonemapping, exposure, bloom_intensity, bloom_threshold, saturation, contrast, temperature, vignette,
            chromatic_aberration, depth_of_field, focus_distance } = self;
        tonemapping.is_some() || [exposure, bloom_intensity, bloom_threshold, saturation, contrast, temperature, vignette, chromatic_aberration,
            depth_of_field, focus_distance].iter().any(|v| v.is_some())
    }
}

pub type Rgb = [f32; 3];

/// Sol (ou lua) numa hora do dia, com as cores do ceu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunAt {
    /// Para onde a luz anda (do sol para o chao), ja girado pelo `azimuth`
    pub dir: [f32; 3],
    /// Multiplica a cor da luz
    pub tint: Rgb,
    /// Multiplica a forca da luz. A lua usa pouca
    pub strength: f32,
    pub moon: bool,
    /// Seno da altura do sol: 1 = em cima, 0 = no horizonte, negativo = abaixo
    pub height: f32,
    /// Multiplica a luz ambiente
    pub ambient: f32,
}

/// Altura maxima do sol ao meio-dia, em graus.
pub const NOON_ELEVATION: f32 = 65.0;

/// Onde fica o sol na hora `hour` (0 a 24). `azimuth` (graus) gira o caminho do sol em volta do eixo Y:
/// com 0, ele nasce em +X, passa por +Z (inclinado) e se poe em -X.
pub fn sun_at(hour: f32, azimuth: f32) -> SunAt {
    let a = (hour.rem_euclid(24.0) - 6.0) / 12.0 * std::f32::consts::PI;
    let e = NOON_ELEVATION.to_radians();
    // Posicao do sol vista do chao.
    let p = [a.cos(), a.sin() * e.sin(), a.sin() * e.cos()];
    let h = p[1];
    let moon = h < -0.02;
    let p = if moon { [-p[0], -p[1], -p[2]] } else { p };
    let (s, c) = azimuth.to_radians().sin_cos();
    let p = [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c];
    let (tint, strength) = if moon {
        ([0.62, 0.72, 1.0], 0.15 * smooth(0.02, 0.2, -h))
    } else {
        let warm = 1.0 - smooth(0.0, 0.45, h);
        (mix([1.0, 1.0, 1.0], [1.0, 0.5, 0.22], warm), smooth(-0.02, 0.12, h))
    };
    SunAt { dir: [-p[0], -p[1], -p[2]], tint, strength, moon, height: h, ambient: 0.25 + 0.75 * smooth(-0.12, 0.3, h) }
}

/// Cores do ceu (alto e horizonte) para a altura do sol. `day` sao as cores da cena ao meio-dia.
pub fn sky_colors(height: f32, day: (Rgb, Rgb)) -> (Rgb, Rgb) {
    const SUNSET: (Rgb, Rgb) = ([0.20, 0.26, 0.48], [1.0, 0.52, 0.28]);
    const DUSK: (Rgb, Rgb) = ([0.06, 0.08, 0.2], [0.42, 0.24, 0.32]);
    const NIGHT: (Rgb, Rgb) = ([0.012, 0.018, 0.05], [0.05, 0.07, 0.14]);
    let lerp2 = |a: (Rgb, Rgb), b: (Rgb, Rgb), t: f32| (mix(a.0, b.0, t), mix(a.1, b.1, t));
    if height >= 0.05 { lerp2(SUNSET, day, smooth(0.05, 0.4, height)) }
    else if height >= -0.08 { lerp2(DUSK, SUNSET, smooth(-0.08, 0.05, height)) }
    else { lerp2(NIGHT, DUSK, smooth(-0.3, -0.08, height)) }
}

/// Horizonte padrao quando a cena nao diz: o ceu clareado.
pub fn default_horizon(sky: Rgb) -> Rgb { mix(sky, [1.0, 1.0, 1.0], 0.55) }

/// Quanto da forca da luz fica no instante `t` (segundos), de 0 a 1. `seed` desencontra luzes iguais.
pub fn flicker(kind: Flicker, t: f32, speed: f32, amount: f32, seed: f32) -> f32 {
    use std::f32::consts::TAU;
    let amount = amount.clamp(0.0, 1.0);
    let w = TAU * speed.max(0.0);
    // Quanto cai, de 0 (cheia) a 1 (apagada).
    let drop = match kind {
        Flicker::None => 0.0,
        Flicker::Torch => {
            let n = 0.5 * (t * w + seed).sin() + 0.3 * (t * w * 2.31 + seed * 1.7).sin() + 0.2 * (t * w * 5.13 + seed * 0.3).sin();
            0.5 + 0.5 * n
        }
        Flicker::Pulse => 0.5 - 0.5 * (t * w + seed).cos(),
        // Sem semente: luzes do mesmo carro precisam ficar no compasso (o flicker_offset desencontra).
        Flicker::Siren => { let f = (t * speed.max(0.0)).rem_euclid(1.0); if f < 0.11 || (0.19..0.30).contains(&f) { 0.0 } else { 1.0 } }
        Flicker::Broken => {
            let x = t * speed.max(0.0);
            let slot = x.floor();
            let f = x - slot;
            // Um terco dos intervalos tem um apagao curto, as vezes com um tremido no meio.
            if hash(slot + seed) < 0.33 && f < 0.45 { if (f * 9.0).fract() < 0.6 { 1.0 } else { 0.3 } } else { 0.0 }
        }
    };
    1.0 - amount * drop
}

/// Numero de 0 a 1 que parece aleatorio, sempre igual para o mesmo x.
fn hash(x: f32) -> f32 { ((x * 12.9898).sin() * 43_758.547).fract().abs() }
/// Semente de um id, para cada luz piscar de um jeito.
pub fn seed(id: &str) -> f32 { (id.bytes().fold(2_166_136_261u32, |h, b| (h ^ b as u32).wrapping_mul(16_777_619)) % 10_000) as f32 * 0.0137 }

pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }

/// Minusculas e sem acento.
pub(crate) fn fold(s: &str) -> String {
    s.trim().to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'â' | 'ã' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' => 'u', 'ç' => 'c', c => c }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sol_nasce_sobe_e_se_poe() {
        assert!(sun_at(6.0, 0.0).height.abs() < 1e-4);
        let noon = sun_at(12.0, 0.0);
        assert!((noon.height - NOON_ELEVATION.to_radians().sin()).abs() < 1e-4 && noon.strength == 1.0 && !noon.moon);
        assert!(noon.dir[1] < 0.0, "a luz desce");
        assert_eq!(noon.tint, [1.0, 1.0, 1.0]);
        let late = sun_at(17.6, 0.0);
        assert!(late.tint[2] < 0.6 && late.strength > 0.5, "fim de tarde e quente e ainda forte: {late:?}");
        let night = sun_at(0.0, 0.0);
        assert!(night.moon && night.strength > 0.0 && night.strength < 0.2 && night.dir[1] < 0.0, "a noite tem lua fraca: {night:?}");
        assert!(night.ambient < 0.3 && noon.ambient > 0.99);
    }

    #[test]
    fn azimute_gira_o_caminho() {
        let a = sun_at(9.0, 0.0).dir;
        let b = sun_at(9.0, 90.0).dir;
        assert!((a[1] - b[1]).abs() < 1e-5, "a altura nao muda");
        assert!((a[0] - b[0]).abs() > 0.1);
    }

    #[test]
    fn ceu_vai_do_dia_a_noite() {
        let day = ([0.5, 0.7, 0.9], [0.8, 0.9, 1.0]);
        assert_eq!(sky_colors(0.9, day), day);
        let (z, _) = sky_colors(-0.5, day);
        assert!(z.iter().all(|c| *c < 0.06));
        let (_, h) = sky_colors(0.05, day);
        assert!(h[0] > h[2], "horizonte laranja no por do sol");
    }

    #[test]
    fn estilo_e_campos_por_cima() {
        let v: Visual = serde_json::from_str(r#"{"preset": "por_do_sol", "vignette": 0.0}"#).unwrap();
        let l = v.look();
        assert_eq!(l.vignette, 0.0);
        assert_eq!(l.tonemapping, Tonemap::Film);
        assert!(v.customized());
        assert!(!Visual { preset: VisualPreset::Noite, ..Default::default() }.customized());
        assert_eq!(Visual::default().look(), Look::NEUTRAL);
        assert_eq!(Visual { bloom_intensity: Some(7.0), ..Default::default() }.look().bloom_intensity, 1.0, "fora da faixa e cortado");
    }

    #[test]
    fn nomes_em_portugues() {
        assert_eq!(VisualPreset::from_name("Pôr do sol"), Some(VisualPreset::PorDoSol));
        assert_eq!(VisualPreset::from_name("retrô"), Some(VisualPreset::Retro));
        assert_eq!(VisualPreset::from_name("noite"), Some(VisualPreset::Noite));
        assert_eq!(VisualPreset::from_name("Fim de tarde"), Some(VisualPreset::FimDeTarde));
        assert_eq!(VisualPreset::from_name("x"), None);
        assert_eq!(Quality::from_name("Média"), Some(Quality::Medium));
        assert!(Quality::Low < Quality::Medium && Quality::Medium < Quality::High);
    }

    #[test]
    fn piscar_fica_entre_os_limites() {
        for k in [Flicker::Torch, Flicker::Pulse, Flicker::Broken, Flicker::Siren] {
            let v: Vec<f32> = (0..600).map(|i| flicker(k, i as f32 / 60.0, 3.0, 0.5, seed("tocha"))).collect();
            assert!(v.iter().all(|x| (0.5..=1.0 + 1e-6).contains(x)), "{k:?}");
            assert!(v.iter().any(|x| *x < 0.9), "{k:?} varia");
        }
        assert_eq!(flicker(Flicker::None, 1.3, 3.0, 1.0, 0.0), 1.0);
        assert_eq!(flicker(Flicker::Torch, 1.3, 3.0, 0.0, 0.0), 1.0, "variacao 0 = parado");
        assert_ne!(seed("a"), seed("b"));
    }

    #[test]
    fn giroflex_pisca_duas_vezes_e_reveza() {
        let at = |t: f32, off: f32| flicker(Flicker::Siren, t + off / 2.0, 2.0, 1.0, 0.0);
        // Ciclo de 0,5 s: duas piscadas no comeco, apagada no resto.
        let on: Vec<bool> = (0..50).map(|i| at(i as f32 / 100.0, 0.0) > 0.5).collect();
        let flashes = on.windows(2).filter(|w| !w[0] && w[1]).count() + on[0] as usize;
        assert_eq!(flashes, 2);
        assert!((0..100).all(|i| { let t = i as f32 / 100.0; !(at(t, 0.0) > 0.5 && at(t, 0.5) > 0.5) }), "vermelho e azul nunca acesos juntos");
    }

}
