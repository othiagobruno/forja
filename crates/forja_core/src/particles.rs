//! Particulas (docs/EFEITOS.md): o emissor que vai na cena e os estilos prontos. Nao depende do motor;
//! o runtime simula e desenha, o editor mostra os campos.
//!
//! Estilo: `{"preset": "fire"}` ja e um fogo inteiro. Os campos escritos junto mudam so aquilo
//! (`{"preset": "fire", "color": "#66aaff"}` e um fogo azul). Ao gravar, so vai o que difere do estilo.
use crate::V3;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use serde_json::{Map, Value};

/// Estilo pronto de particulas.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ParticlePreset {
    /// Chama que sobe e some em brasa
    Fire,
    /// Fumaca que cresce e se espalha devagar
    Smoke,
    /// Faiscas rapidas que caem
    Sparks,
    /// Nuvem de poeira no chao (passo, pouso)
    Dust,
    /// Chuva numa area. Ponha o objeto no alto
    Rain,
    /// Bola de fogo de uma vez
    Explosion,
    /// Respingo de agua
    Water,
}
impl ParticlePreset {
    pub const ALL: [Self; 7] = [Self::Fire, Self::Smoke, Self::Sparks, Self::Dust, Self::Rain, Self::Explosion, Self::Water];
    /// Nome em ingles (o da cena) ou em portugues, com ou sem acento.
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.trim().to_lowercase().as_str() {
            "fire" | "fogo" => Self::Fire,
            "smoke" | "fumaca" | "fumaça" => Self::Smoke,
            "sparks" | "spark" | "faisca" | "faísca" | "faiscas" | "faíscas" => Self::Sparks,
            "dust" | "poeira" => Self::Dust,
            "rain" | "chuva" => Self::Rain,
            "explosion" | "explosao" | "explosão" => Self::Explosion,
            "water" | "agua" | "água" | "respingo" => Self::Water,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self { Self::Fire => "fire", Self::Smoke => "smoke", Self::Sparks => "sparks", Self::Dust => "dust", Self::Rain => "rain", Self::Explosion => "explosion", Self::Water => "water" }
    }
    /// Valores do estilo.
    pub fn def(self) -> Particles {
        let p = Particles { preset: Some(self), ..Particles::default() };
        let c = |s: &str| s.to_string();
        match self {
            Self::Fire => Particles { rate: 90.0, lifetime: 0.8, speed: 1.8, spread: 30.0, gravity: 2.5, drag: 0.8, shape: EmitShape::Cone, radius: 0.2,
                size: 0.5, size_end: 0.05, color: c("#ffc46b"), color_end: Some(c("#ff300000")), emissive: 3.0, blend: Blend::Add, max_particles: 300, ..p },
            Self::Smoke => Particles { rate: 14.0, lifetime: 3.5, speed: 0.9, spread: 44.0, gravity: 0.5, drag: 0.6, shape: EmitShape::Cone, radius: 0.3,
                size: 0.6, size_end: 2.6, color: c("#4a4a4aaa"), color_end: Some(c("#a0a0a000")), blend: Blend::Alpha, max_particles: 200, ..p },
            Self::Sparks => Particles { rate: 30.0, lifetime: 0.8, speed: 6.0, spread: 100.0, gravity: -9.8, drag: 0.3, size: 0.05, size_end: 0.02,
                color: c("#ffd27a"), color_end: Some(c("#ff5a0000")), emissive: 6.0, stretch: 0.06, blend: Blend::Add, max_particles: 400, ..p },
            Self::Dust => Particles { rate: 0.0, burst: 30, lifetime: 1.3, speed: 2.5, spread: 170.0, gravity: -1.0, drag: 3.0, shape: EmitShape::Cone, radius: 0.3,
                size: 0.35, size_end: 1.1, color: c("#c8b69a99"), color_end: Some(c("#d8ccb400")), blend: Blend::Alpha, max_particles: 200, ..p },
            Self::Rain => Particles { rate: 900.0, lifetime: 1.0, speed: 14.0, spread: 6.0, direction: [0.0, -1.0, 0.0], gravity: -9.8, shape: EmitShape::Box, area: [20.0, 0.0, 20.0],
                size: 0.025, size_end: 0.025, color: c("#a9c4ff88"), stretch: 0.05, blend: Blend::Add, max_particles: 2000, ..p },
            Self::Explosion => Particles { rate: 0.0, burst: 80, lifetime: 0.9, speed: 8.0, spread: 360.0, gravity: 1.5, drag: 4.0, shape: EmitShape::Sphere, radius: 0.3,
                size: 0.45, size_end: 1.4, color: c("#ffc85a80"), color_end: Some(c("#b0280000")), emissive: 1.2, blend: Blend::Add, max_particles: 300, ..p },
            Self::Water => Particles { rate: 0.0, burst: 60, lifetime: 0.8, speed: 4.5, spread: 50.0, gravity: -9.8, drag: 0.2, shape: EmitShape::Cone, radius: 0.15,
                size: 0.12, size_end: 0.05, color: c("#e6f4ffee"), color_end: Some(c("#7fb8ff00")), emissive: 0.3, stretch: 0.05, blend: Blend::Alpha, max_particles: 300, ..p },
        }
    }
}

