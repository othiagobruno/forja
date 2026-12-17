//! Roteiro de teste do proprio app, com fotos da janela.
//!
//! `FORJA_EDITOR_TEST=pasta forja_editor projects/ilha` roda e grava as fotos e `manifest.json` em `pasta`.
//! `FORJA_EDITOR_SUITE=fluxo,telas,build` escolhe as partes (padrao: fluxo,telas; build gera o APK e leva minutos).
//!
//! Cada passo espera uma condicao, com tempo maximo, em vez de um horario: o teste nao depende
//! da velocidade da maquina. O projeto aberto e copiado para uma pasta temporaria, entao o
//! original nunca muda, mesmo se o teste cair no meio. Falha = mensagem `FALHOU` e codigo de saida 1.
use crate::{app::cli, doc::*, panels::{build, code::open_code, hierarchy::{delete, duplicate, family}, viewport::View}};
use bevy::{input::touch::{TouchInput, TouchPhase}, prelude::*, render::view::screenshot::{Screenshot, save_to_disk}};
use forja_core::ops;
use serde_json::json;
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

fn plan() -> Vec<Step> {
    let suite = std::env::var("FORJA_EDITOR_SUITE").unwrap_or_else(|_| "fluxo,telas".into());
    let has = |s: &str| suite.split(',').any(|x| x.trim() == s || x.trim() == "tudo");
    let mut v = open_copy();
    if has("fluxo") { v.extend(fluxo()); }
    if has("telas") { v.extend(telas()); }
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
    let manifest = json!({"ok": fail.is_none(), "error": fail, "shots": ctx.shots, "steps": report,
        "suite": std::env::var("FORJA_EDITOR_SUITE").unwrap_or_else(|_| "fluxo,telas".into())});
    let _ = std::fs::write(ctx.out.join("manifest.json"), serde_json::to_string_pretty(&manifest).unwrap_or_default());
    if let Some(p) = ctx.root.parent().filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("forja-editor-test-"))) { let _ = std::fs::remove_dir_all(p); }
    match fail {
        None => { println!("TESTE OK ({} fotos)", ctx.shots.len()); world.write_message(AppExit::Success); }
        Some(e) => { eprintln!("FALHOU: {e}"); world.write_message(AppExit::error()); }
    }
}
