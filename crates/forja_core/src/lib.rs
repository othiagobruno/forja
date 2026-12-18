//! Formato de projeto e de cena da Forja. Nao depende do motor grafico: a CLI e o MCP usam so isto.
pub mod glb;
pub mod bench;
pub mod curve;
pub mod data;
pub mod files;
pub mod history;
pub mod lang;
pub mod lightmap;
pub mod live;
pub mod merge;
pub mod native;
pub mod material_lib;
pub mod services;
pub mod ops;
pub mod material;
pub mod particles;
pub mod project;
pub mod rename;
pub mod rhai_lex;
pub mod shader;
pub mod script_api;
pub mod style;
pub mod terrain;
pub mod texture;
pub mod tiles;
pub mod timeline;
pub mod validate;
pub mod visual;
#[cfg(feature = "watch")]
pub mod watch;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub use visual::{Flicker, Quality, Sky, Tonemap, Visual, VisualPreset};
pub use material::{MaterialSpec, Materials};
pub use shader::CustomShader;
pub use particles::{Blend, EmitFrom, EmitShape, ParticlePreset, ParticleTexture, Particles};
pub use terrain::{GroundLayer, Lod, LodLevel, Terrain};

pub type V3 = [f32; 3];

fn yes() -> bool { true }
fn one() -> f32 { 1.0 }
fn v1() -> V3 { [1.0; 3] }
fn white() -> String { "#ffffff".into() }
fn is_true(b: &bool) -> bool { *b }
fn is_zero(v: &V3) -> bool { *v == [0.0; 3] }
fn is_one(v: &V3) -> bool { *v == [1.0; 3] }

