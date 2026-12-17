//! Material por parte de um modelo (docs/TCR.md item 4, regra do AGENTS.md: peca generica). Cada parte do modelo
//! (no ou material do .glb) pode trocar cor, metalico, aspereza, verniz, brilho proprio, transparencia e textura;
//! o resto continua como veio do arquivo. Serve para carro, personagem, porta, placa, qualquer jogo.
//! O mesmo formato serve para a biblioteca de materiais em dados (MATERIAIS.md): um material e um `MaterialSpec`.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Valores de um material. Campo vazio = fica como o modelo (ou a malha) ja tem.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MaterialSpec {
    /// #rrggbb ou #rrggbbaa
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// 0 = nao metalico, 1 = metal
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metallic: Option<f32>,
    /// 0 = espelho, 1 = fosco
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roughness: Option<f32>,
    /// Camada de verniz por cima: 0 = sem, 1 = cheia
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearcoat: Option<f32>,
    /// Aspereza do verniz: 0 = espelho, 1 = fosco
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearcoat_roughness: Option<f32>,
    /// Brilho proprio. 0 = apagado; acima de 1 aparece com bloom
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive: Option<f32>,
    /// Cor do brilho proprio (#rrggbb). Vazio = a cor do material
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive_color: Option<String>,
    /// 1 = opaco, 0 = invisivel. Abaixo de 1 o material fica transparente (vidro, pelicula, fantasma)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f32>,
    /// Imagem do projeto (images/...) no lugar da textura de cor
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    /// Metros por repeticao da textura (chao de 20 m com 2 repete 10 x 10 vezes). 0 = estica
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture_tile: Option<f32>,
    /// true = sem luz nem sombra (so a cor)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlit: Option<bool>,
}

impl MaterialSpec {
    pub fn colors(&self) -> impl Iterator<Item = &String> { self.color.iter().chain(self.emissive_color.iter()) }
    /// `other` por cima deste: so os campos preenchidos de `other` trocam.
    pub fn layered(&self, other: &MaterialSpec) -> MaterialSpec {
        macro_rules! pick { ($($f:ident),*) => { MaterialSpec { $($f: other.$f.clone().or_else(|| self.$f.clone()),)* } } }
        pick!(color, metallic, roughness, clearcoat, clearcoat_roughness, emissive, emissive_color, opacity, texture, texture_tile, unlit)
    }
}

/// Componente `materials`: material por parte do modelo. Chave = nome do no ou do material no .glb
/// (sem ligar para maiusculas e acento); "*" = todas as partes. Numa malha simples, vale a chave "*".
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(transparent)]
pub struct Materials(pub BTreeMap<String, MaterialSpec>);

impl Materials {
    /// Material da parte com estes nomes (no, material, entidade): "*" embaixo, a chave do nome por cima.
    pub fn for_part(&self, names: &[&str]) -> Option<MaterialSpec> {
        let folded: Vec<String> = names.iter().filter(|n| !n.is_empty()).map(|n| crate::visual::fold(n)).collect();
        let all = self.0.get("*");
        let own = self.0.iter().find(|(k, _)| k.as_str() != "*" && { let k = crate::visual::fold(k); folded.iter().any(|n| *n == k) }).map(|(_, v)| v);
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
