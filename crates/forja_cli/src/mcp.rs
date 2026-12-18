//! Servidor MCP por entrada e saida padrao.
use crate::{api, doctor, files, mobile, project, session, signing};
use base64::Engine;
use forja_core::{RunPlan, history};
use rmcp::{ServerHandler, ServiceExt, handler::server::wrapper::Parameters, model::*, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct Forja { root: PathBuf }

#[derive(Deserialize, JsonSchema)]
struct At<T> {
    /// Pasta do projeto. Sem isto, usa a pasta em que o servidor foi aberto
    #[serde(default)]
    project: Option<PathBuf>,
    #[serde(flatten)]
    args: T,
}
#[derive(Deserialize, JsonSchema)]
struct None_ {}
#[derive(Deserialize, JsonSchema)]
struct Topic {
    /// overview, script, components, object, settings, run, video (cena com vida e video cinematografico), mixamo (personagem do Mixamo e modelos 3D: fbx, obj, stl), app (configurar o app), build (gerar o app), ci (pipeline na nuvem), jogo (como criar ou melhorar o jogo da pessoa) ou o nome de um componente
    #[serde(default)]
    topic: String,
}
#[derive(Deserialize, JsonSchema)]
struct Create {
    name: String,
    /// Identificador nas lojas, como com.estudio.jogo
    bundle_id: String,
}
#[derive(Deserialize, JsonSchema)]
struct Get {
    scene: String,
    /// Sem ids: resumo da cena. Com ids: estes objetos completos
    #[serde(default)]
    ids: Vec<String>,
}
#[derive(Deserialize, JsonSchema)]
struct Edit {
    /// Nome da cena. Uma cena nova e criada se nao existir
    scene: String,
    /// Objetos a criar ou alterar (JSON Merge Patch). Cada um precisa de "id"; null remove um campo
    #[serde(default)]
    upsert: Vec<serde_json::Map<String, Value>>,
    /// ids a remover, junto com os filhos
    #[serde(default)]
    remove: Vec<String>,
    /// Campos de settings a alterar
    #[serde(default)]
    settings: Option<serde_json::Map<String, Value>>,
    /// Blocos de tilemap, depois do upsert, em ordem: {"id", "tile" (-1 apaga), e "cells" [[coluna, linha], ...],
    /// "rect" [coluna, linha, largura, altura] ou "fill" [coluna, linha] (balde)}. Coluna 0 e a da esquerda; linha 0, a de cima
    #[serde(default)]
    paint: Vec<forja_core::tiles::Paint>,
}
#[derive(Deserialize, JsonSchema)]
struct Write {
    /// Caminho relativo, como scripts/player.rhai (ou data/itens.json no data_write)
    path: String,
    /// Conteudo inteiro do arquivo
    source: String,
}
#[derive(Deserialize, JsonSchema)]
struct History {
    /// Quantas mudancas, das mais novas. Padrao 20
    #[serde(default)]
    limit: Option<usize>,
}
#[derive(Deserialize, JsonSchema)]
struct Undo {
    /// Numero da mudanca, visto em history ou no campo "history" da resposta de scene_edit e script_write
    seq: u64,
}
#[derive(Deserialize, JsonSchema)]
struct Run { plan: RunPlan }
#[derive(Deserialize, JsonSchema)]
struct Build { target: mobile::Target }
#[derive(Deserialize, JsonSchema)]
struct CiSetup {
    /// github (GitHub Actions) ou codemagic
    service: crate::ci::Service,
    /// Versao do Forja usada no build, como v0.3.0. Sem isto, main
    #[serde(default)]
    forja_ref: Option<String>,
    /// Troca o arquivo do pipeline se ja existir
    #[serde(default)]
    force: bool,
}
#[derive(Deserialize, JsonSchema)]
struct ProjectSet {
    /// Campos a mudar: name, bundle_id, version (como 1.2.3), orientation (portrait ou landscape), start_scene, icon (PNG quadrado dentro do projeto; null tira), main_language (idioma base, como pt), splash ({color, image}), names (nome por idioma), android e ios (ajustes nativos; veja guide('app')), services (firebase, remote_defaults, admob, store, login, push)
    changes: serde_json::Map<String, Value>,
}
#[derive(Deserialize, JsonSchema)]
struct LanguageSet {
    /// Codigo do idioma, como pt, en ou es (arquivo idiomas/<codigo>.json)
    language: String,
    /// Chave e texto, como {"loja.comprar": "Buy", "fase.n": "Level {n}"}. null apaga a chave
    texts: serde_json::Map<String, Value>,
}
#[derive(Deserialize, JsonSchema)]
struct FilePath {
    /// Caminho relativo ao projeto, como images/moeda.png, scripts/player.rhai ou scenes/main.scene.json. Uma pasta lista os arquivos dela
    path: String,
}
#[derive(Deserialize, JsonSchema)]
struct FileAdd {
    /// Onde gravar: images/ (png, jpg), sounds/ (ogg, wav) ou models/ (glb, gltf, bin). Pode ter subpasta. Se ja existe, o antigo vai para a lixeira
    path: String,
    /// Endereco https:// para baixar, ou caminho completo de um arquivo no computador
    #[serde(default)]
    from: Option<String>,
    /// Conteudo em base64 (aceita "data:image/png;base64,..."), no lugar de from
    #[serde(default)]
    base64: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
struct ModelImport {
    /// Arquivos do modelo: caminhos completos no computador ou enderecos https://. fbx, obj, stl, glb (e blend, dae, 3ds, ply com o Blender instalado).
    /// Varios FBX do Mixamo (o personagem "With Skin" e as animacoes "Without Skin") viram um modelo so, uma animacao por arquivo, com o nome do arquivo
    files: Vec<String>,
    /// Onde gravar, como models/heroi.glb. Sem isto, models/<nome do personagem>.glb
    #[serde(default)]
    to: Option<String>,
    /// Prende no lugar as animacoes que andam sozinhas (root motion): o script move o personagem
    #[serde(default)]
    in_place: bool,
    /// Escala extra. A unidade do arquivo ja vira metro sozinha (o Mixamo vem em centimetros)
    #[serde(default)]
    scale: Option<f32>,
    /// Meia volta para olhar para -Z, a frente do Forja. Sem isto: so quem tem esqueleto
    #[serde(default)]
    turn_around: Option<bool>,
}
#[derive(Deserialize, JsonSchema)]
struct Signing {
    /// Chave de envio do Android (.jks ou .keystore): caminho completo no computador, FORA da pasta do projeto
    #[serde(default)]
    keystore: Option<String>,
    /// Nome (alias) da chave dentro do arquivo
    #[serde(default)]
    alias: Option<String>,
    /// Apple: Team ID (10 letras e numeros, developer.apple.com > Membership)
    #[serde(default)]
    apple_team: Option<String>,
    /// Apple: caminho completo da chave da API do App Store Connect (AuthKey_XXXX.p8), FORA do projeto
    #[serde(default)]
    apple_key: Option<String>,
    /// Apple: Issuer ID da chave (UUID)
    #[serde(default)]
    apple_issuer: Option<String>,
    /// Apple: Key ID da chave (10 letras e numeros)
    #[serde(default)]
    apple_key_id: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
struct FileRename {
    /// Caminho atual, como images/moeda.png
    path: String,
    /// Nome novo na mesma pasta, com ou sem extensao (sem, mantem a antiga)
    to: String,
}
#[derive(Deserialize, JsonSchema)]
struct FileRestore {
    /// Caminho devolvido por file_delete, como .forja/lixeira/1765900000000/images/moeda.png
    trashed: String,
}
fn yes() -> bool { true }
#[derive(Deserialize, JsonSchema)]
struct PlayStart {
    /// Cena para jogar. Sem isto, a inicial
    #[serde(default)]
    scene: Option<String>,
    /// Semente do random(); a mesma semente repete a mesma partida
    #[serde(default)]
    seed: Option<u64>,
    /// Largura e altura da tela em pixels (padrao 390 x 844, celular em pe)
    #[serde(default)]
    screen: Option<[u32; 2]>,
    /// Idioma do jogo, como "en"
    #[serde(default)]
    language: Option<String>,
}
fn thirty() -> u32 { 30 }
#[derive(Deserialize, JsonSchema)]
struct RecordVideo {
    /// Roteiro como no run (bot, inputs, edits, scene, seed...). Sem isto, a cena inicial roda sozinha
    #[serde(default)]
    plan: Option<RunPlan>,
    /// vertical (1080x1920, padrao: TikTok, Reels, Shorts), horizontal (1920x1080, YouTube) ou square (1080x1080)
    #[serde(default)]
    format: Option<forja_core::VideoFormat>,
    /// Duracao em segundos (padrao 15, maximo 120 a 30 fps)
    #[serde(default)]
    seconds: Option<f32>,
    /// 30 (padrao) ou 60
    #[serde(default)]
    fps: Option<u32>,
    /// high (padrao, para postar) ou normal
    #[serde(default)]
    quality: Option<forja_core::VideoQuality>,
    /// Nome do arquivo em .forja/videos/, sem extensao
    #[serde(default)]
    name: Option<String>,
}
#[derive(Deserialize, JsonSchema)]
struct PlayStep {
    /// Partida devolvida por play_start
    session: String,
    /// Quadros a avancar, de 1 a 3600 (60 = 1 segundo). Padrao 30
    #[serde(default = "thirty")]
    frames: u32,
    /// Entradas como no run (touch, button, axis), com frame contado a partir de agora (1 = proximo quadro)
    #[serde(default)]
    inputs: Vec<Value>,
    /// Toca no centro deste objeto ou elemento de interface (id), pelo que a ultima olhada mostrou. Precisa de frames >= 8
    #[serde(default)]
    tap: Option<String>,
    /// Mudancas na cena com o jogo rodando, como edits no run, com frame contado a partir de agora
    #[serde(default)]
    edits: Vec<Value>,
    /// Expressoes de script conferidas no fim do passo, como get_var("vidas") == 3
    #[serde(default)]
    expect: Vec<String>,
    /// ids para foto de perto no fim do passo
    #[serde(default)]
    closeups: Vec<String>,
    /// Planos de camera como no run (chase, side, top, low, orbit, fixed, dolly, crane ou id), com at em segundos a partir de agora; time_scale faz camera lenta
    #[serde(default)]
    shots: Vec<Value>,
}
#[derive(Deserialize, JsonSchema)]
struct PlayStop {
    /// Partida devolvida por play_start
    session: String,
    /// Filma a partida inteira num MP4, com o som do jogo, em .forja/videos/. Para TikTok, comece a partida com screen [1080, 1920]
    #[serde(default)]
    video: bool,
    /// Quadros por segundo do video: 30 (padrao) ou 60
    #[serde(default)]
    fps: Option<u32>,
}
/// Resultado com as fotos anexadas: as de perto primeiro, depois a tela inteira.
fn with_images(rep: api::Res) -> CallToolResult {
    let close = rep.as_ref().ok().and_then(|r| r["closeups"].as_array()).into_iter().flatten().filter_map(|c| c["file"].as_str().map(String::from));
    let full = rep.as_ref().ok().and_then(|r| r["screenshots"].as_array()).into_iter().flatten().filter_map(|s| s.as_str().map(String::from));
    let shots: Vec<String> = close.chain(full).collect();
    let mut res = out(rep);
    for s in shots.iter().take(8) {
        if let Ok(b) = std::fs::read(s) { res.content.push(ContentBlock::image(base64::engine::general_purpose::STANDARD.encode(b), "image/png")); }
    }
    res
}
#[derive(Deserialize, JsonSchema)]
struct ObjectRename {
    scene: String,
    /// Nome (id) atual do objeto
    from: String,
    /// Nome novo
    to: String,
    /// Troca tambem o nome no texto dos scripts que citam o objeto (padrao: sim)
    #[serde(default = "yes")]
    scripts: bool,
}
#[derive(Deserialize, JsonSchema)]
struct Doctor {
    /// android ou ios_simulator. Sem isto, confere os dois
    #[serde(default)]
    target: Option<mobile::Target>,
}

fn out(r: api::Res) -> CallToolResult {
    match r {
        Ok(Value::String(s)) => CallToolResult::success(vec![ContentBlock::text(s)]),
        Ok(v) => CallToolResult::success(vec![ContentBlock::text(v.to_string())]),
        Err(e) => CallToolResult::error(vec![ContentBlock::text(e)]),
    }
}
/// Trabalho pesado fora da fila do servidor.
async fn slow(f: impl FnOnce() -> api::Res + Send + 'static) -> api::Res { tokio::task::spawn_blocking(f).await.unwrap_or_else(|e| Err(e.to_string())) }

#[tool_router]
impl Forja {
    fn at(&self, p: Option<PathBuf>) -> Result<PathBuf, String> { project_dir(&self.root, p) }
    /// Roda `f` na pasta do projeto, ou devolve o erro de caminho. Marca o contato da IA para o editor.
    fn on(&self, tool: &str, p: Option<PathBuf>, f: impl FnOnce(&Path) -> api::Res) -> CallToolResult {
        out(self.at(p).and_then(|r| { let res = f(&r); history::touch_mcp(&r, tool); res }))
    }

    #[tool(description = "Manual da engine. Leia 'overview' primeiro; depois 'script' e os componentes que for usar.", annotations(read_only_hint = true))]
    async fn guide(&self, Parameters(t): Parameters<Topic>) -> CallToolResult { out(api::guide(&t.topic)) }

    #[tool(description = "Cria um projeto de jogo com cena inicial, camera, luz e chao.")]
    async fn project_create(&self, Parameters(a): Parameters<At<Create>>) -> CallToolResult { self.on("project_create", a.project, |r| api::create(r, &a.args.name, &a.args.bundle_id)) }

    #[tool(description = "Mostra configuracao, cenas e arquivos do projeto.", annotations(read_only_hint = true))]
    async fn project_info(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("project_info", a.project, api::info) }

    #[tool(description = "Muda as configuracoes do app (nome e nome por idioma, id do pacote, versao, orientacao, cena inicial, icone, idioma base, tela de abertura e ajustes nativos android e ios). Leia guide(app) antes. Confere tudo antes e nao grava nada se algum campo ficar invalido; devolve o problema e o conserto por campo.")]
    async fn project_update(&self, Parameters(a): Parameters<At<ProjectSet>>) -> CallToolResult { self.on("project_update", a.project, |r| project::set(r, &a.args.changes)) }

    #[tool(description = "Le uma cena: resumo, ou objetos completos quando recebe ids.", annotations(read_only_hint = true))]
    async fn scene_get(&self, Parameters(a): Parameters<At<Get>>) -> CallToolResult { self.on("scene_get", a.project, |r| api::scene_get(r, &a.args.scene, &a.args.ids)) }

    #[tool(description = "Cria, altera e remove objetos de uma cena e pinta blocos de tilemap (paint: casas, retangulo, balde, -1 apaga) numa so chamada, tudo ou nada; cada chamada e um passo do undo e o editor aberto ve na hora. Devolve os problemas achados e como corrigir.")]
    async fn scene_edit(&self, Parameters(a): Parameters<At<Edit>>) -> CallToolResult {
        let e = a.args;
        self.on("scene_edit", a.project, |r| api::scene_edit(r, "mcp", api::SceneEdit { scene: e.scene, upsert: e.upsert, remove: e.remove, settings: e.settings, paint: e.paint }))
    }

    #[tool(description = "Grava um script Rhai (.rhai) ou um shader do projeto (.wgsl) e confere, com linha e coluna do erro. O shader volta com os parametros que declara (linhas // @param); o jogo aberto troca na hora. Leia guide() na parte Shader do projeto.")]
    async fn script_write(&self, Parameters(a): Parameters<At<Write>>) -> CallToolResult { self.on("script_write", a.project, |r| api::script_write(r, "mcp", &a.args.path, &a.args.source)) }

    #[tool(description = "Grava um arquivo de dados do jogo (data/<nome>.json: lista de itens com id, ou objeto em que cada chave e um id) ou as regras deles (data/_rules.json: por arquivo, key, e em fields o type, required, min, max, one_of e ref para ids de outro arquivo). O script le com data(\"nome\"). Devolve os problemas de todos os dados com arquivo e linha; JSON quebrado nao e gravado.")]
    async fn data_write(&self, Parameters(a): Parameters<At<Write>>) -> CallToolResult { self.on("data_write", a.project, |r| api::data_write(r, "mcp", &a.args.path, &a.args.source)) }

    #[tool(description = "Lista as ultimas mudancas feitas pela IA ou pela linha de comando, da mais nova para a mais antiga.", annotations(read_only_hint = true))]
    async fn history(&self, Parameters(a): Parameters<At<History>>) -> CallToolResult { self.on("history", a.project, |r| api::history(r, a.args.limit.unwrap_or(20))) }

    #[tool(description = "Desfaz uma mudanca do historico pelo numero. Recusa se a cena ou o script mudou depois; desfaca primeiro as mais novas.")]
    async fn undo(&self, Parameters(a): Parameters<At<Undo>>) -> CallToolResult { self.on("undo", a.project, |r| api::undo(r, "mcp", a.args.seq)) }

    #[tool(description = "Materiais prontos (ouro, prata, ferro, cromado, plastico, borracha, vidro, grama, terra, areia, pedra, neve, madeira, tabuas, tijolo, concreto, asfalto, azulejo, lava...): os do projeto e os da biblioteca, com nome na tela e valores. Aplique pelo nome no scene_edit: \"mesh\": {\"material\": \"brick\"} numa forma ou \"materials\": {\"*\": \"gold\"} num modelo; o preset e a textura vao para o projeto so na primeira vez.", annotations(read_only_hint = true))]
    async fn material_list(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("material_list", a.project, api::materials) }

    #[tool(description = "Estilos e temas de tela (botao principal, secundario, perigo, vazado, redondo e com moldura; painel; cartao; barra; selo; campo de texto; aba; titulo; texto) e os temas light e dark: os do projeto (styles/) e os da biblioteca, com nome na tela, para que item servem e valores. Use pelo nome no campo style de qualquer item de tela no scene_edit; a copia vai para o projeto so na primeira vez.", annotations(read_only_hint = true))]
    async fn style_list(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("style_list", a.project, api::styles) }

    #[tool(description = "Idiomas do jogo: textos de cada idioma, chaves que faltam traduzir por idioma e chaves usadas (@chave na tela, t(\"chave\") no script) que nao existem em nenhum.", annotations(read_only_hint = true))]
    async fn languages(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("languages", a.project, api::languages) }

    #[tool(description = "Grava textos num idioma (cria idiomas/<idioma>.json se faltar), juntando com o que ja existe. Devolve o que ainda falta traduzir nele.")]
    async fn language_set(&self, Parameters(a): Parameters<At<LanguageSet>>) -> CallToolResult {
        self.on("language_set", a.project, |r| api::language_set(r, "mcp", &a.args.language, &a.args.texts))
    }

    #[tool(description = "Le um arquivo do projeto: script, cena, idioma ou forja.json voltam como texto; imagem volta como imagem para voce ver; pasta lista os arquivos.", annotations(read_only_hint = true))]
    async fn file_read(&self, Parameters(a): Parameters<At<FilePath>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "file_read");
        let path = a.args.path;
        let rep = files::read(&root, &path);
        let image = rep.as_ref().is_ok_and(|r| r["image"] == true);
        let mut res = out(rep);
        if image && let Ok(b) = std::fs::read(root.join(&path)) {
            let mime = if path.to_ascii_lowercase().ends_with(".png") { "image/png" } else { "image/jpeg" };
            res.content.push(ContentBlock::image(base64::engine::general_purpose::STANDARD.encode(b), mime));
        }
        res
    }

    #[tool(description = "Traz uma imagem, som ou modelo 3D para o projeto: de um endereco https://, de um arquivo no computador ou em base64. Confere se o conteudo e mesmo do tipo da extensao. Modelo FBX, OBJ ou STL em models/ vira .glb sozinho (varios arquivos do Mixamo: model_import). O google-services.json e o GoogleService-Info.plist do Firebase vao em config/ com esses nomes e ja ligam services.firebase no forja.json. O editor e o jogo aberto recarregam na hora.")]
    async fn file_add(&self, Parameters(a): Parameters<At<FileAdd>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "file_add");
        let f = a.args;
        out(slow(move || files::add(&root, "mcp", &f.path, f.from.as_deref(), f.base64.as_deref())).await)
    }

    #[tool(description = "Traz um modelo 3D para o projeto como .glb (o formato que o jogo le): FBX, OBJ, STL, glTF, e .blend, .dae, .3ds e .ply com o Blender instalado. Personagem do Mixamo com varias animacoes vira um modelo so; devolve os nomes das animacoes (para play_animation), o tamanho em metros, os ossos e o tempo. Leia guide('mixamo').")]
    async fn model_import(&self, Parameters(a): Parameters<At<ModelImport>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "model_import");
        let m = a.args;
        out(slow(move || files::import_from(&root, "mcp", &m.files, m.to.as_deref(), forja_import::Options { in_place: m.in_place, scale: m.scale, turn_around: m.turn_around, ..Default::default() })).await)
    }

    #[tool(description = "Assinatura do app para as lojas. Sem campos, mostra o que esta registrado e o que falta; com keystore e alias, registra a chave de envio do Android (fica fora do projeto); com apple_team, apple_key (.p8 fora do projeto), apple_issuer e apple_key_id, registra a chave da API da Apple. A senha NUNCA passa por aqui: android_password diz so se ela ja esta guardada no Chaves do macOS, e o conserto de cada problema diz como guardar (editor ou Terminal).")]
    async fn signing(&self, Parameters(a): Parameters<At<Signing>>) -> CallToolResult {
        let g = a.args;
        self.on("signing", a.project, |r| signing::command(r, signing::Set { keystore: g.keystore.map(PathBuf::from), alias: g.alias, apple_team: g.apple_team,
            apple_key: g.apple_key.map(PathBuf::from), apple_issuer: g.apple_issuer, apple_key_id: g.apple_key_id, password: None }))
    }

    #[tool(description = "Renomeia um arquivo (imagem, som, modelo, script ou cena) na mesma pasta e corrige as cenas que apontam para ele. Avisa quais scripts citam o caminho antigo em texto.")]
    async fn file_rename(&self, Parameters(a): Parameters<At<FileRename>>) -> CallToolResult { self.on("file_rename", a.project, |r| files::rename_file(r, "mcp", &a.args.path, &a.args.to)) }

    #[tool(description = "Manda um arquivo ou pasta para a lixeira do projeto (.forja/lixeira). Avisa quais objetos ainda usam o arquivo. Desfaz com file_restore.")]
    async fn file_delete(&self, Parameters(a): Parameters<At<FilePath>>) -> CallToolResult { self.on("file_delete", a.project, |r| files::delete(r, "mcp", &a.args.path)) }

    #[tool(description = "Traz de volta um arquivo da lixeira, pelo caminho que file_delete devolveu.")]
    async fn file_restore(&self, Parameters(a): Parameters<At<FileRestore>>) -> CallToolResult { self.on("file_restore", a.project, |r| files::restore(r, "mcp", &a.args.trashed)) }

    #[tool(description = "Renomeia um objeto da cena sem quebrar quem o cita: filhos, camera, juntas, rodas, parametros de script e, por padrao, o texto dos scripts (position(\"velho\") vira position(\"novo\")). Entra no historico.")]
    async fn object_rename(&self, Parameters(a): Parameters<At<ObjectRename>>) -> CallToolResult {
        self.on("object_rename", a.project, |r| files::rename_object(r, "mcp", &a.args.scene, &a.args.from, &a.args.to, a.args.scripts))
    }

    #[tool(description = "Confere todas as cenas, scripts e os dados (data/*.json com as regras de data/_rules.json) do projeto.", annotations(read_only_hint = true))]
    async fn validate(&self, Parameters(a): Parameters<At<None_>>) -> CallToolResult { self.on("validate", a.project, api::check) }

    #[tool(description = "Executa o jogo sem janela com um roteiro de entradas. Devolve erros, verificacoes, posicoes e as fotos da tela. Com inspect, diz o que esta na tela em cada quadro (objetos e interface com caixa e centro de 0 a 1, o mesmo sistema do toque); com closeups, manda fotos de perto de um objeto ou botao. Use depois de cada mudanca.")]
    async fn run(&self, Parameters(a): Parameters<At<Run>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "run");
        let rep = slow(move || api::run(&root, a.args.plan)).await;
        with_images(rep)
    }

    #[tool(description = "Grava um video MP4 do jogo rodando sozinho, com o som do jogo, pronto para postar (vertical 1080x1920 por padrao). Leia guide('video') para montar uma cena com vida: bot como jogador, carros e perseguidores, cortes de camera, clima e efeitos. Devolve o caminho do MP4 e um quadro do meio para voce conferir.")]
    async fn record_video(&self, Parameters(a): Parameters<At<RecordVideo>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "record_video");
        let r = a.args;
        let mut plan = r.plan.unwrap_or_default();
        let from = plan.video.as_ref().map_or(1, |v| v.from);
        plan.video = Some(forja_core::Video { from, to: None, fps: r.fps.unwrap_or(30), seconds: Some(r.seconds.unwrap_or(15.0)),
            format: Some(r.format.unwrap_or(forja_core::VideoFormat::Vertical)), quality: r.quality.unwrap_or_default(), name: r.name });
        let rep = slow(move || api::run(&root, plan).map(|rep| {
            let tail = |k: &str| rep[k].as_array().map(|a| serde_json::json!(a[a.len().saturating_sub(20)..])).unwrap_or_default();
            serde_json::json!({"ok": rep["ok"], "video": rep["video"], "errors": rep["errors"], "expect": rep["expect"], "vars": rep["vars"], "logs": tail("logs"), "issues": rep["issues"]})
        })).await;
        let thumb = rep.as_ref().ok().and_then(|r| r["video"]["thumbnail"].as_str().map(String::from));
        let mut res = out(rep);
        if let Some(t) = thumb && let Ok(b) = std::fs::read(t) { res.content.push(ContentBlock::image(base64::engine::general_purpose::STANDARD.encode(b), "image/png")); }
        res
    }

    #[tool(description = "Comeca uma partida para jogar aos poucos: devolve a foto da tela e o que esta nela (objetos e interface com center de 0 a 1). Depois use play_step para avancar com toques e botoes, olhando a cada passo. Termine com play_stop.")]
    async fn play_start(&self, Parameters(a): Parameters<At<PlayStart>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "play_start");
        let p = a.args;
        with_images(slow(move || session::start(&root, p.scene, p.seed, p.screen, p.language)).await)
    }

    #[tool(description = "Avanca uma partida: alguns quadros com entradas (toque, botao, joystick), um toque no centro de um botao ou objeto pelo id (tap), troca de camera (shots), mudancas na cena e expressoes a conferir. Devolve a foto e o que esta na tela no ultimo quadro, as variaveis e os erros. Mudou um script ou a cena no meio? O proximo passo ja usa a versao nova.")]
    async fn play_step(&self, Parameters(a): Parameters<At<PlayStep>>) -> CallToolResult {
        let p = a.args;
        let st = session::Step { frames: p.frames, inputs: p.inputs, tap: p.tap, edits: p.edits, expect: p.expect, closeups: p.closeups, shots: p.shots };
        let id = p.session;
        with_images(slow(move || session::step(&id, st)).await)
    }

    #[tool(description = "Fecha uma partida e devolve o roteiro inteiro dela (serve como plan do run para repetir ou virar teste). Com video: true, filma a partida inteira que voce jogou e devolve o caminho do MP4.")]
    async fn play_stop(&self, Parameters(a): Parameters<At<PlayStop>>) -> CallToolResult {
        let p = a.args;
        let v = p.video.then(|| forja_core::Video { fps: p.fps.unwrap_or(30), ..Default::default() });
        out(slow(move || session::stop(&p.session, v)).await)
    }

    #[tool(description = "Compila o app: android (APK de teste), android_release (AAB assinado para a Google Play, precisa da chave de envio) ou ios_simulator. A primeira vez leva alguns minutos. Nunca publica. Antes, leia guide('build').")]
    async fn build(&self, Parameters(a): Parameters<At<Build>>) -> CallToolResult {
        let root = match self.at(a.project) { Ok(r) => r, Err(e) => return out(Err(e)) };
        history::touch_mcp(&root, "build");
        out(slow(move || mobile::build(&root, a.args.target)).await)
    }

    #[tool(description = "Poe no projeto do jogo o pipeline que gera o app na nuvem: github (GitHub Actions, .github/workflows/forja.yml) ou codemagic (codemagic.yaml). So escreve o arquivo e lista os segredos a cadastrar; nao publica nada. Antes, leia guide('ci').")]
    async fn ci_setup(&self, Parameters(a): Parameters<At<CiSetup>>) -> CallToolResult { self.on("ci_setup", a.project, |r| crate::ci::setup(r, a.args.service, a.args.forja_ref, a.args.force)) }

    #[tool(description = "Confere se o computador tem o que precisa para gerar o app (SDK Android, NDK, Java, Xcode, alvos do Rust). Devolve o que falta e como resolver.", annotations(read_only_hint = true))]
    async fn doctor(&self, Parameters(d): Parameters<Doctor>) -> CallToolResult { out(slow(move || Ok(doctor::report(d.target))).await) }
}