/// `forja.json`, na raiz do projeto.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: String,
    /// Identificador do app nas lojas, por exemplo com.estudio.jogo
    pub bundle_id: String,
    #[serde(default = "version")]
    pub version: String,
    /// Nome da cena inicial, sem pasta nem extensao
    pub start_scene: String,
    #[serde(default)]
    pub orientation: Orientation,
    /// Icone do app: PNG quadrado dentro do projeto (ideal 1024x1024), como images/icone.png
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Idioma base do jogo (codigo de `idiomas/<codigo>.json`): vale quando falta uma traducao
    /// ou quando o aparelho fala um idioma que o jogo nao tem.
    #[serde(default = "pt", skip_serializing_if = "is_pt")]
    pub main_language: String,
    /// Tela de abertura (cor de fundo e logo), entre tocar no icone e o primeiro quadro
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub splash: Option<native::Splash>,
    /// Nome do app em outros idiomas (codigo do idioma -> nome). Sem o idioma do aparelho, vale `name`
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub names: std::collections::BTreeMap<String, String>,
    /// Ajustes do app de Android (versao minima, permissoes, bibliotecas, links...)
    #[serde(default, skip_serializing_if = "native::Android::is_default")]
    pub android: native::Android,
    /// Ajustes do app de iPhone (versao minima, aparelhos, permissoes, Info.plist...)
    #[serde(default, skip_serializing_if = "native::Ios::is_default")]
    pub ios: native::Ios,
    /// Servicos do celular: Firebase (Analytics, Crashlytics, Remote Config, mensagens), AdMob, compras no app,
    /// login e notificacoes (docs/SERVICOS_MOBILE.md)
    #[serde(default, skip_serializing_if = "services::Services::is_default")]
    pub services: services::Services,    /// Luz assada (lightmap): densidade e teto de memoria
    #[serde(default, skip_serializing_if = "is_default")]
    pub lightmap: lightmap::Settings,
}
fn version() -> String { "0.1.0".into() }
fn pt() -> String { "pt".into() }
fn is_pt(s: &String) -> bool { s == "pt" }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Orientation { #[default] Portrait, Landscape }

/// `scenes/<nome>.scene.json`
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Scene {
    #[serde(default)]
    pub settings: SceneSettings,
    #[serde(default)]
    pub objects: Vec<GameObject>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct SceneSettings {
    pub gravity: V3,
    pub sky_color: String,
    pub ambient_color: String,
    /// Luz ambiente. 80 = escuro, 400 = dia claro
    pub ambient_brightness: f32,
    /// Distancia em que a nevoa cobre tudo. null = sem nevoa
    pub fog_end: Option<f32>,
    /// Brilho antigo da cena. Prefira o componente visual na camera
    pub bloom: bool,
    /// color = uma cor so; gradient = degrade ate o horizonte; atmosphere = ceu de verdade (qualidade alta)
    #[serde(skip_serializing_if = "is_default")]
    pub sky: Sky,
    /// Cor do ceu na linha do horizonte (degrade). null = o ceu clareado
    #[serde(skip_serializing_if = "Option::is_none")]
    pub horizon_color: Option<String>,
    /// Distancia em que a nevoa comeca. null = 40% de fog_end
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fog_start: Option<f32>,
    /// Cor da nevoa. null = cor do horizonte, que acompanha a hora do dia
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fog_color: Option<String>,
    /// A luz ambiente acompanha o ceu: escurece a noite e esquenta no por do sol
    #[serde(skip_serializing_if = "is_default")]
    pub ambient_from_sky: bool,
    /// Vento em metros por segundo (x, y, z): leva fumaca, folhas, neve e chuva. Script: set_wind(x, y, z)
    #[serde(skip_serializing_if = "is_default")]
    pub wind: V3,
    /// Cena montada pela camera: regioes criadas e soltas pela distancia, e objetos longe que dormem.
    /// null = tudo sempre presente e acordado
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regions: Option<Regions>,
    /// Recorta na placa o que esta escondido atras de outro objeto (so na qualidade alta). Desligado: custou
    /// ~2,4 ms por quadro sem ganho no percurso da prova (docs/BENCH.md); ligue so numa cena que prove ganho
    #[serde(skip_serializing_if = "is_false")]
    pub occlusion: bool,
}

/// Cena em regioes (peca 20). Os objetos de cada quadrado do chao (x, z) nascem quando a camera chega perto e saem
/// quando ela se afasta, com os arquivos lidos em segundo plano e soltos da memoria. Ficam sempre: quem tem a etiqueta
/// `always`, a camera, luz do sol, terreno, rede de caminhos, multidao e objeto maior que uma regiao. Os scripts
/// recebem on_region(regiao, "entrou" ou "saiu")
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Regions {
    /// Lado de cada regiao, em metros. 0 = sem regioes (tudo presente), so o dormir abaixo
    pub size: f32,
    /// Distancia da camera ate onde as regioes ficam carregadas, em metros. Saem a 1,25 x isto
    pub load: f32,
    /// Alem desta distancia o objeto dorme: fisica, on_update e animacao param e voltam onde estavam. 0 = ninguem dorme
    pub sleep: f32,
    /// No editor tudo fica carregado; com mais objetos que isto, o editor carrega as regioes em volta da camera dele
    /// (escolher um objeto de fora carrega a regiao dele; gravar nunca perde os que nao estao carregados)
    pub editor_limit: u32,
}
impl Default for Regions { fn default() -> Self { Self { size: 64.0, load: 160.0, sleep: 0.0, editor_limit: 5000 } } }
/// Etiqueta de quem nunca sai nem dorme com as regioes (jogador, gerentes do jogo).
pub const ALWAYS_TAG: &str = "always";
fn is_default<T: Default + PartialEq>(v: &T) -> bool { *v == T::default() }
impl Default for SceneSettings {
    fn default() -> Self {
        Self { gravity: [0.0, -9.81, 0.0], sky_color: "#87b9e8".into(), ambient_color: white(),
            ambient_brightness: 300.0, fog_end: None, bloom: false, sky: Sky::Color, horizon_color: None, fog_start: None, fog_color: None,
            ambient_from_sky: false, wind: [0.0; 3], regions: None, occlusion: false }
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GameObject {
    /// Nome unico na cena. Scripts e comandos usam este nome
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// false = nao aparece no jogo, mas serve de molde para `create(id, x, y, z)` nos scripts
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub active: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// Metros, Y para cima, -Z para frente
    #[serde(default, skip_serializing_if = "is_zero")]
    pub position: V3,
    /// Graus em X, Y, Z
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: V3,
    #[serde(default = "v1", skip_serializing_if = "is_one")]
    pub scale: V3,
    /// Nao se mexe no jogo: recebe a luz assada (lightmap) das luzes com `baked`. Assar: editor (Luz, Assar luz).
    /// Precisa de forma (caixa, plano ou esfera) ou de modelo com o segundo UV (TEXCOORD_1)
    #[serde(default, rename = "static", skip_serializing_if = "is_false")]
    pub fixed: bool,
    #[serde(default)]
    pub components: Components,
}

macro_rules! components {
    ($($(#[$m:meta])* $name:ident : $ty:ty),* $(,)?) => {
        /// Cada componente aparece no maximo uma vez por objeto.
        #[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
        #[serde(deny_unknown_fields)]
        pub struct Components {
            $($(#[$m])* #[serde(default, skip_serializing_if = "Option::is_none")] pub $name: Option<$ty>,)*
        }
        impl Components {
            pub fn names(&self) -> Vec<&'static str> {
                let mut v = vec![]; $(if self.$name.is_some() { v.push(stringify!($name)); })* v
            }
        }
    };
}
components! {
    /// Forma 3D simples com material
    mesh: Mesh,
    /// Modelo 3D .glb ou .gltf
    model: Model,
    /// IK de 2 ossos: mao ou pe preso a um objeto, ou pisando no chao. Precisa de model
    ik: Ik,
    /// Material por parte do modelo (no ou material do .glb; "*" = todas; numa malha, "*"). Troca cor, metalico,
    /// aspereza, verniz, brilho, transparencia e textura. No script: set_material(id, parte, mapa) e reset_material
    materials: Materials,
    /// Shader do projeto (.wgsl) no lugar do material: agua, ceu, brilho, o que o arquivo desenhar. Os parametros
    /// declarados no arquivo (// @param) aparecem aqui. No script: set_shader_param(id, nome, valor)
    shader: CustomShader,
    /// Este objeto e uma parte do modelo de outro (um no do .glb: porta, tampa, torre, helice). Sai do lugar em que esta no
    /// modelo e vira objeto comum: move, gira, recebe script, corpo, colisao e junta. No script: split_part
    model_part: ModelPart,
    /// Imagem 2D no mundo, sem luz
    sprite: Sprite,
    /// Mapa 2D feito de blocos de uma imagem. Ja tem colisao, sem precisar de collider
    tilemap: Tilemap,
    /// Terreno de uma imagem de relevo (claro = alto), com ate 4 texturas misturadas e pedacos mais simples de longe.
    /// Ja tem colisao. No script: terrain_height(id, x, z)
    terrain: Terrain,
    /// Versoes mais leves do Modelo 3D, trocadas sozinhas pela distancia da camera, com passagem suave
    lod: Lod,
    light: Light,
    camera: Camera,
    /// Perfil visual da camera (no mesmo objeto): tonemapping, brilho, cor, vinheta, desfoque e estilos prontos
    visual: Visual,
    /// Camera de cinema, no mesmo objeto da camera: segue com suavidade e limites, olha para um objeto e abre a cena
    /// com fade. No script: camera_follow, camera_look_at, shake, camera_zoom, camera_to e fade_screen
    camera_rig: CameraRig,
    /// Trilho de camera: passeio por pontos, para abertura e vitrine. No script: play_rail(id) e stop_rail()
    camera_rail: CameraRail,
    /// Camera extra que desenha numa imagem na tela (retrovisor, mapa visto de cima, camera de seguranca, janela
    /// dentro da tela). Fica num objeto qualquer: aponta para onde o objeto aponta. set_visible mostra e esconde
    camera_view: CameraView,
    rigidbody: Rigidbody,
    collider: Collider,
    /// Carro. Precisa de rigidbody dynamic, collider e rodas como objetos filhos
    vehicle: Vehicle,
    /// Prende este corpo a outro objeto ou a um ponto do mundo
    joint: Joint,
    /// Anda sozinho ate um ponto ou atras de outro objeto, desviando do que esta parado
    nav_agent: NavAgent,
    /// Rede de caminhos: pontos ligados entre si, por onde qualquer objeto anda (pessoa, veiculo, animal, inimigo).
    /// Fica num objeto qualquer. No script: roam, travel, find_path e hold_path
    path_graph: PathGraph,
    /// Povoa uma rede de caminhos em volta da camera com copias de moldes, sempre as mesmas, reaproveitadas:
    /// quem fica longe reaparece perto, fora da vista. No script: set_crowd(id, quantidade)
    crowd: Crowd,
    script: Script,
    audio: Audio,
    particles: Particles,
    /// Fita que fica por onde o objeto passou: pneu, espada, projetil
    trail: Trail,
    /// Animacao com marcas no tempo (keyframes) por campo: posicao, giro, escala, cor, luz e transparencia
    timeline: timeline::Timeline,
    /// Texto na tela
    text: Text,
    /// Botao de toque na tela
    button: Button,
    /// Joystick virtual na tela
    joystick: Joystick,
    /// Inclinacao do aparelho lida como um joystick: axis(action) da x e y de -1 a 1
    tilt: Tilt,
    /// Barra de progresso na tela (vida, energia)
    bar: Bar,
    /// Imagem na tela. Com slice, os cantos ficam do mesmo tamanho em qualquer tamanho (9 fatias). Os filhos
    /// de tela ficam dentro dela
    image: UiImage,
    /// Painel na tela: fundo, cantos redondos e margem. Os filhos de tela ficam dentro e andam junto; por cima do
    /// jogo, bloqueia o toque no que esta atras. set_visible mostra e esconde com os filhos
    panel: Panel,
    /// Lista que rola com o dedo: repete um molde para cada item de set_list, e so desenha os visiveis.
    /// No script: set_list, list_tapped e scroll_to
    list: List,
    /// Campo de texto na tela: tocar e digitar. No script: field_text, set_field_text e field_done
    text_field: TextField,
    /// Abas: uma fileira de botoes que mostra uma pagina (objeto) por vez. No script: tab e set_tab
    tabs: Tabs,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Shape { Box, Sphere, Capsule, Cylinder, Cone, Plane, Torus }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Mesh {
    pub shape: Shape,
    /// Largura, altura, profundidade em metros
    #[serde(default = "v1")]
    pub size: V3,
    /// #rrggbb ou #rrggbbaa
    #[serde(default = "white")]
    pub color: String,
    #[serde(default)]
    pub metallic: f32,
    #[serde(default = "rough")]
    pub roughness: f32,
    /// Brilho proprio. 0 = nenhum; acima de 1 aparece com bloom
    #[serde(default)]
    pub emissive: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<String>,
    /// Metros por repeticao da textura: chao de 20 m com 2 repete a imagem 10 x 10 vezes. 0 = estica a imagem no objeto
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub texture_tile: f32,
    /// Material pronto aplicado (materials/<nome>.material.json ou a biblioteca). So etiqueta: os valores estao
    /// nos campos acima, e mexer neles depois deixa o objeto "Personalizado"
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
}
fn rough() -> f32 { 0.7 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Model {
    pub path: String,
    /// Animacao do arquivo que toca em repeticao, pelo nome (ou numero, a partir de 0)
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "name_or_number")]
    #[schemars(with = "Option<String>")]
    pub animation: Option<String>,
    /// 1 = normal, 2 = o dobro
    #[serde(default = "one")]
    pub animation_speed: f32,
    /// Outros .glb so com animacoes (Mixamo "Without Skin") que tocam neste modelo, casando os ossos pelo nome.
    /// O arquivo e lido uma vez e dividido por todos os objetos. Nome repetido: vale o do proprio modelo
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations_from: Vec<String>,
    /// Conjuntos de animacao trocaveis pelo nome: cada um e um .glb so com animacoes, como em animations_from.
    /// As animacoes do conjunto ativo valem por cima das de mesmo nome ("andar" de outro jeito). Todos sao lidos
    /// no comeco, entao a troca e na hora, com mistura. No script: set_animation_set(id, nome)
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub animation_sets: BTreeMap<String, String>,
    /// Conjunto ativo no comeco, pelo nome. Vazio = nenhum
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation_set: Option<String>,
}
impl Default for Model {
    fn default() -> Self { Self { path: String::new(), animation: None, animation_speed: 1.0, animations_from: vec![], animation_sets: BTreeMap::new(), animation_set: None } }
}
impl Model {
    /// Arquivos de animacao alem do modelo: animations_from e depois os conjuntos.
    pub fn animation_files(&self) -> impl Iterator<Item = &String> { self.animations_from.iter().chain(self.animation_sets.values()) }
}

/// IK de 2 ossos: a ponta (mao ou pe) vai ate um objeto ou pisa no chao, dobrando os dois ossos de cima dela
/// (cotovelo e ombro, joelho e coxa) no mesmo plano em que a animacao ja dobra. Roda depois da animacao, so nos
/// objetos com este componente. No script: set_ik(id, osso, opcoes)
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ik {
    #[serde(default)]
    pub chains: Vec<IkChain>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IkChain {
    /// Osso da ponta, pelo nome no .glb (mao ou pe). "mixamorig:RightHand" e "RightHand" valem o mesmo
    pub bone: String,
    /// Objeto que a ponta segue. Vazio = pisa no chao embaixo dela, inclinando com a rampa (o quadril desce se
    /// precisar)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// De 0 a 1: 0 = so a animacao, 1 = ponta no alvo
    #[serde(default = "one")]
    pub weight: f32,
    /// Metros somados ao ponto do alvo, no espaco do alvo (no chao: para cima)
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset: V3,
}
/// A posicao, o giro e a escala vem do modelo; os do objeto so valem se a parte nao existir.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModelPart {
    /// id do objeto que tem o model
    #[serde(default)]
    pub of: String,
    /// Nome do no no arquivo .glb
    #[serde(default)]
    pub part: String,
}
/// Cenas antigas guardavam o numero da animacao.
fn name_or_number<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum X { N(u32), S(String) }
    Ok(Option::<X>::deserialize(d)?.map(|x| match x { X::N(n) => n.to_string(), X::S(s) => s }))
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sprite {
    pub image: String,
    #[serde(default = "one")]
    pub width: f32,
    #[serde(default = "one")]
    pub height: f32,
    #[serde(default = "white")]
    pub color: String,
    /// Espelha na horizontal. O script muda com set_flip
    #[serde(default)]
    pub flip_x: bool,
    #[serde(default)]
    pub flip_y: bool,
    /// Pixels nitidos, sem borrar. Para pixel art
    #[serde(default)]
    pub pixel_art: bool,
    /// Quadros lado a lado na imagem
    #[serde(default = "one_u")]
    pub columns: u32,
    /// Linhas de quadros na imagem
    #[serde(default = "one_u")]
    pub rows: u32,
    /// Quadros por segundo
    #[serde(default = "fps")]
    pub fps: f32,
    /// Sequencias com nome, como andar e pular. Sem nenhuma, passam todos os quadros
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<Frames>,
    /// Qual sequencia toca no comeco. Vazio = a primeira
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<String>,
}
fn one_u() -> u32 { 1 }
fn fps() -> f32 { 10.0 }
impl Sprite { pub fn frames(&self) -> u32 { self.columns.max(1) * self.rows.max(1) } }

/// Sequencia de quadros de uma imagem. Os quadros contam da esquerda para a direita e de cima para baixo, a partir de 0.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Frames {
    pub name: String,
    pub from: u32,
    pub to: u32,
}
impl Default for Frames { fn default() -> Self { Self { name: "andar".into(), from: 0, to: 0 } } }

/// Mapa de blocos no plano XY. A posicao do objeto e o canto de cima, a esquerda; o mapa segue para a direita e para baixo.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tilemap {
    /// Imagem com os blocos, lado a lado
    pub image: String,
    /// Blocos lado a lado na imagem
    #[serde(default = "one_u")]
    pub columns: u32,
    /// Linhas de blocos na imagem
    #[serde(default = "one_u")]
    pub rows: u32,
    /// Lado de cada bloco no jogo, em metros
    #[serde(default = "one")]
    pub tile_size: f32,
    /// Uma linha de texto por linha do mapa, de cima para baixo. Cada letra e um bloco da imagem, contado da esquerda para a
    /// direita e de cima para baixo: . = vazio, 0 a 9 = blocos 0 a 9, a a z = 10 a 35, A a Z = 36 a 61
    #[serde(default)]
    pub map: Vec<String>,
    /// Letras dos blocos que bloqueiam, como "012a". Sem isto, todos bloqueiam; vazio, nenhum
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solid_tiles: Option<String>,
    #[serde(default = "half")]
    pub friction: f32,
    /// Pixels nitidos, sem borrar
    #[serde(default = "yes")]
    pub pixel_art: bool,
}

/// Comanda o proprio corpo: com rigidbody dynamic ele empurra e cai; kinematic ou sem corpo, segue o chao.
/// No script: go_to(id, x, y, z), follow(id, id2) e stop(id); on_arrive() e on_no_path() avisam o resultado.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct NavAgent {
    /// id de quem ele persegue desde o comeco. Sem isto, espera o script mandar
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<String>,
    /// Metros por segundo
    pub speed: f32,
    /// Metros do centro ate o lado. So passa onde cabe
    pub agent_radius: f32,
    /// Altura livre que precisa para passar, em metros
    pub agent_height: f32,
    /// Para a esta distancia do alvo, em metros
    pub stop_distance: f32,
    /// Degrau mais alto que sobe, em metros
    pub max_climb: f32,
    /// Rampa mais inclinada que sobe, em graus
    pub max_slope: f32,
    /// Vira a frente para onde anda. Em jogo 2D nao gira
    pub turn: bool,
}
impl Default for NavAgent {
    fn default() -> Self { Self { follow: None, speed: 3.0, agent_radius: 0.4, agent_height: 1.8, stop_distance: 0.5, max_climb: 0.3, max_slope: 45.0, turn: true } }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum LightKind { Directional, Point, Spot }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Light {
    pub kind: LightKind,
    #[serde(default = "white")]
    pub color: String,
    /// directional: lux (10000 = dia). point e spot: lumens (100000 = forte)
    pub intensity: f32,
    #[serde(default = "range")]
    pub range: f32,
    /// Abertura do spot em graus
    #[serde(default = "angle")]
    pub angle: f32,
    #[serde(default)]
    pub shadows: bool,
    /// So directional: ponto do mundo para onde o sol aponta. Mover o objeto muda de onde vem a luz e a sombra.
    /// null = vale a rotacao do objeto; sem rotacao, aponta para [0, 0, 0]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<V3>,
    /// So directional: hora do dia, de 0 a 24 (6 nasce, 12 meio-dia, 18 se poe). Gira o sol e muda a cor; a
    /// rotacao Y do objeto escolhe de onde ele nasce. null = o sol fica na rotacao do objeto
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_of_day: Option<f32>,
    /// Segundos para passar um dia inteiro (com time_of_day). 0 = a hora fica parada
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub day_seconds: f32,
    /// Luz que pisca: torch (tocha), pulse (pulsar), broken (falhando) ou siren (giroflex). Uma malha com brilho
    /// (emissive) no mesmo objeto pisca junto
    #[serde(default, skip_serializing_if = "is_default")]
    pub flicker: Flicker,
    /// Vezes por segundo que a luz pisca
    #[serde(default = "flicker_speed", skip_serializing_if = "is_flicker_speed")]
    pub flicker_speed: f32,
    /// Quanto a luz cai ao piscar: 0 = parada, 1 = apaga de vez
    #[serde(default = "half", skip_serializing_if = "is_half")]
    pub flicker_amount: f32,
    /// Atraso no ciclo do piscar, de 0 a 1: no giroflex, vermelho com 0 e azul com 0,5 se revezam
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub flicker_offset: f32,    /// Luz assada nos objetos `static` (lightmap): neles a luz e a sombra difusas vem do arquivo assado e no jogo
    /// fica so o brilho. Nos outros objetos ela continua em tempo real
    #[serde(default, skip_serializing_if = "is_false")]
    pub baked: bool,
}
fn range() -> f32 { 20.0 }
fn is_one_f(v: &f32) -> bool { *v == 1.0 }
fn is_zero_f(v: &f32) -> bool { *v == 0.0 }
fn flicker_speed() -> f32 { 4.0 }
fn is_flicker_speed(v: &f32) -> bool { *v == 4.0 }
fn is_half(v: &f32) -> bool { *v == 0.5 }
fn angle() -> f32 { 45.0 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Camera {
    /// Graus na vertical
    pub fov: f32,
    /// Altura visivel em metros; liga a camera 2D (ortografica)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orthographic: Option<f32>,
    /// id do objeto para seguir, mantendo a distancia inicial
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<String>,
    /// Rapidez ao seguir. Maior = mais colado
    pub follow_speed: f32,
}
impl Default for Camera {
    fn default() -> Self { Self { fov: 60.0, orthographic: None, follow: None, follow_speed: 8.0 } }
}

/// Camera de cinema. Fica no objeto que tem `camera`; com ela, `camera.follow` deixa de valer.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct CameraRig {
    /// id do objeto que a camera segue
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<String>,
    /// Distancia da camera ate o alvo, em metros. Sem isto, mantem a distancia do comeco. Com behind, conta na frente do
    /// alvo: [0, 2.5, 7] = 7 m atras e 2,5 m acima
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<V3>,
    /// Fica atras do alvo e gira junto quando ele vira (camera que segue por tras)
    pub behind: bool,
    /// Com behind: segundos para a camera acompanhar a virada do alvo. Maior = mais atraso na curva
    pub turn_smooth: f32,
    /// Graus que a camera inclina na curva, como num carro de verdade. 0 = sem balanco
    pub lean: f32,
    /// Segundos para alcancar o alvo. 0 = colado, 0,3 = suave, 1 = preguicoso
    pub smooth: f32,
    /// Folga em metros: o alvo anda isto sem a camera mexer
    pub dead_zone: f32,
    /// Segundos de adianto: a camera vai na frente, para onde o alvo esta indo. 0 = sem adianto
    pub look_ahead: f32,
    /// Canto minimo que a camera nao passa (x, y, z)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min: Option<V3>,
    /// Canto maximo que a camera nao passa (x, y, z)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<V3>,
    /// id do objeto para onde a camera olha
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_at: Option<String>,
    /// Altura acima do centro do alvo para onde olha, em metros (a cabeca, nao o pe)
    pub look_height: f32,
    /// Segundos para virar ate o alvo. 0 = na hora
    pub look_smooth: f32,
    /// Segundos de fade do preto quando a cena comeca. 0 = sem fade
    pub fade_in: f32,
    /// Nao atravessa parede: chega mais perto do alvo quando algo fica no meio e volta devagar
    pub collide: bool,
    /// O jogador gira a camera em volta do alvo arrastando o dedo (ou o mouse) fora dos controles; pinca aproxima
    pub player_orbit: bool,
    /// Joystick (acao) que gira a camera em volta do alvo
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_action: Option<String>,
    /// Segundos sem mexer na camera para ela voltar sozinha para tras do alvo quando ele anda. 0 = nunca
    pub recenter: f32,
    /// Com desfoque (visual.depth_of_field), o foco acompanha o alvo e muda de um para outro nos cortes
    pub auto_focus: bool,
    /// id do objeto em foco. Sem isto, o alvo do plano, de look_at ou de follow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus: Option<String>,
}
impl Default for CameraRig {
    fn default() -> Self {
        Self { follow: None, offset: None, behind: false, turn_smooth: 0.4, lean: 0.0, smooth: 0.3, dead_zone: 0.0, look_ahead: 0.0, min: None, max: None, look_at: None, look_height: 0.0, look_smooth: 0.15, fade_in: 0.0,
            collide: true, player_orbit: false, look_action: None, recenter: 2.0, auto_focus: true, focus: None }
    }
}

/// Um plano de camera: tipo pronto que acompanha um alvo, ou um objeto da cena. Serve na lista `shots` do run e em
/// `camera_shot` no script.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CameraShot {
    /// Segundos desde o comeco do run em que o plano entra (so na lista `shots`)
    #[serde(default)]
    pub at: f32,
    /// chase (atras, com atraso), side (lateral), top (de cima), low (rasante), orbit (gira em volta), fixed (parada
    /// olhando o alvo), dolly (aproxima), crane (sobe), mount (presa ao alvo, sem atraso, no deslocamento `point`) ou
    /// free (livre: gira com o dedo em volta de um ponto que anda pelo joystick `action`); ou o id de um objeto (ponto de vista, ou trilho com
    /// camera_rail); ou o id da propria camera, para voltar ao normal
    pub camera: String,
    /// id do objeto que o plano acompanha (tipos prontos)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    /// cut = corte seco; blend = passa suave em `secs`
    #[serde(default)]
    pub transition: Transition,
    /// Segundos da troca suave (blend)
    #[serde(default = "one")]
    pub secs: f32,
    /// Distancia ate o alvo, em metros. Sem isto, a de cada tipo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<f32>,
    /// Altura acima do alvo, em metros
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<f32>,
    /// Lente: graus na vertical (menor = mais perto, como teleobjetiva)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fov: Option<f32>,
    /// dolly: distancia final; crane: altura final
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<f32>,
    /// dolly e crane: segundos do movimento; orbit: graus por segundo quando ninguem mexe (0 = parada)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
    /// fixed: ponto do mundo onde a camera fica (sem isto, um ponto na frente do alvo); mount: deslocamento no alvo,
    /// em metros (x, y, z; -z e a frente)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point: Option<V3>,
    /// Inclinacao da imagem em graus (plano holandes)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<f32>,
    /// free: joystick (acao) que anda com o centro da camera pelo chao
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// Camera lenta a partir deste plano: 1 = normal, 0.3 = lenta. Sem isto, mantem a de antes
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_scale: Option<f32>,
}
impl Default for CameraShot {
    fn default() -> Self { Self { at: 0.0, camera: "chase".into(), target: None, transition: Transition::Cut, secs: 1.0, distance: None, height: None, fov: None, to: None, speed: None, point: None, roll: None, action: None, time_scale: None } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Transition { #[default] Cut, Blend }
/// Tipos prontos de plano.
pub const SHOT_KINDS: [&str; 10] = ["chase", "side", "top", "low", "orbit", "fixed", "dolly", "crane", "mount", "free"];

/// Camera extra que desenha numa imagem na tela. So fica ligada nos quadros em que redesenha (`fps`), sem
/// suavizacao de bordas, numa imagem pequena: fica leve.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct CameraView {
    /// Graus na vertical
    pub fov: f32,
    /// Altura visivel em metros; liga a camera 2D (ortografica), como num mapa visto de cima
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orthographic: Option<f32>,
    /// id do objeto que a camera acompanha. Sem isto, fica onde o objeto dela esta (filho de um carro, anda junto)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follow: Option<String>,
    /// Com follow: distancia ate o alvo, em metros. [0, 100, 0] = 100 m acima
    pub follow_offset: V3,
    /// Com follow: gira com o alvo (so o giro de lado, sem inclinar)
    pub follow_turn: bool,
    /// Canto da tela
    pub anchor: Anchor,
    /// Deslocamento do canto, em pontos da tela (x positivo vai para a direita: no canto direito, use negativo)
    pub offset: [f32; 2],
    /// Largura e altura na tela, em pontos
    pub size: [f32; 2],
    /// Redondo
    pub round: bool,
    /// Espelhada de lado, como um retrovisor
    pub mirror: bool,
    /// Cor da borda. "" = sem borda
    pub border_color: String,
    /// Vezes por segundo que redesenha. Menos = mais leve; 0 = todo quadro
    pub fps: f32,
    /// Pixels da imagem na altura (a largura segue o formato de size)
    pub resolution: u32,
}
impl Default for CameraView {
    fn default() -> Self {
        Self { fov: 60.0, orthographic: None, follow: None, follow_offset: [0.0; 3], follow_turn: false, anchor: Anchor::TopRight, offset: [-16.0, 16.0], size: [200.0, 200.0],
            round: false, mirror: false, border_color: "#ffffffc0".into(), fps: 10.0, resolution: 256 }
    }
}

/// Trilho de camera. Fica num objeto qualquer (pode ser vazio); os pontos contam a partir da posicao dele,
/// entao mover o objeto move o trilho inteiro. A camera passa por todos os pontos numa curva suave.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct CameraRail {
    /// Pontos por onde a camera passa, em ordem, em metros a partir do objeto. Precisa de pelo menos 2
    pub points: Vec<V3>,
    /// Segundos do comeco ao fim
    pub duration: f32,
    /// Comeca sozinho quando a cena abre
    pub autoplay: bool,
    /// Volta ao comeco e repete ate stop_rail()
    pub looped: bool,
    /// id do objeto para onde a camera olha no passeio. Sem isto, olha para onde o trilho vai
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look_at: Option<String>,
    /// Ritmo do passeio: linear, smooth (comeca e termina devagar) e as outras curvas
    pub curve: curve::Curve,
    /// Segundos para voltar a camera normal no fim. 0 = fica parada no ultimo ponto
    pub blend_time: f32,
}
impl Default for CameraRail {
    fn default() -> Self { Self { points: vec![], duration: 6.0, autoplay: true, looped: false, look_at: None, curve: curve::Curve::Smooth, blend_time: 1.0 } }
}
impl CameraRail {
    /// Caminho suave por todos os pontos, `seg` pedacos por trecho, nas coordenadas do objeto do trilho.
    pub fn curve(&self, seg: usize) -> Vec<V3> { catmull_rom(&self.points, seg) }
}
/// Curva Catmull-Rom que passa por todos os pontos: o caminho do trilho de camera, no jogo e no editor.
pub fn catmull_rom(pts: &[V3], seg: usize) -> Vec<V3> {
    let n = pts.len();
    if n < 2 { return pts.to_vec(); }
    let seg = seg.max(1);
    let mut out = Vec::with_capacity((n - 1) * seg + 1);
    for i in 0..n - 1 {
        let p = |j: isize| pts[(i as isize + j).clamp(0, n as isize - 1) as usize];
        let (p0, p1, p2, p3) = (p(-1), p(0), p(1), p(2));
        for k in 0..seg {
            let (t, t2, t3) = { let t = k as f32 / seg as f32; (t, t * t, t * t * t) };
            out.push(std::array::from_fn(|a| 0.5 * (2.0 * p1[a] + (p2[a] - p0[a]) * t + (2.0 * p0[a] - 5.0 * p1[a] + 4.0 * p2[a] - p3[a]) * t2 + (3.0 * p1[a] - p0[a] - 3.0 * p2[a] + p3[a]) * t3)));
        }
    }
    out.push(pts[n - 1]);
    out
}

/// Rede de caminhos. Quem anda nela guarda distancia de quem vai na frente, espera a vez no cruzamento e desvia do
/// que estiver parado no caminho.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct PathGraph {
    /// Pontos em metros a partir do objeto, na altura do chao. O numero do ponto e a posicao dele na lista, a partir de 0
    pub points: Vec<V3>,
    /// Que ponto liga com qual
    pub links: Vec<PathLink>,
    /// Metros a direita da linha para quem anda numa ligacao de mao dupla (negativo = esquerda). 0 = todos na linha
    pub side: f32,
    /// Metros antes do ponto em que a curva comeca; e tambem onde se espera a vez no cruzamento
    pub corner: f32,
    /// Ate quantos metros pode sair da linha para desviar de um obstaculo. 0 = so espera
    pub room: f32,
}
impl Default for PathGraph {
    fn default() -> Self { Self { points: vec![], links: vec![], side: 1.0, corner: 3.0, room: 1.5 } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct PathLink {
    /// Numero de um dos pontos, a partir de 0
    pub a: u32,
    /// Numero do outro ponto
    pub b: u32,
    /// Mao unica: so se anda de a para b
    #[serde(default, skip_serializing_if = "is_false")]
    pub one_way: bool,
    /// Velocidade maxima neste trecho, em metros por segundo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
    /// No cruzamento, quem vem da ligacao de numero maior passa primeiro. Iguais: quem chegou antes
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub priority: i32,
}
fn is_false(v: &bool) -> bool { !v }
fn is_zero_i(v: &i32) -> bool { *v == 0 }

/// Gente, veiculos ou bichos numa rede de caminhos, so em volta de quem joga.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Crowd {
    /// id do objeto com path_graph
    pub graph: String,
    /// ids dos moldes, sorteados (objetos da cena com active false)
    pub templates: Vec<String>,
    /// Quantos ao mesmo tempo. E tambem o maximo que existe na memoria
    pub count: u32,
    /// Metros: ninguem aparece mais perto que isto, para nao surgir na cara do jogador
    pub near: f32,
    /// Metros: mais longe que isto, sai dali e reaparece mais perto
    pub far: f32,
    /// id do objeto que fica no centro. Sem isto, a camera
    #[serde(skip_serializing_if = "Option::is_none")]
    pub around: Option<String>,
    /// Velocidade minima e maxima em metros por segundo: cada um sorteia a sua
    pub speed: [f32; 2],
    /// Animacao do molde enquanto anda
    #[serde(skip_serializing_if = "Option::is_none")]
    pub move_animation: Option<String>,
    /// Animacao do molde enquanto espera
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idle_animation: Option<String>,
}
impl Default for Crowd {
    fn default() -> Self { Self { graph: String::new(), templates: vec![], count: 20, near: 25.0, far: 80.0, around: None, speed: [1.2, 1.8], move_animation: None, idle_animation: None } }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BodyKind { Dynamic, Static, Kinematic }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rigidbody {
    pub kind: BodyKind,
    #[serde(default = "one")]
    pub mass: f32,
    #[serde(default = "one")]
    pub gravity_scale: f32,
    #[serde(default)]
    pub linear_damping: f32,
    #[serde(default)]
    pub angular_damping: f32,
    #[serde(default)]
    pub lock_rotation: bool,
    /// Prende o corpo no plano XY, para jogos 2D
    #[serde(default)]
    pub lock_2d: bool,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Fit { Hull, Exact }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Collider {
    /// Sem este campo, usa a forma e o tamanho do mesh, ou o contorno do model
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<Shape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<V3>,
    /// Como seguir o model: hull (padrao; contorno sem buracos, leve) ou exact (cada triangulo; so para o que nao e dynamic).
    /// Personagem animado: prefira shape capsule
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit>,
    /// true = detecta o contato sem bloquear (moeda, linha de chegada)
    #[serde(default)]
    pub sensor: bool,
    #[serde(default = "half")]
    pub friction: f32,
    /// 0 = nao quica, 1 = quica por completo
    #[serde(default)]
    pub bounce: f32,
}
fn half() -> f32 { 0.5 }

/// Junta entre este corpo e outro. Na cena, ponha os dois ja na posicao em que ficam presos.
/// No script: attach(id, id2) prende, detach(id) solta e set_motor(id, velocidade) move.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Joint {
    pub kind: JointKind,
    /// id do outro objeto, que tambem precisa de rigidbody. Sem isto, prende no mundo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Ponto preso, em metros a partir do centro deste objeto. Numa porta, a borda da dobradica
    #[serde(default)]
    pub anchor: V3,
    /// Ponto preso no outro objeto, a partir do centro dele. Sem isto, usa o mesmo lugar de anchor
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_anchor: Option<V3>,
    /// hinge: em volta de que eixo gira. slider: para que lado corre
    #[serde(default = "up")]
    pub axis: V3,
    /// Limite de baixo: graus na hinge, metros no slider
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f32>,
    /// Limite de cima: graus na hinge, metros no slider
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f32>,
    /// rope e spring: comprimento em metros. Sem isto, a distancia que eles tem na cena
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<f32>,
    /// Liga o motor: graus por segundo na hinge, metros por segundo no slider. 0 = segura parado
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motor_speed: Option<f32>,
    /// Forca maxima do motor. Sem isto, nada segura o motor
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motor_force: Option<f32>,
    /// Balancos por segundo da mola. 1 = mole, 4 = dura. Nao depende da massa
    #[serde(default = "spring_hz")]
    pub spring_hz: f32,
    /// 0 = balanca para sempre, 0.3 = normal, 1 = nao balanca
    #[serde(default = "spring_damping")]
    pub spring_damping: f32,
    /// Quebra quando a forca passa disto, em newtons. Segurar 1 kg pede cerca de 10
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub break_force: Option<f32>,
    /// Os dois objetos batem um no outro
    #[serde(default)]
    pub collide: bool,
}
fn up() -> V3 { [0.0, 1.0, 0.0] }
fn spring_hz() -> f32 { 2.0 }
fn spring_damping() -> f32 { 0.3 }

/// fixed = colado; hinge = dobradica, gira num eixo; slider = trilho, corre num eixo; rope = corda; spring = mola; ball = engate de
/// reboque, gira para todo lado
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JointKind { Fixed, Hinge, Slider, Rope, Spring, Ball }

/// Carro com suspensao. A frente e -Z. Use drive(id, acelerador, volante, freio) no script.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Vehicle {
    /// Rodas: objetos filhos sem colisor, na posicao em que ficam com o carro parado
    pub wheels: Vec<Wheel>,
    #[serde(default = "wheel_radius")]
    pub wheel_radius: f32,
    /// Forca total do motor, em newtons. 8 vezes a massa = carro comum; 15 vezes = esportivo
    #[serde(default = "engine_force")]
    pub engine_force: f32,
    #[serde(default = "brake_force")]
    pub brake_force: f32,
    /// Metros por segundo. 30 = 108 km/h
    #[serde(default = "max_speed")]
    pub max_speed: f32,
    /// Angulo maximo do volante, em graus
    #[serde(default = "max_steer")]
    pub max_steer: f32,
    /// Aderencia dos pneus. 0.5 = gelo, 1.5 = asfalto, 3 = arcade
    #[serde(default = "grip")]
    pub grip: f32,
    /// Quanto a roda sobe ao passar em um buraco, em metros
    #[serde(default = "travel")]
    pub suspension_travel: f32,
    /// Dureza: 1.5 = macia, 2.5 = normal, 4 = dura. Nao depende da massa
    #[serde(default = "suspension_hz")]
    pub suspension_hz: f32,
    /// 0.2 = balanca muito, 0.6 = normal, 1 = sem balanco
    #[serde(default = "suspension_damping")]
    pub suspension_damping: f32,
    /// Aderencia que sobra quando o pneu ja esta escorregando: 1 = a mesma, 0.5 = metade (a traseira segue solta)
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub slide_grip: f32,
    /// Controle de estabilidade: graus que o veiculo pode andar de lado antes de se endireitar sozinho. 0 = desligado
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub stability: f32,
    /// Veiculo de 2 rodas: fica em pe e inclina na curva ate este angulo, em graus (moto e bicicleta: 45). 0 = desligado
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub balance: f32,
    /// Marchas: ate que parte da velocidade maxima vai cada uma, em ordem. Vazio = 5 marchas comuns
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gears: Vec<f32>,
    /// Giro do motor parado e no limite, por minuto
    #[serde(default = "rpm", skip_serializing_if = "is_rpm")]
    pub rpm: [f32; 2],
    /// Curva do motor: pontos [giro de 0 a 1, forca de 0 a 1]. Vazio = forca igual em todo giro
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub engine_curve: Vec<[f32; 2]>,
}
fn rpm() -> [f32; 2] { [900.0, 7000.0] }
fn is_rpm(v: &[f32; 2]) -> bool { *v == rpm() }
fn wheel_radius() -> f32 { 0.35 }
fn engine_force() -> f32 { 9000.0 }
fn brake_force() -> f32 { 14000.0 }
fn max_speed() -> f32 { 30.0 }
fn max_steer() -> f32 { 32.0 }
fn grip() -> f32 { 1.8 }
fn travel() -> f32 { 0.2 }
fn suspension_hz() -> f32 { 2.2 }
fn suspension_damping() -> f32 { 0.6 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Wheel {
    /// id do objeto filho que aparece como roda
    pub object: String,
    /// Vira com o volante
    #[serde(default)]
    pub steer: bool,
    /// Recebe a forca do motor
    #[serde(default)]
    pub drive: bool,
    /// Quanto esta roda vira, em graus. Vazio = max_steer; negativo = vira para o lado contrario (eixo de tras de um caminhao)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steer_angle: Option<f32>,
    /// Raio desta roda, em metros. Vazio = wheel_radius
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    /// Largura, em vezes a do modelo da roda
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub width: f32,
    /// Afasta a roda do corpo, em metros
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub wheel_offset: f32,
    /// Dureza da suspensao desta roda. Vazio = a do veiculo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspension_hz: Option<f32>,
    /// Quanto a suspensao desta roda segura o balanco. Vazio = a do veiculo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspension_damping: Option<f32>,
    /// Curso da suspensao desta roda, em metros. Vazio = o do veiculo
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suspension_travel: Option<f32>,
    /// Cambagem em graus: negativo = o topo da roda cai para dentro
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub camber: f32,
    /// Aderencia desta roda, em vezes: 0.7 = 30% menos que as outras
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub grip: f32,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Script {
    /// Caminho do arquivo .rhai
    pub path: String,
    /// Valores lidos no script como this.params.nome
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Audio {
    /// .ogg ou .wav
    pub path: String,
    #[serde(default = "one")]
    pub volume: f32,
    #[serde(default)]
    pub looped: bool,
    /// Tom: 1 = o do arquivo, 2 = uma oitava acima e duas vezes mais rapido
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub pitch: f32,
    /// Canal de volume: effects, music, voice ou um nome do jogo. No script: channel_volume(canal, volume)
    #[serde(default = "effects", skip_serializing_if = "is_effects")]
    pub channel: String,
    /// Metros em que o som some. 0 = toca igual em qualquer lugar
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub far: f32,
    /// Metros ate onde ele ainda esta no volume cheio
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub near: f32,
    /// Curva da distancia: 1 = reta, 2 = cai rapido perto, 0.5 = segura e some no fim
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub falloff: f32,
    /// Quanto o som perde os agudos de longe: 0 = nada, 1 = bem abafado
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub far_muffle: f32,
    /// Segundos para subir do silencio no comeco
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub fade_in: f32,
    /// Batidas por minuto, para sound_info contar a batida. Vazio = a etiqueta BPM do .ogg, se houver
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bpm: Option<f32>,
}
fn effects() -> String { "effects".into() }
fn is_effects(v: &String) -> bool { v == "effects" }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Trail {
    /// Segundos ate sumir
    pub lifetime: f32,
    /// Largura na ponta nova, em metros
    pub width: f32,
    /// Largura na ponta velha, antes de sumir
    pub width_end: f32,
    pub color: String,
    /// Brilho proprio. Acima de 0 aparece com bloom
    pub emissive: f32,
    /// true = deitado no chao, como marca de pneu. false = virado para a camera
    pub flat: bool,
    /// Comeca ligado. O script liga e desliga com set_trail(id, ligado)
    pub on: bool,
}
impl Default for Trail {
    fn default() -> Self { Self { lifetime: 0.5, width: 0.3, width_end: 0.0, color: "#ffffff".into(), emissive: 0.0, flat: false, on: true } }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    #[default] TopLeft, Top, TopRight, Left, Center, Right, BottomLeft, Bottom, BottomRight,
}
impl Anchor {
    /// Fracao da tela, com 0,0 no canto superior esquerdo
    pub fn fraction(self) -> [f32; 2] {
        use Anchor::*;
        let x = match self { TopLeft | Left | BottomLeft => 0.0, Top | Center | Bottom => 0.5, _ => 1.0 };
        let y = match self { TopLeft | Top | TopRight => 0.0, Left | Center | Right => 0.5, _ => 1.0 };
        [x, y]
    }
}

/// Lado menor da tela, em pontos de projeto. Toda interface e escalada a partir dele.
pub const UI_SHORT_SIDE: f32 = 390.0;

/// Margem [cima, direita, baixo, esquerda] livre de entalhe e barra do sistema.
/// Estimada pelo formato da tela; telas alongadas sao tratadas como telas com entalhe.
pub fn safe_insets(screen: [f32; 2]) -> [f32; 4] {
    let k = screen[0].min(screen[1]) / UI_SHORT_SIDE;
    if screen[0].max(screen[1]) / screen[0].min(screen[1]) < 1.9 { [0.0; 4] }
    else if screen[1] > screen[0] { [54.0 * k, 0.0, 30.0 * k, 0.0] }
    else { [0.0, 54.0 * k, 20.0 * k, 54.0 * k] }
}

/// Retangulo [x, y, largura, altura] em pixels logicos, ja dentro da area segura.
pub fn ui_rect(anchor: Anchor, offset: [f32; 2], size: [f32; 2], screen: [f32; 2]) -> [f32; 4] {
    let k = screen[0].min(screen[1]) / UI_SHORT_SIDE;
    let [t, r, b, l] = safe_insets(screen);
    let f = anchor.fraction();
    let (w, h) = (size[0] * k, size[1] * k);
    [l + f[0] * (screen[0] - l - r - w) + offset[0] * k, t + f[1] * (screen[1] - t - b - h) + offset[1] * k, w, h]
}

/// Item de tela dentro de um panel ou image: retangulo [x, y, largura, altura] em pontos, a partir do canto do
/// pai. `parent` e o tamanho do pai e `padding` a margem dele, em pontos; sem area segura. Para pixels, multiplique
/// tudo pelo k da tela (lado menor / 390).
pub fn ui_rect_in(anchor: Anchor, offset: [f32; 2], size: [f32; 2], parent: [f32; 2], padding: f32) -> [f32; 4] {
    let f = anchor.fraction();
    let (iw, ih) = ((parent[0] - 2.0 * padding).max(0.0), (parent[1] - 2.0 * padding).max(0.0));
    [padding + f[0] * (iw - size[0]) + offset[0], padding + f[1] * (ih - size[1]) + offset[1], size[0], size[1]]
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub text: String,
    #[serde(default = "font")]
    pub size: f32,
    #[serde(default = "white")]
    pub color: String,
    #[serde(default)]
    pub anchor: Anchor,
    /// Deslocamento em pontos (tela = 390 no lado menor). Y cresce para baixo
    #[serde(default)]
    pub offset: [f32; 2],
    /// Estilo do projeto (styles/<nome>.style.json) ou da biblioteca. Vale mais que a cor e o tamanho escritos aqui
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
fn font() -> f32 { 24.0 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Button {
    /// Nome lido em pressed(nome), just_pressed(nome)
    pub action: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "btn")]
    pub size: [f32; 2],
    #[serde(default = "btn_color")]
    pub color: String,
    /// Tecla equivalente no computador, por exemplo Space
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Estilo do projeto (styles/<nome>.style.json) ou da biblioteca. Vale mais que a cor e o tamanho escritos aqui
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Desligado: nao responde ao toque e usa a aparencia disabled do estilo. No script: set_enabled(id, ligado)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub disabled: bool,
}
fn btn() -> [f32; 2] { [88.0, 88.0] }
fn btn_color() -> String { "#2f6fedcc".into() }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Joystick {
    /// Nome lido em axis(nome). No computador responde a WASD e setas
    pub action: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    /// Diametro
    #[serde(default = "joy")]
    pub size: f32,
}
fn joy() -> f32 { 130.0 }

/// Inclinacao do aparelho como um joystick, sem nada na tela: axis(action) devolve x (direita positivo) e y (frente
/// positivo: topo do aparelho para baixo) de -1 a 1. O ponto zero e como a pessoa segura o aparelho ao comecar.
/// O sensor so liga com este componente na cena. No computador responde a I, J, K e L; no run, a bot_axis e aos inputs de eixo
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tilt {
    /// Nome lido em axis(nome)
    #[serde(default = "tilt_action")]
    pub action: String,
    /// 1 = inclinar 30 graus vai ate o fim; 2 = bastam 15 graus
    #[serde(default = "one")]
    pub sensitivity: f32,
    /// Parte do comeco que nao conta, de 0 a 0,9: segura a mao que treme
    #[serde(default = "tilt_dead")]
    pub dead_zone: f32,
}
impl Default for Tilt { fn default() -> Self { Self { action: tilt_action(), sensitivity: 1.0, dead_zone: tilt_dead() } } }
fn tilt_action() -> String { "tilt".into() }
fn tilt_dead() -> f32 { 0.08 }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bar {
    /// 0 a 1
    #[serde(default = "one")]
    pub value: f32,
    #[serde(default = "bar_color")]
    pub color: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "bar_size")]
    pub size: [f32; 2],
    /// Estilo do projeto (styles/<nome>.style.json) ou da biblioteca. Vale mais que a cor e o tamanho escritos aqui
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
fn bar_color() -> String { "#3ecf6b".into() }
fn bar_size() -> [f32; 2] { [160.0, 16.0] }

/// Imagem na tela (botao, moldura, icone, fundo de painel).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiImage {
    /// Arquivo .png ou .jpg do projeto
    pub path: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "img_size")]
    pub size: [f32; 2],
    /// Tinta multiplicada na imagem; o alfa deixa transparente
    #[serde(default = "white")]
    pub color: String,
    /// 9 fatias: [cima, direita, baixo, esquerda] em pixels da imagem. Os cantos nao esticam, as bordas esticam
    /// num sentido so e o meio estica nos dois
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slice: Option<[f32; 4]>,
    /// Tamanho dos cantos: pontos de tela por pixel da imagem
    #[serde(default = "one", skip_serializing_if = "is_one_f")]
    pub slice_scale: f32,
    /// Estilo de styles/<nome>.style.json
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
fn img_size() -> [f32; 2] { [100.0, 100.0] }

/// Painel: agrupa itens de tela (menu de pausa, loja, caixa de dialogo).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Panel {
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "panel_size")]
    pub size: [f32; 2],
    #[serde(default = "panel_color")]
    pub color: String,
    /// Raio dos cantos, em pontos
    #[serde(default = "panel_radius")]
    pub radius: f32,
    /// Margem interna, em pontos: os filhos contam o anchor a partir dela
    #[serde(default = "panel_radius")]
    pub padding: f32,
    /// Toque no painel nao passa para o que esta atras (botoes, joystick, toque no jogo)
    #[serde(default = "yes")]
    pub block: bool,
    /// Camada: maior fica por cima. Mesma camada: o que vem depois na cena fica por cima
    #[serde(default, skip_serializing_if = "is_zero_i")]
    pub layer: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
fn panel_size() -> [f32; 2] { [300.0, 200.0] }
fn panel_color() -> String { "#14161ccc".into() }
fn panel_radius() -> f32 { 12.0 }

/// Lista com rolagem: cada item e uma copia do molde com os campos do item.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct List {
    /// Objeto molde (active: false) com itens de tela: panel, image, text, button. Um texto "{nome}" mostra o
    /// campo nome do item; um path "{icone}" troca a imagem; "{index}" e o numero da linha
    pub item: String,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "list_size")]
    pub size: [f32; 2],
    /// Tamanho de cada item, em pontos
    #[serde(default = "list_item")]
    pub item_size: [f32; 2],
    /// Colunas: 1 = lista, 2 a 4 = grade
    #[serde(default = "one_u")]
    pub columns: u32,
    /// Espaco entre itens, em pontos
    #[serde(default = "list_spacing")]
    pub spacing: f32,
    /// Fundo da lista
    #[serde(default = "clear")]
    pub color: String,
    /// Barra fina na direita mostrando onde a lista esta (so aparece quando ha o que rolar)
    #[serde(default, skip_serializing_if = "is_false")]
    pub scrollbar: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
fn list_size() -> [f32; 2] { [300.0, 400.0] }
fn list_item() -> [f32; 2] { [300.0, 64.0] }
fn list_spacing() -> f32 { 8.0 }
fn clear() -> String { "#00000000".into() }

/// Campo de texto: nome do jogador, busca, codigo.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TextField {
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    #[serde(default = "field_size")]
    pub size: [f32; 2],
    /// Texto inicial
    #[serde(default)]
    pub text: String,
    /// Aparece apagado enquanto o campo esta vazio
    #[serde(default)]
    pub placeholder: String,
    /// Maximo de letras
    #[serde(default = "field_max")]
    pub max_length: u32,
    #[serde(default = "field_color")]
    pub color: String,
    #[serde(default = "field_text_color")]
    pub text_color: String,
    #[serde(default = "field_font")]
    pub font_size: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Teclado do celular: letras ou numeros
    #[serde(default, skip_serializing_if = "Keyboard::is_text")]
    pub keyboard: Keyboard,
}
/// Teclado que o celular abre no campo de texto.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Keyboard { #[default] Text, Number }
impl Keyboard { fn is_text(&self) -> bool { *self == Keyboard::Text } }
fn field_size() -> [f32; 2] { [260.0, 48.0] }
fn field_max() -> u32 { 24 }
fn field_color() -> String { "#ffffffee".into() }
fn field_text_color() -> String { "#1b1d22".into() }
fn field_font() -> f32 { 20.0 }

