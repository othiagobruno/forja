//! Capturas e video de previa para as lojas, feitos jogando (`store/capture.json`, peca S4).
//!
//! O `forja run` joga com o plano do bot e tira as fotos nos tamanhos que cada loja pede, por aparelho e por idioma;
//! a moldura com legenda e opcional (texto do catalogo de idiomas, fundo e posicao como dado do projeto). O video de
//! previa da App Store sai do mesmo jogo, com a camera e os cortes que o plano pedir.
//!
//! Tamanhos conferidos nas docs oficiais em 18/12/2026 (tabela `DEVICES`, fontes em docs/STORE_MEDIA.md).
use crate::{Orientation, RunPlan};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Arquivo do plano, dentro do projeto.
pub const FILE: &str = "store/capture.json";
/// Pasta das capturas, dentro do projeto.
pub const SHOTS_DIR: &str = "store/screenshots";
/// Pasta dos videos de previa, dentro do projeto.
pub const PREVIEW_DIR: &str = "store/preview";

/// How the store screenshots and the preview video are made by playing the game (`store/capture.json`).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StoreCapture {
    /// The run plan that plays the game (scene, frames, seed, bot, inputs, shots, edits). Its screen, screenshots,
    /// language and video are set by the capture for each device and language
    #[serde(default)]
    pub plan: RunPlan,
    /// One screenshot per item, in this order: the frame and an optional caption. 1 to 10 (Apple takes up to 10,
    /// Google Play up to 8: the extra ones only go to Apple)
    pub shots: Vec<Shot>,
    /// Devices to capture (ids of `forja_core::capture::DEVICES`). Without this, the set of docs/STORE_RULES.md §2:
    /// phone, iphone_6_3, iphone_6_9 and, with `ipad`, ipad_13
    /// The game runs on iPad: the default set also captures ipad_13 (the App Store asks for it)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ipad: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devices: Vec<String>,
    /// Languages, with the store codes (pt-BR, en-US): the game plays in languages/<code>.json, or in the two-letter
    /// one (pt). "all" = one set for every language without its own folder (played in the base language).
    /// Without this, every language of the project, or the base one
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub languages: Vec<String>,
    /// Caption frame: the game picture smaller over a background, with the shot's caption above or below.
    /// Without this, the screenshot is the game screen as it is
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<Frame>,
    /// Frame of the run for the Google Play feature graphic (1024 x 500, landscape crop of the game). Without this, none
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature_graphic: Option<u32>,
    /// App Store preview video. Without this, none
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<Preview>,
}

/// One screenshot.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    /// Frame of the run (60 per second)
    pub frame: u32,
    /// Caption on the frame: a key of languages/<code>.json (translated per language) or the text itself.
    /// Only shows with `frame`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
}

