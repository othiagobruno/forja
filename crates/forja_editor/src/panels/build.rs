//! Painel Build (aba do painel de baixo): escolher o alvo, gerar o app com progresso e log ao vivo,
//! conferir as ferramentas do computador (`forja doctor`) e abrir o resultado.
//! O trabalho pesado roda no `forja build --stream`, fora da janela; aqui so chegam os eventos.
use crate::{app::cli, doc::*, ds::{fonts::semibold, icons::{self, icon}, textos::{build as tx, plural, preencher}, tokens::{color as c, space, text}, widgets::{Button, Segmented, Tone, chip}}};
use bevy_egui::egui::{self, Align, Layout, RichText};
use serde_json::{Value, json};
use std::{collections::VecDeque, io::{BufRead, BufReader}, process::{Command, Stdio}, sync::{Mutex, mpsc::{Receiver, channel}}, time::Instant};

/// Alvos: (nome na CLI, nome na tela).
pub const TARGETS: [(&str, &str); 2] = [("android", tx::ALVO_ANDROID), ("ios_simulator", tx::ALVO_IOS)];
const MAX_LINES: usize = 3000;

#[derive(Default)]
pub struct Builds {
    /// Aba Build aberta no painel de baixo
    pub open: bool,
    /// Alvo escolhido no seletor (indice de TARGETS)
    pub target: usize,
    pub run: Option<Run>,
    pub last: Option<Done>,
    pub lines: VecDeque<String>,
    /// Ultimo relatorio do `forja doctor`, e o pedido em andamento
    pub env: Option<Value>,
    env_rx: Option<Mutex<Receiver<Value>>>,
}
pub struct Run { pub target: usize, pub label: String, pub progress: f32, started: Instant, rx: Mutex<Receiver<Value>> }
pub struct Done { pub target: usize, pub v: Value, pub secs: u64 }

/// Alvo e progresso do build em andamento, para a barra de cima. Curto de proposito: a etapa
/// inteira ("Compilando o jogo para Android (a primeira vez...)") invadia o botao Jogar.
pub fn status(ed: &Ed) -> Option<(String, f32)> { ed.build.run.as_ref().map(|r| (TARGETS[r.target].1.to_string(), r.progress)) }

/// Roda a CLI e repassa cada linha JSON. Se ela terminar sem resultado, o erro vira o resultado.
fn spawn(args: Vec<String>) -> Receiver<Value> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let child = Command::new(cli()).args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
        let mut child = match child { Ok(c) => c, Err(e) => { let _ = tx.send(json!({"ok": false, "error": format!("{} {e}", preencher(tx::ERRO_CLI_NAO_ABRIU, &[("caminho", &cli().display())]))})); return; } };
        let mut got = false;
        for l in BufReader::new(child.stdout.take().unwrap()).lines().map_while(Result::ok) {
            let v: Value = serde_json::from_str(&l).unwrap_or_else(|_| json!({"event": "log", "line": l}));
            got |= v.get("event").is_none();
            if tx.send(v).is_err() { return; }
        }
        let err = child.wait_with_output().map(|o| String::from_utf8_lossy(&o.stderr).trim().to_string()).unwrap_or_default();
        if !got { let _ = tx.send(json!({"ok": false, "error": if err.is_empty() { tx::ERRO_CLI_SEM_RESPOSTA.into() } else { err }})); }
    });
    rx
}

/// Comeca a gerar o app do alvo escolhido. Grava a cena antes, como o jogar.
pub fn start(ed: &mut Ed, target: usize) {
    if ed.build.run.is_some() { return; }
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    ed.commit(true);
    let (t, name) = TARGETS[target];
    let b = &mut ed.build;
    b.target = target;
    b.lines.clear();
    b.last = None;
    b.open = true;
    b.run = Some(Run { target, label: preencher(tx::GERANDO, &[("alvo", &name)]), progress: 0.0, started: Instant::now(),
        rx: spawn(vec!["-p".into(), root.display().to_string(), "build".into(), t.into(), "--stream".into()]).into() });
    ed.say(Level::Info, format!("{} {}", preencher(tx::GERANDO, &[("alvo", &name)]), tx::PRIMEIRA_VEZ));
}