/// Onde as particulas nascem.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmitShape {
    /// No centro do objeto
    #[default]
    Point,
    /// Dentro de uma bola de raio radius, saindo para fora
    Sphere,
    /// Num disco de raio radius, saindo na direcao direction com abertura spread
    Cone,
    /// Numa caixa do tamanho de area
    Box,
}

/// Como a particula se mistura com o que esta atras.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Blend {
    /// Soma luz: fogo, faisca, magia. Nao precisa ordenar, e o mais leve
    Add,
    /// Transparente comum: fumaca, poeira
    #[default]
    Alpha,
}

/// Emissor de particulas. Desenhado de uma vez so, sem um objeto por particula.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(remote = "Self", deny_unknown_fields, default)]
pub struct Particles {
    /// Estilo pronto. Os outros campos escritos mudam so aquilo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<ParticlePreset>,
    /// Particulas por segundo. 0 = so a rajada e o que o script pedir com emit(id, n)
    pub rate: f32,
    /// Quantas saem de uma vez quando o objeto aparece
    pub burst: u32,
    /// Segundos de vida de cada particula
    pub lifetime: f32,
    /// Metros por segundo ao nascer
    pub speed: f32,
    /// Abertura do jato em graus. 360 = todas as direcoes
    pub spread: f32,
    pub direction: V3,
    /// Metros por segundo ao quadrado. Negativo cai, positivo sobe (fogo, fumaca)
    pub gravity: f32,
    /// Freio do ar: quanto da velocidade some por segundo. 0 = nenhum
    pub drag: f32,
    pub shape: EmitShape,
    /// Raio da esfera ou do cone, em metros
    pub radius: f32,
    /// Tamanho da caixa (shape box), em metros
    pub area: V3,
    /// Tamanho ao nascer, em metros
    pub size: f32,
    /// Tamanho ao sumir
    pub size_end: f32,
    /// #rrggbb ou #rrggbbaa ao nascer
    pub color: String,
    /// Cor ao sumir. Com alfa 00 some aos poucos. Sem isto, a cor nao muda
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_end: Option<String>,
    /// Brilho proprio. Acima de 0 aparece com bloom
    pub emissive: f32,
    /// Imagem de cada particula (.png). Sem isto, um ponto redondo e macio
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    pub blend: Blend,
    /// Alonga a particula na direcao em que anda, em segundos de movimento. 0 = redonda (faisca e chuva usam)
    pub stretch: f32,
    /// Maximo de particulas vivas deste emissor. Protege o celular
    pub max_particles: u32,
}
impl Default for Particles {
    fn default() -> Self {
        Self { preset: None, rate: 0.0, burst: 0, lifetime: 0.8, speed: 4.0, spread: 60.0, direction: [0.0, 1.0, 0.0], gravity: -9.0, drag: 0.0,
            shape: EmitShape::Point, radius: 0.5, area: [1.0; 3], size: 0.15, size_end: 0.0, color: "#ffd24a".into(), color_end: None, emissive: 0.0,
            image: None, blend: Blend::Alpha, stretch: 0.0, max_particles: 500 }
    }
}

