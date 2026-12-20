//! Material por parte de um modelo (peca generica, AGENTS.md). Cada parte do modelo
//! (no ou material do .glb) pode trocar cor, metalico, aspereza, verniz, brilho proprio, transparencia e textura;
//! o resto continua como veio do arquivo. Serve para carro, personagem, porta, placa, qualquer jogo.
//! O mesmo formato serve para a biblioteca de materiais em dados (MATERIALS.md): um material e um `MaterialSpec`.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Material values. Empty field = stays as the model (or mesh) already has it.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MaterialSpec {
    /// #rrggbb or #rrggbbaa
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// 0 = not metallic, 1 = metal
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metallic: Option<f32>,
    /// 0 = mirror, 1 = matte
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roughness: Option<f32>,
    /// Clearcoat layer on top: 0 = none, 1 = full
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearcoat: Option<f32>,
    /// Clearcoat roughness: 0 = mirror, 1 = matte
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearcoat_roughness: Option<f32>,
    /// Own glow. 0 = off; above 1 it shows with bloom
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive: Option<f32>,
    /// Glow color (#rrggbb). Empty = the material color
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive_color: Option<String>,
    /// 1 = opaque, 0 = invisible. Below 1 the material becomes transparent (glass, film, ghost)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    /// Project image (images/...) instead of the color texture
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    /// Meters per texture repeat, on a shape (a 20 m floor with 2 repeats 10 x 10 times). 0 = stretches. A model keeps the places
    /// that its file gives to the image
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture_tile: Option<f32>,
    /// true = no light or shadow (color only)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlit: Option<bool>,
    /// How the color mixes with what is behind: normal, additive (adds light: neon, glow, halo; black adds nothing,
    /// opacity sets how much) or cutout (the image's transparent parts are holes, in the shadow too: leaf, fence, grate)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<Blend>,
}

/// How a material mixes with what is behind it.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Blend {
    /// Opaque, or transparent with opacity below 1
    #[default]
    Normal,
    /// Adds its light to what is behind (color x opacity): neon, glow, halo. Black adds nothing
    Additive,
    /// Holes where the image is less than half opaque, solid in the rest: leaf, fence, grate. Both sides are drawn and
    /// the shadow has the holes. Lighter than transparent, and it never shows in the wrong order
    Cutout,
}
/// Below this alpha a `cutout` is a hole.
pub const CUT: f32 = 0.5;

impl MaterialSpec {
    pub fn colors(&self) -> impl Iterator<Item = &String> { self.color.iter().chain(self.emissive_color.iter()) }
    /// `other` por cima deste: so os campos preenchidos de `other` trocam.
    pub fn layered(&self, other: &MaterialSpec) -> MaterialSpec {
        macro_rules! pick { ($($f:ident),*) => { MaterialSpec { $($f: other.$f.clone().or_else(|| self.$f.clone()),)* } } }
        pick!(color, metallic, roughness, clearcoat, clearcoat_roughness, emissive, emissive_color, opacity, texture, texture_tile, unlit, blend)
    }
}

/// `materials` component: material per model part. Key = name of the node or material in the .glb
/// (ignoring case and accents); "*" = all parts. On a simple mesh, use the key "*".
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(transparent)]
pub struct Materials(pub BTreeMap<String, MaterialSpec>);

impl Materials {
    /// Material da parte com estes nomes (no, material, entidade): "*" embaixo, a chave do nome por cima.
    pub fn for_part(&self, names: &[&str]) -> Option<MaterialSpec> {
        let folded: Vec<String> = names.iter().filter(|n| !n.is_empty()).map(|n| crate::visual::fold(n)).collect();
        let all = self.0.get("*");
        let own = self.0.iter().find(|(k, _)| k.as_str() != "*" && { let k = crate::visual::fold(k); folded.contains(&k) }).map(|(_, v)| v);
        match (all, own) {
            (None, None) => None,
            (Some(a), None) => Some(a.clone()),
            (None, Some(o)) => Some(o.clone()),
            (Some(a), Some(o)) => Some(a.layered(o)),
        }
    }
    pub fn colors(&self) -> impl Iterator<Item = &String> { self.0.values().flat_map(|m| m.colors()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parte_pelo_nome_por_cima_do_geral() {
        let m: Materials = serde_json::from_value(json!({"*": {"roughness": 0.3, "clearcoat": 1.0}, "Capô": {"color": "#111111"}})).unwrap();
        let capo = m.for_part(&["capo", "tinta"]).unwrap();
        assert_eq!((capo.color.as_deref(), capo.roughness, capo.clearcoat), (Some("#111111"), Some(0.3), Some(1.0)));
        let teto = m.for_part(&["teto"]).unwrap();
        assert_eq!((teto.color, teto.roughness), (None, Some(0.3)));
        let so_nome: Materials = serde_json::from_value(json!({"vidro": {"opacity": 0.3}})).unwrap();
        assert!(so_nome.for_part(&["pneu"]).is_none());
        assert_eq!(so_nome.for_part(&["", "Vidro"]).unwrap().opacity, Some(0.3));
    }

    #[test]
    fn campo_desconhecido_da_erro() {
        assert!(serde_json::from_value::<Materials>(json!({"*": {"cor": "#fff"}})).is_err());
    }
}
