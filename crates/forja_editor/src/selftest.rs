//! Roteiro de teste do proprio app, com fotos da janela.
//!
//! `FORJA_EDITOR_TEST=pasta forja_editor test_scenes/basic` roda e grava as fotos e `manifest.json` em `pasta`.
//! `FORJA_EDITOR_SUITE=fluxo,telas,montar,idioma,codigo,ia,build` (`montar-telas` roda com test_scenes/screens, `pincel` com
//! test_scenes/tilemap, `luz` com test_scenes/baked_light, `sculpt` com test_scenes/sculpt) escolhe as partes (padrao: todas menos build, que gera o APK e leva minutos;
//! `tudo` inclui o build). `codigo` e `ia` esperam o projeto de teste (test_scenes/basic). `pecas` abre e joga cada
//! cena de `FORJA_EDITOR_CENAS` com fotos (scripts/proof-editor.sh).
//!
//! Cada passo espera uma condicao, com tempo maximo, em vez de um horario: o teste nao depende
//! da velocidade da maquina. O projeto aberto e copiado para uma pasta temporaria, entao o
//! original nunca muda, mesmo se o teste cair no meio. Falha = mensagem `FALHOU` e codigo de saida 1.
use crate::{app::cli, doc::*, panels::{build, code::{error_link, open_at, open_code}, hierarchy::{self, delete, duplicate, family}, viewport::View}};
use bevy::{camera::{ImageRenderTarget, RenderTarget}, input::touch::{TouchInput, TouchPhase}, prelude::*, render::view::screenshot::{Screenshot, save_to_disk}};
use bevy_egui::{PrimaryEguiContext, egui, input::EguiInputEvent};
use forja_core::{history, ops};
use serde_json::{Value, json};
use std::{path::{Path, PathBuf}, time::{Duration, Instant}};

type Res = Result<bool, String>;
type Run = Box<dyn FnMut(&mut World, &mut Ctx) -> Res + Send + Sync>;

/// Um passo: devolve Ok(true) quando terminou, Ok(false) para tentar de novo no proximo quadro.
struct Step { name: String, max: f32, run: Run }

#[derive(Default)]
pub struct Ctx {
    out: PathBuf,
    /// Copia do projeto, onde o teste mexe
    root: PathBuf,
    shots: Vec<String>,
    frames: u32,
    /// Bugs conhecidos que o teste viu: nao derrubam o resto, mas saem no fim e no manifest
    warnings: Vec<String>,
    /// Suite bench: inicio da medida, medidas, tempos de quadro e CPU no inicio da janela de 10 s
    t0: Option<Instant>,
    bench: Vec<Value>,
    samples: Vec<f32>,
    cpu: Option<(Instant, f64)>,
    images: bevy::ecs::message::MessageCursor<AssetEvent<Image>>,
}

#[derive(Default)]
pub struct State { steps: Vec<Step>, at: usize, started: f32, ctx: Ctx, report: Vec<serde_json::Value>, done: bool }

fn step(name: impl Into<String>, max: f32, run: impl FnMut(&mut World, &mut Ctx) -> Res + Send + Sync + 'static) -> Step { Step { name: name.into(), max, run: Box::new(run) } }
/// Faz algo uma vez.
fn act(name: &str, mut f: impl FnMut(&mut Ed, &Path) -> Result<(), String> + Send + Sync + 'static) -> Step {
    // Cada passo pede o proximo quadro: parado, o editor so acordaria com um evento de verdade (o mouse da pessoa).
    step(name, 1.0, move |w, c| { redraw(w); let root = c.root.clone(); f(&mut w.resource_mut::<Ed>(), &root).map(|_| true) })
}
/// Espera ate a condicao valer.
fn until(name: &str, max: f32, f: impl Fn(&Ed, &Path) -> bool + Send + Sync + 'static) -> Step {
    step(name, max, move |w, c| { redraw(w); Ok(f(w.resource::<Ed>(), &c.root)) })
}
/// Deixa a tela assentar (layout do egui, cena carregada) antes de uma foto.
/// Parado, o editor nao desenha sozinho (frente LEVE): a espera acorda a janela a cada quadro.
fn settle(n: u32) -> Step { step(format!("esperar {n} quadros"), 30.0, move |w, c| { redraw(w); c.frames += 1; if c.frames >= n { c.frames = 0; Ok(true) } else { Ok(false) } }) }
/// The screen of the Mac is locked: the system gives a black picture of any window.
fn locked() -> bool {
    cfg!(target_os = "macos") && std::process::Command::new("ioreg").args(["-n", "Root", "-d1"]).output().is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("\"CGSSessionScreenIsLocked\"=Yes"))
}
/// Where the interface is drawn: the window or, only for a picture with the screen locked, an image of the same size.
fn surface(w: &mut World, to: RenderTarget) { for mut t in w.query_filtered::<&mut RenderTarget, With<PrimaryEguiContext>>().iter_mut(w) { *t = to.clone(); } }
/// Foto da janela, e espera o arquivo existir.
fn shot(name: &'static str) -> Vec<Step> {
    // The picture is taken of the same target, scale included: with another scale Bevy gives a black one.
    let img: std::sync::Arc<std::sync::Mutex<Option<RenderTarget>>> = Default::default();
    let (made, seen) = (img.clone(), img.clone());
    vec![
        step(format!("onde desenhar {name}"), 2.0, move |w, _| {
            redraw(w);
            if !locked() { return Ok(true); }
            let (px, scale) = w.query_filtered::<&Window, With<bevy::window::PrimaryWindow>>().single(w).map(|x| (x.physical_size(), x.scale_factor())).map_err(|e| e.to_string())?;
            let h = w.resource_mut::<Assets<Image>>().add(Image::new_target_texture(px.x, px.y, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None));
            let to = RenderTarget::Image(ImageRenderTarget { handle: h, scale_factor: scale });
            surface(w, to.clone());
            *made.lock().unwrap() = Some(to);
            Ok(true)
        }),
        settle(8),
        step(format!("foto {name}"), 1.0, move |w, c| {
            let file = c.out.join(format!("{name}.png"));
            let _ = std::fs::remove_file(&file);
            w.spawn(seen.lock().unwrap().clone().map_or_else(Screenshot::primary_window, Screenshot)).observe(save_to_disk(file));
            c.shots.push(name.into());
            Ok(true)
        }),
        step(format!("gravar {name}.png"), 10.0, move |w, c| {
            redraw(w);
            if !c.out.join(format!("{name}.png")).is_file() { return Ok(false); }
            if img.lock().unwrap().take().is_some() { surface(w, RenderTarget::Window(bevy::window::WindowRef::Primary)); }
            Ok(true)
        }),
    ]
}
/// Foto da janela e da imagem onde o editor desenha a cena ou o jogo (`<nome>-vista.png`). A da imagem sai certa
/// mesmo com a tela do Mac bloqueada, quando o sistema entrega a janela preta.
fn shot_vista(name: &'static str) -> Vec<Step> {
    let mut v = shot(name);
    v.push(step(format!("foto da vista {name}"), 1.0, move |w, c| {
        let img = w.get_resource::<forja_runtime::OffscreenTarget>().ok_or("o editor nao tem a imagem da vista")?.image.clone();
        let file = c.out.join(format!("{name}-vista.png"));
        let _ = std::fs::remove_file(&file);
        w.spawn(Screenshot::image(img)).observe(save_to_disk(file));
        Ok(true)
    }));
    v.push(step(format!("gravar {name}-vista.png"), 10.0, move |w, c| { redraw(w); Ok(c.out.join(format!("{name}-vista.png")).is_file()) }));
    v
}
fn check(ok: bool, msg: impl FnOnce() -> String) -> Result<(), String> { if ok { Ok(()) } else { Err(msg()) } }
fn on_disk(root: &Path) -> forja_core::Scene { ops::load_scene(root, "main").unwrap_or_else(|e| panic!("cena do disco: {e}")) }
fn x_of(ed: &Ed, id: &str) -> Option<f32> { ed.doc.as_ref()?.scene.objects.iter().find(|o| o.id == id).map(|o| o.position[0]) }
fn has(ed: &Ed, id: &str) -> bool { ed.doc.as_ref().is_some_and(|d| d.scene.objects.iter().any(|o| o.id == id)) }
fn logs(ed: &Ed) -> String { ed.log.iter().map(|l| l.1.as_str()).collect::<Vec<_>>().join(" | ") }

/// ⌘ no Mac, Ctrl nos outros: como o teclado de verdade chega ao egui.
fn cmd() -> egui::Modifiers { egui::Modifiers { mac_cmd: cfg!(target_os = "macos"), ctrl: !cfg!(target_os = "macos"), command: true, ..Default::default() } }
fn alt_cmd() -> egui::Modifiers { egui::Modifiers { alt: true, ..cmd() } }
/// Tecla apertada e solta, como o egui recebe da janela.
fn key(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    [true, false].map(|pressed| egui::Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers }).into()
}
/// Manda eventos de teclado para a interface e espera alguns quadros para ela reagir.
fn input(name: &str, events: Vec<egui::Event>) -> Vec<Step> {
    vec![
        step(name, 1.0, move |w, _| {
            let ctx = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("sem contexto do egui")?;
            for event in events.clone() { w.write_message(EguiInputEvent { context: ctx, event }); }
            Ok(true)
        }),
        settle(4),
    ]
}
fn typing(text: &str) -> Vec<Step> { input(&format!("digitar {text:?}"), vec![egui::Event::Text(text.into())]) }
/// Aba de codigo ativa, com o caminho esperado.
fn active<'a>(ed: &'a mut Ed, path: &str) -> Result<&'a mut Code, String> {
    let at = ed.code_at;
    match ed.code.get_mut(at) { Some(c) if c.path == path => Ok(c), c => Err(format!("aba ativa {:?}, esperava {path}", c.map(|c| c.path.clone()))) }
}

/// Uma chamada de ferramenta no servidor MCP de verdade, como a IA faria: abre `forja mcp`, chama e fecha.
fn mcp_call(root: &Path, tool: &str, args: Value) -> Result<Value, String> {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    let mut child = Command::new(cli()).arg("-p").arg(root).arg("mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|e| format!("abrir {} mcp: {e}", cli().display()))?;
    let (mut stdin, out) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || for l in BufReader::new(out).lines().map_while(Result::ok) { if tx.send(l).is_err() { break; } });
    // Sem id e um aviso: nao tem resposta.
    let mut ask = |id: Option<u64>, method: &str, params: Value| -> Result<Value, String> {
        let msg = match id { Some(id) => json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}), None => json!({"jsonrpc": "2.0", "method": method}) };
        writeln!(stdin, "{msg}").map_err(|e| e.to_string())?;
        let Some(id) = id else { return Ok(Value::Null) };
        loop {
            let l = rx.recv_timeout(std::time::Duration::from_secs(20)).map_err(|_| format!("{method}: sem resposta do MCP em 20 s"))?;
            if let Ok(v) = serde_json::from_str::<Value>(&l) && v["id"] == id { return Ok(v); }
        }
    };
    let r = ask(Some(1), "initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "forja-selftest", "version": "0"}}))
        .and_then(|_| ask(None, "notifications/initialized", Value::Null))
        .and_then(|_| ask(Some(2), "tools/call", json!({"name": tool, "arguments": args})));
    let _ = child.kill();
    let _ = child.wait();
    let r = r?;
    check(r["error"].is_null() && r["result"]["isError"] != true, || format!("{tool} falhou: {r}"))?;
    Ok(r)
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let name = e.file_name();
        if name == ".forja" { continue; }
        if e.file_type()?.is_dir() { copy_dir(&e.path(), &to.join(&name))?; } else { std::fs::copy(e.path(), to.join(&name))?; }
    }
    Ok(())
}

/// Abre uma copia do projeto que o editor abriu.
fn open_copy() -> Vec<Step> {
    vec![
        until("abrir o projeto", 30.0, |ed, _| ed.doc.is_some()),
        step("copiar o projeto", 1.0, |w, c| {
            let ed = w.resource::<Ed>();
            let src = ed.doc.as_ref().unwrap().root.clone();
            let dst = std::env::temp_dir().join(format!("forja-editor-test-{}", std::process::id())).join(src.file_name().unwrap_or_default());
            let _ = std::fs::remove_dir_all(&dst);
            copy_dir(&src, &dst).map_err(|e| format!("copiar {}: {e}", src.display()))?;
            c.root = dst.canonicalize().map_err(|e| e.to_string())?;
            let root = c.root.clone();
            w.resource_mut::<Ed>().acts.push(Act::Open(root));
            Ok(true)
        }),
        until("abrir a copia", 30.0, |ed, root| ed.doc.as_ref().is_some_and(|d| d.root == root)),
        settle(60),
    ]
}

