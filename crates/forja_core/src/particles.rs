//! Particulas (docs/EFEITOS.md): o emissor que vai na cena e os efeitos prontos. Nao depende do motor;
//! o runtime simula e desenha, o editor mostra os campos.
//!
//! Efeito pronto e DADO, nao codigo: o arquivo `particles/<nome>.particles.json` do projeto, com as camadas e
//! todos os parametros abertos. `{"preset": "fire"}` na cena usa esse arquivo; os campos escritos junto mudam
//! so a camada principal (`{"preset": "fire", "color": "#66aaff"}` e um fogo azul). Ao gravar, so vai o que
//! difere do efeito. A biblioteca (`library/particles/`, nomes genericos) e o que o editor copia para o projeto;
//! enquanto o projeto nao tem a copia, o efeito vem dela.
use crate::V3;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use serde_json::{Map, Value};
use std::{collections::{BTreeMap, HashMap}, sync::{Arc, OnceLock, RwLock}};

/// Final do nome dos arquivos de efeito: `particles/fogo.particles.json`.
pub const EXT: &str = "particles.json";

/// Efeito pronto: um arquivo `.particles.json`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ParticlePreset {
    /// Outros nomes aceitos na cena e em emit(id, nome)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// Nome na galeria do editor por idioma: {"pt": "Fogo", "en": "Fire"}. O jogo nao usa
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
    /// Uma linha sobre o efeito na galeria, por idioma. O jogo nao usa
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub description: BTreeMap<String, String>,
    /// Grupo na galeria do editor (fire_smoke, sparks_impact, weather, magic_glow, ground_light; outro nome cai
    /// em "Outros"). O jogo nao usa
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Imagem do projeto que a galeria do editor mostra para este efeito (sem ela, a da biblioteca com o
    /// mesmo nome, ou as cores do efeito). O jogo nao carrega.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    /// Camadas, da principal (a que os campos da cena mudam) as extras, que vem junto sem mudar
    pub layers: Vec<Particles>,
}
impl ParticlePreset {
    /// Le um arquivo de efeito. Precisa de ao menos uma camada; respingo (on_hit) aponta para camada depois.
    pub fn parse(text: &str) -> Result<Self, String> {
        let p: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if p.layers.is_empty() { return Err("efeito sem camadas (layers)".into()); }
        for (i, l) in p.layers.iter().enumerate() {
            if l.preset.is_some() { return Err(format!("camada {i}: preset nao vale dentro de um efeito")); }
            if let Some((t, n)) = l.on_hit && (t <= i || t >= p.layers.len() || n == 0) { return Err(format!("camada {i}: on_hit aponta para a camada {t}, que nao existe depois dela")); }
        }
        Ok(p)
    }
    /// Nome na galeria no idioma pedido; sem ele, pt, en ou a chave.
    pub fn title(&self, key: &str, lang: &str) -> String { pick(&self.names, lang).unwrap_or_else(|| key.to_string()) }
    /// Linha de descricao no idioma pedido (pt, en ou vazia).
    pub fn about(&self, lang: &str) -> String { pick(&self.description, lang).unwrap_or_default() }
    /// A busca da galeria acha este efeito? Procura sem acento e sem maiuscula no nome do arquivo, nos nomes,
    /// nos apelidos e na descricao, em qualquer idioma. Busca vazia acha todos.
    pub fn matches(&self, key: &str, query: &str) -> bool {
        let q = crate::visual::fold(query.trim());
        q.is_empty() || std::iter::once(key).chain(self.names.values().map(String::as_str)).chain(self.aliases.iter().map(String::as_str))
            .chain(self.description.values().map(String::as_str)).any(|t| crate::visual::fold(t).contains(&q))
    }
    /// Camada principal com o nome do efeito: o que a cena guarda.
    pub fn main(&self, name: &str) -> Particles { Particles { preset: Some(name.into()), ..self.layers[0].clone() } }
}

