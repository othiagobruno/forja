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
    /// Tiro batendo: poeira, faiscas e lascas de uma vez
    Impact,
    /// Clarao na boca da arma, para a frente do objeto (-Z), com luz e um fio de fumaca
    MuzzleFlash,
    /// Estrelinhas piscando em volta (moeda, item, tesouro)
    Sparkle,
    /// Aura de magia que sobe girando, com luz roxa
    Magic,
    /// Cura: brilhos verdes subindo e um anel que abre
    Heal,
    /// Neve caindo numa area. Ponha o objeto no alto
    Snow,
    /// Folhas caindo e girando numa area. Ponha o objeto no alto
    Leaves,
    /// Vaga-lumes piscando devagar em volta
    Fireflies,
    /// Neblina baixa e lenta numa area
    Mist,
    /// Fumaca do escapamento, para tras do objeto (+Z)
    Exhaust,
    /// Chama do nitro: jato azul e laranja para tras do objeto (+Z), preso ao carro, com luz. Liga com emitter_on
    Nitro,
    /// Faisca de raspar. Ponha no carro: sai onde a lataria encosta no chao ou no muro, mais forte com mais velocidade
    Scrape,
    /// Raio da tempestade: cai do objeto ate o chao, pisca e clareia tudo. Ponha o objeto no alto
    Lightning,
    /// Fumaca e lascas de pneu furado. Ponha no objeto da roda: sai mais quanto mais rapido ela anda
    FlatTire,
    /// Brilho do neon no chao embaixo do carro, que acompanha o carro. Mude a cor com color
    NeonGlow,
}
impl ParticlePreset {
    pub const ALL: [Self; 23] = [Self::Fire, Self::Smoke, Self::Sparks, Self::Dust, Self::Rain, Self::Explosion, Self::Water, Self::TireSmoke,
        Self::Impact, Self::MuzzleFlash, Self::Sparkle, Self::Magic, Self::Heal, Self::Snow, Self::Leaves, Self::Fireflies, Self::Mist, Self::Exhaust,
        Self::Nitro, Self::Scrape, Self::Lightning, Self::FlatTire, Self::NeonGlow];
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
            "impact" | "impacto" | "tiro" | "bala" => Self::Impact,
            "muzzle_flash" | "muzzle" | "disparo" | "clarao" | "clarão" | "boca da arma" => Self::MuzzleFlash,
            "sparkle" | "brilho" | "brilhos" | "estrelinhas" => Self::Sparkle,
            "magic" | "magia" => Self::Magic,
            "heal" | "cura" => Self::Heal,
            "snow" | "neve" => Self::Snow,
            "leaves" | "folhas" | "folha" => Self::Leaves,
            "fireflies" | "vaga-lumes" | "vagalumes" | "vaga_lumes" => Self::Fireflies,
            "mist" | "neblina" | "nevoa" | "névoa" => Self::Mist,
            "exhaust" | "escapamento" | "fumaca_escapamento" => Self::Exhaust,
            "nitro" | "nos" | "turbo" => Self::Nitro,
            "scrape" | "raspar" | "raspando" | "faisca_raspar" | "faísca de raspar" | "faisca de raspar" => Self::Scrape,
            "lightning" | "raio" | "relampago" | "relâmpago" | "trovao" | "trovão" => Self::Lightning,
            "flat_tire" | "pneu_furado" | "pneu furado" | "furado" => Self::FlatTire,
            "neon_glow" | "neon" | "brilho_neon" | "brilho do neon" => Self::NeonGlow,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Fire => "fire", Self::Smoke => "smoke", Self::Sparks => "sparks", Self::Dust => "dust", Self::Rain => "rain", Self::Explosion => "explosion",
            Self::Water => "water", Self::TireSmoke => "tire_smoke", Self::Impact => "impact", Self::MuzzleFlash => "muzzle_flash", Self::Sparkle => "sparkle",
            Self::Magic => "magic", Self::Heal => "heal", Self::Snow => "snow", Self::Leaves => "leaves", Self::Fireflies => "fireflies", Self::Mist => "mist",
            Self::Exhaust => "exhaust", Self::Nitro => "nitro", Self::Scrape => "scrape", Self::Lightning => "lightning", Self::FlatTire => "flat_tire",
            Self::NeonGlow => "neon_glow",
        }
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
                Particles { rate: 12.0, lifetime: 4.5, speed: 0.9, spread: 26.0, gravity: 0.7, drag: 0.5, turbulence: 0.9, shape: EmitShape::Cone, radius: 0.35,
                    size: 0.6, size_end: 2.4, color: s("#5a5a5a00"), color_mid: c("#6e6e6ec0"), color_end: c("#8a8a8a00"), texture: T::Smoke, blend: Alpha, max_particles: 120, ..p },
            ],
            Self::Sparks => vec![
                Particles { rate: 45.0, lifetime: 1.3, speed: 5.5, spread: 70.0, gravity: -9.8, drag: 0.4, size: 0.05, size_end: 0.025, stretch: 0.035, hit_ground: true,
                    color: s("#fffbe6"), color_mid: c("#ffc040"), color_end: c("#ff3a0000"), emissive: 7.0, texture: T::Sparks, blend: Add, max_particles: 300, on_hit: Some((2, 2)), ..p },
                Particles { rate: 14.0, lifetime: 0.12, speed: 0.0, size: 0.35, size_end: 0.5, color: s("#ffd27a90"), color_end: c("#ff802000"), emissive: 3.0,
                    texture: T::Soft, blend: Add, max_particles: 4, ..x.clone() },
                // Ao bater no chao, a faisca se parte em duas menores.
                Particles { lifetime: 0.3, speed: 2.2, spread: 120.0, gravity: -9.8, drag: 0.6, size: 0.022, size_end: 0.01, stretch: 0.025, hit_ground: true,
                    color: s("#ffe9a8"), color_end: c("#ff300000"), emissive: 6.0, texture: T::Sparks, blend: Add, max_particles: 120, ..x.clone() },
            ],
            Self::Dust => vec![
                Particles { rate: 0.0, burst: 16, lifetime: 1.6, speed: 2.0, spread: 120.0, gravity: 0.3, drag: 3.0, turbulence: 0.5, shape: EmitShape::Cone, radius: 0.3,
                    size: 0.3, size_end: 1.0, color: s("#bfae9000"), color_mid: c("#c4b49670"), color_end: c("#d6cab400"), texture: T::Smoke, blend: Alpha, max_particles: 120, hit_ground: true, emit_from: EmitFrom::Wheels, ..p },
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
                    size: 0.8, size_end: 3.4, color: s("#24222000"), color_mid: c("#383532c0"), color_end: c("#5a585500"), texture: T::Smoke, blend: Alpha, max_particles: 60, hit_ground: true, delay: 0.25, ..x.clone() },
                // 3. Faiscas finas, so depois que a chama cresceu.
                Particles { rate: 0.0, burst: 40, lifetime: 1.2, speed: 8.0, spread: 360.0, gravity: -9.8, drag: 1.2, size: 0.022, size_end: 0.012, stretch: 0.012, hit_ground: true,
                    color: s("#fffbe6"), color_mid: c("#ffb030"), color_end: c("#ff300000"), emissive: 6.0, texture: T::Sparks, blend: Add, max_particles: 80, delay: 0.14, on_hit: Some((4, 2)), ..x.clone() },
                // Estilhaco da faisca no chao.
                Particles { lifetime: 0.25, speed: 1.8, spread: 120.0, gravity: -9.8, drag: 0.6, size: 0.014, size_end: 0.006, stretch: 0.02,
                    color: s("#ffe0a0"), color_end: c("#ff300000"), emissive: 5.0, texture: T::Sparks, blend: Add, max_particles: 80, ..x.clone() },
            ],
            Self::Water => vec![
                Particles { rate: 0.0, burst: 80, lifetime: 0.9, speed: 4.8, spread: 46.0, gravity: -9.8, drag: 0.2, shape: EmitShape::Cone, radius: 0.18, hit_ground: true,
                    size: 0.03, size_end: 0.018, stretch: 0.03, color: s("#f4fbffe0"), color_end: c("#cfe6ff00"), texture: T::Sparks, blend: Alpha, max_particles: 160, on_hit: Some((2, 2)), emit_from: EmitFrom::Wheels, ..p },
                Particles { rate: 0.0, burst: 18, lifetime: 0.9, speed: 1.8, spread: 160.0, gravity: -0.8, drag: 2.5, shape: EmitShape::Cone, radius: 0.3,
                    size: 0.15, size_end: 0.6, color: s("#ffffff00"), color_mid: c("#eef7ff1c"), color_end: c("#ffffff00"), texture: T::Smoke, blend: Alpha, max_particles: 30, ..x.clone() },
                // A gota que cai no chao respinga em gotinhas.
                Particles { lifetime: 0.35, speed: 1.4, spread: 100.0, gravity: -9.8, drag: 0.3, size: 0.016, size_end: 0.01, stretch: 0.02,
                    color: s("#f4fbffc0"), color_end: c("#cfe6ff00"), texture: T::Sparks, blend: Alpha, max_particles: 120, ..x.clone() },
            ],
            Self::TireSmoke => vec![
                Particles { rate: 70.0, lifetime: 2.2, speed: 0.8, spread: 140.0, gravity: 0.3, drag: 1.4, turbulence: 0.8, shape: EmitShape::Sphere, radius: 0.15,
                    size: 0.45, size_end: 3.0, color: s("#d6d6d600"), color_mid: c("#cfcfcfa0"), color_end: c("#e2e2e200"), texture: T::Smoke, blend: Alpha,
                    hit_ground: true, max_particles: 400, emit_from: EmitFrom::WheelSlip, ..p },
            ],
            Self::Impact => vec![
                // Poeira da parede ou do chao, saindo para cima do objeto.
                Particles { burst: 10, lifetime: 0.8, speed: 2.6, spread: 70.0, gravity: 0.3, drag: 4.0, turbulence: 0.4, shape: EmitShape::Cone, radius: 0.05,
                    size: 0.12, size_end: 0.7, color: s("#b8a89000"), color_mid: c("#a8987cb0"), color_end: c("#c0b4a000"), texture: T::Smoke, blend: Alpha, hit_ground: true, max_particles: 30, ..p },
                Particles { burst: 10, lifetime: 0.35, speed: 6.5, spread: 80.0, gravity: -9.8, drag: 1.0, size: 0.02, size_end: 0.01, stretch: 0.02, hit_ground: true,
                    color: s("#fffbe6"), color_mid: c("#ffb030"), color_end: c("#ff300000"), emissive: 6.0, texture: T::Sparks, blend: Add, max_particles: 20, ..x.clone() },
                Particles { burst: 1, lifetime: 0.08, speed: 0.0, size: 0.4, size_end: 0.55, color: s("#ffd8a0c0"), color_end: c("#ff802000"), emissive: 3.0,
                    texture: T::Sparkle, blend: Add, max_particles: 2, ..x.clone() },
                // Lascas que caem e quicam.
                Particles { burst: 6, lifetime: 0.9, speed: 3.5, spread: 90.0, gravity: -9.8, drag: 0.3, size: 0.035, size_end: 0.03, hit_ground: true,
                    color: s("#4a4036"), texture: T::Soft, blend: Alpha, max_particles: 12, ..x.clone() },
            ],
            Self::MuzzleFlash => vec![
                Particles { burst: 5, lifetime: 0.09, speed: 6.0, spread: 20.0, direction: [0.0, 0.0, -1.0], drag: 10.0, gravity: 0.0, size: 0.28, size_end: 0.1, stretch: 0.03,
                    color: s("#fff2c0"), color_end: c("#ff702000"), emissive: 4.0, texture: T::Fire, blend: Add, max_particles: 8, light: 30_000.0, ..p },
                Particles { burst: 1, lifetime: 0.08, speed: 0.0, size: 0.55, size_end: 0.35, color: s("#ffe0a0d0"), color_end: c("#ff902000"), emissive: 4.0,
                    texture: T::Sparkle, blend: Add, max_particles: 2, ..x.clone() },
                Particles { burst: 3, lifetime: 0.9, speed: 1.2, spread: 30.0, direction: [0.0, 0.0, -1.0], gravity: 0.4, drag: 3.0, turbulence: 0.5, size: 0.1, size_end: 0.5,
                    color: s("#8a8a8a00"), color_mid: c("#8a8a8a50"), color_end: c("#a0a0a000"), texture: T::Smoke, blend: Alpha, max_particles: 9, delay: 0.03, ..x.clone() },
            ],
            Self::Sparkle => vec![
                Particles { rate: 16.0, lifetime: 0.9, speed: 0.3, spread: 360.0, gravity: 0.2, drag: 1.0, shape: EmitShape::Sphere, radius: 0.45, size: 0.26, size_end: 0.06,
                    color: s("#fff8d0"), color_mid: c("#ffe070c0"), color_end: c("#ffd04000"), emissive: 3.0, texture: T::Sparkle, blend: Add, max_particles: 20, blink: 6.0, ..p },
            ],
            Self::Magic => vec![
                Particles { rate: 40.0, lifetime: 1.4, speed: 0.6, spread: 30.0, gravity: 1.0, drag: 1.0, turbulence: 1.5, shape: EmitShape::Cone, radius: 0.5, size: 0.12, size_end: 0.02,
                    color: s("#d9c0ff"), color_mid: c("#8a5dffc0"), color_end: c("#3020ff00"), emissive: 3.0, texture: T::Soft, blend: Add, max_particles: 80, light: 20_000.0, ..p },
                Particles { rate: 8.0, lifetime: 1.0, speed: 0.5, spread: 60.0, gravity: 0.6, drag: 1.0, shape: EmitShape::Cone, radius: 0.45, size: 0.16, size_end: 0.04,
                    color: s("#f0e6ff"), color_end: c("#a080ff00"), emissive: 3.0, texture: T::Sparkle, blend: Add, max_particles: 16, blink: 8.0, ..x.clone() },
                Particles { rate: 1.2, lifetime: 1.0, speed: 0.0, gravity: 0.0, size: 0.6, size_end: 2.4, color: s("#c8a0ffc0"), color_end: c("#7040ff00"), emissive: 2.5,
                    texture: T::Ring, blend: Add, max_particles: 3, flat: true, on_floor: true, ..x.clone() },
            ],
            Self::Heal => vec![
                Particles { rate: 18.0, lifetime: 1.6, speed: 0.9, spread: 10.0, gravity: 0.3, drag: 0.8, shape: EmitShape::Cone, radius: 0.5, size: 0.16, size_end: 0.05,
                    color: s("#d0ffd0"), color_mid: c("#60ff80c0"), color_end: c("#20c04000"), emissive: 2.0, texture: T::Sparkle, blend: Add, max_particles: 40, blink: 3.0, light: 6_000.0, ..p },
                Particles { rate: 25.0, lifetime: 1.2, speed: 0.7, spread: 15.0, gravity: 0.5, drag: 0.8, turbulence: 0.6, shape: EmitShape::Cone, radius: 0.45, size: 0.08, size_end: 0.02,
                    color: s("#a0ffb0"), color_end: c("#40ff6000"), emissive: 2.0, texture: T::Soft, blend: Add, max_particles: 40, ..x.clone() },
                Particles { rate: 0.8, lifetime: 1.2, speed: 0.0, gravity: 0.0, size: 0.5, size_end: 2.0, color: s("#90ffa0a0"), color_end: c("#40ff6000"), emissive: 2.0,
                    texture: T::Ring, blend: Add, max_particles: 2, flat: true, on_floor: true, ..x.clone() },
            ],
            Self::Snow => vec![
                Particles { rate: 500.0, lifetime: 7.0, speed: 1.0, spread: 10.0, direction: [0.0, -1.0, 0.0], gravity: -1.0, drag: 0.8, turbulence: 1.2, shape: EmitShape::Box, area: [20.0, 0.0, 20.0],
                    size: 0.05, size_end: 0.05, color: s("#ffffffe0"), texture: T::Soft, blend: Alpha, max_particles: 2000, ..p },
            ],
            Self::Leaves => vec![
                Particles { rate: 10.0, lifetime: 7.0, speed: 0.5, spread: 20.0, direction: [0.0, -1.0, 0.0], gravity: -1.3, drag: 1.2, turbulence: 2.0, shape: EmitShape::Box, area: [8.0, 0.0, 8.0],
                    size: 0.14, size_end: 0.14, color: s("#e0a040"), color_mid: c("#c86428"), color_end: c("#8a402000"), texture: T::Leaves, blend: Alpha, hit_ground: true, max_particles: 80, ..p },
            ],
            Self::Fireflies => vec![
                Particles { rate: 6.0, lifetime: 5.0, speed: 0.3, spread: 360.0, gravity: 0.0, drag: 0.5, turbulence: 0.8, shape: EmitShape::Sphere, radius: 3.0, size: 0.2, size_end: 0.16,
                    color: s("#f4ffb0"), color_mid: c("#d8ff60e0"), color_end: c("#a0e02000"), emissive: 6.0, texture: T::Soft, blend: Add, max_particles: 40, blink: 1.5, ..p },
            ],
            Self::Mist => vec![
                Particles { rate: 6.0, burst: 30, lifetime: 9.0, speed: 0.1, spread: 360.0, gravity: 0.0, drag: 0.3, turbulence: 0.3, shape: EmitShape::Box, area: [12.0, 0.6, 12.0], size: 3.0, size_end: 5.0,
                    color: s("#dfe6ee00"), color_mid: c("#dfe6ee48"), color_end: c("#dfe6ee00"), texture: T::Smoke, blend: Alpha, max_particles: 60, ..p },
            ],
            Self::Nitro => vec![
                // Miolo azul e branco, fino e rapido; a luz azul vem da cor do meio.
                Particles { rate: 170.0, lifetime: 0.09, speed: 15.0, spread: 5.0, direction: [0.0, 0.0, 1.0], gravity: 0.0, drag: 2.0, shape: EmitShape::Cone, radius: 0.025,
                    size: 0.13, size_end: 0.05, stretch: 0.022, color: s("#f0f6ff"), color_mid: c("#5a8cff"), color_end: c("#2a30ff00"), emissive: 6.0, texture: T::Soft,
                    blend: Add, max_particles: 40, light: 14_000.0, follow: true, ..p },
                // Ponta laranja e rosa, mais larga e que dura um pouco mais.
                Particles { rate: 110.0, lifetime: 0.16, speed: 10.0, spread: 10.0, direction: [0.0, 0.0, 1.0], gravity: 0.0, drag: 2.0, shape: EmitShape::Cone, radius: 0.04,
                    size: 0.2, size_end: 0.08, stretch: 0.02, color: s("#9ab8ff"), color_mid: c("#ff7a3a"), color_end: c("#ff206000"), emissive: 4.0, texture: T::Fire,
                    blend: Add, max_particles: 40, follow: true, ..x.clone() },
                // Brilho na boca do escapamento.
                Particles { rate: 20.0, lifetime: 0.08, speed: 0.0, size: 0.22, size_end: 0.18, color: s("#c8dcff90"), color_end: c("#6080ff00"), emissive: 3.0,
                    texture: T::Soft, blend: Add, max_particles: 3, follow: true, ..x.clone() },
            ],
            Self::Scrape => vec![
                // Faiscas compridas que ficam para tras e quicam no chao.
                Particles { rate: 260.0, lifetime: 0.45, speed: 3.2, spread: 70.0, gravity: -9.8, drag: 0.8, size: 0.022, size_end: 0.012, stretch: 0.03, hit_ground: true,
                    color: s("#fffbe6"), color_mid: c("#ffc040"), color_end: c("#ff3a0000"), emissive: 7.0, texture: T::Sparks, blend: Add, max_particles: 260, light: 6_000.0, emit_from: EmitFrom::Contacts, ..p },
                // Clarao no ponto que raspa.
                Particles { rate: 30.0, lifetime: 0.06, speed: 0.0, size: 0.3, size_end: 0.22, color: s("#ffd890a0"), color_end: c("#ff803000"), emissive: 3.0,
                    texture: T::Soft, blend: Add, max_particles: 6, ..x.clone() },
            ],
            Self::Lightning => vec![
                // O raio: segmentos em zigue-zague do objeto ate o chao, que piscam.
                Particles { rate: 0.12, burst: 34, lifetime: 0.4, speed: 0.0, gravity: 0.0, size: 0.07, size_end: 0.05, color: s("#ffffff"), color_mid: c("#e0e8ff"),
                    color_end: c("#a8bcff00"), emissive: 14.0, texture: T::Sparks, blend: Add, max_particles: 120, blink: 9.0, light: 900_000.0, bolt: true, ..p },
                // Halo azul em volta do mesmo raio.
                Particles { rate: 0.12, burst: 34, lifetime: 0.4, speed: 0.0, gravity: 0.0, size: 0.9, size_end: 0.7, color: s("#a8c0ff30"), color_end: c("#6080ff00"),
                    emissive: 4.0, texture: T::Soft, blend: Add, max_particles: 120, blink: 9.0, bolt: true, ..x.clone() },
                // Clarao no chao onde cai.
                Particles { rate: 0.12, burst: 1, lifetime: 0.5, speed: 0.0, gravity: 0.0, size: 3.5, size_end: 4.5, color: s("#d0dcff70"), color_end: c("#8090ff00"),
                    emissive: 3.0, texture: T::Soft, blend: Add, max_particles: 3, flat: true, on_floor: true, ..x.clone() },
            ],
            Self::FlatTire => vec![
                // Fumaca cinza clara do pneu raspando a roda.
                Particles { rate: 26.0, lifetime: 1.4, speed: 0.6, spread: 120.0, gravity: 0.4, drag: 1.6, turbulence: 0.6, shape: EmitShape::Sphere, radius: 0.12,
                    size: 0.25, size_end: 1.3, color: s("#bdbdbd00"), color_mid: c("#b4b4b490"), color_end: c("#d0d0d000"), texture: T::Smoke, blend: Alpha,
                    hit_ground: true, max_particles: 60, rate_by_speed: 10.0, inherit: 0.3, ..p },
                // Lascas de borracha saindo.
                Particles { rate: 8.0, lifetime: 0.7, speed: 2.2, spread: 80.0, gravity: -9.8, drag: 0.4, size: 0.035, size_end: 0.03, color: s("#1e1c1a"),
                    texture: T::Soft, blend: Alpha, hit_ground: true, max_particles: 12, rate_by_speed: 10.0, inherit: 0.3, ..x.clone() },
            ],
            Self::NeonGlow => vec![
                // Manchas de luz deitadas no chao, numa caixa do tamanho do carro, que seguem o carro.
                Particles { rate: 9.0, lifetime: 1.4, speed: 0.0, gravity: 0.0, shape: EmitShape::Box, area: [1.4, 0.0, 3.4], size: 1.6, size_end: 1.6,
                    color: s("#ff30e000"), color_mid: c("#ff30e070"), color_end: c("#ff30e000"), emissive: 2.0, texture: T::Soft, blend: Add, max_particles: 16,
                    flat: true, on_floor: true, follow: true, ..p },
            ],
            Self::Exhaust => vec![
                Particles { rate: 25.0, lifetime: 1.2, speed: 1.2, spread: 15.0, direction: [0.0, 0.0, 1.0], gravity: 0.4, drag: 1.5, turbulence: 0.6, size: 0.08, size_end: 0.7,
                    color: s("#70707000"), color_mid: c("#7a7a7a78"), color_end: c("#9a9a9a00"), texture: T::Smoke, blend: Alpha, max_particles: 60, ..p },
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
    /// Nasce no chao embaixo do emissor (respingo de chuva, anel no chao)
    pub on_floor: bool,
    /// Segundos de espera antes de soltar (numa camada extra: as faiscas saem depois da chama crescer)
    pub delay: f32,
    /// Ao bater no chao, solta n particulas da camada i: [i, n] (a faisca se parte, a gota respinga)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_hit: Option<(usize, u32)>,
    /// Pisca tantas vezes por segundo. 0 = nao pisca
    pub blink: f32,
    /// Deitada no chao em vez de virada para a camera
    pub flat: bool,
    /// As particulas vivas andam e giram junto com o objeto (jato preso, brilho embaixo de algo que anda)
    pub follow: bool,
    /// Cada rajada vira um zigue-zague do objeto ate o chao: burst = segmentos, rate = vezes por segundo
    pub bolt: bool,
    /// De onde saem: do objeto, das rodas de um vehicle pela velocidade, das rodas que derrapam, ou dos pontos
    /// onde o objeto encosta em algo deslizando
    pub emit_from: EmitFrom,
    /// Velocidade do objeto (m/s) em que a taxa fica cheia; parado sai pouco. 0 = taxa fixa
    pub rate_by_speed: f32,
    /// Quanto da velocidade do objeto a particula leva ao nascer (0 a 1)
    pub inherit: f32,
}