fn full(p: &Particles) -> Map<String, Value> {
    match Particles::serialize(p, serde_json::value::Serializer) { Ok(Value::Object(m)) => m, _ => Map::new() }
}
impl Serialize for Particles {
    /// Com estilo, grava so o estilo e o que mudou nele.
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let Some(pre) = self.preset else { return Particles::serialize(self, s) };
        let base = full(&pre.def());
        let mut out = full(self);
        out.retain(|k, v| k == "preset" || base.get(k) != Some(v));
        // Campo opcional que o estilo tem e este nao: grava null para nao voltar o do estilo.
        for k in ["color_end", "image"] { if base.contains_key(k) && !out.contains_key(k) && !full(self).contains_key(k) { out.insert(k.into(), Value::Null); } }
        out.serialize(s)
    }
}
impl<'de> Deserialize<'de> for Particles {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let given = Map::<String, Value>::deserialize(d)?;
        let pre = match given.get("preset") {
            None | Some(Value::Null) => None,
            Some(v) => Some(serde_json::from_value::<ParticlePreset>(v.clone()).map_err(D::Error::custom)?),
        };
        let mut all = pre.map(|p| full(&p.def())).unwrap_or_default();
        for (k, v) in given { if v.is_null() { all.remove(&k); } else { all.insert(k, v); } }
        Particles::deserialize(Value::Object(all)).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn estilo_vira_valores_e_volta_curto() {
        let p: Particles = serde_json::from_value(json!({"preset": "fire", "color": "#66aaff"})).unwrap();
        assert_eq!(p.rate, ParticlePreset::Fire.def().rate);
        assert_eq!(p.color, "#66aaff");
        assert_eq!(serde_json::to_value(&p).unwrap(), json!({"preset": "fire", "color": "#66aaff"}));
        let back: Particles = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(back, p);
    }
    #[test]
    fn sem_estilo_le_as_cenas_antigas() {
        let old = json!({"rate": 0.0, "lifetime": 0.5, "speed": 2.5, "spread": 170.0, "direction": [0.0, 1.0, 0.0], "gravity": -2.0, "size": 0.16, "size_end": 0.0, "color": "#efe3cf", "emissive": 0.0});
        let p: Particles = serde_json::from_value(old).unwrap();
        assert_eq!((p.lifetime, p.burst, p.blend, p.color_end.clone()), (0.5, 0, Blend::Alpha, None));
        assert_eq!(serde_json::from_value::<Particles>(serde_json::to_value(&p).unwrap()).unwrap(), p);
        assert!(serde_json::from_value::<Particles>(json!({"rat": 1.0})).is_err(), "campo errado continua dando erro");
    }
    #[test]
    fn tirar_campo_opcional_do_estilo_fica_gravado() {
        let mut p = ParticlePreset::Smoke.def();
        p.color_end = None;
        let v = serde_json::to_value(&p).unwrap();
        assert_eq!(v["color_end"], Value::Null);
        assert_eq!(serde_json::from_value::<Particles>(v).unwrap().color_end, None);
    }
    #[test]
    fn todos_os_estilos_tem_nome_nas_duas_linguas() {
        for p in ParticlePreset::ALL {
            assert_eq!(ParticlePreset::parse(p.name()), Some(p));
            assert_eq!(p.def().preset, Some(p));
        }
        assert_eq!(ParticlePreset::parse("Explosão"), Some(ParticlePreset::Explosion));
    }
}
