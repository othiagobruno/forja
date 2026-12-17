//! Roteiro de teste do proprio app, com fotos da janela.
//!
//! `FORJA_EDITOR_TEST=pasta forja_editor projects/ilha` roda e grava as fotos e `manifest.json` em `pasta`.
//! `FORJA_EDITOR_SUITE=fluxo,telas,codigo,ia,build` escolhe as partes (padrao: todas menos build, que gera o APK e leva minutos;
//! `tudo` inclui o build). `codigo` e `ia` esperam o projeto de exemplo Ilha.
//!
//! Cada passo espera uma condicao, com tempo maximo, em vez de um horario: o teste nao depende
//! da velocidade da maquina. O projeto aberto e copiado para uma pasta temporaria, entao o
//! original nunca muda, mesmo se o teste cair no meio. Falha = mensagem `FALHOU` e codigo de saida 1.
use crate::{app::cli, doc::*, panels::{build, code::{error_link, open_at, open_code}, hierarchy::{delete, duplicate, family}, viewport::View}};
use bevy::{input::touch::{TouchInput, TouchPhase}, prelude::*, render::view::screenshot::{Screenshot, save_to_disk}};
use bevy_egui::{PrimaryEguiContext, egui, input::EguiInputEvent};
use forja_core::{history, ops};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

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
}

#[derive(Default)]
pub struct State { steps: Vec<Step>, at: usize, started: f32, ctx: Ctx, report: Vec<serde_json::Value>, done: bool }

fn step(name: impl Into<String>, max: f32, run: impl FnMut(&mut World, &mut Ctx) -> Res + Send + Sync + 'static) -> Step { Step { name: name.into(), max, run: Box::new(run) } }
/// Faz algo uma vez.
fn act(name: &str, mut f: impl FnMut(&mut Ed, &Path) -> Result<(), String> + Send + Sync + 'static) -> Step {
    step(name, 1.0, move |w, c| { let root = c.root.clone(); f(&mut w.resource_mut::<Ed>(), &root).map(|_| true) })
}
/// Espera ate a condicao valer.
fn until(name: &str, max: f32, f: impl Fn(&Ed, &Path) -> bool + Send + Sync + 'static) -> Step {
    step(name, max, move |w, c| Ok(f(w.resource::<Ed>(), &c.root)))
}
/// Deixa a tela assentar (layout do egui, cena carregada) antes de uma foto.
fn settle(n: u32) -> Step { step(format!("esperar {n} quadros"), 30.0, move |_, c| { c.frames += 1; if c.frames >= n { c.frames = 0; Ok(true) } else { Ok(false) } }) }
/// Foto da janela, e espera o arquivo existir.
fn shot(name: &'static str) -> Vec<Step> {
    vec![
        settle(8),
        step(format!("foto {name}"), 1.0, move |w, c| {
            let file = c.out.join(format!("{name}.png"));
            let _ = std::fs::remove_file(&file);
            w.spawn(Screenshot::primary_window()).observe(save_to_disk(file));
            c.shots.push(name.into());
            Ok(true)
        }),
        step(format!("gravar {name}.png"), 10.0, move |_, c| Ok(c.out.join(format!("{name}.png")).is_file())),
    ]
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
        check(ed.doc.as_ref().is_some_and(|d| d.issues.iter().any(|i| i.code == "bad_scale")), || "o validador nao apontou bad_scale".into())
    }));
    v.extend(shot("15-problemas"));
    v.push(act("tirar o problema", |ed, _| { ed.step(true); ed.problems = false; ed.selected = None; Ok(()) }));
    v.push(act("painel IA", |ed, _| { ed.show_ai = true; Ok(()) }));
    // A janela da IA entra com fade: sem esperar, a foto sai translucida.
    v.push(settle(40));
    v.extend(shot("16-ia"));
    v.push(act("painel build", |ed, _| { ed.show_ai = false; ed.build.open = true; build::check_env(ed); Ok(()) }));
    v.push(until("checagem do ambiente", 60.0, |ed, _| ed.build.env.is_some()));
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

fn inicio() -> Vec<Step> {
    let mut v = vec![act("tela inicial", |ed, _| { ed.doc = None; ed.code.clear(); ed.selected = None; Ok(()) })];
    v.extend(shot("00-inicio"));
    v
}

fn suite() -> String { std::env::var("FORJA_EDITOR_SUITE").unwrap_or_else(|_| "fluxo,telas,codigo,ia".into()) }

fn plan() -> Vec<Step> {
    let suite = suite();
    let has = |s: &str| suite.split(',').any(|x| x.trim() == s || x.trim() == "tudo");
    let mut v = open_copy();
    if has("fluxo") { v.extend(fluxo()); }
    if has("telas") { v.extend(telas()); }
    if has("codigo") { v.extend(codigo()); }
    if has("ia") { v.extend(ia()); }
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
    let manifest = json!({"ok": fail.is_none(), "error": fail, "warnings": ctx.warnings, "shots": ctx.shots, "steps": report,
        "suite": suite()});
    let _ = std::fs::write(ctx.out.join("manifest.json"), serde_json::to_string_pretty(&manifest).unwrap_or_default());
    if let Some(p) = ctx.root.parent().filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("forja-editor-test-"))) { let _ = std::fs::remove_dir_all(p); }
    for w in &ctx.warnings { eprintln!("AVISO: {w}"); }
    match fail {
        None => { println!("TESTE OK ({} fotos, {} avisos)", ctx.shots.len(), ctx.warnings.len()); world.write_message(AppExit::Success); }
        // O main ignora o AppExit do run(): sai aqui para o codigo 1 chegar ao script que chamou.
        Some(e) => { eprintln!("FALHOU: {e}"); std::process::exit(1); }
    }
}
