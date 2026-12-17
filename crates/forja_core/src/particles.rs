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
    /// Fumaca de pneu. Ponha no carro: sai das rodas na derrapagem, na freada forte e na arrancada
    TireSmoke,
}
impl ParticlePreset {
    pub const ALL: [Self; 8] = [Self::Fire, Self::Smoke, Self::Sparks, Self::Dust, Self::Rain, Self::Explosion, Self::Water, Self::TireSmoke];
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
            "tire_smoke" | "pneu" | "fumaca_pneu" | "fumaca de pneu" | "fumaça de pneu" | "derrapagem" => Self::TireSmoke,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self { Self::Fire => "fire", Self::Smoke => "smoke", Self::Sparks => "sparks", Self::Dust => "dust", Self::Rain => "rain", Self::Explosion => "explosion", Self::Water => "water", Self::TireSmoke => "tire_smoke" }
    }
    /// Valores do estilo: a camada principal, a que os campos da cena mudam.
    pub fn def(self) -> Particles { let mut l = self.layers(); l.swap_remove(0) }
    /// Camadas do estilo, da principal as extras (brasas e fumaca do fogo, clarao e destrocos da explosao).
    /// As extras nao vao para a cena: vem junto com o estilo e nao mudam com os campos.
    pub fn layers(self) -> Vec<Particles> {
        let p = Particles { preset: Some(self), ..Particles::default() };
        let x = Particles { preset: None, ..Particles::default() };
        let c = |s: &str| Some(s.to_string());
        let s = |s: &str| s.to_string();
        use Blend::*;
        use ParticleTexture as T;
        match self {
            Self::Fire => vec![
                // Chamas finas que sobem e afinam; a luz pisca junto.
                Particles { rate: 100.0, lifetime: 0.7, speed: 0.7, spread: 12.0, gravity: 3.6, drag: 1.6, turbulence: 0.6, shape: EmitShape::Cone, radius: 0.18,
                    size: 0.95, size_end: 0.2, color: s("#ffe4a850"), color_mid: c("#ff741880"), color_end: c("#4a080000"), emissive: 1.3, texture: T::Fire, blend: Add,
                    max_particles: 300, light: 40_000.0, ..p },
                // Brasa na base: junta as chamas num miolo quente.
                Particles { rate: 24.0, lifetime: 0.35, speed: 0.2, spread: 60.0, shape: EmitShape::Cone, radius: 0.15, size: 0.7, size_end: 0.9,
                    color: s("#ff8a2a50"), color_end: c("#ff400000"), emissive: 1.2, texture: T::Soft, blend: Add, max_particles: 20, ..x.clone() },
                Particles { rate: 9.0, lifetime: 1.6, speed: 1.8, spread: 50.0, gravity: 1.2, drag: 0.6, turbulence: 2.5, shape: EmitShape::Cone, radius: 0.2,
                    size: 0.03, size_end: 0.015, color: s("#ffe9a8"), color_mid: c("#ffa030"), color_end: c("#ff300000"), emissive: 5.0, texture: T::Sparks, blend: Add, max_particles: 60, ..x.clone() },
                Particles { rate: 5.0, lifetime: 2.8, speed: 1.6, spread: 20.0, gravity: 0.8, drag: 0.7, turbulence: 0.6, shape: EmitShape::Cone, radius: 0.2,
                    size: 0.5, size_end: 2.0, color: s("#30303000"), color_mid: c("#3a3a3a50"), color_end: c("#5a5a5a00"), texture: T::Smoke, blend: Alpha, max_particles: 40, delay: 0.3, ..x.clone() },
            ],
            Self::Smoke => vec![
                Particles { rate: 9.0, lifetime: 4.5, speed: 0.9, spread: 26.0, gravity: 0.7, drag: 0.5, turbulence: 0.9, shape: EmitShape::Cone, radius: 0.35,
                    size: 0.6, size_end: 2.4, color: s("#6a6a6a00"), color_mid: c("#7a7a7a90"), color_end: c("#9a9a9a00"), texture: T::Smoke, blend: Alpha, max_particles: 120, ..p },
            ],
            Self::Sparks => vec![
                Particles { rate: 45.0, lifetime: 0.9, speed: 5.5, spread: 70.0, gravity: -9.8, drag: 0.4, size: 0.05, size_end: 0.025, stretch: 0.035, hit_ground: true,
                    color: s("#fffbe6"), color_mid: c("#ffc040"), color_end: c("#ff3a0000"), emissive: 7.0, texture: T::Sparks, blend: Add, max_particles: 300, ..p },
                Particles { rate: 14.0, lifetime: 0.12, speed: 0.0, size: 0.35, size_end: 0.5, color: s("#ffd27a90"), color_end: c("#ff802000"), emissive: 3.0,
                    texture: T::Soft, blend: Add, max_particles: 4, ..x.clone() },
            ],
            Self::Dust => vec![
                Particles { rate: 0.0, burst: 16, lifetime: 1.6, speed: 2.0, spread: 120.0, gravity: 0.3, drag: 3.0, turbulence: 0.5, shape: EmitShape::Cone, radius: 0.3,
                    size: 0.3, size_end: 1.0, color: s("#bfae9000"), color_mid: c("#c4b49670"), color_end: c("#d6cab400"), texture: T::Smoke, blend: Alpha, max_particles: 120, hit_ground: true, ..p },
                Particles { rate: 0.0, burst: 12, lifetime: 0.8, speed: 3.2, spread: 90.0, gravity: -9.8, drag: 0.5, shape: EmitShape::Cone, radius: 0.2,
                    size: 0.05, size_end: 0.04, color: s("#5e5040"), texture: T::Soft, blend: Alpha, hit_ground: true, max_particles: 40, ..x.clone() },
            ],
            Self::Rain => vec![
                Particles { rate: 1400.0, lifetime: 1.1, speed: 16.0, spread: 4.0, direction: [0.0, -1.0, 0.0], gravity: -9.8, shape: EmitShape::Box, area: [20.0, 0.0, 20.0],
                    size: 0.018, size_end: 0.018, color: s("#c8d8ff55"), stretch: 0.03, texture: T::Soft, blend: Add, emissive: 0.5, max_particles: 2500, ..p },
                Particles { rate: 500.0, lifetime: 0.28, speed: 0.9, spread: 150.0, gravity: -5.0, shape: EmitShape::Box, area: [20.0, 0.0, 20.0], on_floor: true,
                    size: 0.03, size_end: 0.14, color: s("#dfe8ff70"), color_end: c("#dfe8ff00"), texture: T::Soft, blend: Add, max_particles: 600, ..x.clone() },
            ],
            Self::Explosion => vec![
                // 1. A chama nasce pequena no centro e cresce rolando: nuvem de fogo opaca, de branco para laranja e brasa escura.
                Particles { rate: 0.0, burst: 40, lifetime: 1.2, speed: 3.4, spread: 360.0, gravity: 2.0, drag: 3.2, turbulence: 0.8, shape: EmitShape::Sphere, radius: 0.25,
                    size: 0.4, size_end: 2.1, color: s("#fff0c8f0"), color_mid: c("#ff6a14f0"), color_end: c("#2a1a1400"), emissive: 1.6, texture: T::Explosion, blend: Alpha,
                    max_particles: 100, light: 1_000_000.0, ..p },
                // Brilho de dentro: soma luz no miolo enquanto a chama cresce.
                Particles { rate: 0.0, burst: 8, lifetime: 0.45, speed: 1.0, spread: 360.0, drag: 3.0, shape: EmitShape::Sphere, radius: 0.2,
                    size: 1.0, size_end: 2.6, color: s("#ffd08060"), color_end: c("#ff501000"), emissive: 1.5, texture: T::Soft, blend: Add, max_particles: 12, ..x.clone() },
                // 2. Fumaca escura que sobe por cima da chama.
                Particles { rate: 0.0, burst: 30, lifetime: 3.2, speed: 2.4, spread: 360.0, gravity: 1.0, drag: 2.4, turbulence: 0.6, shape: EmitShape::Sphere, radius: 0.6,
                    size: 0.8, size_end: 3.4, color: s("#1c1c1c00"), color_mid: c("#2a2a2ac8"), color_end: c("#55555500"), texture: T::Smoke, blend: Alpha, max_particles: 60, hit_ground: true, delay: 0.25, ..x.clone() },
                // 3. Faiscas finas, so depois que a chama cresceu.
                Particles { rate: 0.0, burst: 40, lifetime: 1.2, speed: 8.0, spread: 360.0, gravity: -9.8, drag: 1.2, size: 0.022, size_end: 0.012, stretch: 0.012, hit_ground: true,
                    color: s("#fffbe6"), color_mid: c("#ffb030"), color_end: c("#ff300000"), emissive: 6.0, texture: T::Sparks, blend: Add, max_particles: 80, delay: 0.14, ..x.clone() },
            ],
            Self::Water => vec![
                Particles { rate: 0.0, burst: 80, lifetime: 0.9, speed: 4.8, spread: 46.0, gravity: -9.8, drag: 0.2, shape: EmitShape::Cone, radius: 0.18, hit_ground: true,
                    size: 0.03, size_end: 0.018, stretch: 0.03, color: s("#f4fbffe0"), color_end: c("#cfe6ff00"), texture: T::Sparks, blend: Alpha, max_particles: 160, ..p },
                Particles { rate: 0.0, burst: 18, lifetime: 0.9, speed: 1.8, spread: 160.0, gravity: -0.8, drag: 2.5, shape: EmitShape::Cone, radius: 0.3,
                    size: 0.15, size_end: 0.6, color: s("#ffffff00"), color_mid: c("#eef7ff1c"), color_end: c("#ffffff00"), texture: T::Smoke, blend: Alpha, max_particles: 30, ..x.clone() },
            ],
            Self::TireSmoke => vec![
                Particles { rate: 70.0, lifetime: 2.2, speed: 0.8, spread: 140.0, gravity: 0.3, drag: 1.4, turbulence: 0.8, shape: EmitShape::Sphere, radius: 0.15,
                    size: 0.45, size_end: 3.0, color: s("#d6d6d600"), color_mid: c("#cfcfcfa0"), color_end: c("#e2e2e200"), texture: T::Smoke, blend: Alpha,
                    hit_ground: true, max_particles: 400, ..p },
            ],
        }
    }
}