/// Abas: uma fileira de botoes; cada um mostra a sua pagina e esconde as outras.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tabs {
    /// Texto de cada aba
    #[serde(default)]
    pub labels: Vec<String>,
    /// Objeto mostrado por cada aba, na mesma ordem
    #[serde(default)]
    pub pages: Vec<String>,
    /// Aba aberta no comeco, de 0 em diante
    #[serde(default)]
    pub open: u32,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub offset: [f32; 2],
    /// Tamanho da fileira toda
    #[serde(default = "tabs_size")]
    pub size: [f32; 2],
    #[serde(default = "tabs_color")]
    pub color: String,
    #[serde(default = "btn_color")]
    pub selected_color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
}
fn tabs_size() -> [f32; 2] { [300.0, 44.0] }
fn tabs_color() -> String { "#00000066".into() }

/// Converte #rrggbb ou #rrggbbaa em RGBA de 0 a 1.
pub fn parse_color(s: &str) -> Option<[f32; 4]> {
    let h = s.strip_prefix('#')?;
    if !h.is_ascii() || (h.len() != 6 && h.len() != 8) { return None; }
    let b = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok().map(|v| v as f32 / 255.0);
    Some([b(0)?, b(2)?, b(4)?, if h.len() == 8 { b(6)? } else { 1.0 }])
}