/// Confere as ferramentas do computador de novo (Android e iOS).
pub fn check_env(ed: &mut Ed) {
    if ed.build.env_rx.is_some() { return; }
    ed.build.env_rx = Some(spawn(vec!["doctor".into()]).into());
}

/// Recebe os eventos dos trabalhos em segundo plano. Chamado a cada quadro.
pub fn poll(ed: &mut Ed) {
    let env = ed.build.env_rx.as_ref().and_then(|rx| rx.lock().unwrap().try_recv().ok());
    if let Some(v) = env { ed.build.env = Some(v); ed.build.env_rx = None; }
    let Some(run) = &ed.build.run else { return };
    let evs: Vec<Value> = run.rx.lock().unwrap().try_iter().collect();
    for v in evs {
        let b = &mut ed.build;
        let Some(r) = &mut b.run else { break };
        match v["event"].as_str() {
            Some("stage") => { r.label = v["label"].as_str().unwrap_or("").into(); r.progress = v["progress"].as_f64().unwrap_or(0.0) as f32; }
            Some("progress") => r.progress = v["progress"].as_f64().unwrap_or(0.0) as f32,
            Some(_) => { b.lines.push_back(v["line"].as_str().unwrap_or("").into()); if b.lines.len() > MAX_LINES { b.lines.pop_front(); } }
            None => {
                let (target, secs) = (r.target, r.started.elapsed().as_secs());
                b.run = None;
                let name = TARGETS[target].1;
                let msg = if v["ok"] == true { (Level::Ok, format!("{} ({})", preencher(tx::PRONTO, &[("alvo", &name)]), time(secs))) } else { (Level::Error, format!("{} {}", preencher(tx::FALHOU, &[("alvo", &name)]), headline(&v))) };
                b.last = Some(Done { target, v, secs });
                ed.say(msg.0, msg.1);
            }
        }
    }
}

fn time(s: u64) -> String {
    if s < 60 { preencher(tx::TEMPO_SEG, &[("s", &s)]) } else { preencher(tx::TEMPO_MIN, &[("m", &(s / 60)), ("s", &format!("{:02}", s % 60))]) }
}
fn mb(v: &Value) -> String { preencher(tx::TAMANHO, &[("n", &format!("{:.1}", v["bytes"].as_f64().unwrap_or(0.0) / 1_000_000.0).replace('.', ","))]) }
/// Primeira linha util do erro, ou quantos problemas impediram o build.
fn headline(v: &Value) -> String {
    if let Some(n) = v["issues"].as_array().map(Vec::len).filter(|n| *n > 0) { return preencher(plural(n, tx::PROBLEMAS_ANTES_UM, tx::PROBLEMAS_ANTES_VARIOS), &[("n", &n)]); }
    v["error"].as_str().and_then(|e| e.lines().next()).unwrap_or(tx::ERRO_DESCONHECIDO).to_string()
}
fn stage_name(s: &str) -> &str {
    match s { "validate" => tx::ETAPA_NOME_VALIDATE, "environment" => tx::ETAPA_NOME_ENVIRONMENT, "package" => tx::ETAPA_NOME_PACKAGE, "compile" => tx::ETAPA_NOME_COMPILE, "gradle" => tx::ETAPA_NOME_GRADLE, "sign" => tx::ETAPA_NOME_SIGN, s => s }
}
/// Abre no Finder (ou no gerenciador de arquivos) mostrando o arquivo.
fn reveal(p: &str) {
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg("-R").arg(p).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("explorer").arg(format!("/select,{p}")).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = Command::new("xdg-open").arg(std::path::Path::new(p).parent().unwrap_or(std::path::Path::new("."))).spawn();
}
fn open(p: &str) {
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(p).spawn();
    #[cfg(target_os = "windows")]
    let _ = Command::new("cmd").args(["/C", "start", "", p]).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = Command::new("xdg-open").arg(p).spawn();
}