/// Caption frame around the game picture.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Frame {
    /// Background color (#rrggbb)
    pub background: String,
    /// Caption color (#rrggbb)
    pub text_color: String,
    /// Where the caption goes: top or bottom
    pub position: CaptionPosition,
    /// Caption band height, from 0.1 to 0.4 of the picture height
    pub band: f32,
    /// Margin around the game picture, from 0 to 0.15 of the picture width
    pub margin: f32,
}
impl Default for Frame {
    fn default() -> Self { Self { background: "#101418".into(), text_color: "#ffffff".into(), position: CaptionPosition::Top, band: 0.18, margin: 0.06 } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum CaptionPosition { #[default] Top, Bottom }

/// App Store preview video, filmed from the game playing.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Preview {
    /// First filmed frame of the run
    pub from: u32,
    /// Length in seconds: 15 to 30 (App Store)
    pub seconds: f32,
    /// Which videos: iphone (886 x 1920) and/or ipad (1200 x 1600, when the game runs on iPad)
    pub devices: Vec<String>,
}
impl Default for Preview { fn default() -> Self { Self { from: 1, seconds: 20.0, devices: vec!["iphone".into()] } } }

/// Aparelho de uma loja: tamanho da captura em pe (deitado = trocado) e se a loja exige.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Device { pub id: &'static str, pub store: &'static str, pub size: [u32; 2], pub label: &'static str,
    /// A loja exige este tamanho (o iPad, so se o jogo roda em iPad).
    pub required: bool,
    /// Entra no conjunto padrao (docs/STORE_RULES.md §2).
    pub default: bool }

/// Tamanhos aceitos (docs oficiais, 18/12/2026): Apple "Screenshot specifications" e Google Play "Add preview assets".
pub const DEVICES: &[Device] = &[
    Device { id: "iphone_6_9", store: "apple", size: [1320, 2868], label: "iPhone with Dynamic Island, large display (6.9\")", required: false, default: true },
    Device { id: "iphone_6_5", store: "apple", size: [1284, 2778], label: "iPhone with Face ID, large display (6.5\")", required: false, default: false },
    Device { id: "iphone_6_3", store: "apple", size: [1206, 2622], label: "iPhone with Dynamic Island, medium display (6.3\")", required: true, default: true },
    Device { id: "ipad_13", store: "apple", size: [2064, 2752], label: "iPad 13-inch display", required: true, default: false },
    Device { id: "phone", store: "google", size: [1080, 1920], label: "Phone, 9:16 (minimum for game recommendations)", required: true, default: true },
    Device { id: "tablet_7", store: "google", size: [1440, 2560], label: "7-inch tablet, 9:16", required: false, default: false },
    Device { id: "tablet_10", store: "google", size: [2160, 3840], label: "10-inch tablet, 9:16", required: false, default: false },
];
/// Imagem de destaque do Google Play.
pub const FEATURE_GRAPHIC: [u32; 2] = [1024, 500];
/// Tamanhos do video de previa da App Store (em pe).
pub const PREVIEW_SIZES: &[(&str, [u32; 2])] = &[("iphone", [886, 1920]), ("ipad", [1200, 1600])];

pub fn device(id: &str) -> Option<&'static Device> { DEVICES.iter().find(|d| d.id == id) }
/// Tabela de aparelhos, para quem confere tamanhos (validate da loja, S5).
pub fn devices() -> &'static [Device] { DEVICES }
/// Idioma de todos (pasta `all`): vale para quem nao tem pasta propria.
pub const ALL_LANGUAGES: &str = "all";

impl Device {
    /// Tamanho na orientacao do jogo.
    pub fn size_for(&self, o: Orientation) -> [u32; 2] { turn(self.size, o) }
}
/// Em pe como esta; deitado, largura e altura trocadas.
pub fn turn(s: [u32; 2], o: Orientation) -> [u32; 2] { if o == Orientation::Landscape { [s[1], s[0]] } else { s } }

impl StoreCapture {
    /// Aparelhos pedidos, ou os exigidos.
    pub fn device_list(&self) -> Vec<&'static Device> {
        if self.devices.is_empty() { DEVICES.iter().filter(|d| d.default || (self.ipad && d.id == "ipad_13")).collect() } else { self.devices.iter().filter_map(|d| device(d)).collect() }
    }
    /// Problemas do plano, em ingles, para o MCP e o validate.
    pub fn problems(&self) -> Vec<String> {
        let mut out = vec![];
        if self.shots.is_empty() || self.shots.len() > 10 { out.push(format!("shots: use 1 to 10 screenshots (there are {})", self.shots.len())); }
        let frames = self.plan.frames;
        for s in &self.shots { if s.frame == 0 || s.frame > frames { out.push(format!("shots: frame {} is outside the run (1 to {frames}); raise plan.frames", s.frame)); } }
        for d in &self.devices { if device(d).is_none() { out.push(format!("devices: '{d}' does not exist; use {}", DEVICES.iter().map(|d| d.id).collect::<Vec<_>>().join(", "))); } }
        if let Some(f) = self.feature_graphic && (f == 0 || f > frames) { out.push(format!("feature_graphic: frame {f} is outside the run (1 to {frames})")); }
        if let Some(fr) = &self.frame {
            if !(0.1..=0.4).contains(&fr.band) { out.push("frame.band: use 0.1 to 0.4".into()); }
            if !(0.0..=0.15).contains(&fr.margin) { out.push("frame.margin: use 0 to 0.15".into()); }
            for (k, c) in [("background", &fr.background), ("text_color", &fr.text_color)] { if crate::parse_color(c).is_none() { out.push(format!("frame.{k}: '{c}' is not a color; use #rrggbb")); } }
        }
        if let Some(p) = &self.preview {
            if !(15.0..=30.0).contains(&p.seconds) { out.push(format!("preview.seconds: the App Store takes 15 to 30 seconds (there are {})", p.seconds)); }
            if p.devices.is_empty() { out.push("preview.devices: use iphone and/or ipad".into()); }
            for d in &p.devices { if !PREVIEW_SIZES.iter().any(|(n, _)| n == d) { out.push(format!("preview.devices: '{d}' does not exist; use iphone or ipad")); } }
            if p.from == 0 { out.push("preview.from: frames start at 1".into()); }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn plan(v: serde_json::Value) -> StoreCapture { serde_json::from_value(v).unwrap() }

    #[test]
    fn defaults_take_the_required_devices_and_turn_for_landscape() {
        let c = plan(json!({"plan": {"frames": 300}, "shots": [{"frame": 60}]}));
        let ids: Vec<&str> = c.device_list().iter().map(|d| d.id).collect();
        assert_eq!(ids, ["iphone_6_9", "iphone_6_3", "phone"]);
        let ids: Vec<&str> = plan(json!({"shots": [{"frame": 1}], "ipad": true})).device_list().iter().map(|d| d.id).collect();
        assert_eq!(ids, ["iphone_6_9", "iphone_6_3", "ipad_13", "phone"]);
        assert!(c.problems().is_empty(), "{:?}", c.problems());
        assert_eq!(device("ipad_13").unwrap().size_for(Orientation::Landscape), [2752, 2064]);
        // Google Play: cada lado de 320 a 3840 (celular) e de 1080 a 7680 (tablet), no maximo 2,3:1.
        for d in DEVICES.iter().filter(|d| d.store == "google") {
            let (lo, hi) = (d.size[0].min(d.size[1]) as f32, d.size[0].max(d.size[1]) as f32);
            assert!(hi / lo <= 2.3 && lo >= 1080.0 && hi <= if d.id == "phone" { 3840.0 } else { 7680.0 }, "{}", d.id);
        }
    }

    #[test]
    fn problems_name_the_field() {
        let c = plan(json!({"plan": {"frames": 100}, "shots": [{"frame": 200}], "devices": ["watch"], "feature_graphic": 0,
            "frame": {"band": 0.9, "background": "azul"}, "preview": {"seconds": 40, "devices": ["tv"]}}));
        let p = c.problems().join(" | ");
        for k in ["frame 200", "'watch'", "feature_graphic", "frame.band", "frame.background", "15 to 30", "'tv'"] { assert!(p.contains(k), "{k}: {p}"); }
        assert!(plan(json!({"shots": []})).problems()[0].contains("1 to 10"));
    }
}