/// Grupos da galeria, na ordem em que aparecem.
pub const CATEGORIES: [&str; 5] = ["fire_smoke", "sparks_impact", "weather", "magic_glow", "ground_light"];
fn pick(m: &BTreeMap<String, String>, lang: &str) -> Option<String> { [lang, "pt", "en"].iter().find_map(|l| m.get(*l)).cloned() }

/// Biblioteca pronta: dados (library/particles), nomes genericos. O editor copia para o projeto.
const LIBRARY: &[(&str, &str)] = &[
    ("contact_sparks", include_str!("../library/particles/contact_sparks.particles.json")),
    ("dust", include_str!("../library/particles/dust.particles.json")),
    ("explosion", include_str!("../library/particles/explosion.particles.json")),
    ("fire", include_str!("../library/particles/fire.particles.json")),
    ("fireflies", include_str!("../library/particles/fireflies.particles.json")),
    ("flame_jet", include_str!("../library/particles/flame_jet.particles.json")),
    ("flash", include_str!("../library/particles/flash.particles.json")),
    ("ground_glow", include_str!("../library/particles/ground_glow.particles.json")),
    ("heal", include_str!("../library/particles/heal.particles.json")),
    ("impact", include_str!("../library/particles/impact.particles.json")),
    ("leaves", include_str!("../library/particles/leaves.particles.json")),
    ("lightning", include_str!("../library/particles/lightning.particles.json")),
    ("low_smoke", include_str!("../library/particles/low_smoke.particles.json")),
    ("magic", include_str!("../library/particles/magic.particles.json")),
    ("mist", include_str!("../library/particles/mist.particles.json")),
    ("rain", include_str!("../library/particles/rain.particles.json")),
    ("smoke", include_str!("../library/particles/smoke.particles.json")),
    ("smoke_jet", include_str!("../library/particles/smoke_jet.particles.json")),
    ("snow", include_str!("../library/particles/snow.particles.json")),
    ("sparkle", include_str!("../library/particles/sparkle.particles.json")),
    ("sparks", include_str!("../library/particles/sparks.particles.json")),
    ("water", include_str!("../library/particles/water.particles.json")),
];
fn library() -> &'static HashMap<String, Arc<ParticlePreset>> {
    static L: OnceLock<HashMap<String, Arc<ParticlePreset>>> = OnceLock::new();
    L.get_or_init(|| LIBRARY.iter().map(|(n, t)| (n.to_string(), Arc::new(ParticlePreset::parse(t).unwrap_or_else(|e| panic!("biblioteca {n}: {e}"))))).collect())
}
/// Nomes da biblioteca, em ordem.
pub fn library_names() -> Vec<&'static str> { LIBRARY.iter().map(|(n, _)| *n).collect() }
/// Texto do arquivo da biblioteca, para copiar para particles/ do projeto.
pub fn library_file(name: &str) -> Option<&'static str> { LIBRARY.iter().find(|(n, _)| *n == name).map(|(_, t)| *t) }

