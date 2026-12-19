//! Camadas de colisao (`collider.layer` e `settings.ignore_collision`), como o IgnoreLayerCollision do Unity.
//!
//! Cada nome de camada ganha um bit na ordem em que aparece; "default" e o bit 0, o mesmo que o avian da a quem
//! nao tem camada. Um par em `ignore_collision` tira um do filtro do outro. Raios pedem so algumas camadas com a
//! mascara (`raycast(..., #{layers: [...]})`).
//!
//! LEVE: sem `layer` e sem pares, nada e inserido (o avian usa as camadas padrao, todos com todos).
use crate::*;

pub const DEFAULT: &str = "default";

/// Nomes conhecidos (indice = bit) e os pares que nao colidem.
#[derive(Resource, Default)]
pub struct Layers { names: Vec<String>, apart: Vec<[String; 2]> }

impl Layers {
    /// Bit da camada; nome novo ganha o proximo (32 no maximo: depois disso, divide o ultimo).
    pub fn bit(&mut self, name: &str) -> u32 {
        if self.names.is_empty() { self.names.push(DEFAULT.into()); }
        let i = match self.names.iter().position(|n| n == name) {
            Some(i) => i,
            None if self.names.len() < 32 => { self.names.push(name.into()); self.names.len() - 1 }
            None => 31,
        };
        1 << i
    }
    /// Camadas desta: a propria e todas menos as que passam por ela.
    pub fn of(&mut self, name: &str) -> CollisionLayers {
        let me = self.bit(name);
        let apart: Vec<String> = self.apart.iter().filter_map(|[a, b]| if a == name { Some(b.clone()) } else if b == name { Some(a.clone()) } else { None }).collect();
        let off = apart.iter().fold(0, |m, n| m | self.bit(n));
        CollisionLayers::new(LayerMask(me), LayerMask(LayerMask::ALL.0 & !off))
    }
    /// Mascara de raio com estas camadas. Nome que nenhum collider usa nao acha nada.
    pub fn mask(&self, names: &[String]) -> LayerMask {
        LayerMask(names.iter().fold(0, |m, n| m | match self.names.iter().position(|x| x == n) { Some(i) => 1 << i, None if n == DEFAULT => 1, None => 0 }))
    }
    /// Algum par usa a camada padrao: os colliders sem `layer` tambem precisam das camadas.
    fn default_apart(&self) -> bool { self.apart.iter().any(|p| p.iter().any(|n| n == DEFAULT)) }
}

/// Configuracoes da cena: os pares que nao colidem. Os nomes entram na ordem dos pares.
pub fn settings(world: &mut World, s: &core::SceneSettings) {
    let mut l = Layers { names: vec![], apart: s.ignore_collision.clone() };
    for [a, b] in &s.ignore_collision { l.bit(a); l.bit(b); }
    world.insert_resource(l);
}

/// Camadas do collider, ou nada quando ele colide com tudo (o padrao do avian).
pub fn of(world: &mut World, k: &core::Collider) -> Option<CollisionLayers> {
    let mut l = world.get_resource_mut::<Layers>()?;
    match &k.layer {
        Some(n) => Some(l.of(n)),
        None if l.default_apart() => Some(l.of(DEFAULT)),
        None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pares_tiram_um_do_outro_e_o_resto_colide() {
        let mut l = Layers { names: vec![], apart: vec![["curb".into(), "body".into()]] };
        let (curb, body, wheel, ground) = (l.of("curb"), l.of("body"), l.of("wheel"), l.of(DEFAULT));
        assert!(!curb.interacts_with(body), "meio-fio e carroceria passam");
        assert!(curb.interacts_with(wheel) && body.interacts_with(ground) && curb.interacts_with(ground));
        assert!(curb.interacts_with(CollisionLayers::default()), "quem nao tem camada continua batendo");
        assert_eq!(l.bit(DEFAULT), 1, "padrao e o bit 0, como no avian");
        let m = l.mask(&["curb".into()]);
        assert!(m.has_all(curb.memberships) && !m.has_all(body.memberships));
    }
}