/// Desenho de cada particula. As imagens prontas sao geradas pelo motor, sem arquivo.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ParticleTexture {
    /// Ponto redondo e macio
    #[default]
    Soft,
    /// Nuvem com textura (fumaca, poeira, neblina)
    Smoke,
    /// Lingua de fogo
    Fire,
    /// Brilho com centro quente (faisca, brasa)
    Sparks,
    /// Gota com reflexo
    Water,
    /// Nuvem de fogo com borda firme e dobras (explosao)
    Explosion,
    /// Folha com nervura
    Leaves,
    /// Estrela de quatro pontas (brilho, magia)
    Sparkle,
    /// Anel que abre (onda de impacto, cura)
    Ring,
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
    /// Cor no meio da vida. Sem isto, vai direto da cor inicial para a final
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_mid: Option<String>,
    /// Cor ao sumir. Com alfa 00 some aos poucos. Sem isto, a cor nao muda
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_end: Option<String>,
    /// Brilho proprio. Acima de 0 aparece com bloom
    pub emissive: f32,
    /// Desenho pronto de cada particula. Uma imagem (image) vale mais que isto
    pub texture: ParticleTexture,
    /// Imagem de cada particula (.png). Sem isto, vale texture
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    pub blend: Blend,
    /// Alonga a particula na direcao em que anda, em segundos de movimento. 0 = redonda (faisca e chuva usam)
    pub stretch: f32,
    /// Balanco irregular no caminho, em metros por segundo (chama, fumaca ao vento)
    pub turbulence: f32,
    /// Bate no chao embaixo do emissor e quica, em vez de atravessar
    pub hit_ground: bool,
    /// Maximo de particulas vivas deste emissor. Protege o celular
    pub max_particles: u32,
    /// Luz que o efeito solta ao redor, em lumens (fogo 40 mil, explosao 1 milhao). Acompanha o brilho das particulas. 0 = nenhuma
    pub light: f32,
    /// So nos estilos: nasce no chao embaixo do emissor (respingo da chuva).
    #[serde(skip)]
    pub on_floor: bool,
    /// So nos estilos: segundos de espera antes de soltar (as faiscas da explosao saem depois da chama crescer).
    #[serde(skip)]
    pub delay: f32,
}
impl Default for Particles {
    fn default() -> Self {
        Self { preset: None, rate: 0.0, burst: 0, lifetime: 0.8, speed: 4.0, spread: 60.0, direction: [0.0, 1.0, 0.0], gravity: -9.0, drag: 0.0,
            shape: EmitShape::Point, radius: 0.5, area: [1.0; 3], size: 0.15, size_end: 0.0, color: "#ffd24a".into(), color_mid: None, color_end: None, emissive: 0.0,
            texture: ParticleTexture::Soft, image: None, blend: Blend::Alpha, stretch: 0.0, turbulence: 0.0, hit_ground: false, max_particles: 500, light: 0.0, on_floor: false, delay: 0.0 }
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
        for k in ["color_mid", "color_end", "image"] { if base.contains_key(k) && !out.contains_key(k) && !full(self).contains_key(k) { out.insert(k.into(), Value::Null); } }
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