fn project() -> &'static RwLock<HashMap<String, Arc<ParticlePreset>>> {
    static P: OnceLock<RwLock<HashMap<String, Arc<ParticlePreset>>>> = OnceLock::new();
    P.get_or_init(Default::default)
}
/// Troca os efeitos do projeto aberto (os arquivos de particles/).
pub fn set_presets(list: impl IntoIterator<Item = (String, ParticlePreset)>) {
    *project().write().unwrap() = list.into_iter().map(|(n, p)| (n, Arc::new(p))).collect();
}
/// Poe ou troca um efeito do projeto (o editor chama ao copiar ou salvar um).
pub fn add_preset(name: &str, p: ParticlePreset) { project().write().unwrap().insert(name.into(), Arc::new(p)); }
/// Nomes dos efeitos do projeto, em ordem.
pub fn project_names() -> Vec<String> { let mut v: Vec<String> = project().read().unwrap().keys().cloned().collect(); v.sort(); v }
/// Le os efeitos de uma pasta particles/ (computador). Devolve os que leram e os erros, por arquivo.
pub fn read_presets(dir: &std::path::Path) -> (Vec<(String, ParticlePreset)>, Vec<String>) {
    let (mut ok, mut bad) = (vec![], vec![]);
    let Ok(rd) = std::fs::read_dir(dir) else { return (ok, bad) };
    for f in rd.flatten() {
        let name = f.file_name().to_string_lossy().to_string();
        let Some(stem) = name.strip_suffix(&format!(".{EXT}")) else { continue };
        match std::fs::read_to_string(f.path()).map_err(|e| e.to_string()).and_then(|t| ParticlePreset::parse(&t)) {
            Ok(p) => ok.push((stem.to_string(), p)),
            Err(e) => bad.push(format!("particles/{name}: {e}")),
        }
    }
    (ok, bad)
}
/// Acha o efeito pelo nome ou apelido (sem diferenca de maiuscula e acento): primeiro no projeto, depois na
/// biblioteca. Devolve o nome de verdade e o efeito.
pub fn find(name: &str) -> Option<(String, Arc<ParticlePreset>)> {
    let key = crate::visual::fold(name);
    let hit = |m: &HashMap<String, Arc<ParticlePreset>>| {
        m.iter().find(|(n, _)| crate::visual::fold(n) == key)
            .or_else(|| m.iter().find(|(_, p)| p.aliases.iter().any(|a| crate::visual::fold(a) == key)))
            .map(|(n, p)| (n.clone(), p.clone()))
    };
    hit(&project().read().unwrap()).or_else(|| hit(library()))
}
/// Camadas do efeito pelo nome (projeto, depois biblioteca).
pub fn preset(name: &str) -> Option<Arc<ParticlePreset>> { find(name).map(|x| x.1) }