/// Uma mudanca feita com o jogo rodando.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct LiveEdit {
    pub frame: u32,
    /// Objetos novos ou so os campos que mudam, com `id`
    pub upsert: Vec<serde_json::Value>,
    /// ids que saem, com tudo que esta dentro deles
    pub remove: Vec<String>,
}
/// Roteiro de uma execucao automatica: entradas, capturas e verificacoes.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct RunPlan {
    /// Mudancas na cena com o jogo ja rodando, como no editor: nao reinicia nem grava em disco
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<LiveEdit>,
    /// Cena a executar. Sem isto, usa a inicial
    pub scene: Option<String>,
    /// Quadros a simular, a 60 por segundo
    pub frames: u32,
    /// Semente do random(): mesma semente, mesmo resultado
    pub seed: u64,
    /// Data e hora de mentira para now() e today(): segundos desde 1970 (UTC) no comeco, andando com o jogo.
    /// Para provar premio do dia, evento com data e contagem regressiva. Vazio = o relogio do computador
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<i64>,
    pub inputs: Vec<InputEvent>,
    /// Codigo Rhai de um jogador automatico, com fn on_update(dt). Enxerga o jogo com as funcoes de script
    /// e joga com bot_axis(acao, x, y) e bot_press(acao). Melhor que inputs quando o jogo tem acaso ou alvos moveis
    pub bot: Option<String>,
    /// Termina antes de frames quando esta expressao fica verdadeira, por exemplo get_var("state") == "win"
    pub until: Option<String>,
    /// Quadros em que a tela e salva em PNG
    pub screenshots: Vec<u32>,
    /// Pinta de azul, nas capturas, onde cada nav_agent consegue andar
    pub show_nav: bool,
    /// Largura e altura das capturas, em pixels
    pub screen: [u32; 2],
    /// ids cuja posicao entra no relatorio a cada 10 quadros
    pub track: Vec<String>,
    /// Quadros em que o relatorio traz o que esta na tela: cada objeto visivel com posicao no mundo, ponto e
    /// caixa na tela, e cada texto, botao, joystick e barra com caixa e texto. Tela de 0 a 1 a partir do canto
    /// de cima a esquerda, o mesmo sistema do toque: o centro de uma caixa ja serve para tocar nela
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inspect: Vec<u32>,
    /// Fotos de perto de um objeto ou da interface dele, recortadas da captura daquele quadro
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub closeups: Vec<Closeup>,
    /// Lista de planos: troca de camera em horas marcadas, com tipos prontos (chase, side, top, low, orbit, fixed,
    /// dolly, crane), pontos de vista da cena, trilhos e camera lenta por trecho
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub shots: Vec<CameraShot>,
    /// Grava um video MP4 da tela, com o som do jogo, em .forja/videos/. Para TikTok, use screen [1080, 1920]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<Video>,
    /// Grava o som da partida em audio.wav na pasta de saida (com video, ele ja vai junto)
    #[serde(default)]
    pub audio: bool,
    /// Expressoes de script que devem ser verdadeiras no fim, por exemplo get_var("score") >= 3
    pub expect: Vec<String>,
    /// Idioma do jogo nesta execucao, como "en" (arquivo idiomas/en.json). Sem isto, usa o idioma base
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Qualidade dos efeitos nesta execucao: low, medium ou high. Sem isto, a do aparelho
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quality: Option<Quality>,
}
impl Default for RunPlan {
    fn default() -> Self {
        Self { edits: vec![], scene: None, frames: 120, seed: 1, clock: None, inputs: vec![], bot: None, until: None, audio: false, screenshots: vec![], show_nav: false, screen: [390, 844], track: vec![], inspect: vec![], closeups: vec![], shots: vec![], video: None, expect: vec![], language: None, quality: None }
    }
}