/// De onde as particulas saem.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmitFrom {
    /// Do proprio objeto (com shape)
    #[default]
    Object,
    /// Das rodas de um vehicle no chao, mais quanto mais rapido. Sem vehicle, do objeto
    Wheels,
    /// Das rodas de um vehicle que derrapam (curva de lado, freada forte, arrancada). Sem vehicle, do objeto
    WheelSlip,
    /// Dos pontos onde o objeto encosta em outro deslizando, mais quanto mais rapido desliza. Sem contato, nada
    Contacts,
}
impl Particles {
    /// Traz do estilo os campos que a cena nao grava (espera, respingo, piscar).
    pub fn with_internals(mut self) -> Self {
        if let Some(p) = self.preset { let d = p.def(); (self.on_floor, self.delay, self.on_hit, self.blink, self.flat, self.follow, self.bolt) = (d.on_floor, d.delay, d.on_hit, d.blink, d.flat, d.follow, d.bolt); }
        self
    }
}
impl Default for Particles {
    fn default() -> Self {
        Self { preset: None, rate: 0.0, burst: 0, lifetime: 0.8, speed: 4.0, spread: 60.0, direction: [0.0, 1.0, 0.0], gravity: -9.0, drag: 0.0,
            shape: EmitShape::Point, radius: 0.5, area: [1.0; 3], size: 0.15, size_end: 0.0, color: "#ffd24a".into(), color_mid: None, color_end: None, emissive: 0.0,
            texture: ParticleTexture::Soft, image: None, blend: Blend::Alpha, stretch: 0.0, turbulence: 0.0, hit_ground: false, max_particles: 500, light: 0.0, on_floor: false, delay: 0.0, on_hit: None, blink: 0.0, flat: false, follow: false, bolt: false,
            emit_from: EmitFrom::Object, rate_by_speed: 0.0, inherit: 0.0 }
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
    #[ignore]
    fn exportar_biblioteca() {
        let base = full(&Particles::default());
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("library/particles");
        std::fs::create_dir_all(&dir).unwrap();
        // Nome generico na biblioteca e os outros nomes que o script e as cenas antigas usam.
        let names: &[(&str, &str, &[&str])] = &[
            ("fire", "fire", &["fogo"]), ("smoke", "smoke", &["fumaca", "fumaça"]), ("sparks", "sparks", &["spark", "faisca", "faísca", "faiscas", "faíscas"]),
            ("dust", "dust", &["poeira"]), ("rain", "rain", &["chuva"]), ("explosion", "explosion", &["explosao", "explosão"]),
            ("water", "water", &["agua", "água", "respingo"]), ("tire_smoke", "low_smoke", &["tire_smoke", "fumaca baixa", "fumaça baixa", "pneu", "fumaca_pneu", "derrapagem"]),
            ("impact", "impact", &["impacto", "tiro", "bala"]), ("muzzle_flash", "flash", &["muzzle_flash", "clarao", "clarão", "disparo"]),
            ("sparkle", "sparkle", &["brilho", "brilhos", "estrelinhas"]), ("magic", "magic", &["magia"]), ("heal", "heal", &["cura"]),
            ("snow", "snow", &["neve"]), ("leaves", "leaves", &["folhas", "folha"]), ("fireflies", "fireflies", &["vaga-lumes", "vagalumes"]),
            ("mist", "mist", &["neblina", "nevoa", "névoa"]), ("exhaust", "smoke_jet", &["exhaust", "jato de fumaca", "escapamento"]),
            ("nitro", "flame_jet", &["jato de chama"]), ("scrape", "contact_sparks", &["faisca de contato", "faísca de contato", "raspar"]),
            ("lightning", "lightning", &["raio", "relampago", "relâmpago"]), ("neon_glow", "ground_glow", &["brilho no chao", "brilho no chão"]),
        ];
        for &(old, new, aliases) in names {
            let p = ParticlePreset::parse(old).unwrap();
            let layers: Vec<Value> = p.layers().into_iter().map(|mut l| { l.preset = None; let mut m = full(&l); m.retain(|k, v| base.get(k) != Some(v)); Value::Object(m) }).collect();
            let txt = serde_json::to_string_pretty(&json!({"aliases": aliases, "layers": layers})).unwrap();
            std::fs::write(dir.join(format!("{new}.particles.json")), txt + "\n").unwrap();
        }
    }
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
        assert_eq!(ParticlePreset::parse("vaga-lumes"), Some(ParticlePreset::Fireflies));
    }
    #[test]
    fn respingo_aponta_para_camada_que_existe_e_volta_da_cena() {
        for p in ParticlePreset::ALL {
            let l = p.layers();
            for (i, d) in l.iter().enumerate() {
                if let Some((t, n)) = d.on_hit { assert!(t > i && t < l.len() && n > 0, "{} camada {i}", p.name()); }
            }
        }
        // A cena nao grava o piscar; ao ler, ele volta do estilo.
        let p: Particles = serde_json::from_value(serde_json::to_value(ParticlePreset::Fireflies.def()).unwrap()).unwrap();
        assert_eq!(p.blink, 0.0);
        assert_eq!(p.with_internals().blink, ParticlePreset::Fireflies.def().blink);
    }
}