/// Desenho de cada particula, quando nao ha imagem propria (image).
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
    /// Efeito pronto: nome do arquivo particles/<nome>.particles.json (ou da biblioteca). Os outros campos
    /// escritos mudam so a camada principal dele
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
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
        let Some(base) = self.preset.as_deref().and_then(preset).map(|p| full(&p.layers[0])) else { return Particles::serialize(self, s) };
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
        // Efeito que nao existe (nem no projeto nem na biblioteca) le com os valores padrao; o validate avisa.
        let base = match given.get("preset") {
            Some(Value::String(n)) => preset(n).map(|p| full(&p.layers[0])),
            None | Some(Value::Null) => None,
            Some(v) => return Err(D::Error::custom(format!("preset precisa ser um nome, veio {v}"))),
        };
        let mut all = base.unwrap_or_default();
        for (k, v) in given { if v.is_null() { all.remove(&k); } else { all.insert(k, v); } }
        Particles::deserialize(Value::Object(all)).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn lib(n: &str) -> Particles { preset(n).unwrap().layers[0].clone() }
    #[test]
    fn efeito_vira_valores_e_volta_curto() {
        let p: Particles = serde_json::from_value(json!({"preset": "fire", "color": "#66aaff"})).unwrap();
        assert_eq!(p.rate, lib("fire").rate);
        assert_eq!(p.color, "#66aaff");
        assert_eq!(serde_json::to_value(&p).unwrap(), json!({"preset": "fire", "color": "#66aaff"}));
        let back: Particles = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(back, p);
    }
    #[test]
    fn sem_efeito_le_as_cenas_antigas() {
        let old = json!({"rate": 0.0, "lifetime": 0.5, "speed": 2.5, "spread": 170.0, "direction": [0.0, 1.0, 0.0], "gravity": -2.0, "size": 0.16, "size_end": 0.0, "color": "#efe3cf", "emissive": 0.0});
        let p: Particles = serde_json::from_value(old).unwrap();
        assert_eq!((p.lifetime, p.burst, p.blend, p.color_end.clone()), (0.5, 0, Blend::Alpha, None));
        assert_eq!(serde_json::from_value::<Particles>(serde_json::to_value(&p).unwrap()).unwrap(), p);
        assert!(serde_json::from_value::<Particles>(json!({"rat": 1.0})).is_err(), "campo errado continua dando erro");
    }
    #[test]
    fn tirar_campo_opcional_do_efeito_fica_gravado() {
        let mut p = Particles { preset: Some("smoke".into()), ..lib("smoke") };
        p.color_end = None;
        let v = serde_json::to_value(&p).unwrap();
        assert_eq!(v["color_end"], Value::Null);
        assert_eq!(serde_json::from_value::<Particles>(v).unwrap().color_end, None);
    }
    #[test]
    fn biblioteca_tem_grupo_e_projeto_pode_ter_imagem() {
        for n in library_names() {
            let c = preset(n).unwrap().category.clone();
            assert!(c.as_deref().is_some_and(|c| CATEGORIES.contains(&c)), "{n}: grupo {c:?}");
            let p = preset(n).unwrap();
            assert!(p.names.contains_key("pt") && p.names.contains_key("en") && !p.about("en").is_empty() && !p.about("pt").is_empty(), "{n}: nome e descricao pt/en");
        }
        assert_eq!(preset("fire").unwrap().title("fire", "en"), "Fire");
        assert_eq!(preset("fire").unwrap().title("fire", "es"), "Fogo", "idioma sem texto cai no pt");
        let fog = |q: &str| library_names().into_iter().filter(|n| preset(n).unwrap().matches(n, q)).collect::<Vec<_>>();
        assert_eq!(fog("FUMACA").len(), 3, "sem acento e sem maiuscula: {:?}", fog("FUMACA"));
        assert!(fog("fog").contains(&"fire"), "nome em ingles");
        assert!(fog("relampago").contains(&"lightning"), "apelido");
        assert!(fog("zzz").is_empty());
        assert_eq!(fog("  ").len(), library_names().len());
        let p = ParticlePreset::parse(r#"{"category": "meu", "thumbnail": "images/x.png", "layers": [{}]}"#).unwrap();
        assert_eq!((p.category.as_deref(), p.thumbnail.as_deref()), (Some("meu"), Some("images/x.png")));
        assert!(ParticlePreset::parse(r#"{"layers": [{}]}"#).unwrap().thumbnail.is_none(), "arquivo antigo continua lendo");
    }
    #[test]
    fn biblioteca_le_toda_e_acha_por_apelido() {
        for n in library_names() { assert!(preset(n).is_some(), "{n}"); }
        assert_eq!(find("Explosão").unwrap().0, "explosion");
        assert_eq!(find("tire_smoke").unwrap().0, "low_smoke", "cena antiga continua achando");
        assert!(find("nao_existe").is_none());
        // Campo que so efeito tinha (piscar) agora e aberto e volta da cena.
        let p: Particles = serde_json::from_value(json!({"preset": "fireflies"})).unwrap();
        assert_eq!(p.blink, lib("fireflies").blink);
        assert!(p.blink > 0.0);
    }
    #[test]
    fn efeito_do_projeto_vale_mais_que_a_biblioteca() {
        let mut fogo = (*preset("fire").unwrap()).clone();
        fogo.layers[0].color = "#00ff00".into();
        add_preset("fogo_verde_teste", fogo);
        let p: Particles = serde_json::from_value(json!({"preset": "fogo_verde_teste"})).unwrap();
        assert_eq!(p.color, "#00ff00");
        assert_eq!(serde_json::to_value(&p).unwrap(), json!({"preset": "fogo_verde_teste"}));
    }
    #[test]
    fn arquivo_de_efeito_errado_explica() {
        assert!(ParticlePreset::parse(r#"{"layers": []}"#).unwrap_err().contains("sem camadas"));
        assert!(ParticlePreset::parse(r#"{"layers": [{"on_hit": [0, 2]}]}"#).unwrap_err().contains("on_hit"));
        assert!(ParticlePreset::parse(r#"{"layers": [{"rat": 2}]}"#).is_err());
    }
}