fn fluxo() -> Vec<Step> {
    let mut v = vec![act("selecionar player", |ed, _| { ed.selected = Some("player".into()); ed.tab = Tab::Scene; Ok(()) })];
    v.extend(shot("01-cena"));
    v.extend([
        act("mover player", |ed, _| { ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "player").unwrap().position[0] = 3.0); Ok(()) }),
        until("a edicao chega ao disco", 5.0, |_, root| on_disk(root).objects.iter().any(|o| o.id == "player" && o.position[0] == 3.0)),
        act("desfazer e refazer", |ed, _| {
            ed.step(true);
            check(x_of(ed, "player") == Some(0.0), || format!("desfazer falhou: x = {:?}", x_of(ed, "player")))?;
            ed.step(false);
            check(x_of(ed, "player") == Some(3.0), || format!("refazer falhou: x = {:?}", x_of(ed, "player")))?;
            ed.step(true);
            Ok(())
        }),
        act("duplicar e excluir com filhos", |ed, root| {
            duplicate(ed);
            let f = family(ed, "player_2");
            check(f.len() == 4, || format!("filhos nao foram copiados: {f:?}"))?;
            delete(ed);
            check(!on_disk(root).objects.iter().any(|o| o.id.starts_with("player_2")), || "a copia ficou no disco".into())
        }),
        act("a IA edita pela CLI", |_, root| {
            let o = std::process::Command::new(cli()).arg("-p").arg(root).args(["edit", r##"{"scene":"main","upsert":[{"id":"torre","position":[3,1.5,2],"components":{"mesh":{"shape":"cylinder","size":[1.5,3,1.5],"color":"#8a6cff"},"collider":{}}}]}"##])
                .output().map_err(|e| format!("CLI {}: {e}", cli().display()))?;
            check(o.status.success(), || format!("a CLI falhou: {}", String::from_utf8_lossy(&o.stdout)))
        }),
        until("a mudanca da IA chega", 5.0, |ed, _| has(ed, "torre")),
    ]);
    v.extend(shot("02-ia"));
    v.extend([
        act("desfazer a IA", |ed, _| { ed.step(true); Ok(()) }),
        // Espera o disco em vez de conferir na hora: se falhar, o log mostra o que o desfazer pegou.
        step("o desfazer da IA chega ao disco", 3.0, |w, c| {
            let gone = !on_disk(&c.root).objects.iter().any(|o| o.id == "torre");
            if !gone && w.resource::<Ed>().doc.as_ref().is_some_and(|d| d.scene.objects.iter().any(|o| o.id == "torre")) {
                return Err(format!("desfazer a IA pegou outro passo; a torre continua. Log: {}", logs(w.resource::<Ed>())));
            }
            Ok(gone)
        }),
        act("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }),
        until("o jogo comeca", 10.0, |ed, _| ed.mode == Mode::Play),
        step("tocar na tela", 1.0, |w, _| {
            w.write_message(TouchInput { phase: TouchPhase::Started, position: Vec2::new(87.0, 700.0), window: Entity::PLACEHOLDER, force: None, id: 9 });
            Ok(true)
        }),
        settle(90),
    ]);
    v.extend(shot("03-jogando"));
    v.extend([
        act("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }),
        until("volta a editar", 10.0, |ed, _| ed.mode == Mode::Edit),
        act("sem erros no log", |ed, _| check(!ed.log.iter().any(|l| l.0 == Level::Error), || logs(ed))),
    ]);
    v
}

fn telas() -> Vec<Step> {
    let mut v = vec![act("cena sem selecao", |ed, _| { ed.tab = Tab::Scene; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; Ok(()) })];
    v.extend(shot("10-cena-sem-selecao"));
    v.push(step("vista de cima", 1.0, |w, _| { let mut view = w.resource_mut::<View>(); view.yaw = 0.0; view.pitch = 1.55; Ok(true) }));
    v.extend(shot("11-cena-de-cima"));
    v.push(step("vista padrao", 1.0, |w, _| { *w.resource_mut::<View>() = View::default(); Ok(true) }));
    v.push(act("aba jogo", |ed, _| { ed.tab = Tab::Game; Ok(()) }));
    v.extend(shot("12-jogo-parado"));
    v.push(act("abrir script", |ed, _| { open_code(ed, "scripts/player.rhai"); check(ed.tab == Tab::Code, || logs(ed)) }));
    v.extend(shot("13-codigo"));
    v.push(act("script com erro", |ed, _| {
        let c = &mut ed.code[ed.code_at];
        c.text = c.text.replacen("fn ", "fn fn ", 1);
        c.error = forja_core::validate::syntax_error(&c.text);
        check(c.error.is_some(), || "o erro de sintaxe nao apareceu".into())
    }));
    v.extend(shot("14-codigo-erro"));
    v.push(act("desfazer o erro", |ed, _| { let c = &mut ed.code[ed.code_at]; c.text = c.saved.clone(); c.error = None; ed.tab = Tab::Scene; Ok(()) }));
    v.push(act("objeto com problema", |ed, _| {
        ed.selected = Some("player".into());
        ed.edit(|s| s.objects.iter_mut().find(|o| o.id == "player").unwrap().scale = [0.0, 1.0, 1.0]);
        ed.commit(true);
        ed.problems = true;
        Ok(())
    }));
    // A validacao roda em segundo plano (doc::recheck): o resultado chega em alguns quadros.
    v.push(until("o validador aponta bad_scale", 10.0, |ed, _| ed.doc.as_ref().is_some_and(|d| d.issues.iter().any(|i| i.code == "bad_scale"))));
    v.extend(shot("15-problemas"));
    v.push(act("tirar o problema", |ed, _| { ed.step(true); ed.problems = false; ed.selected = None; Ok(()) }));
    v.push(act("painel IA", |ed, _| { ed.show_ai = true; Ok(()) }));
    // A janela da IA entra com fade: sem esperar, a foto sai translucida.
    v.push(settle(40));
    v.extend(shot("16-ia"));
    v.push(act("painel build", |ed, _| { ed.show_ai = false; ed.build.open = true; build::check_env(ed); Ok(()) }));
    v.push(until("checagem do ambiente", 60.0, |ed, _| !ed.build.env.is_empty()));
    v.extend(shot("17-build-ambiente"));
    v.push(act("fechar build", |ed, _| { ed.build.open = false; Ok(()) }));
    v
}

const PLAYER: &str = "scripts/player.rhai";
const COIN: &str = "scripts/coin.rhai";
/// Linha que so existe na versao nao salva do script.
const MARCA: &str = "log(\"versao-nova-sem-salvar\");";
/// player.rhai como estava no disco, para devolver no fim.
static ORIGINAL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Aba Codigo pelo teclado, jogar com script nao salvo e erro de script que abre a linha.
fn codigo() -> Vec<Step> {
    let mut v = vec![
        act("abrir dois scripts", |ed, _| {
            ed.show_ai = false; ed.problems = false; ed.build.open = false;
            open_code(ed, COIN);
            open_code(ed, PLAYER);
            check(ed.tab == Tab::Code, || logs(ed))?;
            let c = active(ed, PLAYER)?;
            c.text = c.saved.clone();
            let _ = ORIGINAL.set(c.saved.clone());
            Ok(())
        }),
        settle(10),
    ];
    v.extend(input("⌘F", key(egui::Key::F, cmd())));
    v.extend(typing("coin"));
    v.extend(shot("30-codigo-buscar"));
    v.extend(input("⌥⌘F", key(egui::Key::F, alt_cmd())));
    v.extend(shot("31-codigo-substituir"));
    v.extend(input("Esc fecha a busca", key(egui::Key::Escape, egui::Modifiers::NONE)));
    v.extend(input("⌘G", key(egui::Key::G, cmd())));
    v.extend(typing("20"));
    v.extend(input("Enter vai para a linha", key(egui::Key::Enter, egui::Modifiers::NONE)));
    v.push(step("o Enter do ⌘G nao entra no codigo", 1.0, |w, c| {
        let mut ed = w.resource_mut::<Ed>();
        let s = active(&mut ed, PLAYER)?;
        if s.text != s.saved {
            c.warnings.push("⌘G 20 + Enter tambem inseriu uma linha vazia no codigo (o Enter vazou para o editor)".into());
            s.text = s.saved.clone();
        }
        Ok(true)
    }));
    v.extend(shot("32-codigo-linha-20"));
    v.extend(typing("set_po"));
    v.push(act("o texto entrou no codigo", |ed, _| {
        let c = active(ed, PLAYER)?;
        check(c.text.lines().any(|l| l.trim_start().starts_with("set_po")), || "o texto digitado nao entrou no editor".into())
    }));
    v.extend(shot("33-codigo-autocompletar"));
    v.extend(input("Esc fecha a lista", key(egui::Key::Escape, egui::Modifiers::NONE)));
    // Trocar de aba salva a anterior: so a aba ativa fica com "•".
    v.push(act("mudar coin.rhai sem salvar", |ed, _| {
        let c = active(ed, PLAYER)?;
        c.text = c.saved.clone();
        open_code(ed, COIN);
        let c = active(ed, COIN)?;
        c.text = format!("{}\n// mudanca do teste\n", c.saved);
        Ok(())
    }));
    v.extend(shot("34-codigo-abas-alteradas"));
    v.extend(input("⌘W", key(egui::Key::W, cmd())));
    v.push(act("⌘W salvou e fechou a aba", |ed, root| {
        check(!ed.code.iter().any(|c| c.path == COIN), || "a aba coin.rhai continua aberta".into())?;
        let disk = std::fs::read_to_string(root.join(COIN)).map_err(|e| e.to_string())?;
        check(disk.contains("mudanca do teste"), || "coin.rhai fechou sem salvar".into())
    }));
    v.extend([
        act("mudar player.rhai sem salvar", |ed, _| {
            open_code(ed, PLAYER);
            let c = active(ed, PLAYER)?;
            c.text = c.saved.replacen("set_var(\"lives\", 3);", &format!("set_var(\"lives\", 3);\n    {MARCA}"), 1);
            check(c.text.contains(MARCA), || "player.rhai nao tem set_var(\"lives\", 3)".into())
        }),
        act("jogar com o script sem salvar", |ed, root| {
            let disk = std::fs::read_to_string(root.join(PLAYER)).map_err(|e| e.to_string())?;
            check(!disk.contains(MARCA), || "player.rhai ja estava salvo; o teste nao prova nada".into())?;
            ed.acts.push(Act::Play);
            Ok(())
        }),
        until("o jogo comeca", 10.0, |ed, _| ed.mode == Mode::Play),
        until("o jogo roda a versao nova", 10.0, |ed, _| ed.log.iter().any(|l| l.1.contains("versao-nova-sem-salvar"))),
        act("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }),
        until("volta a editar", 10.0, |ed, _| ed.mode == Mode::Edit),
        // Erro que so aparece rodando: funcao com nome errado.
        act("script com funcao errada", |ed, _| {
            open_code(ed, PLAYER);
            let c = active(ed, PLAYER)?;
            c.text = c.text.replacen(MARCA, "set_postion(this.id, 0.0, 1.0, 0.0);", 1);
            ed.acts.push(Act::Play);
            Ok(())
        }),
        until("o erro do script chega ao log", 10.0, |ed, _| ed.log.iter().any(|l| l.0 == Level::Error && l.1.contains("set_postion"))),
        act("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }),
        until("volta a editar", 10.0, |ed, _| ed.mode == Mode::Edit),
        act("mostrar a atividade", |ed, _| { ed.problems = false; ed.tab = Tab::Scene; Ok(()) }),
    ]);
    v.extend(shot("35-erro-script-log"));
    v.push(act("o clique no erro abre a linha", |ed, _| {
        let msg = ed.log.iter().rev().find(|l| l.0 == Level::Error && l.1.contains("set_postion")).map(|l| l.1.clone()).unwrap_or_default();
        let (path, line) = error_link(&msg).ok_or_else(|| format!("o erro nao vira link: {msg}"))?;
        check(path == PLAYER, || format!("o link abre {path}"))?;
        open_at(ed, &path, line);
        check(ed.tab == Tab::Code && active(ed, PLAYER).is_ok(), || logs(ed))
    }));
    v.extend(shot("36-erro-abre-linha"));
    // Erro de sintaxe salvo: aparece em Problemas, com link para a linha.
    v.extend([
        act("script com erro de sintaxe salvo", |ed, root| {
            let c = active(ed, PLAYER)?;
            let bad = c.text.replacen("set_postion(this.id, 0.0, 1.0, 0.0);", "set_var(\"x\" 1);", 1);
            ops::write(&root.join(PLAYER), &bad)?;
            c.text = bad.clone();
            c.saved = bad;
            ed.tab = Tab::Scene;
            ed.problems = true;
            Ok(())
        }),
        until("Problemas aponta o script", 10.0, |ed, _| ed.doc.as_ref().is_some_and(|d| d.issues.iter().any(|i| i.code == "script_syntax"))),
    ]);
    v.extend(shot("37-problemas-script"));
    v.push(act("o clique em Problemas abre a linha", |ed, _| {
        let msg = ed.doc.as_ref().and_then(|d| d.issues.iter().find(|i| i.code == "script_syntax")).map(|i| i.message.clone()).unwrap_or_default();
        let (path, line) = error_link(&msg).ok_or_else(|| format!("o problema nao vira link: {msg}"))?;
        open_at(ed, &path, line);
        check(ed.tab == Tab::Code && active(ed, PLAYER).is_ok(), || logs(ed))
    }));
    v.extend(shot("38-problemas-abre-linha"));
    v.extend([
        act("devolver o script original", |ed, root| {
            let orig = ORIGINAL.get().cloned().ok_or("sem o player.rhai original")?;
            ops::write(&root.join(PLAYER), &orig)?;
            let c = active(ed, PLAYER)?;
            c.text = orig.clone();
            c.saved = orig;
            c.error = None;
            ed.problems = false;
            ed.tab = Tab::Scene;
            Ok(())
        }),
        until("Problemas limpa", 10.0, |ed, _| ed.doc.as_ref().is_some_and(|d| !d.issues.iter().any(|i| i.code == "script_syntax"))),
    ]);
    v
}

/// Painel da IA: antes de conectar, conectada pelo MCP de verdade, e o Desfazer da linha do tempo.
fn ia() -> Vec<Step> {
    let mut v = vec![
        act("IA sem conexao", |ed, root| { let _ = std::fs::remove_file(root.join(history::MCP_SEEN)); ed.tab = Tab::Scene; ed.show_ai = true; Ok(()) }),
        settle(40),
    ];
    v.extend(shot("40-ia-sem-conexao"));
    v.extend([
        step("a IA chama o MCP", 30.0, |_, c| {
            mcp_call(&c.root, "scene_edit", json!({"scene": "main", "upsert": [{"id": "torre_ia", "position": [3, 1.5, 2],
                "components": {"mesh": {"shape": "cylinder", "size": [1.5, 3, 1.5], "color": "#8a6cff"}}}]}))?;
            check(history::mcp_seen(&c.root).is_some(), || format!("{} nao foi gravado", history::MCP_SEEN))?;
            Ok(true)
        }),
        until("a mudanca da IA chega", 5.0, |ed, _| has(ed, "torre_ia")),
        // O painel rele o disco a cada meio segundo.
        settle(60),
    ]);
    v.extend(shot("41-ia-conectada"));
    v.extend([
        act("Desfazer na linha do tempo", |_, root| {
            let items = history::timeline(root);
            let (e, _) = items.iter().rev().find(|(e, undone)| !undone && e.by == "mcp").ok_or("a linha do tempo nao tem a mudanca do MCP")?;
            history::undo_to(root, e.seq, "editor").map(|_| ()).map_err(|(n, e)| format!("{n} desfeita(s); parou porque {e}"))
        }),
        until("o desfazer chega ao editor", 5.0, |ed, _| !has(ed, "torre_ia")),
        settle(60),
    ]);
    v.extend(shot("42-ia-desfeita"));
    v.push(act("fechar a IA", |ed, _| { ed.show_ai = false; Ok(()) }));
    v
}

// ---- Medidas de docs/REAL_TIME.md §2 (suite bench, so quando pedida) ----

/// 4x4 pixels, para trocar a imagem de um material.
const PNG_VERMELHO: &[u8] = &[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,4,0,0,0,4,8,2,0,0,0,38,147,9,41,0,0,0,16,73,68,65,84,120,156,99,184,163,161,1,71,12,196,113,0,243,3,18,193,35,211,130,69,0,0,0,0,73,69,78,68,174,66,96,130];
const PNG_AZUL: &[u8] = &[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,4,0,0,0,4,8,2,0,0,0,38,147,9,41,0,0,0,16,73,68,65,84,120,156,99,208,8,184,3,71,12,196,113,0,29,146,21,65,199,129,64,56,0,0,0,0,73,69,78,68,174,66,96,130];

fn ms(d: f64) -> f64 { (d * 10.0).round() / 10.0 }
fn write_bytes(p: &Path, b: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
    std::fs::write(p, b).map_err(|e| format!("gravar {}: {e}", p.display()))
}
/// Acorda a janela como um clique faria (o editor parado so redesenha com evento ou a cada 300 ms).
fn redraw(w: &mut World) { w.write_message(bevy::window::RequestRedraw); }
/// Uma acao da pessoa: faz, acorda a janela e zera o relogio.
fn trigger(name: &str, mut f: impl FnMut(&mut Ed, &Path) -> Result<(), String> + Send + Sync + 'static) -> Step {
    step(name, 1.0, move |w, c| { let root = c.root.clone(); f(&mut w.resource_mut::<Ed>(), &root)?; c.t0 = Some(Instant::now()); redraw(w); Ok(true) })
}
/// Tempo ate a condicao valer, conferido depois do `work` do quadro. `awake` mantem a janela acordada
/// (acao da pessoa); sem ele vale o ritmo real do editor parado (mudanca de fora: IA, disco).
/// Passou do maximo: anota que nao aconteceu e segue.
fn measure(name: &'static str, max: f32, awake: bool, f: impl Fn(&mut World, &Path) -> bool + Send + Sync + 'static) -> Step {
    step(format!("medir {name}"), max + 2.0, move |w, c| {
        let t = c.t0.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0);
        let root = c.root.clone();
        if f(w, &root) { c.bench.push(json!({"medida": name, "ms": ms(t)})); return Ok(true); }
        if t > max as f64 * 1000.0 { c.bench.push(json!({"medida": name, "ms": null, "nota": format!("nao aconteceu em {max} s")})); return Ok(true); }
        if awake { redraw(w); }
        Ok(false)
    })
}
/// Media e p95 do intervalo entre quadros, com a janela sempre acordada.
fn frame_times(name: &'static str, n: usize) -> Step {
    step(format!("quadros {name}"), 60.0, move |w, c| {
        redraw(w);
        if c.samples.is_empty() && let Some(mut p) = w.get_resource_mut::<forja_runtime::perf::Perf>() { forja_runtime::perf::reset(&mut p); }
        c.samples.push(w.resource::<Time<Real>>().delta_secs() * 1000.0);
        if c.samples.len() <= n { return Ok(false); }
        let mut s: Vec<f32> = c.samples.drain(..).skip(1).collect();
        s.sort_by(f32::total_cmp);
        let avg = s.iter().sum::<f32>() / s.len() as f32;
        let fases = w.get_resource::<forja_runtime::perf::Perf>().map(forja_runtime::perf::report);
        c.bench.push(json!({"medida": name, "quadro_ms_media": ms(avg as f64), "quadro_ms_p95": ms(s[s.len() * 95 / 100] as f64), "fps": (1000.0 / avg).round(), "fases": fases}));
        Ok(true)
    })
}
fn has_live(w: &mut World, id: &str) -> bool { w.query::<&forja_runtime::Obj>().iter(w).any(|o| o.def.id == id) }
fn log_has(w: &World, text: &str) -> bool { w.resource::<Ed>().log.iter().any(|l| l.1.contains(text)) }
/// Segundos de CPU usados por este processo ate agora (ps: "m:ss.cc" ou "h:mm:ss").
fn cpu_secs() -> Result<f64, String> {
    let o = std::process::Command::new("ps").args(["-o", "time=", "-p", &std::process::id().to_string()]).output().map_err(|e| e.to_string())?;
    let t = String::from_utf8_lossy(&o.stdout).trim().to_string();
    t.split(':').try_fold(0.0, |acc, p| p.trim().parse::<f64>().map(|v| acc * 60.0 + v)).map_err(|_| format!("ps devolveu {t:?}"))
}

/// CPU com o editor parado: 10 s sem acordar a janela.
fn idle_cpu(what: &'static str) -> Step {
    step(format!("medir {what} (10 s)"), 20.0, move |w, c| {
        let now = cpu_secs()?;
        match c.cpu {
            None => {
                c.cpu = Some((Instant::now(), now));
                // Out of focus or with the screen locked, the sleeping editor takes up to 60 s to have another frame.
                std::thread::spawn(|| { std::thread::sleep(Duration::from_secs(10)); wake(); });
                Ok(false)
            }
            Some((t, s0)) if t.elapsed() >= Duration::from_secs(10) => {
                let pct = (now - s0) / t.elapsed().as_secs_f64() * 100.0;
                c.bench.push(json!({"medida": what, "pct": ms(pct)}));
                c.cpu = None;
                // The time of the next step already counts, and it only runs when there is a frame.
                redraw(w);
                Ok(true)
            }
            _ => Ok(false),
        }
    })
}

/// Da criacao do app ate o projeto da linha de comando aberto.
fn app_open() -> Step {
    step("medir abrir o app com o projeto", 30.0, |w, c| {
        if w.resource::<Ed>().doc.is_none() { return Ok(false); }
        let t = w.resource::<Time<Real>>().startup().elapsed().as_secs_f64() * 1000.0;
        c.bench.push(json!({"medida": "abrir o app com o projeto", "ms": ms(t)}));
        // Com a hora do lancamento (ms desde 1970), mede tambem desde o processo comecar, como no Unity.
        if let Some(l) = std::env::var("FORJA_BENCH_LAUNCH_MS").ok().and_then(|v| v.parse::<f64>().ok()) {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0);
            c.bench.push(json!({"medida": "abrir o app com o projeto (desde o lancamento)", "ms": ms(now - l)}));
        }
        Ok(true)
    })
}

fn bench() -> Vec<Step> {
    let mut v = vec![act("bench: so a cena", |ed, _| { ed.tab = Tab::Scene; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; ed.code.clear(); Ok(()) }), settle(20)];
    for _ in 0..5 {
        v.push(trigger("reabrir o projeto", |ed, root| { ed.doc = None; ed.acts.push(Act::Open(root.to_path_buf())); Ok(()) }));
        v.push(measure("abrir projeto (ja aberto antes)", 10.0, true, |w, _| w.resource::<Ed>().doc.is_some()));
        v.push(settle(10));
        v.push(trigger("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
        v.push(measure("entrar no Jogar", 10.0, true, |w, _| w.resource::<Ed>().mode == Mode::Play && has_live(w, "player")));
        v.push(settle(30));
        v.push(trigger("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }));
        v.push(measure("parar e voltar a editar", 10.0, true, |w, _| w.resource::<Ed>().mode == Mode::Edit));
        v.push(settle(10));
    }
    for i in 0..5 {
        let id: &'static str = ["torre_b0", "torre_b1", "torre_b2", "torre_b3", "torre_b4"][i];
        v.push(step("a IA muda a cena pelo MCP", 30.0, move |_, c| {
            mcp_call(&c.root, "scene_edit", json!({"scene": "main", "upsert": [{"id": id, "position": [i as f32, 3.0, 0.0], "components": {"mesh": {"shape": "box"}}}]}))?;
            c.t0 = Some(Instant::now());
            Ok(true)
        }));
        v.push(measure("mudanca da IA (MCP) visivel no editor", 5.0, false, move |w, _| has(w.resource::<Ed>(), id)));
    }
    v.push(settle(10));
    v.push(idle_cpu("CPU do editor parado"));
    // Com o jogo rodando: script salvo e mudanca da IA chegam?
    v.extend([
        trigger("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }),
        measure("entrar no Jogar", 10.0, true, |w, _| w.resource::<Ed>().mode == Mode::Play),
        settle(30),
        step("salvar script com o jogo rodando", 1.0, |_, c| {
            let f = c.root.join(PLAYER);
            let t = std::fs::read_to_string(&f).map_err(|e| e.to_string())?;
            let _ = ORIGINAL.set(t.clone());
            ops::write(&f, &t.replacen("fn on_update(dt) {", "fn on_update(dt) {\n    log(\"bench-quente\");", 1))?;
            c.t0 = Some(Instant::now());
            Ok(true)
        }),
        measure("salvar script -> efeito no jogo rodando", 3.0, false, |w, _| log_has(w, "bench-quente")),
        step("a IA muda a cena com o jogo rodando", 30.0, |_, c| {
            mcp_call(&c.root, "scene_edit", json!({"scene": "main", "upsert": [{"id": "torre_jogo", "position": [0.0, 3.0, 0.0], "components": {"mesh": {"shape": "box"}}}]}))?;
            c.t0 = Some(Instant::now());
            Ok(true)
        }),
        measure("mudanca da IA (MCP) visivel no jogo rodando", 3.0, false, |w, _| has_live(w, "torre_jogo")),
        trigger("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }),
        measure("parar e voltar a editar", 10.0, true, |w, _| w.resource::<Ed>().mode == Mode::Edit),
        step("devolver o script", 1.0, |_, c| { ops::write(&c.root.join(PLAYER), ORIGINAL.get().ok_or("sem o original")?)?; Ok(true) }),
    ]);
    // Trocar a imagem de um material.
    v.extend([
        step("imagem no material", 1.0, |w, c| {
            write_bytes(&c.root.join("images/bench.png"), PNG_VERMELHO)?;
            let mut ed = w.resource_mut::<Ed>();
            ed.edit(|s| if let Some(m) = s.objects.iter_mut().find(|o| o.id == "island_1").and_then(|o| o.components.mesh.as_mut()) { m.texture = Some("images/bench.png".into()); });
            ed.commit(true);
            Ok(true)
        }),
        settle(60),
        step("trocar a imagem no disco", 1.0, |w, c| {
            c.images = w.resource::<Messages<AssetEvent<Image>>>().get_cursor_current();
            write_bytes(&c.root.join("images/bench.png"), PNG_AZUL)?;
            c.t0 = Some(Instant::now());
            Ok(true)
        }),
        step("medir trocar imagem -> atualizada", 6.0, |w, c| {
            let t = c.t0.map_or(0.0, |t| t.elapsed().as_secs_f64() * 1000.0);
            let msgs = w.resource::<Messages<AssetEvent<Image>>>();
            if c.images.read(msgs).any(|e| matches!(e, AssetEvent::Modified { .. })) { c.bench.push(json!({"medida": "trocar imagem -> atualizada", "ms": ms(t)})); return Ok(true); }
            if t > 5000.0 { c.bench.push(json!({"medida": "trocar imagem -> atualizada", "ms": null, "nota": "nao aconteceu em 5 s"})); return Ok(true); }
            Ok(false)
        }),
    ]);
    // FORJA_BENCH_SO_QUADROS=1: so a cena de estresse (rodadas curtas do scripts/bench-keys.sh).
    if std::env::var("FORJA_BENCH_SO_QUADROS").is_ok_and(|x| x == "1") { v.truncate(2); }
    // Cena de estresse do forja bench (1500 objetos, 600 corpos, 300 scripts).
    v.extend([
        step("gravar a cena de estresse", 5.0, |_, c| {
            let mut scene = forja_core::bench::scene(forja_core::bench::Stress::default());
            scene["settings"] = json!({"sky_color": "#8fd0f5"});
            ops::write(&c.root.join("scenes/estresse.scene.json"), &scene.to_string())?;
            ops::write(&c.root.join("scripts/spin.rhai"), "fn on_start() { this.t = 0.0; }\nfn on_update(dt) { this.t += dt; set_rotation(this.id, 0, this.t * 90.0, 0); }\n")?;
            Ok(true)
        }),
        settle(5),
        trigger("abrir a cena de estresse", |ed, _| { ed.acts.push(Act::Scene("estresse".into())); Ok(()) }),
        measure("abrir a cena de 1500 objetos", 30.0, true, |w, _| w.resource::<Ed>().doc.as_ref().is_some_and(|d| d.name == "estresse")),
        settle(30),
        frame_times("editor com 1500 objetos", 120),
        trigger("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }),
        measure("entrar no Jogar com 1500 objetos", 30.0, true, |w, _| w.resource::<Ed>().mode == Mode::Play && has_live(w, "body_0")),
        settle(30),
        frame_times("jogo com 1500 objetos", 300),
        trigger("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }),
        measure("parar com 1500 objetos", 30.0, true, |w, _| w.resource::<Ed>().mode == Mode::Edit),
    ]);
    v
}

/// Suite escala: o projeto da prova de escala (`forja bench midia --keep pasta`, docs/BENCH.md), cena a cena:
/// abrir no editor, quadros do editor, entrar no Jogar com tudo carregado, quadros do jogo e parar.
/// `FORJA_EDITOR_TEST=saida FORJA_EDITOR_SUITE=escala forja_editor pasta` (scripts/bench-media.sh faz isso).
fn escala() -> Vec<Step> {
    let mut v = vec![act("escala: so a cena", |ed, _| { ed.tab = Tab::Scene; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; ed.code.clear(); Ok(()) }), settle(20)];
    let name = |what: &str, scene: &str| -> &'static str { Box::leak(format!("{what} {scene}").into_boxed_str()) };
    // A cena inicial ja esta aberta: comeca pela segunda, para cada abertura ser uma troca de verdade.
    let mut order: Vec<&'static str> = forja_core::bench::MEDIA_SCENES.iter().map(|s| s.0).collect();
    order.rotate_left(1);
    for scene in order {
        v.push(trigger("abrir a cena", move |ed, _| { ed.acts.push(Act::Scene(scene.into())); Ok(()) }));
        v.push(measure(name("abrir a cena", scene), 60.0, true, move |w, _| w.resource::<Ed>().doc.as_ref().is_some_and(|d| d.name == scene)));
        // Mesmo relogio da troca: ate a ultima textura da cena chegar (a troca em si nao espera os arquivos).
        v.push(measure(name("abrir a cena com as texturas carregadas", scene), 60.0, true, move |w, _| {
            let Some(d) = w.resource::<Ed>().doc.as_ref().filter(|d| d.name == scene) else { return false };
            let server = w.resource::<AssetServer>();
            d.scene.objects.iter().filter_map(|o| o.components.mesh.as_ref()?.texture.as_deref())
                .all(|p| server.get_handle::<Image>(p.to_string()).is_some_and(|h| server.is_loaded_with_dependencies(h.id()) || server.load_state(h.id()).is_failed()))
        }));
        v.push(settle(30));
        v.push(frame_times(name("editor com a cena", scene), 120));
        v.push(trigger("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
        v.push(measure(name("entrar no Jogar com a cena", scene), 60.0, true, |w, _| w.resource::<Ed>().mode == Mode::Play && has_live(w, "peca_0")));
        v.push(settle(30));
        v.push(frame_times(name("jogo com a cena", scene), 300));
        v.push(trigger("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }));
        v.push(measure(name("parar com a cena", scene), 30.0, true, |w, _| w.resource::<Ed>().mode == Mode::Edit));
        v.push(settle(10));
    }
    v
}

/// Suite jogar: quadros do editor e do Jogar numa cena de um projeto qualquer (`FORJA_EDITOR_CENAS=cena`, padrao a
/// inicial), sem copiar o projeto. Para medir onde o usuario joga: `FORJA_EDITOR_TEST=saida FORJA_EDITOR_SUITE=jogar
/// FORJA_EDITOR_CENAS=world forja_editor /tmp/copia` (com o medidor por fase e sem teto da tela, como a bench).
fn jogar_cena() -> Vec<Step> {
    let scene: &'static str = Box::leak(std::env::var("FORJA_EDITOR_CENAS").unwrap_or_default().split(',').next().unwrap_or("").trim().to_string().into_boxed_str());
    vec![
        until("abrir o projeto", 60.0, |ed, _| ed.doc.is_some()),
        act("jogar: so a cena", |ed, _| { ed.tab = Tab::Scene; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; ed.code.clear(); Ok(()) }),
        trigger("abrir a cena", move |ed, _| { if !scene.is_empty() { ed.acts.push(Act::Scene(scene.into())); } Ok(()) }),
        measure("abrir a cena", 120.0, true, move |w, _| w.resource::<Ed>().doc.as_ref().is_some_and(|d| scene.is_empty() || d.name == scene)),
        settle(120),
        frame_times("editor com a cena", std::env::var("FORJA_JOGAR_QUADROS_EDITOR").ok().and_then(|v| v.parse().ok()).unwrap_or(240)),
        trigger("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }),
        measure("entrar no Jogar", 120.0, true, |w, _| w.resource::<Ed>().mode == Mode::Play),
        settle(120),
        frame_times("jogo no editor", 600),
        trigger("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }),
        measure("parar", 60.0, true, |w, _| w.resource::<Ed>().mode == Mode::Edit),
    ]
}

/// Suite andar: 20 agentes com caminhos longos num terreno de relevo (`test_scenes/terrain`, cena `walk`): quadros do
/// editor parado na cena, tempo do botao que mostra onde da para andar e quadros com o jogo rodando.
/// `FORJA_EDITOR_TEST=saida FORJA_EDITOR_SUITE=andar forja_editor test_scenes/terrain`.
fn andar() -> Vec<Step> {
    let mut v = vec![
        act("andar: so a cena", |ed, _| { ed.tab = Tab::Scene; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; ed.code.clear(); Ok(()) }),
        settle(20),
        trigger("abrir a cena", |ed, _| { ed.acts.push(Act::Scene("walk".into())); Ok(()) }),
        measure("abrir a cena do terreno", 60.0, true, |w, _| w.resource::<Ed>().doc.as_ref().is_some_and(|d| d.name == "walk")),
        settle(60),
        frame_times("editor com o terreno", 120),
        step("mostrar onde da para andar", 1.0, |w, c| { w.resource_mut::<View>().ways = true; c.t0 = Some(Instant::now()); redraw(w); Ok(true) }),
        measure("area de andar pronta", 30.0, true, |w, _| w.resource::<forja_runtime::nav::ShowArea>().ready()),
        settle(10),
    ];
    v.extend(shot("andar_area"));
    v.extend([
        step("esconder a area", 1.0, |w, _| { w.resource_mut::<View>().ways = false; redraw(w); Ok(true) }),
        settle(10),
        trigger("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }),
        measure("entrar no Jogar com o terreno", 60.0, true, |w, _| w.resource::<Ed>().mode == Mode::Play && has_live(w, "agente1")),
        settle(5),
        frame_times("jogo: 20 agentes procurando caminho", 300),
        frame_times("jogo: 20 agentes andando no terreno", 1200),
    ]);
    v.extend(shot("andar_jogo"));
    v.push(trigger("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }));
    v.push(measure("parar com o terreno", 30.0, true, |w, _| w.resource::<Ed>().mode == Mode::Edit));
    v
}

/// Lado da grade da cena enorme da suite regioes: 90 x 90 caixas, 8 m entre elas (720 m de lado).
const ENORME: usize = 90;
const PASSO: f32 = 8.0;
fn caixas(w: &mut World) -> usize { w.query::<&forja_runtime::Obj>().iter(w).filter(|o| o.def.id.starts_with("caixa_")).count() }
fn caixa_y(s: &forja_core::Scene, id: &str) -> Option<f32> { s.objects.iter().find(|o| o.id == id).map(|o| o.position[1]) }

/// Suite regioes: cena enorme no editor. A mesma cena aberta com tudo carregado (antes) e carregando em volta da
/// camera do editor (depois, acima de `editor_limit`). Escolher um objeto de uma regiao fora traz a regiao dele, e
/// salvar nunca perde os objetos que nao estao carregados (conferido no disco, de proposito).
/// `FORJA_EDITOR_TEST=saida FORJA_EDITOR_SUITE=regioes forja_editor projeto`.
fn regioes() -> Vec<Step> {
    let total = ENORME * ENORME;
    let perto = format!("caixa_{}_{}", ENORME / 2, ENORME / 2);
    let longe = "caixa_0_0".to_string();
    let mut v = vec![
        act("regioes: so a cena", |ed, _| { ed.tab = Tab::Scene; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; ed.code.clear(); Ok(()) }),
        step("gravar a cena enorme", 5.0, |_, c| {
            let half = ENORME as f32 * PASSO / 2.0;
            let mut objs = vec![
                json!({"id": "camera", "position": [0.0, 30.0, 40.0], "rotation": [-35.0, 0.0, 0.0], "components": {"camera": {"fov": 60.0}}}),
                json!({"id": "sun", "rotation": [-50.0, 30.0, 0.0], "components": {"light": {"kind": "directional", "intensity": 6000.0}}}),
                json!({"id": "chao", "components": {"mesh": {"shape": "plane", "size": [half * 2.0 + 8.0, 1.0, half * 2.0 + 8.0], "color": "#5a8f4a"}}}),
            ];
            for i in 0..ENORME { for j in 0..ENORME {
                objs.push(json!({"id": format!("caixa_{i}_{j}"), "position": [i as f32 * PASSO - half + PASSO / 2.0, 0.5, j as f32 * PASSO - half + PASSO / 2.0],
                    "components": {"mesh": {"shape": "box", "size": [1.0, 1.0, 1.0], "color": "#8a8f99"}}}));
            } }
            for (name, limit) in [("enorme_tudo", 1_000_000), ("enorme", 5000)] {
                let s = json!({"settings": {"sky_color": "#8fd0f5", "regions": {"size": 64.0, "load": 160.0, "editor_limit": limit}}, "objects": objs});
                ops::write(&c.root.join(format!("scenes/{name}.scene.json")), &s.to_string())?;
            }
            Ok(true)
        }),
        settle(5),
    ];
    for (scene, quando) in [("enorme_tudo", "antes"), ("enorme", "depois")] {
        let name = move |what: &str| -> &'static str { Box::leak(format!("{what} ({quando})").into_boxed_str()) };
        let p = perto.clone();
        v.extend([
            step("camera do editor no meio", 1.0, |w, _| { w.resource_mut::<View>().target = Vec3::ZERO; w.resource_mut::<forja_runtime::region::Eye>().0 = Some(Vec3::ZERO); Ok(true) }),
            trigger("abrir a cena enorme", move |ed, _| { ed.acts.push(Act::Scene(scene.into())); Ok(()) }),
            measure(name("abrir a cena de 8100 objetos"), 60.0, true, move |w, _| w.resource::<Ed>().doc.as_ref().is_some_and(|d| d.name == scene) && has_live(w, &p)),
            settle(30),
            step("contar o que carregou", 1.0, move |w, c| { let n = caixas(w); c.bench.push(json!({"medida": name("objetos carregados no editor"), "n": n, "cena": total})); Ok(true) }),
            frame_times(name("editor com a cena enorme"), 120),
        ]);
    }
    let (p, l) = (perto.clone(), longe.clone());
    v.push(step("so a regiao da camera carregou", 1.0, move |w, _| {
        let n = caixas(w);
        check(n > 0 && n < total, || format!("carregou {n} de {total}"))?;
        check(has_live(w, &p) && !has_live(w, &l), || "a caixa perto devia estar e a longe nao".into())?;
        Ok(true)
    }));
    // Salvar com a maior parte da cena fora do motor.
    let p = perto.clone();
    v.push(act("mudar a caixa perto e salvar", move |ed, _| { let id = p.clone(); ed.edit(|s| if let Some(o) = s.objects.iter_mut().find(|o| o.id == id) { o.position[1] = 3.0; }); ed.commit(true); Ok(()) }));
    let (p, l) = (perto.clone(), longe.clone());
    v.push(act("o disco tem a cena inteira", move |_, root| {
        let s = ops::load_scene(root, "enorme").map_err(|e| e.to_string())?;
        let n = s.objects.iter().filter(|o| o.id.starts_with("caixa_")).count();
        check(n == total, || format!("o disco ficou com {n} de {total} caixas"))?;
        check(caixa_y(&s, &p) == Some(3.0) && caixa_y(&s, &l) == Some(0.5), || "a mudanca nao foi gravada certa".into())
    }));
    // Escolher um objeto de longe traz a regiao dele.
    let l = longe.clone();
    v.push(trigger("escolher a caixa de longe", move |ed, _| { ed.selected = Some(l.clone()); Ok(()) }));
    let l = longe.clone();
    v.push(measure("escolher um objeto de uma regiao fora -> carregado", 10.0, true, move |w, _| has_live(w, &l)));
    let l = longe.clone();
    v.push(act("mudar a caixa de longe e salvar", move |ed, _| { let id = l.clone(); ed.edit(|s| if let Some(o) = s.objects.iter_mut().find(|o| o.id == id) { o.position[1] = 5.0; }); ed.commit(true); Ok(()) }));
    v.push(settle(10));
    let l = longe.clone();
    v.push(step("a caixa de longe mudou no motor", 1.0, move |w, _| {
        let y = w.query::<(&forja_runtime::Obj, &Transform)>().iter(w).find(|(o, _)| o.def.id == l).map(|(_, t)| t.translation.y);
        check(y.is_some_and(|y| (y - 5.0).abs() < 0.01), || format!("a caixa de longe esta em y {y:?}"))?;
        Ok(true)
    }));
    // Soltar a caixa de longe e salvar de novo: a regiao dela sai e o disco continua inteiro.
    v.push(act("soltar e salvar de novo", |ed, _| { ed.selected = None; Ok(()) }));
    v.push(settle(30));
    let p = perto.clone();
    v.push(act("mudar a caixa perto de novo", move |ed, _| { let id = p.clone(); ed.edit(|s| if let Some(o) = s.objects.iter_mut().find(|o| o.id == id) { o.position[1] = 4.0; }); ed.commit(true); Ok(()) }));
    let (p, l) = (perto.clone(), longe.clone());
    v.push(step("a regiao de longe saiu e o disco continua inteiro", 1.0, move |w, c| {
        check(!has_live(w, &l), || "a caixa de longe devia ter saido".into())?;
        let s = ops::load_scene(&c.root, "enorme").map_err(|e| e.to_string())?;
        let n = s.objects.iter().filter(|o| o.id.starts_with("caixa_")).count();
        check(n == total, || format!("o disco ficou com {n} de {total} caixas"))?;
        check(caixa_y(&s, &p) == Some(4.0) && caixa_y(&s, &l) == Some(5.0), || "faltou mudanca no disco".into())?;
        Ok(true)
    }));
    v
}

/// Suite pecas: prova na janela do editor, cena a cena (`FORJA_EDITOR_CENAS=a,b`, padrao `main`). Para cada cena:
/// abrir, esperar as texturas, foto do editor, Jogar uns 3 s, quadros do jogo, foto do jogo, Parar, e os erros e
/// avisos que o log teve nessa cena. Cada foto vem da janela e da imagem da vista (`shot_vista`). Cena com erro de proposito: `FORJA_EDITOR_ERRO_ESPERADO=nome` (ai falha se o
/// erro NAO aparecer). No fim grava `folha.png` (janela, cena e jogo lado a lado, uma linha por cena) e falha se alguma
/// cena teve erro inesperado ou nao entrou no Jogar. `scripts/proof-editor.sh` roda isto em todos os test_scenes/.
fn pecas() -> Vec<Step> {
    use std::sync::{Arc, Mutex};
    let lista = |k: &str| -> Vec<String> { std::env::var(k).unwrap_or_default().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect() };
    let mut cenas = lista("FORJA_EDITOR_CENAS");
    if cenas.is_empty() { cenas.push("main".into()); }
    let esperado = lista("FORJA_EDITOR_ERRO_ESPERADO");
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let falhas: Arc<Mutex<Vec<String>>> = Default::default();
    let mut v = vec![act("pecas: so a cena", |ed, _| { ed.tab = Tab::Scene; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; ed.code.clear(); Ok(()) }), settle(20)];
    // A primeira foto da janela pode sair preta no Mac: esta e so para aquecer.
    v.extend(shot("00-aquecer"));
    for cena in &cenas {
        let c: &'static str = leak(cena.clone());
        let marca: &'static str = leak(format!("--- prova da cena {c} ---"));
        let quer_erro = esperado.contains(cena);
        v.push(act(&format!("marcar o log de {c}"), move |ed, _| { ed.say(Level::Info, marca); Ok(()) }));
        v.push(trigger(&format!("abrir {c}"), move |ed, _| { ed.tab = Tab::Scene; ed.selected = None; ed.acts.push(Act::Scene(c.into())); Ok(()) }));
        v.push(step(format!("a cena {c} abriu"), 60.0, move |w, _| { redraw(w); Ok(w.resource::<Ed>().doc.as_ref().is_some_and(|d| d.name == c)) }));
        // Mesmo relogio da troca: ate a ultima textura da cena chegar (ou falhar, que aparece no log).
        v.push(measure(leak(format!("abrir {c} com as texturas")), 60.0, true, move |w, _| {
            let Some(d) = w.resource::<Ed>().doc.as_ref().filter(|d| d.name == c) else { return false };
            let server = w.resource::<AssetServer>();
            d.scene.objects.iter().filter_map(|o| o.components.mesh.as_ref()?.texture.as_deref())
                .all(|p| server.get_handle::<Image>(p.to_string()).is_some_and(|h| server.is_loaded_with_dependencies(h.id()) || server.load_state(h.id()).is_failed()))
        }));
        v.push(settle(30));
        v.extend(shot_vista(leak(format!("{c}-1-editor"))));
        v.push(act("aba Jogo parada", |ed, _| { ed.tab = Tab::Game; Ok(()) }));
        v.push(settle(30));
        v.extend(shot_vista(leak(format!("{c}-0-jogo-parado"))));
        v.push(trigger("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
        v.push(measure(leak(format!("entrar no Jogar {c}")), 30.0, true, |w, _| w.resource::<Ed>().mode == Mode::Play));
        let f = falhas.clone();
        v.push(act(&format!("{c} esta jogando"), move |ed, _| {
            if ed.mode != Mode::Play { f.lock().unwrap().push(format!("{c}: nao entrou no Jogar ({})", logs(ed))); }
            Ok(())
        }));
        v.push(settle(180));
        v.push(frame_times(leak(format!("jogo {c}")), 120));
        // Quais cameras desenham e para onde: a do jogo tem de ir para a imagem da vista.
        v.push(step(format!("cameras de {c}"), 1.0, move |w, ctx| {
            let alvo = w.get_resource::<forja_runtime::OffscreenTarget>().map(|t| t.image.id());
            let cams: Vec<Value> = w.query::<(&Camera, &bevy::camera::RenderTarget, Option<&forja_runtime::Obj>)>().iter(w)
                .map(|(cam, r, o)| json!({"obj": o.map(|o| o.def.id.clone()), "ativa": cam.is_active, "ordem": cam.order, "recorte": cam.viewport.as_ref().map(|v| [v.physical_position.x, v.physical_position.y, v.physical_size.x, v.physical_size.y]), "tamanho": cam.physical_target_size().map(|s| [s.x, s.y]),
                    "alvo": match r { bevy::camera::RenderTarget::Image(i) if Some(i.handle.id()) == alvo => "vista".to_string(), bevy::camera::RenderTarget::Image(_) => "outra imagem".into(), other => format!("{other:?}").chars().take(30).collect() }}))
                .collect();
            ctx.bench.push(json!({"medida": format!("cameras de {c}"), "cameras": cams}));
            Ok(true)
        }));
        let foto = leak(format!("{c}-2-jogando"));
        v.extend(shot_vista(foto));
        // Imagem do jogo lisa = nada desenhado: vira aviso, quem olha a folha decide.
        v.push(step(format!("a foto de {c} tem desenho"), 1.0, move |_, ctx| {
            let img = image::open(ctx.out.join(format!("{foto}-vista.png"))).map_err(|e| format!("abrir {foto}-vista.png: {e}"))?.to_luma8();
            let (w, h) = img.dimensions();
            let px: Vec<f64> = (0..h).step_by(4).flat_map(|y| (0..w).step_by(4).map(move |x| (x, y))).map(|(x, y)| img.get_pixel(x, y)[0] as f64).collect();
            let media = px.iter().sum::<f64>() / px.len().max(1) as f64;
            let desvio = (px.iter().map(|p| (p - media).powi(2)).sum::<f64>() / px.len().max(1) as f64).sqrt();
            ctx.bench.push(json!({"medida": format!("foto do jogo {c}: variacao"), "valor": ms(desvio)}));
            if desvio < 2.0 { ctx.warnings.push(format!("{c}: a imagem do jogo esta lisa (variacao {desvio:.1})")); }
            Ok(true)
        }));
        v.push(trigger("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }));
        v.push(until(&format!("{c} parou"), 30.0, |ed, _| ed.mode == Mode::Edit));
        let f = falhas.clone();
        v.push(step(format!("log da cena {c}"), 1.0, move |w, ctx| {
            let ed = w.resource::<Ed>();
            // O log guarda 500 linhas: se a marca saiu, vale o log inteiro.
            let de = ed.log.iter().rposition(|l| l.1 == marca).map_or(0, |i| i + 1);
            let linhas = &ed.log[de..];
            let erros: Vec<&str> = linhas.iter().filter(|l| l.0 == Level::Error).map(|l| l.1.as_str()).collect();
            let avisos: Vec<&str> = linhas.iter().filter(|l| l.0 == Level::Warn).map(|l| l.1.as_str()).collect();
            ctx.bench.push(json!({"medida": format!("log da cena {c}"), "erros": erros, "avisos": avisos.len(), "primeiros_avisos": avisos.iter().take(5).collect::<Vec<_>>(), "erro_esperado": quer_erro}));
            if quer_erro && erros.is_empty() { f.lock().unwrap().push(format!("{c}: esperava um erro no log e nao veio")); }
            if !quer_erro && !erros.is_empty() { f.lock().unwrap().push(format!("{c}: {}", erros.join(" | "))); }
            Ok(true)
        }));
    }
    let nomes = cenas.clone();
    v.push(step("folha com as fotos", 10.0, move |_, ctx| {
        // Por cena: a janela jogando (preta com a tela bloqueada), a cena no editor e o jogo.
        let (lado, alto) = (480u32, 360u32);
        let mut folha = image::RgbaImage::from_pixel(lado * 3 + 16, (alto + 6) * nomes.len() as u32 + 6, image::Rgba([24, 24, 28, 255]));
        for (i, c) in nomes.iter().enumerate() {
            for (j, qual) in ["2-jogando", "1-editor-vista", "2-jogando-vista"].iter().enumerate() {
                let Ok(img) = image::open(ctx.out.join(format!("{c}-{qual}.png"))) else { continue };
                let t = img.thumbnail(lado, alto).to_rgba8();
                image::imageops::overlay(&mut folha, &t, (4 + j as u32 * (lado + 4)) as i64, (6 + i as u32 * (alto + 6)) as i64);
            }
        }
        folha.save(ctx.out.join("folha.png")).map_err(|e| format!("gravar folha.png: {e}"))?;
        Ok(true)
    }));
    v.push(step("nenhuma cena com erro inesperado", 1.0, move |_, _| { let f = falhas.lock().unwrap(); check(f.is_empty(), || f.join(" || ")).map(|_| true) }));
    v
}

fn build_android() -> Vec<Step> {
    let mut v = vec![
        act("gerar APK", |ed, _| { build::start(ed, 0); check(ed.build.run.is_some(), || logs(ed)) }),
        settle(30),
    ];
    v.extend(shot("20-build-andamento"));
    v.push(until("o build termina", 600.0, |ed, _| ed.build.run.is_none() && ed.build.last.is_some()));
    v.extend(shot("21-build-fim"));
    v.push(act("o build deu certo", |ed, _| {
        let last = ed.build.last.as_ref().unwrap();
        check(last.v["ok"] == true, || format!("build falhou: {}", last.v))
    }));
    v
}

/// Montar a tela arrastando, na janela de verdade, parado e jogando (com o botao Montar tela): o motor desenha o
/// botao onde a conta do editor diz; arrastar o botao ate o meio de baixo grava anchor bottom e offset 0 (encaixe),
/// com um passo de desfazer, e desfazer volta. Jogando, o jogo continua rodando e nao recebe o dedo.
fn montar() -> Vec<Step> {
    use std::sync::{Arc, Mutex};
    let jump = |ed: &Ed| -> Option<Value> { let o = ed.doc.as_ref()?.scene.objects.iter().find(|o| o.id == "jump")?; serde_json::to_value(&o.components).ok().map(|c| c["button"].clone()) };
    fn egui_ctx(w: &mut World) -> Option<egui::Context> { let mut q = w.query_filtered::<&mut bevy_egui::EguiContext, With<PrimaryEguiContext>>(); q.iter_mut(w).next().map(|mut c| c.get_mut().clone()) }
    let mut v = vec![act("aba jogo parada", |ed, _| { ed.tab = Tab::Game; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; Ok(()) }), settle(30)];
    for jogando in [false, true] {
        let ponto: Arc<Mutex<(egui::Pos2, egui::Pos2, usize, f32)>> = Default::default();
        if jogando {
            v.push(act("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
            v.push(until("jogo rodando", 20.0, |ed, _| ed.mode == Mode::Play));
            v.push(settle(90));
            v.push(act("ligar Montar tela", |ed, _| { ed.montar = true; ed.tab = Tab::Game; ed.selected = None; Ok(()) }));
            v.push(settle(10));
        }
        let p = ponto.clone();
        v.push(step("o motor desenhou os itens", 10.0, move |w, _| {
            redraw(w);
            let Some((tela, cx)) = egui_ctx(w).and_then(|c| crate::panels::screens::caixas(&c)) else { return Ok(false) };
            let get = |id: &str| cx.iter().find(|x| x.0 == id).map(|x| x.1);
            let (Some(b), Some(_score)) = (get("jump"), get("score")) else { return Ok(false) };
            check(tela.contains_rect(b) && b.width() > 10.0, || format!("botao fora da tela: {b:?} em {tela:?}"))?;
            let steps = w.resource::<Ed>().steps();
            *p.lock().unwrap() = (b.center(), egui::pos2(tela.center().x, b.center().y), steps, 0.0);
            Ok(true)
        }));
        // A primeira foto da janela pode sair preta no Mac: esta e a do antes, a do arrasto vem depois.
        if !jogando { v.extend(shot("39-montar-antes")); }
        let p = ponto.clone();
        v.push(step("apertar e arrastar o botao", 1.0, move |w, _| {
            let (de, ate, ..) = *p.lock().unwrap();
            let ctx = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("sem contexto do egui")?;
            let mut evs = vec![egui::Event::PointerButton { pos: de, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }];
            for k in [0.1, 0.4, 0.8, 1.0] { evs.push(egui::Event::PointerMoved(de + (ate - de) * k)); }
            // Um evento por quadro, como a mao: o egui ve o arrasto comecar e andar.
            w.write_message(EguiInputEvent { context: ctx, event: egui::Event::PointerMoved(de) });
            w.insert_resource(Pendentes(evs, ctx));
            redraw(w);
            Ok(true)
        }));
        let p = ponto.clone();
        v.push(step("arrastando", 30.0, move |w, _| {
            redraw(w);
            // Jogando, o jogo nao pode sentir o dedo enquanto a tela e montada.
            if jogando && let Some(t) = w.get_resource::<bevy::input::touch::Touches>() { check(t.iter().next().is_none(), || "o jogo recebeu o toque com Montar tela ligado".into())?; }
            if let Some(us) = egui_ctx(w).and_then(|c| c.data(|d| d.get_temp::<f32>(egui::Id::new("montar-tela-us")))) { let mut g = p.lock().unwrap(); g.3 = g.3.max(us); }
            let Some(mut pend) = w.remove_resource::<Pendentes>() else { return Ok(true) };
            if pend.0.is_empty() { return Ok(true); }
            let e = pend.0.remove(0);
            w.write_message(EguiInputEvent { context: pend.1, event: e });
            w.insert_resource(pend);
            Ok(false)
        }));
        v.push(settle(6));
        v.extend(shot(if jogando { "42-montar-jogando" } else { "40-montar-arrastando" }));
        let p = ponto.clone();
        v.push(step("soltar", 1.0, move |w, _| {
            let (_, ate, ..) = *p.lock().unwrap();
            let ctx = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("sem contexto do egui")?;
            w.write_message(EguiInputEvent { context: ctx, event: egui::Event::PointerButton { pos: ate, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() } });
            redraw(w);
            Ok(true)
        }));
        v.push(settle(6));
        let p = ponto.clone();
        v.push(step("gravou bottom com offset 0, um passo so", 3.0, move |w, c| {
            redraw(w);
            let ed = w.resource::<Ed>();
            let b = jump(ed).ok_or("sem o botao jump")?;
            if b["anchor"] != "bottom" { return Ok(false); }
            check(b["offset"][0] == 0.0, || format!("offset {}", b["offset"]))?;
            check(ed.selected.as_deref() == Some("jump"), || format!("selecionado {:?}", ed.selected))?;
            check(!jogando || ed.mode == Mode::Play, || "o jogo parou".into())?;
            let (_, _, antes, us) = *p.lock().unwrap();
            check(ed.steps() == antes + 1, || format!("{} passos de desfazer, esperava {}", ed.steps(), antes + 1))?;
            let disco = on_disk(&c.root);
            let d = disco.objects.iter().find(|o| o.id == "jump").and_then(|o| serde_json::to_value(&o.components).ok()).ok_or("jump no disco")?;
            check(d["button"]["anchor"] == "bottom", || format!("disco: {}", d["button"]))?;
            c.bench.push(json!({"medida": if jogando { "montar tela jogando: maior custo de um quadro (us)" } else { "montar tela parado: maior custo de um quadro (us)" }, "valor": us, "build": if cfg!(debug_assertions) { "debug" } else { "release" }}));
            Ok(true)
        }));
        v.extend(shot(if jogando { "43-montar-jogando-solto" } else { "41-montar-solto" }));
        v.push(act("desfazer o arrasto", |ed, _| { ed.step(true); Ok(()) }));
        v.push(until("o botao voltou", 3.0, move |ed, _| jump(ed).is_some_and(|b| b["anchor"] == "bottom_right" && b["offset"] == json!([-24.0, -26.0]))));
        if jogando {
            v.push(act("desligar Montar tela e parar", |ed, _| { check(ed.mode == Mode::Play, || "o jogo parou".into())?; ed.montar = false; ed.acts.push(Act::Stop); Ok(()) }));
            v.push(until("parado", 10.0, |ed, _| ed.mode == Mode::Edit && !ed.montar));
        }
    }
    v.push(act("sem erros no log", |ed, _| check(!ed.log.iter().any(|l| l.0 == Level::Error), || logs(ed))));
    v
}
/// Montar a tela com os itens do runtime (test_scenes/screens, cena inicial: painel dentro de painel, abas, lista, campo,
/// imagem): a caixa que o editor calcula bate com a que o motor desenhou, e arrastar um item de dentro de um painel
/// grava o offset dele contado a partir do pai, com o motor desenhando no lugar novo.
fn montar_telas() -> Vec<Step> {
    fn ctx_de(w: &mut World) -> Option<egui::Context> { let mut q = w.query_filtered::<&mut bevy_egui::EguiContext, With<PrimaryEguiContext>>(); q.iter_mut(w).next().map(|mut c| c.get_mut().clone()) }
    /// Itens em que a conta do editor e o motor diferem mais de 1,5 px; e quantos foram comparados.
    fn confere(c: &egui::Context) -> Option<(usize, Vec<String>)> {
        let (_, editor) = crate::panels::screens::caixas(c)?;
        let motor: Vec<(String, egui::Rect)> = c.data(|d| d.get_temp(egui::Id::new("montar-tela-motor")))?;
        let mut n = 0;
        let mut ruins = vec![];
        for (id, e) in &editor {
            let Some((_, m)) = motor.iter().find(|x| &x.0 == id) else { continue };
            n += 1;
            let d = (e.min - m.min).length().max((e.max - m.max).length());
            if d > 1.5 { ruins.push(format!("{id}: editor {e:?}, motor {m:?}")); }
        }
        Some((n, ruins))
    }
    let abas = |ed: &Ed| -> Option<Value> { let o = ed.doc.as_ref()?.scene.objects.iter().find(|o| o.id == "abas")?; serde_json::to_value(&o.components).ok().map(|c| c["tabs"].clone()) };
    let mut v = vec![act("aba jogo na cena de telas", |ed, _| { ed.tab = Tab::Game; ed.selected = None; ed.show_ai = false; ed.problems = false; ed.build.open = false; check(ed.doc.as_ref().is_some_and(|d| d.scene.objects.iter().any(|o| o.id == "abas")), || "a cena aberta nao tem as abas".into()) }), settle(40)];
    v.push(step("a conta do editor bate com o motor", 10.0, |w, c| {
        redraw(w);
        let Some((n, ruins)) = ctx_de(w).and_then(|x| confere(&x)) else { return Ok(false) };
        if n < 5 { return Ok(false); }
        check(ruins.is_empty(), || ruins.join(" | "))?;
        c.bench.push(json!({"medida": "itens de tela comparados com o motor", "valor": n}));
        Ok(true)
    }));
    v.extend(shot("44-montar-telas"));
    let ponto: std::sync::Arc<std::sync::Mutex<(egui::Pos2, f32, usize)>> = Default::default();
    let p = ponto.clone();
    v.push(step("apertar nas abas e descer 30 px", 3.0, move |w, _| {
        let (_, cx) = ctx_de(w).and_then(|c| crate::panels::screens::caixas(&c)).ok_or("sem caixas")?;
        let b = cx.iter().find(|x| x.0 == "abas").map(|x| x.1).ok_or("abas nao aparecem na aba Jogo")?;
        let y0 = abas(w.resource::<Ed>()).and_then(|t| t["offset"][1].as_f64()).unwrap_or(0.0) as f32;
        let de = b.center();
        *p.lock().unwrap() = (de, y0, w.resource::<Ed>().steps());
        let ctx = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("sem contexto do egui")?;
        let mut evs = vec![egui::Event::PointerButton { pos: de, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }];
        for k in [4.0, 12.0, 22.0, 30.0] { evs.push(egui::Event::PointerMoved(de + egui::vec2(0.0, k))); }
        evs.push(egui::Event::PointerButton { pos: de + egui::vec2(0.0, 30.0), button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
        w.write_message(EguiInputEvent { context: ctx, event: egui::Event::PointerMoved(de) });
        w.insert_resource(Pendentes(evs, ctx));
        redraw(w);
        Ok(true)
    }));
    v.push(step("arrastando", 30.0, |w, _| {
        redraw(w);
        let Some(mut pend) = w.remove_resource::<Pendentes>() else { return Ok(true) };
        if pend.0.is_empty() { return Ok(true); }
        let e = pend.0.remove(0);
        w.write_message(EguiInputEvent { context: pend.1, event: e });
        w.insert_resource(pend);
        Ok(false)
    }));
    v.push(settle(10));
    let p = ponto.clone();
    v.push(step("o offset conta do pai e o motor acompanha", 5.0, move |w, _| {
        redraw(w);
        let (_, y0, antes) = *p.lock().unwrap();
        let ed = w.resource::<Ed>();
        let t = abas(ed).ok_or("sem as abas")?;
        let y = t["offset"][1].as_f64().unwrap_or(0.0) as f32;
        if y <= y0 { return Ok(false); }
        check(t["anchor"] == "top", || format!("anchor {}", t["anchor"]))?;
        check(ed.steps() == antes + 1, || format!("{} passos de desfazer, esperava {}", ed.steps(), antes + 1))?;
        let Some((_, ruins)) = ctx_de(w).and_then(|x| confere(&x)) else { return Ok(false) };
        Ok(ruins.is_empty())
    }));
    v.extend(shot("45-montar-telas-abas"));
    v.push(act("desfazer", |ed, _| { ed.step(true); Ok(()) }));
    let p = ponto.clone();
    v.push(until("as abas voltaram", 3.0, move |ed, _| { let y0 = p.lock().unwrap().1; abas(ed).is_some_and(|t| t["offset"][1].as_f64().unwrap_or(0.0) as f32 == y0) }));
    // Jogando, com Montar tela ligado: o mesmo arrasto, o jogo nao para e a conta continua batendo com o motor.
    v.push(act("jogar e ligar Montar tela", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
    v.push(until("jogo rodando", 20.0, |ed, _| ed.mode == Mode::Play));
    v.push(settle(60));
    v.push(act("Montar tela ligado", |ed, _| { ed.montar = true; ed.tab = Tab::Game; ed.selected = None; Ok(()) }));
    v.push(settle(10));
    let p = ponto.clone();
    v.push(step("jogando: apertar nas abas e descer 30 px", 3.0, move |w, _| {
        redraw(w);
        let Some((_, cx)) = ctx_de(w).and_then(|c| crate::panels::screens::caixas(&c)) else { return Ok(false) };
        let Some(b) = cx.iter().find(|x| x.0 == "abas").map(|x| x.1) else { return Ok(false) };
        let y0 = abas(w.resource::<Ed>()).and_then(|t| t["offset"][1].as_f64()).unwrap_or(0.0) as f32;
        let de = b.center();
        *p.lock().unwrap() = (de, y0, w.resource::<Ed>().steps());
        let ctx = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("sem contexto do egui")?;
        let mut evs = vec![egui::Event::PointerButton { pos: de, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }];
        for k in [4.0, 12.0, 22.0, 30.0] { evs.push(egui::Event::PointerMoved(de + egui::vec2(0.0, k))); }
        evs.push(egui::Event::PointerButton { pos: de + egui::vec2(0.0, 30.0), button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
        w.write_message(EguiInputEvent { context: ctx, event: egui::Event::PointerMoved(de) });
        w.insert_resource(Pendentes(evs, ctx));
        Ok(true)
    }));
    v.push(step("arrastando jogando", 30.0, |w, _| {
        redraw(w);
        let Some(mut pend) = w.remove_resource::<Pendentes>() else { return Ok(true) };
        if pend.0.is_empty() { return Ok(true); }
        let e = pend.0.remove(0);
        w.write_message(EguiInputEvent { context: pend.1, event: e });
        w.insert_resource(pend);
        Ok(false)
    }));
    v.push(settle(10));
    let p = ponto.clone();
    v.push(step("jogando: o offset mudou, um passo, e o motor acompanha", 5.0, move |w, _| {
        redraw(w);
        let (_, y0, antes) = *p.lock().unwrap();
        let ed = w.resource::<Ed>();
        check(ed.mode == Mode::Play, || "o jogo parou".into())?;
        let y = abas(ed).and_then(|t| t["offset"][1].as_f64()).unwrap_or(0.0) as f32;
        if y <= y0 { return Ok(false); }
        check(ed.steps() == antes + 1, || format!("{} passos de desfazer, esperava {}", ed.steps(), antes + 1))?;
        let Some((_, ruins)) = ctx_de(w).and_then(|x| confere(&x)) else { return Ok(false) };
        Ok(ruins.is_empty())
    }));
    // Os 4 aparelhos da aba Jogo, com Montar tela ligado (contorno de aviso no que sai da area segura).
    for i in 0..crate::panels::viewport::DEVICES.len() {
        v.push(act("trocar de aparelho", move |ed, _| { ed.device = i; Ok(()) }));
        v.push(settle(20));
        v.extend(shot(["51-montar-iphone", "52-montar-iphone-pro-max", "53-montar-android", "54-montar-ipad"][i]));
    }
    v.push(act("voltar o aparelho e parar", |ed, _| { ed.device = 0; ed.montar = false; ed.acts.push(Act::Stop); Ok(()) }));
    v.push(until("parado", 10.0, |ed, _| ed.mode == Mode::Edit));
    let p = ponto.clone();
    v.push(until("o arrasto feito jogando ficou na cena ao parar", 3.0, move |ed, _| abas(ed).is_some_and(|t| t["offset"][1].as_f64().unwrap_or(0.0) as f32 > p.lock().unwrap().1)));
    v.push(act("desfazer", |ed, _| { ed.step(true); Ok(()) }));
    v.push(act("sem erros no log", |ed, _| check(!ed.log.iter().any(|l| l.0 == Level::Error), || logs(ed))));
    v
}
fn ui_ctx(w: &mut World) -> Option<egui::Context> { let mut q = w.query_filtered::<&mut bevy_egui::EguiContext, With<PrimaryEguiContext>>(); q.iter_mut(w).next().map(|mut c| c.get_mut().clone()) }
/// Manda os eventos um por quadro (como a mao) e guarda o maior custo do pincel visto no caminho.
fn bombear(nome: &str, maior: std::sync::Arc<std::sync::Mutex<f32>>) -> Step {
    step(nome, 30.0, move |w, _| {
        redraw(w);
        if let Some(us) = ui_ctx(w).and_then(|c| c.data(|d| d.get_temp::<f32>(egui::Id::new("pincel-us")))) { let mut g = maior.lock().unwrap(); *g = g.max(us); }
        let Some(mut pend) = w.remove_resource::<Pendentes>() else { return Ok(true) };
        if pend.0.is_empty() { return Ok(true); }
        let e = pend.0.remove(0);
        w.write_message(EguiInputEvent { context: pend.1, event: e });
        w.insert_resource(pend);
        Ok(false)
    })
}

/// Pincel do mapa de blocos (test_scenes/tilemap, vista de frente): pintar uma plataforma, encher o chao, apagar e desfazer
/// com o jogo parado; jogando, pintar um bloco solido muda o mapa do jogo na hora e fica na cena ao parar.
fn pincel() -> Vec<Step> {
    use crate::panels::brush::{self, Ferramenta};
    use std::sync::{Arc, Mutex};
    fn mapa(ed: &Ed) -> Vec<String> { ed.doc.as_ref().and_then(|d| d.scene.objects.iter().find(|o| o.id == "mapa")).and_then(|o| o.components.tilemap.as_ref()).map(|t| t.map.clone()).unwrap_or_default() }
    fn mapa_disco(root: &Path) -> Vec<String> { on_disk(root).objects.into_iter().find(|o| o.id == "mapa").and_then(|o| o.components.tilemap).map(|t| t.map).unwrap_or_default() }
    /// Centro da casa na tela, pelo contorno do mapa desenhado no ultimo quadro (vista de frente: conta direta).
    fn casa(w: &mut World, col: f32, lin: f32) -> Result<egui::Pos2, String> {
        let q = ui_ctx(w).and_then(|c| c.data(|d| d.get_temp::<Option<[egui::Pos2; 4]>>(egui::Id::new("pincel-borda")))).flatten().ok_or("o contorno do mapa nao apareceu")?;
        let m = mapa(w.resource::<Ed>());
        let (cw, ch) = (m.iter().map(|r| r.chars().count()).max().unwrap_or(1) as f32, m.len().max(1) as f32);
        Ok(q[0] + (q[1] - q[0]) * ((col + 0.5) / cw) + (q[3] - q[0]) * ((lin + 0.5) / ch))
    }
    /// Liga a ferramenta e poe na fila: apertar em `de`, passar pelas casas ate `ate` e soltar.
    fn pincelada(nome: &str, f: Ferramenta, bloco: u32, de: (f32, f32), ate: (f32, f32), antes: Arc<Mutex<(usize, Vec<String>)>>) -> Step {
        let nome = nome.to_string();
        step(nome, 3.0, move |w, _| {
            redraw(w);
            let c = ui_ctx(w).ok_or("sem contexto do egui")?;
            brush::escolher(&c, "mapa", f, bloco);
            let (a, b) = (casa(w, de.0, de.1)?, casa(w, ate.0, ate.1)?);
            let ed = w.resource::<Ed>();
            *antes.lock().unwrap() = (ed.steps(), mapa(ed));
            let ctx = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("sem contexto do egui")?;
            let mut evs = vec![egui::Event::PointerButton { pos: a, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }];
            for k in [0.25, 0.5, 0.75, 1.0] { evs.push(egui::Event::PointerMoved(a + (b - a) * k)); }
            evs.push(egui::Event::PointerButton { pos: b, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() });
            w.write_message(EguiInputEvent { context: ctx, event: egui::Event::PointerMoved(a) });
            w.insert_resource(Pendentes(evs, ctx));
            Ok(true)
        })
    }
    /// Espera o mapa ficar como `quer` (linhas pelo numero), com um passo de desfazer a mais e o disco igual.
    fn ficou(nome: &str, quer: Vec<(usize, &'static str)>, antes: Arc<Mutex<(usize, Vec<String>)>>) -> Step {
        step(nome, 5.0, move |w, c| {
            redraw(w);
            let ed = w.resource::<Ed>();
            let m = mapa(ed);
            if quer.iter().any(|(l, s)| m.get(*l).map(String::as_str) != Some(*s)) { return Ok(false); }
            let n = antes.lock().unwrap().0;
            check(ed.steps() == n + 1, || format!("{} passos de desfazer, esperava {} (uma pincelada, um passo)", ed.steps(), n + 1))?;
            Ok(mapa_disco(&c.root) == m)
        })
    }
    let maior: Arc<Mutex<f32>> = Default::default();
    let antes: Arc<Mutex<(usize, Vec<String>)>> = Default::default();
    let original: Arc<Mutex<Vec<String>>> = Default::default();
    let o = original.clone();
    let mut v = vec![
        act("mapa selecionado na aba Cena", move |ed, _| {
            (ed.tab, ed.show_ai, ed.problems, ed.build.open) = (Tab::Scene, false, false, false);
            ed.selected = Some("mapa".into());
            *o.lock().unwrap() = mapa(ed);
            check(!o.lock().unwrap().is_empty(), || "a cena aberta nao tem o mapa (abra test_scenes/tilemap)".into())
        }),
        step("vista de frente", 1.0, |w, _| { let mut v = w.resource_mut::<View>(); (v.yaw, v.pitch, v.dist, v.target) = (0.0, 0.0, 17.0, Vec3::new(8.0, -3.0, 0.0)); redraw(w); Ok(true) }),
        settle(20),
    ];
    v.extend(shot("46-pincel-painel"));
    v.push(pincelada("pintar uma plataforma de (3,2) a (8,2)", Ferramenta::Pintar, 2, (3.0, 2.0), (8.0, 2.0), antes.clone()));
    v.push(bombear("pintando", maior.clone()));
    v.push(ficou("plataforma pintada, um passo e no disco", vec![(2, "...222222.......")], antes.clone()));
    v.extend(shot("47-pincel-plataforma"));
    v.push(pincelada("encher o chao com o balde", Ferramenta::Preencher, 3, (0.0, 5.0), (0.0, 5.0), antes.clone()));
    v.push(bombear("enchendo", maior.clone()));
    v.push(ficou("chao cheio de 3, um passo", vec![(4, "0303030303030303"), (5, "3333333333333333")], antes.clone()));
    v.push(pincelada("apagar o meio da plataforma", Ferramenta::Apagar, 0, (5.0, 2.0), (5.0, 2.0), antes.clone()));
    v.push(bombear("apagando", maior.clone()));
    v.push(ficou("plataforma com buraco, um passo", vec![(2, "...22.222.......")], antes.clone()));
    v.extend(shot("48-pincel-apagado"));
    let m = maior.clone();
    v.push(step("custo do pincel", 1.0, move |_, c| {
        let us = *m.lock().unwrap();
        check(us > 0.0, || "o pincel nao mediu nenhum quadro".into())?;
        c.bench.push(json!({"medida": "pincel parado: maior custo de um quadro pintando (us)", "valor": us, "build": if cfg!(debug_assertions) { "debug" } else { "release" }}));
        Ok(true)
    }));
    v.push(act("desfazer as 3 pinceladas", |ed, _| { for _ in 0..3 { ed.step(true); } Ok(()) }));
    let o = original.clone();
    v.push(until("o mapa voltou", 3.0, move |ed, _| mapa(ed) == *o.lock().unwrap()));
    // Jogando: o mapa e a colisao do jogo mudam na hora.
    v.push(act("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
    v.push(until("jogo rodando", 20.0, |ed, _| ed.mode == Mode::Play));
    v.push(settle(30));
    v.push(act("aba Cena com o mapa", |ed, _| { ed.tab = Tab::Scene; ed.selected = Some("mapa".into()); Ok(()) }));
    v.push(settle(10));
    v.push(pincelada("parede solida em (10,3) jogando (a direita fica o painel)", Ferramenta::Pintar, 0, (10.0, 3.0), (10.0, 3.0), antes.clone()));
    v.push(bombear("pintando jogando", maior.clone()));
    v.push(until("a cena do editor tem o bloco novo", 5.0, |ed, _| mapa(ed).get(3).is_some_and(|r| r.chars().nth(10) == Some('0'))));
    v.push(step("o jogo tem o bloco novo", 5.0, |w, _| {
        redraw(w);
        let no_jogo = forja_runtime::script::with(w, |s| s.maps.get("mapa").map(|m| m.grid.get(10, 3)));
        check(w.resource::<Ed>().mode == Mode::Play, || "o jogo parou".into())?;
        Ok(no_jogo == Some(Some(0)))
    }));
    v.extend(shot("49-pincel-jogando"));
    v.push(act("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }));
    v.push(until("parado", 10.0, |ed, _| ed.mode == Mode::Edit));
    v.push(until("a parede ficou na cena e no disco", 5.0, |ed, root| mapa(ed).get(3).is_some_and(|r| r.chars().nth(10) == Some('0')) && mapa_disco(root) == mapa(ed)));
    v.push(act("sem erros no log", |ed, _| check(!ed.log.iter().any(|l| l.0 == Level::Error), || logs(ed))));
    v
}

/// Modeling in the scene (test_scenes/sculpt). The proof is the model alive in the world, not only the file: the mouse
/// pulls the top of the stand up, undo gives it back, the AI changes a measure through the real MCP server with the game
/// stopped and playing (the ball resting on the stand falls to the new height), and the Add menu makes a new model.
fn sculpt() -> Vec<Step> {
    use crate::panels::sculpt::Tool;
    use bevy::camera::primitives::Aabb;
    use std::sync::{Arc, Mutex};
    /// Box of the object as the engine has it now, in the world: every mesh under it.
    fn alive(w: &World, id: &str) -> Option<(Vec3, Vec3)> { under(w, *w.resource::<forja_runtime::Index>().0.get(id)?) }
    /// The same, only of the copies that the object spreads (component `scatter`).
    fn copies(w: &World, id: &str) -> Option<(Vec3, Vec3)> {
        let e = *w.resource::<forja_runtime::Index>().0.get(id)?;
        under(w, *w.get::<Children>(e)?.into_iter().find(|k| w.get::<Name>(**k).is_some_and(|n| n.as_str() == "copies"))?)
    }
    fn under(w: &World, e: Entity) -> Option<(Vec3, Vec3)> {
        let (mut lo, mut hi, mut todo) = (Vec3::MAX, Vec3::MIN, vec![e]);
        while let Some(e) = todo.pop() {
            if let Some(c) = w.get::<Children>(e) { todo.extend(c.iter()); }
            let (Some(_), Some(a), Some(g)) = (w.get::<Mesh3d>(e), w.get::<Aabb>(e), w.get::<GlobalTransform>(e)) else { continue };
            for i in 0..8 {
                let side = Vec3::new(if i & 1 == 0 { -1.0 } else { 1.0 }, if i & 2 == 0 { -1.0 } else { 1.0 }, if i & 4 == 0 { -1.0 } else { 1.0 });
                let p = g.transform_point(Vec3::from(a.center) + Vec3::from(a.half_extents) * side);
                (lo, hi) = (lo.min(p), hi.max(p));
            }
        }
        (lo.x <= hi.x).then_some((lo, hi))
    }
    fn text(root: &Path) -> String { std::fs::read_to_string(root.join("models/stand.sculta")).unwrap_or_default() }
    /// Waits for the live model to have this height and this width.
    fn becomes(name: &str, id: &'static str, height: f32, width: f32) -> Step {
        let seen: Arc<Mutex<Option<(Vec3, Vec3)>>> = Default::default();
        let mut tries = 0;
        step(name, 8.0, move |w, _| {
            redraw(w);
            *seen.lock().unwrap() = alive(w, id);
            let ok = seen.lock().unwrap().is_some_and(|(lo, hi)| (hi.y - lo.y - height).abs() < 0.006 && (hi.x - lo.x - width).abs() < 0.006);
            tries += 1;
            check(ok || tries < 360, || format!("{id} is {:?}, expected height {height} and width {width}", seen.lock().unwrap().map(|(a, b)| b - a)))?;
            Ok(ok)
        })
    }
    /// Asks the AI tool for a change, in another program, and measures until the live model has the new height.
    fn ai(name: &'static str, height: f32, what: &'static str) -> Vec<Step> {
        let t0: Arc<Mutex<Option<Instant>>> = Default::default();
        let t = t0.clone();
        vec![
            step(name, 30.0, move |w, c| {
                redraw(w);
                mcp_call(&c.root, "model_sculpt", json!({"action": "set", "name": "stand", "values": {"height": height}}))?;
                *t.lock().unwrap() = Some(Instant::now());
                Ok(true)
            }),
            step(format!("{name}: on the screen"), 8.0, move |w, c| {
                redraw(w);
                if !alive(w, "stand").is_some_and(|(lo, hi)| (hi.y - lo.y - height).abs() < 0.006) { return Ok(false); }
                c.bench.push(json!({"medida": what, "valor": ms(t0.lock().unwrap().unwrap().elapsed().as_secs_f64() * 1000.0), "build": if cfg!(debug_assertions) { "debug" } else { "release" }}));
                Ok(true)
            }),
        ]
    }
    /// A panel that just opened is half transparent for some frames: the picture waits.
    fn faded_in() -> Step {
        let mut since: Option<Instant> = None;
        step("the panel is fully in", 3.0, move |w, _| { redraw(w); Ok(since.get_or_insert_with(Instant::now).elapsed().as_secs_f32() > 0.4) })
    }
    /// What the panel and the tools cost in each frame (viewport.rs), while the mouse events in the queue go in (or for
    /// 40 frames, without any): median and worst.
    fn cost(name: &str, what: &'static str) -> Step {
        let mut all: Vec<f32> = vec![];
        step(name, 30.0, move |w, c| {
            redraw(w);
            all.extend(ui_ctx(w).and_then(|x| x.data(|d| d.get_temp::<f32>(egui::Id::new("escultura-us")))));
            let more = match w.remove_resource::<Pendentes>() {
                Some(mut p) if !p.0.is_empty() => { w.write_message(EguiInputEvent { context: p.1, event: p.0.remove(0) }); w.insert_resource(p); true }
                Some(_) => false,
                None => all.len() < 40,
            };
            if more { return Ok(false); }
            all.sort_by(f32::total_cmp);
            c.bench.push(json!({"medida": what, "mediana_us": all.get(all.len() / 2), "maior_us": all.last(), "quadros": all.len(), "build": if cfg!(debug_assertions) { "debug" } else { "release" }}));
            Ok(true)
        })
    }
    let top: Arc<Mutex<egui::Pos2>> = Default::default();
    let steps: Arc<Mutex<usize>> = Default::default();
    let mut v = vec![
        act("stand selected in the Scene tab", |ed, _| {
            (ed.tab, ed.show_ai, ed.problems, ed.build.open) = (Tab::Scene, false, false, false);
            ed.selected = Some("stand".into());
            check(has(ed, "stand"), || "the open scene has no stand (open test_scenes/sculpt)".into())
        }),
        step("view", 1.0, |w, _| { let mut v = w.resource_mut::<View>(); (v.yaw, v.pitch, v.dist, v.target) = (0.6, 0.5, 4.2, Vec3::new(0.0, 0.55, 0.0)); redraw(w); Ok(true) }),
        becomes("the model of the file is on the screen", "stand", 0.8, 1.4),
    ];
    v.push(faded_in());
    v.extend(shot("57-sculpt-panel"));
    v.push(cost("cost of the open panel", "modelar: custo do painel aberto por quadro"));
    // Nobody touching anything: the open panel and nothing selected must cost the same.
    v.push(settle(10));
    v.push(idle_cpu("modelar: CPU do editor parado, com o painel aberto"));
    v.push(act("nothing selected", |ed, _| { ed.selected = None; Ok(()) }));
    v.push(settle(10));
    v.push(idle_cpu("modelar: CPU do editor parado, sem nada selecionado"));
    v.push(act("stand selected again", |ed, _| { ed.selected = Some("stand".into()); Ok(()) }));
    v.push(settle(4));
    // P, and the mouse walks over the scene until the top of the stand lights up.
    v.extend(input("P: pull", key(egui::Key::P, egui::Modifiers::NONE)));
    v.push(act("the tool is on", |ed, _| check(ed.sculpt.tool == Tool::Pull, || format!("{:?}", ed.sculpt.tool))));
    let (t, mut n) = (top.clone(), 0usize);
    v.push(step("mouse on the top of the stand", 20.0, move |w, _| {
        redraw(w);
        let ctx = ui_ctx(w).ok_or("no egui context")?;
        let r = ctx.content_rect();
        // Three frames in each place: the event, the look for the face, the answer.
        let at = |k: usize| r.min + r.size() * egui::vec2(0.36 + 0.04 * (k / 24) as f32, 0.2 + 0.025 * (k % 24) as f32);
        if n % 3 == 2 && w.resource::<Ed>().sculpt.face().is_some_and(|f| f.part == "top" && f.normal == [0.0, 1.0, 0.0]) { *t.lock().unwrap() = at(n / 3); return Ok(true); }
        if n % 3 == 0 {
            let e = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("no egui context")?;
            w.write_message(EguiInputEvent { context: e, event: egui::Event::PointerMoved(at(n / 3)) });
        }
        n += 1;
        check(n < 3 * 24 * 8, || "the top of the stand never lit up".into())?;
        Ok(false)
    }));
    v.extend(shot("58-sculpt-face"));
    let (t, s) = (top.clone(), steps.clone());
    v.push(step("press and pull up, without letting go", 2.0, move |w, _| {
        redraw(w);
        *s.lock().unwrap() = w.resource::<Ed>().steps();
        let a = *t.lock().unwrap();
        let e = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("no egui context")?;
        let mut evs = vec![egui::Event::PointerButton { pos: a, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }];
        evs.extend((1..=30).map(|k| egui::Event::PointerMoved(a - egui::vec2(0.0, 3.0 * k as f32))));
        w.insert_resource(Pendentes(evs, e));
        Ok(true)
    }));
    v.push(cost("pulling", "modelar: custo por quadro puxando a face, com o modelo gerado e gravado"));
    let (s, mut tries) = (steps.clone(), 0);
    v.push(step("the model follows the mouse and the text waits", 8.0, move |w, c| {
        redraw(w);
        tries += 1;
        let now = alive(w, "stand");
        let ed = w.resource::<Ed>();
        if !now.is_some_and(|(_, hi)| hi.y > 0.95) {
            check(tries < 360, || format!("the stand goes from {:?}, expected a top above 0.95; face {:?}; log: {}", now, ed.sculpt.face().map(|f| (&f.part, f.normal)), logs(ed)))?;
            return Ok(false);
        }
        check(ed.steps() == *s.lock().unwrap() && !text(&c.root).contains("extrude"), || "the text changed before the person let go".into())?;
        Ok(true)
    }));
    v.extend(shot("59-sculpt-pulling"));
    let t = top.clone();
    v.push(step("let go", 1.0, move |w, _| {
        redraw(w);
        let e = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("no egui context")?;
        let pos = *t.lock().unwrap() - egui::vec2(0.0, 90.0);
        w.write_message(EguiInputEvent { context: e, event: egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() } });
        Ok(true)
    }));
    let s = steps.clone();
    v.push(step("one undo step, and the screen shows what the text says", 8.0, move |w, c| {
        redraw(w);
        let src = text(&c.root);
        if !src.contains("top = top | extrude(\"top\"") { return Ok(false); }
        let n = w.resource::<Ed>().steps();
        check(n == *s.lock().unwrap() + 1, || format!("{n} undo steps"))?;
        let want = forja_import::sculpt::build(&src)?.parts.iter().find(|p| p.name == "top").map(|p| p.size[1]).ok_or("no top")?;
        Ok(alive(w, "stand").is_some_and(|(_, hi)| (hi.y - (0.74 + want)).abs() < 0.006))
    }));
    v.push(act("undo", |ed, _| { ed.step(true); Ok(()) }));
    v.push(becomes("the model came back", "stand", 0.8, 1.4));
    v.push(until("the text came back", 2.0, |_, root| !text(root).contains("extrude")));
    // B, and the mouse goes down from the same place until it is close to the edge of the top: only that edge lights up.
    v.extend(input("B: round", key(egui::Key::B, egui::Modifiers::NONE)));
    let (t, mut n) = (top.clone(), 0usize);
    v.push(step("mouse close to one edge of the top", 10.0, move |w, _| {
        redraw(w);
        if n % 3 == 2 && w.resource::<Ed>().sculpt.face().is_some_and(|f| f.part == "top" && f.edge.is_some()) { return Ok(true); }
        if n % 3 == 0 {
            let e = w.query_filtered::<Entity, With<PrimaryEguiContext>>().iter(w).next().ok_or("no egui context")?;
            w.write_message(EguiInputEvent { context: e, event: egui::Event::PointerMoved(*t.lock().unwrap() + egui::vec2(0.0, 4.0 * (n / 3) as f32)) });
        }
        n += 1;
        check(n < 3 * 80, || "no edge of the top lit up".into())?;
        Ok(false)
    }));
    v.extend(shot("59-sculpt-edge"));
    v.extend(input("Esc: no tool", key(egui::Key::Escape, egui::Modifiers::NONE)));
    v.push(act("the tool is off", |ed, _| check(ed.sculpt.tool == Tool::Off, || format!("{:?}", ed.sculpt.tool))));
    // The AI, in another program, with the game stopped.
    v.extend(ai("AI: height 1.2", 1.2, "modelar: da resposta da IA ao modelo novo na tela, parado (ms)"));
    v.extend(shot("60-sculpt-ai"));
    v.extend(ai("AI: height 0.8 again", 0.8, "modelar: da resposta da IA ao modelo novo na tela, parado, 2a vez (ms)"));
    // Playing: the game goes on, and what stands on the model follows it.
    v.push(act("play", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
    v.push(until("game running", 20.0, |ed, _| ed.mode == Mode::Play));
    v.push(step("the ball rests on the stand", 10.0, |w, _| { redraw(w); Ok(alive(w, "ball").is_some_and(|(lo, _)| (lo.y - 0.8).abs() < 0.03)) }));
    v.push(act("Scene tab", |ed, _| { ed.tab = Tab::Scene; Ok(()) }));
    v.extend(ai("AI, playing: height 0.5", 0.5, "modelar: da resposta da IA ao modelo novo na tela, jogando (ms)"));
    v.push(step("the ball fell to the new height, in the same game", 10.0, |w, _| {
        redraw(w);
        check(w.resource::<Ed>().mode == Mode::Play, || "the game stopped".into())?;
        Ok(alive(w, "ball").is_some_and(|(lo, _)| (lo.y - 0.5).abs() < 0.03))
    }));
    v.extend(shot("61-sculpt-playing"));
    v.push(act("stop", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }));
    v.push(until("stopped", 10.0, |ed, _| ed.mode == Mode::Edit));
    v.push(becomes("the change made while playing stays", "stand", 0.5, 1.4));
    // Changed with the game stopped, and played again: the collision is of the new model too.
    v.extend(ai("AI, stopped again: height 0.7", 0.7, "modelar: da resposta da IA ao modelo novo na tela, parado de novo (ms)"));
    v.push(act("play again", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
    v.push(until("game running again", 20.0, |ed, _| ed.mode == Mode::Play));
    v.push(step("the ball rests on the new height", 10.0, |w, _| { redraw(w); Ok(alive(w, "ball").is_some_and(|(lo, _)| (lo.y - 0.7).abs() < 0.03)) }));
    v.push(act("stop again", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }));
    v.push(until("stopped again", 10.0, |ed, _| ed.mode == Mode::Edit));
    // Some seconds after the last change, `forja textures` gives the model its ready version, like any other, and it enters the
    // stopped scene. The next change goes back to the file itself.
    v.push(step("the ready version of the model is in the scene", 60.0, |w, c| {
        redraw(w);
        let made = forja_core::ready::Ready::open(&c.root).is_some_and(|r| r.find(&c.root, "models/stand.glb").is_some());
        Ok(made && w.resource::<Ed>().textures.idle() && crate::reload::idle(w))
    }));
    v.push(becomes("the ready version has the same size", "stand", 0.7, 1.4));
    v.extend(ai("AI, over the ready version: height 0.9", 0.9, "modelar: da resposta da IA ao modelo novo na tela, depois da versao pronta (ms)"));
    // Add menu: a new model, with its text, selected and ready.
    v.push(act("Add: model to shape", |ed, _| { hierarchy::add_preset(ed, "model"); Ok(()) }));
    v.push(until("object, text and .glb exist", 5.0, |ed, root| ed.selected.as_deref() == Some("model") && root.join("models/model.sculta").is_file() && root.join("models/model.glb").is_file()));
    v.push(becomes("the new model is on the screen", "model", 1.0, 1.0));
    v.push(faded_in());
    v.extend(shot("62-sculpt-new"));
    // The same model spread over an area: the copies follow it too.
    let tall = |name: &str, height: f32| step(name, 10.0, move |w, _| { redraw(w); Ok(copies(w, "spread").is_some_and(|(lo, hi)| (hi.y - lo.y - height).abs() < 0.006)) });
    v.push(step("AI: copies of the model over an area", 30.0, |w, c| {
        redraw(w);
        let spread = json!({"count": 6, "area": [8, 4], "size": [1, 1], "tilt": 0, "on_ground": false, "distance": 0});
        mcp_call(&c.root, "scene_edit", json!({"scene": "main", "upsert": [{"id": "spread", "position": [0, 0, -5], "components": {"model": {"path": "models/stand.glb"}, "scatter": spread}}]})).map(|_| true)
    }));
    v.push(tall("the copies are on the screen", 0.9));
    v.extend(ai("AI, with copies: height 0.6", 0.6, "modelar: da resposta da IA ao modelo novo na tela, com copias (ms)"));
    v.push(tall("the copies follow the model", 0.6));
    v.extend(shot("63-sculpt-copies"));
    v.push(act("no errors in the log", |ed, _| check(!ed.log.iter().any(|l| l.0 == Level::Error), || logs(ed))));
    v
}

/// Seletor de idioma da aba Jogo: o projeto ganha dois idiomas (pt e en), o seletor troca o motor parado e jogando,
/// "Do aparelho" volta ao que o motor escolhe sozinho, e nada vai para o progresso gravado do jogador.
fn idioma() -> Vec<Step> {
    fn lang(w: &World) -> String { forja_runtime::script::with(w, |s| s.lang.clone()) }
    let mut v = vec![
        act("dois idiomas no projeto", |ed, root| {
            ops::write(&root.join("languages/pt.json"), "{\n  \"teste.ola\": \"Olá\"\n}\n")?;
            ops::write(&root.join("languages/en.json"), "{\n  \"teste.ola\": \"Hello\"\n}\n")?;
            ed.acts.push(Act::Open(root.to_path_buf()));
            Ok(())
        }),
        until("o seletor ve pt e en", 10.0, |ed, _| ed.idiomas.todos == ["en", "pt"]),
        act("aba Jogo, escolher en", |ed, _| { (ed.tab, ed.show_ai, ed.problems, ed.build.open) = (Tab::Game, false, false, false); ed.idiomas.escolhido = Some("en".into()); Ok(()) }),
        step("o motor parado fala en", 3.0, |w, _| { redraw(w); Ok(lang(w) == "en") }),
    ];
    v.extend(shot("50-idioma-seletor"));
    v.push(act("jogar", |ed, _| { ed.acts.push(Act::Play); Ok(()) }));
    v.push(until("jogo rodando", 20.0, |ed, _| ed.mode == Mode::Play));
    v.push(settle(20));
    v.push(step("jogando continua en, sem gravar no progresso", 3.0, |w, _| {
        redraw(w);
        check(forja_runtime::script::with(w, |s| !s.saves.contains_key("@idioma")), || "o seletor gravou a escolha no progresso do jogador".into())?;
        Ok(lang(w) == "en")
    }));
    v.push(act("escolher pt jogando", |ed, _| { ed.idiomas.escolhido = Some("pt".into()); Ok(()) }));
    v.push(step("o jogo troca para pt na hora", 3.0, |w, _| { redraw(w); check(w.resource::<Ed>().mode == Mode::Play, || "o jogo parou".into())?; Ok(lang(w) == "pt") }));
    v.push(act("Do aparelho", |ed, _| { ed.idiomas.escolhido = None; Ok(()) }));
    v.push(until("o motor volta a escolher sozinho", 3.0, |ed, _| !ed.idiomas.forcado));
    v.push(act("parar", |ed, _| { ed.acts.push(Act::Stop); Ok(()) }));
    v.push(until("parado", 10.0, |ed, _| ed.mode == Mode::Edit));
    v.push(step("o projeto nao mudou", 1.0, |_, c| {
        let p = ops::load_project(&c.root).map_err(|e| e.to_string())?;
        check(p.main_language == "pt", || format!("main_language mudou: {}", p.main_language))?;
        check(!c.root.join(".forja/save.json").is_file() || !std::fs::read_to_string(c.root.join(".forja/save.json")).unwrap_or_default().contains("@idioma"), || "save.json com @idioma".into())?;
        Ok(true)
    }));
    v.push(act("sem erros no log", |ed, _| check(!ed.log.iter().any(|l| l.0 == Level::Error), || logs(ed))));
    v
}
/// Luz calculada pelo botao das configuracoes da cena (test_scenes/baked_light, cena neighborhood): calcula de verdade na thread,
/// a interface segue viva, a cena reabre e o arquivo existe; depois Cancelar no meio nao grava nada.
fn luz() -> Vec<Step> {
    use crate::panels::light;
    use std::sync::{Arc, Mutex, atomic::Ordering};
    let mapa = |root: &Path| root.join(forja_core::lightmap::map_path("neighborhood"));
    /// Inicio do calculo e a data do arquivo da luz depois dele.
    type Marca = Arc<Mutex<Option<(Instant, Option<std::time::SystemTime>)>>>;
    let t0: Marca = Default::default();
    let mut v = vec![
        act("abrir a cena neighborhood", |ed, _| { ed.acts.push(Act::Scene("neighborhood".into())); Ok(()) }),
        until("cena neighborhood aberta", 20.0, |ed, _| ed.doc.as_ref().is_some_and(|d| d.name == "neighborhood")),
        act("nada selecionado: configuracoes da cena", |ed, _| { (ed.selected, ed.tab, ed.show_ai, ed.problems) = (None, Tab::Scene, false, false); Ok(()) }),
        settle(10),
    ];
    let t = t0.clone();
    v.push(act("Calcular luz", move |ed, root| {
        let _ = std::fs::remove_dir_all(root.join(forja_core::lightmap::DIR).join("neighborhood"));
        *t.lock().unwrap() = Some((Instant::now(), None));
        ed.assar = Some(light::comecar(root, "neighborhood", forja_runtime::bake::headless));
        Ok(())
    }));
    v.extend(shot("55-luz-calculando"));
    let t = t0.clone();
    v.push(step("luz calculada, cena reaberta", 600.0, move |w, c| {
        redraw(w);
        let ed = w.resource::<Ed>();
        if ed.assar.is_some() { return Ok(false); }
        check(!ed.log.iter().any(|l| l.0 == Level::Error), || logs(ed))?;
        let pronta = crate::ds::texts::luz_fixa::PRONTA.get().split('{').next().unwrap_or_default();
        check(ed.log.iter().any(|l| l.1.starts_with(pronta)), || logs(ed))?;
        check(mapa(&c.root).is_file(), || "sem lightmaps/neighborhood/map.lightmap.json".into())?;
        let mut g = t.lock().unwrap();
        let (i, _) = g.take().unwrap();
        c.bench.push(json!({"medida": "calcular luz da cena neighborhood pelo editor (s)", "valor": ms(i.elapsed().as_secs_f64()), "build": if cfg!(debug_assertions) { "debug" } else { "release" }}));
        *g = Some((Instant::now(), std::fs::metadata(mapa(&c.root)).and_then(|m| m.modified()).ok()));
        Ok(true)
    }));
    v.push(settle(20));
    v.extend(shot("56-luz-pronta"));
    v.push(act("calcular de novo e cancelar no meio", |ed, root| { ed.assar = Some(light::comecar(root, "neighborhood", forja_runtime::bake::headless)); Ok(()) }));
    v.push(step("cancelar quando o andamento passar de 0", 300.0, |w, _| {
        redraw(w);
        let ed = w.resource::<Ed>();
        let Some(a) = &ed.assar else { return Err("terminou antes de cancelar".into()) };
        if a.progress.load(Ordering::Relaxed) == 0 { return Ok(false); }
        a.cancel.store(true, Ordering::Relaxed);
        Ok(true)
    }));
    let t = t0.clone();
    v.push(step("cancelado sem gravar", 60.0, move |w, c| {
        redraw(w);
        let ed = w.resource::<Ed>();
        if ed.assar.is_some() { return Ok(false); }
        check(!ed.log.iter().any(|l| l.0 == Level::Error), || logs(ed))?;
        let antes = t.lock().unwrap().as_ref().and_then(|x| x.1);
        let agora = std::fs::metadata(mapa(&c.root)).and_then(|m| m.modified()).ok();
        check(antes == agora, || "cancelar regravou a luz".into())?;
        Ok(true)
    }));
    v
}
/// Eventos que faltam mandar, um por quadro.
#[derive(Resource)]
struct Pendentes(Vec<egui::Event>, Entity);

fn inicio() -> Vec<Step> {
    let mut v = vec![act("tela inicial", |ed, _| { ed.doc = None; ed.code.clear(); ed.selected = None; Ok(()) })];
    v.extend(shot("00-inicio"));
    v
}

fn suite() -> String { std::env::var("FORJA_EDITOR_SUITE").unwrap_or_else(|_| "fluxo,telas,codigo,ia".into()) }

fn plan() -> Vec<Step> {
    let suite = suite();
    let has = |s: &str| suite.split(',').any(|x| x.trim() == s || x.trim() == "tudo");
    let mut v = vec![];
    let escala_on = suite.split(',').any(|x| x.trim() == "escala");
    if has("bench") || escala_on { v.push(app_open()); }
    // jogar: mede um projeto que ja e uma copia (pode ser grande): abre direto, sem copiar de novo.
    let jogar = suite.split(',').any(|x| x.trim() == "jogar");
    if jogar { v.extend(jogar_cena()); return v; }
    v.extend(open_copy());
    if has("fluxo") { v.extend(fluxo()); }
    if has("telas") { v.extend(telas()); }
    if has("montar") { v.extend(montar()); }
    if suite.split(',').any(|x| x.trim() == "montar-telas") { v.extend(montar_telas()); }
    if suite.split(',').any(|x| x.trim() == "pincel") { v.extend(pincel()); }
    if suite.split(',').any(|x| x.trim() == "sculpt") { v.extend(sculpt()); }
    if has("idioma") { v.extend(idioma()); }
    if suite.split(',').any(|x| x.trim() == "luz") { v.extend(luz()); }
    if has("codigo") { v.extend(codigo()); }
    if has("ia") { v.extend(ia()); }
    if suite.split(',').any(|x| x.trim() == "bench") { v.extend(bench()); }
    if escala_on { v.extend(escala()); }
    if suite.split(',').any(|x| x.trim() == "regioes") { v.extend(regioes()); }
    if suite.split(',').any(|x| x.trim() == "pecas") { v.extend(pecas()); }
    if suite.split(',').any(|x| x.trim() == "walk") { v.extend(andar()); }
    if has("build") { v.extend(build_android()); }
    if has("telas") { v.extend(inicio()); }
    v
}

pub fn selftest(world: &mut World, mut st: Local<State>) {
    if st.done { return; }
    let now = world.resource::<Time<Real>>().elapsed_secs();
    if st.steps.is_empty() {
        st.steps = plan();
        st.ctx.out = PathBuf::from(std::env::var_os("FORJA_EDITOR_TEST").unwrap());
        let _ = std::fs::create_dir_all(&st.ctx.out);
        st.started = now;
    }
    let State { steps, at, started, ctx, report, done } = &mut *st;
    let Some(s) = steps.get_mut(*at) else {
        *done = true;
        finish(world, ctx, report, None);
        return;
    };
    let r = (s.run)(world, ctx);
    let took = now - *started;
    let fail = match r {
        Ok(true) => { report.push(json!({"step": s.name, "s": (took * 100.0).round() / 100.0})); *at += 1; *started = now; None }
        Ok(false) if took <= s.max => None,
        Ok(false) => Some(format!("{}: passou de {} s", s.name, s.max)),
        Err(e) => Some(format!("{}: {e}", s.name)),
    };
    if let Some(e) = fail { *done = true; finish(world, ctx, report, Some(e)); }
}

fn finish(world: &mut World, ctx: &Ctx, report: &[serde_json::Value], fail: Option<String>) {
    let manifest = json!({"ok": fail.is_none(), "error": fail, "warnings": ctx.warnings, "bench": ctx.bench, "shots": ctx.shots, "steps": report,
        "suite": suite()});
    let _ = std::fs::write(ctx.out.join("manifest.json"), serde_json::to_string_pretty(&manifest).unwrap_or_default());
    if let Some(p) = ctx.root.parent().filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("forja-editor-test-"))) { let _ = std::fs::remove_dir_all(p); }
    for w in &ctx.warnings { eprintln!("AVISO: {w}"); }
    for b in &ctx.bench { println!("MEDIDA {b}"); }
    match fail {
        None => { println!("TESTE OK ({} fotos, {} avisos)", ctx.shots.len(), ctx.warnings.len()); world.write_message(AppExit::Success); }
        // O main ignora o AppExit do run(): sai aqui para o codigo 1 chegar ao script que chamou.
        Some(e) => { eprintln!("FALHOU: {e}"); std::process::exit(1); }
    }
}