#[tool_handler]
impl ServerHandler for Forja {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build()).with_instructions("Forja: motor de jogos mobile operado por IA. Comece por guide(topic: overview).")
    }
}

/// Pasta do projeto pedida pela IA. So vale dentro da raiz do servidor: a IA nao le nem grava fora dela.
fn project_dir(root: &Path, p: Option<PathBuf>) -> Result<PathBuf, String> {
    let Some(p) = p else { return Ok(root.to_path_buf()) };
    let rel = if p.is_absolute() { p.strip_prefix(root).map(Path::to_path_buf).unwrap_or(p) } else { p };
    if rel.as_os_str().is_empty() || rel == Path::new(".") { return Ok(root.to_path_buf()); }
    let s = rel.to_str().ok_or("caminho invalido: use letras comuns no nome da pasta")?;
    forja_core::ops::inside(root, s).map_err(|e| format!("{e}. O servidor so mexe dentro de {}", root.display()))
}

pub async fn serve(root: PathBuf) -> Result<(), String> {
    let root = root.canonicalize().map_err(|e| format!("pasta {}: {e}", root.display()))?;
    let s = Forja { root }.serve(rmcp::transport::stdio()).await.map_err(|e| e.to_string())?;
    s.waiting().await.map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_stays_inside_root() {
        let root = Path::new("/p/jogos");
        assert_eq!(project_dir(root, None).unwrap(), root);
        assert_eq!(project_dir(root, Some(".".into())).unwrap(), root);
        assert_eq!(project_dir(root, Some("meu_jogo".into())).unwrap(), root.join("meu_jogo"));
        assert_eq!(project_dir(root, Some("/p/jogos/meu_jogo".into())).unwrap(), root.join("meu_jogo"));
        for bad in ["/Users/thiago", "../fora", "meu_jogo/../../fora", "/p/jogos/../fora", "/p/jogosx"] {
            let e = project_dir(root, Some(bad.into())).unwrap_err();
            assert!(e.contains("caminho invalido"), "{bad}: {e}");
        }
    }
}
