//! Pintura de carro (docs/TCR.md, item 4): lataria com verniz, cor por peca, vidro com insulfilm, farois e
//! lanternas que acendem e neon embaixo. Vale para um modelo .glb (pelos nomes dos materiais e das pecas) e
//! para uma malha simples (a malha vira lataria). O runtime aplica; aqui ficam a descricao e as contas puras.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Paint {
    /// Cor da lataria (#rrggbb). Pinta o material "tinta" (ou paint, body, lataria) do modelo, ou a malha do objeto
    #[serde(default = "red")]
    pub color: String,
    /// 0 = tinta comum, 1 = metalica
    #[serde(default = "half")]
    pub metallic: f32,
    /// Aspereza da tinta embaixo do verniz: 0 = espelho, 1 = fosca
    #[serde(default = "rough")]
    pub roughness: f32,
    /// Verniz por cima da tinta: 0 = sem verniz (fosco), 1 = brilho de fabrica
    #[serde(default = "one")]
    pub clearcoat: f32,
    /// Pecas com cor propria, pelo nome da peca ou do material no modelo: {"capo": "#111111", "teto": "#ffffff"}
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parts: BTreeMap<String, String>,
    /// Insulfilm: 0 = vidro claro, 1 = preto. Vazio = o vidro do modelo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<f32>,
    /// Farois e lanternas acesos. Na media e na alta, o farol tambem ilumina a rua
    #[serde(default)]
    pub lights: bool,
    /// Neon embaixo do carro (#rrggbb). Vazio = desligado
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neon: Option<String>,
}
fn red() -> String { "#b01818".into() }
fn half() -> f32 { 0.5 }
fn rough() -> f32 { 0.4 }
fn one() -> f32 { 1.0 }

impl Default for Paint {
    fn default() -> Self {
        Self { color: red(), metallic: half(), roughness: rough(), clearcoat: one(), parts: BTreeMap::new(), tint: None, lights: false, neon: None }
    }
}

/// O papel de um material do modelo na pintura.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role { Body, Glass, Headlight, Taillight, Other }

impl Role {
    /// Pelo nome do material ou da peca, em portugues ou ingles, sem ligar para maiusculas e acentos.
    pub fn of(name: &str) -> Self {
        let n = crate::visual::fold(name);
        let has = |ws: &[&str]| ws.iter().any(|w| n.contains(w));
        if has(&["farol", "headlight", "head_light", "head light", "frontlight"]) { Role::Headlight }
        else if has(&["lanterna", "taillight", "tail_light", "tail light", "brake", "freio"]) { Role::Taillight }
        else if has(&["vidro", "glass", "window", "janela", "parabrisa", "windshield"]) { Role::Glass }
        else if has(&["tinta", "paint", "body", "lataria", "carroceria", "carpaint"]) { Role::Body }
        else { Role::Other }
    }
}

impl Paint {
    /// Cor propria da peca ou do material, se a pintura tiver uma para ele.
    pub fn part_color(&self, names: &[&str]) -> Option<&str> {
        let folded: Vec<String> = names.iter().map(|n| crate::visual::fold(n)).collect();
        self.parts.iter().find(|(k, _)| { let k = crate::visual::fold(k); folded.iter().any(|n| *n == k) }).map(|(_, v)| v.as_str())
    }
    /// Todas as cores da pintura, para a validacao.
    pub fn colors(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.color).chain(self.parts.values()).chain(self.neon.iter())
    }
    /// Cor do vidro com insulfilm `t`: claro e azulado ate quase preto; a transparencia cai junto.
    pub fn glass(t: f32) -> [f32; 4] {
        let t = t.clamp(0.0, 1.0);
        let (a, b) = ([0.55, 0.66, 0.74], [0.012, 0.014, 0.018]);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, 0.28 + 0.68 * t]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn papel_pelo_nome() {
        assert_eq!(Role::of("tinta"), Role::Body);
        assert_eq!(Role::of("CarPaint_Red"), Role::Body);
        assert_eq!(Role::of("Vidro"), Role::Glass);
        assert_eq!(Role::of("Windshield"), Role::Glass);
        assert_eq!(Role::of("farol"), Role::Headlight);
        assert_eq!(Role::of("Tail_Light_L"), Role::Taillight);
        assert_eq!(Role::of("pneu"), Role::Other);
    }

    #[test]
    fn cor_da_peca_ignora_maiusculas_e_acento() {
        let p: Paint = serde_json::from_value(serde_json::json!({"parts": {"Capô": "#111111"}})).unwrap();
        assert_eq!(p.part_color(&["capo"]), Some("#111111"));
        assert_eq!(p.part_color(&["teto", "tinta"]), None);
        assert_eq!(p.color, "#b01818");
        assert_eq!(p.clearcoat, 1.0);
    }

    #[test]
    fn insulfilm_escurece_e_fecha() {
        let (claro, preto) = (Paint::glass(0.0), Paint::glass(1.0));
        assert!(claro[3] < 0.3 && preto[3] > 0.95);
        assert!(preto[0] < 0.02 && claro[0] > 0.5);
    }
}
