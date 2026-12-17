//! `forja`: linha de comando e servidor MCP. A saida e sempre JSON; codigo de saida 0 = certo, 1 = problema.
mod api;
mod ci;
mod device;
mod doctor;
mod files;
mod mcp;
mod mobile;
mod native;
mod project;
mod quick;
mod session;
mod signing;
mod textures;
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::{io::Read, path::PathBuf};

#[derive(Parser)]
#[command(name = "forja", version, about = "Motor de jogos mobile feito para IAs")]
struct Cli {
    /// Pasta do projeto
    #[arg(short, long, global = true, default_value = ".")]
    project: PathBuf,
    #[command(subcommand)]
    cmd: Cmd,
}
#[derive(Subcommand)]
enum Cmd {
    /// Cria um projeto
    New { name: String, bundle_id: String },
    /// Configuracao, cenas e arquivos
    Info,
    /// Manual: overview, script, components, object, settings, run ou um componente
    Guide { #[arg(default_value = "overview")] topic: String },
    /// Le uma cena ou objetos dela
    Scene { name: String, ids: Vec<String> },
    /// Edita uma cena. JSON com scene, upsert, remove e settings; "-" le da entrada padrao
    Edit { json: String },
    /// Traz modelos 3D para models/ como .glb: fbx, obj, stl, glb (e blend, dae, 3ds, ply com o Blender).
    /// Varios FBX do Mixamo (personagem e animacoes) viram um modelo so, uma animacao por arquivo
    Import {
        files: Vec<PathBuf>,
        /// Caminho no projeto, como models/heroi.glb. Sem isto, models/<nome do personagem>.glb
        #[arg(long)] to: Option<String>,
        /// Prende no lugar as animacoes que andam sozinhas (root motion)
        #[arg(long)] in_place: bool,
        /// Escala extra (a unidade do arquivo ja vira metro sozinha)
        #[arg(long)] scale: Option<f32>,
        /// Meia volta para olhar para -Z (padrao: so quem tem esqueleto); --turn-around false desliga
        #[arg(long)] turn_around: Option<bool>,
    },
    /// Grava um script; o codigo vem da entrada padrao
    Script { path: String },
    /// Confere todas as cenas e scripts
    Check,
    /// Ultimas mudancas feitas pela IA ou pela linha de comando
    History { #[arg(default_value_t = 20)] limit: usize },
    /// Desfaz uma mudanca do historico pelo numero
    Undo { seq: u64 },
    /// Executa sem janela com um roteiro em JSON; "-" le da entrada padrao
    Run { #[arg(default_value = "{}")] plan: String },
    /// Mede o motor com a cena de estresse (sem janela): carga e tempo por quadro, fisica e scripts
    Bench {
        /// "grande": mede checar, editar e rodar um projeto de 10 mil objetos, 61 cenas e 200 scripts.
        /// "midia": prova de escala com muitos modelos, texturas e sons, rodada com a placa de video
        #[arg(value_parser = ["grande", "midia"])] kind: Option<String>,
        /// Com "grande" ou "midia": deixa o projeto nesta pasta nova, em vez de apagar no fim
        #[arg(long, requires = "kind")] keep: Option<PathBuf>,
        /// Com "midia": quantos modelos .glb, texturas e sons o projeto tem
        #[arg(long, default_value_t = 80)] models: u32,
        #[arg(long, default_value_t = 900)] textures: u32,
        #[arg(long, default_value_t = 250)] sounds: u32,
        #[arg(long, default_value_t = 1500)] objects: u32,
        #[arg(long, default_value_t = 600)] bodies: u32,
        #[arg(long, default_value_t = 300)] scripts: u32,
        #[arg(long, default_value_t = 600)] frames: u32,
    },
    /// Abre o jogo numa janela
    Play,
    /// Compila o app
    Build {
        target: mobile::Target,
        /// Uma linha JSON por evento (etapa, progresso, log) enquanto compila; o resultado vem na ultima linha
        #[arg(long)]
        stream: bool,
    },
    /// Confere se o computador tem o que precisa para gerar o app (SDK Android, Xcode, Rust) e diz como resolver
    Doctor { target: Option<mobile::Target> },
    /// Ver no celular (modo de teste): liga o emulador Android, instala o app de teste so quando o motor
    /// muda e liga ao editor aberto (ou ao `forja live`): cena, scripts, imagens e sons mudam la na hora.
    /// --restart volta o jogo ao comeco; --stop desliga (com --close-emulator fecha o emulador)
    Device {
        target: mobile::Target,
        #[arg(long)] stream: bool,
        #[arg(long)] restart: bool,
        #[arg(long)] stop: bool,
        #[arg(long, requires = "stop")] close_emulator: bool,
    },
    /// Tempo real sem o editor: abre a porta do projeto e repassa o que muda no disco, ate Ctrl-C
    Live,
    /// Poe no projeto do jogo o pipeline que gera o app no GitHub Actions ou no Codemagic (so escreve o
    /// arquivo; nao publica nada). --forja-ref fixa a versao do Forja usada no build
    Ci { service: ci::Service, #[arg(long)] forja_ref: Option<String>, #[arg(long)] force: bool },
    /// Chave de envio do Android (fica fora do projeto; a senha vai no Chaves do macOS). Sem argumentos, mostra o que falta
    /// --password-stdin le a senha da entrada padrao e guarda no Chaves (nunca na linha de comando).
    /// Apple: --apple-team, --apple-key (.p8 fora do projeto), --apple-issuer e --apple-key-id; texto vazio apaga
    Signing {
        #[arg(long)] keystore: Option<PathBuf>,
        #[arg(long)] alias: Option<String>,
        #[arg(long)] password_stdin: bool,
        #[arg(long)] apple_team: Option<String>,
        #[arg(long)] apple_key: Option<PathBuf>,
        #[arg(long)] apple_issuer: Option<String>,
        #[arg(long)] apple_key_id: Option<String>,
    },
    /// Configuracoes do projeto (nome, bundle_id, version, orientation, start_scene, icon) com validacao.
    /// Com --set, muda so os campos do JSON ("-" le da entrada padrao); icon: null tira o icone
    Project { #[arg(long)] set: Option<String> },
    /// Servidor MCP
    Mcp,
}
fn input(s: String) -> Result<String, String> {
    if s != "-" { return Ok(s); }
    let mut b = String::new();
    std::io::stdin().read_to_string(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}
fn parse<T: serde::de::DeserializeOwned>(s: String) -> Result<T, String> { serde_json::from_str(&input(s)?).map_err(|e| format!("JSON invalido: {e}")) }

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let c = Cli::parse();
    let p = c.project;
    let r: api::Res = match c.cmd {
        Cmd::New { name, bundle_id } => api::create(&p, &name, &bundle_id),
        Cmd::Info => api::info(&p),
        Cmd::Guide { topic } => api::guide(&topic),
        Cmd::Scene { name, ids } => api::scene_get(&p, &name, &ids),
        Cmd::Edit { json } => parse(json).and_then(|e| api::scene_edit(&p, "cli", e)),
        Cmd::Import { files: list, to, in_place, scale, turn_around } => {
            let list: Vec<PathBuf> = list.into_iter().map(|f| if f.is_absolute() { f } else { std::env::current_dir().map(|d| d.join(&f)).unwrap_or(f) }).collect();
            files::import(&p, "cli", &list, to.as_deref(), forja_import::Options { in_place, scale, turn_around, ..Default::default() })
        }
        Cmd::Script { path } => input("-".into()).and_then(|s| api::script_write(&p, "cli", &path, &s)),
        Cmd::Check => api::check(&p),
        Cmd::History { limit } => api::history(&p, limit),
        Cmd::Undo { seq } => api::undo(&p, "cli", seq),
        Cmd::Run { plan } => parse(plan).and_then(|x| api::run(&p, x)),
        Cmd::Bench { kind: Some(k), keep, models, textures, sounds, frames, .. } if k == "midia" =>
            api::bench_media(forja_core::bench::Media { models, textures, sounds }, keep.as_deref(), frames),
        Cmd::Bench { kind: Some(_), keep, .. } => api::bench_big(keep.as_deref()),
        Cmd::Bench { objects, bodies, scripts, frames, .. } => api::bench(forja_core::bench::Stress { objects, bodies, scripts }, frames),
        Cmd::Play => api::play(&p),
        Cmd::Build { target, stream: false } => mobile::build(&p, target),
        Cmd::Build { target, stream: true } => mobile::build_with(&p, target, &mut |e| println!("{e}")),
        Cmd::Doctor { target } => Ok(doctor::report(target)),
        Cmd::Device { target, stream, restart, stop, close_emulator } => {
            let a = if stop { device::Action::Stop { close: close_emulator } } else if restart { device::Action::Restart } else { device::Action::Open };
            device::act(&p, target, a, &mut |e| if stream { println!("{e}") })
        }
        Cmd::Live => device::live(&p),
        Cmd::Ci { service, forja_ref, force } => ci::setup(&p, service, forja_ref, force),
        Cmd::Signing { keystore, alias, password_stdin, apple_team, apple_key, apple_issuer, apple_key_id } => {
            let password = if password_stdin {
                let mut t = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut t).map(|_| Some(t.trim_end_matches(['\n', '\r']).to_string())).map_err(|e| e.to_string())
            } else { Ok(None) };
            password.and_then(|password| signing::command(&p, signing::Set { keystore, alias, apple_team, apple_key, apple_issuer, apple_key_id, password }))
        }
        Cmd::Project { set: None } => project::get(&p),
        Cmd::Project { set: Some(j) } => parse::<serde_json::Map<String, Value>>(j).and_then(|m| project::set(&p, &m)),
        Cmd::Mcp => { if let Err(e) = mcp::serve(p).await { eprintln!("{e}"); std::process::exit(1); } return }
    };
    let (v, ok) = match r { Ok(v) => { let ok = v["ok"] != false; (v, ok) } Err(e) => (json!({"ok": false, "error": e}), false) };
    match v { Value::String(s) => println!("{s}"), v => println!("{v}") }
    std::process::exit(if ok { 0 } else { 1 });
}