/// Trecho filmado de uma execucao.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Video {
    /// Primeiro quadro filmado (padrao 1)
    pub from: u32,
    /// Ultimo quadro filmado. Sem isto, ate o fim
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<u32>,
    /// Quadros por segundo do video: 30 (padrao) ou 60
    pub fps: u32,
    /// Duracao em segundos a partir de `from`. Estica `frames` da execucao se precisar
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f32>,
    /// Formato pronto, que troca o `screen`: vertical (1080x1920, TikTok, Reels, Shorts), horizontal (1920x1080, YouTube) ou square (1080x1080)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<VideoFormat>,
    /// high (padrao, para postar) ou normal (arquivo menor, mais rapido)
    pub quality: VideoQuality,
    /// Nome do arquivo em .forja/videos/, sem extensao. Sem isto, video-<hora>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VideoFormat { Vertical, Horizontal, Square }
impl VideoFormat {
    pub fn size(self) -> [u32; 2] { match self { Self::Vertical => [1080, 1920], Self::Horizontal => [1920, 1080], Self::Square => [1080, 1080] } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VideoQuality { #[default] High, Normal }
impl Default for Video { fn default() -> Self { Self { from: 1, to: None, fps: 30, seconds: None, format: None, quality: VideoQuality::High, name: None } } }
impl Video {
    /// Ajusta o roteiro ao video: formato vira `screen`; duracao vira `to` e estica `frames`.
    pub fn fit(plan: &mut RunPlan) {
        let Some(v) = plan.video.as_mut() else { return };
        if let Some(f) = v.format { plan.screen = f.size(); }
        if let Some(s) = v.seconds {
            let to = v.from.max(1) + (s.max(0.0) * 60.0).round() as u32 - 1;
            v.to = Some(to);
            plan.frames = plan.frames.max(to);
        }
    }
    /// Quadros do jogo (60 por segundo) que entram no video de uma execucao com `frames` quadros.
    pub fn frames(&self, frames: u32) -> impl Iterator<Item = u32> {
        let step = if self.fps >= 60 { 1 } else { 2 };
        (self.from.max(1)..=self.to.unwrap_or(frames).min(frames)).step_by(step)
    }
}

/// Foto de perto de um objeto (ou do texto, botao ou barra dele) num quadro.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Closeup { pub frame: u32, pub id: String }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(tag = "do", rename_all = "snake_case", deny_unknown_fields)]
pub enum InputEvent {
    /// Toque real na tela; x e y de 0 a 1
    Touch { frame: u32, x: f32, y: f32, #[serde(default = "tap")] frames: u32,
        /// Arrasta ate este ponto durante o toque
        #[serde(default)] to: Option<[f32; 2]> },
    /// Segura um botao pelo nome da acao
    Button { frame: u32, action: String, #[serde(default = "tap")] frames: u32 },
    /// Segura um joystick pelo nome da acao; x e y de -1 a 1, y positivo = para cima
    Axis { frame: u32, action: String, x: f32, y: f32, frames: u32 },
    /// Segura uma tecla do computador pelo nome: KeyW, KeyA, KeyS, KeyD, ArrowUp, ArrowLeft, Space, Enter, Escape, ShiftLeft, Digit1...
    Key { frame: u32, key: String, #[serde(default = "tap")] frames: u32 },
    /// Digita no campo de texto que esta aberto (toque nele antes). "\n" confirma, como o Enter
    Text { frame: u32, text: String },
    /// Roda do mouse no ponto x, y (0 a 1): dy em pontos, positivo rola a lista para baixo
    Scroll { frame: u32, x: f32, y: f32, dy: f32 },
}
fn tap() -> u32 { 3 }