fn muted(t: impl Into<String>) -> RichText { RichText::new(t).size(text::SMALL).color(c::TEXT_MUTED) }

pub fn show(ui: &mut egui::Ui, ed: &mut Ed) {
    if ed.build.env.is_none() { check_env(ed); }
    let running = ed.build.run.is_some();
    // Linha de cima: alvo, gerar e progresso.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = space::S8;
        let opts = [(icons::ANDROID_LOGO, TARGETS[0].1, ""), (icons::APPLE_LOGO, TARGETS[1].1, "")];
        let mut t = ed.build.target;
        ui.add_enabled_ui(!running, |ui| ui.add(Segmented::new(&mut t, &opts)));
        ed.build.target = t;
        if ui.add(Button::primary(tx::GERAR).icon(icons::HAMMER).enabled(!running && ed.doc.is_some())).clicked() { start(ed, t); }
        if let Some(r) = &ed.build.run {
            ui.add(egui::ProgressBar::new(r.progress).desired_width(220.0).show_percentage());
            ui.label(RichText::new(&r.label).size(text::SMALL).color(c::TEXT_SECONDARY));
            ui.label(muted(time(r.started.elapsed().as_secs())));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let busy = ed.build.env_rx.is_some();
            if ui.add(Button::new(if busy { tx::AMBIENTE_CHECANDO } else { tx::AMBIENTE_CONFERIR_DE_NOVO }).icon(icons::ARROW_CLOCKWISE).enabled(!busy)).on_hover_text(tx::AMBIENTE_CONFERIR_DICA).clicked() { check_env(ed); }
        });
    });
    ui.add_space(space::S8);
    ui.columns(2, |cols| {
        environment(&mut cols[0], ed);
        result_and_log(&mut cols[1], ed);
    });
}

/// Lista de checagem do alvo escolhido: o que falta vem com o conserto.
fn environment(ui: &mut egui::Ui, ed: &Ed) {
    let (t, name) = TARGETS[ed.build.target];
    let Some(env) = &ed.build.env else { ui.horizontal(|ui| { ui.spinner(); ui.label(muted(tx::AMBIENTE_CHECANDO)); }); return };
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{}: {name}", tx::AMBIENTE_TITULO)).font(semibold(text::BODY)).color(c::TEXT_PRIMARY));
        if env["ready"][t] == true { chip(ui, tx::AMBIENTE_OK, Tone::Success); } else { chip(ui, tx::AMBIENTE_FALTA, Tone::Danger); }
    });
    ui.add_space(space::S4);
    egui::ScrollArea::vertical().id_salt("build-env").auto_shrink([false, false]).show(ui, |ui| {
        for ch in env["checks"].as_array().into_iter().flatten().filter(|ch| ch["target"] == t || ch["target"] == "all") {
            let (ok, required) = (ch["ok"] == true, ch["required"] == true);
            let (glyph, ink) = if ok { (icons::CHECK_CIRCLE, c::SUCCESS) } else if required { (icons::X_CIRCLE, c::DANGER) } else { (icons::WARNING_CIRCLE, c::WARNING) };
            ui.horizontal(|ui| {
                ui.label(icon(glyph).color(ink));
                ui.label(RichText::new(ch["label"].as_str().unwrap_or("")).size(text::SMALL).color(c::TEXT_PRIMARY));
                if !required { ui.label(muted(tx::AMBIENTE_OPCIONAL)); }
            });
            ui.indent(ch["id"].as_str().unwrap_or(""), |ui| {
                ui.label(muted(ch["detail"].as_str().unwrap_or("")));
                if !ok { ui.label(RichText::new(preencher(tx::CONSERTO, &[("conserto", &ch["fix"].as_str().unwrap_or(""))])).size(text::SMALL).color(c::TEXT_SECONDARY)); }
            });
        }
    });
}

/// Resultado do ultimo build (com as acoes) e o log, que rola sozinho.
fn result_and_log(ui: &mut egui::Ui, ed: &Ed) {
    if let Some(d) = &ed.build.last {
        let v = &d.v;
        let name = TARGETS[d.target].1;
        if v["ok"] == true {
            let file = v["apk"].as_str().or(v["app"].as_str()).unwrap_or("");
            ui.horizontal(|ui| {
                chip(ui, tx::CHIP_PRONTO, Tone::Success);
                ui.label(RichText::new(preencher(tx::RESULTADO, &[("alvo", &name), ("tamanho", &mb(v)), ("tempo", &time(d.secs))])).size(text::SMALL).color(c::TEXT_PRIMARY));
            });
            ui.horizontal(|ui| {
                if ui.add(Button::new(tx::ABRIR_PASTA).icon(icons::FOLDER_OPEN)).clicked() { reveal(file); }
                if let Some(log) = v["log"].as_str() && ui.add(Button::new(tx::ABRIR_REGISTRO).icon(icons::FILE_TEXT)).clicked() { open(log); }
                if let Some(next) = v["next"].as_str() && ui.add(Button::new(tx::COPIAR_INSTALAR).icon(icons::COPY)).on_hover_text(next).clicked() { ui.ctx().copy_text(next.into()); }
            });
        } else {
            ui.horizontal(|ui| {
                chip(ui, tx::CHIP_FALHOU, Tone::Danger);
                ui.label(RichText::new(preencher(tx::PAROU_NA_ETAPA, &[("alvo", &name), ("etapa", &stage_name(v["stage"].as_str().unwrap_or("")))])).size(text::SMALL).color(c::TEXT_PRIMARY));
                if let Some(log) = v["log"].as_str() && ui.add(Button::new(tx::ABRIR_REGISTRO).icon(icons::FILE_TEXT)).clicked() { open(log); }
            });
            for i in v["issues"].as_array().into_iter().flatten() {
                let what = i["label"].as_str().or(i["field"].as_str()).or(i["object"].as_str()).unwrap_or("");
                let msg = i["detail"].as_str().or(i["message"].as_str()).unwrap_or("");
                ui.label(RichText::new(format!("{what}: {msg}")).size(text::SMALL).color(c::DANGER));
                if let Some(fix) = i["fix"].as_str() { ui.label(muted(preencher(tx::CONSERTO, &[("conserto", &fix)]))); }
            }
            if let Some(e) = v["error"].as_str() { ui.label(RichText::new(e.lines().next().unwrap_or("")).size(text::SMALL).color(c::DANGER)); }
        }
        ui.add_space(space::S6);
    }
    let frame = egui::Frame::new().fill(c::BG_INPUT).stroke(egui::Stroke::new(1.0, c::BORDER_SUBTLE)).corner_radius(6).inner_margin(space::S8);
    frame.show(ui, |ui| {
        egui::ScrollArea::both().id_salt("build-log").auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            if ed.build.lines.is_empty() { ui.label(muted(tx::REGISTRO_VAZIO)); }
            for l in &ed.build.lines {
                let low = l.to_lowercase();
                let ink = if low.starts_with("error") || low.contains("falhou") { c::DANGER } else if low.starts_with("warning") || low.starts_with("aviso") { c::WARNING } else { c::TEXT_SECONDARY };
                // Sem quebra de linha: o log rola na horizontal, e linhas longas nao saem com letras espacadas.
                ui.add(egui::Label::new(RichText::new(l).monospace().size(text::MONO).color(ink)).extend());
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn textos_do_resultado() {
        assert_eq!(time(45), "45 s");
        assert_eq!(time(125), "2 min 05 s");
        assert_eq!(mb(&json!({"bytes": 83_956_434})), "84,0 MB");
        assert_eq!(headline(&json!({"issues": [{}, {}]})), "2 problemas para resolver antes");
        assert_eq!(headline(&json!({"issues": [{}]})), "1 problema para resolver antes");
        assert_eq!(stage_name("gradle"), tx::ETAPA_NOME_GRADLE);
        assert_eq!(headline(&json!({"error": "compilar para iOS falhou:\nlinha"})), "compilar para iOS falhou:");
    }
}
