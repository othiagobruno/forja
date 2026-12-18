//! Painel Build (aba do painel de baixo), sem cartoes: barra de acoes em cima, checagem e registro embaixo:
//! - Gerar app: escolher o alvo (celular ou computador), gerar com progresso e log ao vivo, conferir as
//!   ferramentas do computador (`forja doctor`, ou `forja doctor <alvo>` para Windows, Linux e Web) e abrir o resultado;
//! - Modo de teste: "Ver no celular" abre o jogo no emulador Android ligado ao editor; dali em diante
//!   cada mudanca chega ao vivo. Reiniciar jogo e Parar (com a oferta de fechar o emulador).
//!
//! O trabalho pesado roda no `forja build|device --stream`, fora da janela; aqui so chegam os eventos.
use crate::{app::cli, doc::*, ds::{controls::Select, fields::{mono, section}, icons::{self, icon}, texts::{barra, build as tx, celular as cel, plural, preencher, status as st}, tokens::{color as c, radius, size, space, text}, widgets::{Button, Size, Tone, Variant, chip, icon_button, status_dot}}};
use bevy_egui::egui::{self, Align, Layout, RichText};
use serde_json::{Value, json};
use std::{collections::VecDeque, io::{BufRead, BufReader}, process::{Command, Stdio}, sync::{Mutex, mpsc::{Receiver, channel}}, time::Instant};

/// Alvos: (nome na CLI, nome na tela). O AAB e o pacote da Play, assinado com a chave de envio
/// registrada em `forja signing`; o Forja nao envia nada a loja. Os de computador (U10) vem depois dos
/// de celular: o indice 0 continua sendo o Android do modo de teste.
pub const TARGETS: [(&str, crate::ds::texts::Txt); 7] = [("android", tx::ALVO_ANDROID), ("android_release", barra::GERAR_APP_ANDROID_LOJA), ("ios_simulator", tx::ALVO_IOS),
    ("mac", tx::ALVO_MAC), ("windows", tx::ALVO_WINDOWS), ("linux", tx::ALVO_LINUX), ("web", tx::ALVO_WEB)];
const GLYPHS: [&str; 7] = [icons::ANDROID_LOGO, icons::ANDROID_LOGO, icons::APPLE_LOGO, icons::APPLE_LOGO, icons::WINDOWS_LOGO, icons::LINUX_LOGO, icons::GLOBE];
/// Alvo do `forja doctor` para cada alvo de build (o AAB usa as ferramentas do Android).
fn env_target(t: &str) -> &str { if t == "android_release" { "android" } else { t } }
/// Relatorio do `forja doctor` que traz o alvo: "" e o sem alvo (Android, iOS e Mac); Windows, Linux e
/// Web so aparecem pedindo o alvo.
fn doctor_of(t: &str) -> &str { if matches!(t, "windows" | "linux" | "web") { t } else { "" } }
/// Alvo de computador: o resultado e uma pasta (ou o .app) e o "next" e uma orientacao, sem comando de instalar.
fn desktop(t: &str) -> bool { matches!(t, "mac" | "windows" | "linux" | "web") }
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
    /// Ultimo relatorio do `forja doctor` por alvo pedido ("" = sem alvo), e o pedido em andamento
    pub env: std::collections::HashMap<String, Value>,
    env_rx: Option<(String, Mutex<Receiver<Value>>)>,
    /// Modo de teste: ligado, comando curto em andamento (reiniciar, parar) e a oferta de fechar o emulador
    pub phone: Phone,
}
#[derive(Default)]
pub struct Phone {
    /// Ligado pelo "Ver no celular" e ainda nao parado
    pub on: bool,
    /// Depois de Parar, com o emulador ainda aberto: oferece fechar (gasta CPU do Mac)
    pub offer_close: bool,
    /// Ultimo erro do modo de teste (aparece no cartao)
    pub error: Option<String>,
    ctl: Option<Mutex<Receiver<Value>>>,
}
/// `phone`: "Ver no celular" (gera, instala no emulador ou simulador e liga ao editor), em vez de so gerar.
pub struct Run { pub target: usize, pub phone: bool, pub label: String, pub stage: String, pub progress: f32, started: Instant, rx: Mutex<Receiver<Value>> }
pub struct Done { pub target: usize, pub v: Value, pub secs: u64 }

/// Alvo e progresso do build em andamento. Curto de proposito: a etapa inteira
/// ("Compilando o jogo para Android (a primeira vez...)") nao cabe numa barra.
pub fn status(ed: &Ed) -> Option<(String, f32)> { ed.build.run.as_ref().map(|r| ((if r.phone { cel::VER } else { TARGETS[r.target].1 }).to_string(), r.progress)) }

/// Item da barra de status (EDITOR_THEME §2.4): "APK de Android · 42%" com uma barra fina do acento.
/// Nao desenha nada sem build em andamento. Clicar abre a aba Build.
pub fn status_item(ui: &mut egui::Ui, ed: &mut Ed) -> Option<egui::Response> {
    let (name, p) = status(ed)?;
    let label = preencher(st::GERANDO_PROGRESSO, &[("alvo", &name), ("pct", &((p * 100.0).round() as u32))]);
    let r = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = space::S6;
        ui.label(RichText::new(label).size(text::CAPTION).color(c::TEXT_MUTED));
        thin_bar(ui, p, 64.0);
    }).response.interact(egui::Sense::click()).on_hover_text(ed.build.run.as_ref().map(|r| r.label.clone()).unwrap_or_default());
    if r.clicked() { ed.build.open = true; }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    Some(r)
}

/// Barra de progresso fina, trilho `bg.input` e preenchimento do acento, sem contorno.
fn thin_bar(ui: &mut egui::Ui, p: f32, w: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, size::INDICATOR * 2.0), egui::Sense::hover());
    let r = egui::CornerRadius::same(radius::FULL);
    ui.painter().rect_filled(rect, r, c::BG_INPUT);
    let mut fill = rect;
    fill.set_width(rect.width() * p.clamp(0.0, 1.0));
    if fill.width() > 0.0 { ui.painter().rect_filled(fill, r, c::ACCENT); }
}

/// Roda a CLI e repassa cada linha JSON. Se ela terminar sem resultado, o erro vira o resultado.
pub(crate) fn spawn(args: Vec<String>) -> Receiver<Value> {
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
pub fn start(ed: &mut Ed, target: usize) { launch(ed, target, false); }

/// "Ver no celular" (modo de teste): liga o emulador Android se precisar, instala o app de teste so
/// quando o motor muda e liga ao editor. Dai em diante cena, scripts, imagens e sons mudam ao vivo.
/// O simulador de iPhone fica para a fase 2 (decisao do usuario). Para a toolbar e a paleta tambem.
pub fn see_on_phone(ed: &mut Ed) {
    ed.build.phone.offer_close = false;
    ed.build.phone.error = None;
    launch(ed, 0, true);
}
/// "Reiniciar jogo": volta ao comeco da cena, sem instalar nada.
pub fn restart_phone(ed: &mut Ed) { phone_ctl(ed, &["--restart"]); }
/// "Parar": desliga do editor; o emulador fica aberto e o cartao oferece fecha-lo.
pub fn stop_phone(ed: &mut Ed) { phone_ctl(ed, &["--stop"]); }
fn close_emulator(ed: &mut Ed) { phone_ctl(ed, &["--stop", "--close-emulator"]); }
fn phone_ctl(ed: &mut Ed, flags: &[&str]) {
    if ed.build.phone.ctl.is_some() { return; }
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    let mut args = vec!["-p".to_string(), root.display().to_string(), "device".into(), "android".into()];
    args.extend(flags.iter().map(|f| f.to_string()));
    ed.build.phone.ctl = Some(spawn(args).into());
}
/// Modo de teste ligado: pelo botao, ou porque o celular esta conectado ao editor.
pub fn phone_on(ed: &Ed) -> bool { ed.build.phone.on || crate::panels::status::phone_state().is_some() }

fn launch(ed: &mut Ed, target: usize, phone: bool) {
    if ed.build.run.is_some() { return; }
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    ed.commit(true);
    let (t, name) = TARGETS[target];
    let b = &mut ed.build;
    b.target = target;
    b.lines.clear();
    b.last = None;
    b.open = true;
    b.run = Some(Run { target, phone, label: if phone { cel::PROCURANDO.into() } else { preencher(tx::GERANDO, &[("alvo", &name)]) }, stage: String::new(), progress: 0.0, started: Instant::now(),
        rx: spawn(vec!["-p".into(), root.display().to_string(), (if phone { "device" } else { "build" }).into(), t.into(), "--stream".into()]).into() });
    if !phone { ed.say(Level::Info, format!("{} {}", preencher(tx::GERANDO, &[("alvo", &name)]), tx::PRIMEIRA_VEZ)); }
}

/// Confere as ferramentas do computador de novo para o alvo escolhido.
pub fn check_env(ed: &mut Ed) {
    if ed.build.env_rx.is_some() { return; }
    let d = doctor_of(TARGETS[ed.build.target].0);
    let args = if d.is_empty() { vec!["doctor".into()] } else { vec!["doctor".into(), d.into()] };
    ed.build.env_rx = Some((d.into(), spawn(args).into()));
}
/// Relatorio do `forja doctor` que vale para o alvo escolhido, se ja chegou.
fn env_of(ed: &Ed) -> Option<&Value> { ed.build.env.get(doctor_of(TARGETS[ed.build.target].0)) }

/// Recebe os eventos dos trabalhos em segundo plano. Chamado a cada quadro.
pub fn poll(ed: &mut Ed) {
    let env = ed.build.env_rx.as_ref().and_then(|(d, rx)| Some((d.clone(), rx.lock().unwrap().try_recv().ok()?)));
    if let Some((d, v)) = env { ed.build.env.insert(d, v); ed.build.env_rx = None; }
    let ctl = ed.build.phone.ctl.as_ref().and_then(|rx| rx.lock().unwrap().try_iter().find(|v| v.get("event").is_none()));
    if let Some(v) = ctl {
        let ph = &mut ed.build.phone;
        ph.ctl = None;
        if v["ok"] != true { ph.error = Some(headline(&v)); }
        else if v["stopped"] == true {
            ph.on = false;
            ph.offer_close = v["device"].as_str().is_some_and(|d| d.starts_with("emulator-")) && v["emulator_closed"] != true;
            if v["emulator_closed"] != true { ed.say(Level::Info, cel::PARADO); }
        }
    }
    let Some(run) = &ed.build.run else { return };
    let evs: Vec<Value> = run.rx.lock().unwrap().try_iter().collect();
    for v in evs {
        let b = &mut ed.build;
        let Some(r) = &mut b.run else { break };
        match v["event"].as_str() {
            Some("stage") => { r.label = crate::engine::cli(v["label"].as_str().unwrap_or("")).into_owned(); r.stage = v["stage"].as_str().unwrap_or("").into(); r.progress = v["progress"].as_f64().unwrap_or(0.0) as f32; }
            Some("progress") => r.progress = v["progress"].as_f64().unwrap_or(0.0) as f32,
            Some(_) => { b.lines.push_back(v["line"].as_str().unwrap_or("").into()); if b.lines.len() > MAX_LINES { b.lines.pop_front(); } }
            None => {
                let (target, secs, phone) = (r.target, r.started.elapsed().as_secs(), r.phone);
                b.run = None;
                if phone {
                    b.phone.on = v["ok"] == true;
                    b.phone.error = (v["ok"] != true).then(|| headline(&v));
                }
                let name = TARGETS[target].1;
                let msg = if v["ok"] == true && let Some(dev) = v["device"].as_str() { (Level::Ok, preencher(cel::CONECTADO, &[("aparelho", &dev)])) }
                    else if v["ok"] == true { (Level::Ok, format!("{} ({})", preencher(tx::PRONTO, &[("alvo", &name)]), time(secs))) } else { (Level::Error, format!("{} {}", preencher(tx::FALHOU, &[("alvo", &name)]), headline(&v))) };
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
    v["error"].as_str().and_then(|e| e.lines().next()).map_or(tx::ERRO_DESCONHECIDO.get().to_string(), |e| crate::engine::cli(e).into_owned())
}
fn stage_name(s: &str) -> &str {
    match s { "validate" => tx::ETAPA_NOME_VALIDATE.get(), "environment" => tx::ETAPA_NOME_ENVIRONMENT.get(), "package" => tx::ETAPA_NOME_PACKAGE.get(), "compile" => tx::ETAPA_NOME_COMPILE.get(), "gradle" => tx::ETAPA_NOME_GRADLE.get(), "sign" => tx::ETAPA_NOME_SIGN.get(), s => s }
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
    if env_of(ed).is_none() { check_env(ed); }
    // Sem cartoes: uma barra de acoes em cima (gerar a esquerda, Modo de teste a direita) e,
    // embaixo, a checagem do computador e o registro lado a lado.
    ui.spacing_mut().item_spacing = egui::vec2(space::S8, 0.0);
    actions(ui, ed);
    ui.add_space(space::S8);
    let full = ui.available_rect_before_wrap();
    let lw = (full.width() * 0.36).clamp(240.0, 380.0);
    let left = egui::Rect::from_min_max(full.min, egui::pos2(full.left() + lw, full.bottom()));
    let right = egui::Rect::from_min_max(egui::pos2(left.right() + space::S16 + 1.0, full.top()), full.max);
    ui.painter().vline(left.right() + space::S8, full.y_range(), egui::Stroke::new(1.0, c::BORDER_SUBTLE));
    let mut check = false;
    ui.scope_builder(egui::UiBuilder::new().max_rect(left).layout(Layout::top_down(Align::Min)), |ui| check = environment(ui, ed));
    ui.scope_builder(egui::UiBuilder::new().max_rect(right).layout(Layout::top_down(Align::Min)), |ui| result_and_log(ui, ed));
    ui.allocate_rect(full, egui::Sense::hover());
    if check { check_env(ed); }
}

/// Linha vertical curta entre grupos da barra.
fn divider(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(1.0, size::CONTROL_MD - 8.0), egui::Sense::hover());
    ui.painter().vline(r.center().x, r.y_range(), egui::Stroke::new(1.0, c::BORDER_DEFAULT));
}

/// Barra de acoes: alvo (lista), Gerar (o unico botao azul cheio) e o progresso; a direita, o Modo de teste.
fn actions(ui: &mut egui::Ui, ed: &mut Ed) {
    let running = ed.build.run.is_some();
    enum Click { Build(usize), See, Restart, Stop, Close, Keep }
    let mut click = None;
    ui.horizontal(|ui| {
        ui.set_min_height(size::CONTROL_MD);
        // Alvo e Gerar
        let mut v = TARGETS[ed.build.target].0.to_string();
        let names: Vec<(&str, &str)> = TARGETS.iter().map(|(k, n)| (*k, n.get())).collect();
        ui.add_enabled_ui(!running, |ui| Select::new("build-alvo", &mut v, &names).glyphs(&GLYPHS).width(220.0).height(size::CONTROL_MD).show(ui));
        ed.build.target = TARGETS.iter().position(|t| t.0 == v).unwrap_or(0);
        if ui.add(Button::primary(tx::GERAR.get()).icon(icons::HAMMER).enabled(!running && ed.doc.is_some())).clicked() { click = Some(Click::Build(ed.build.target)); }
        if let Some(r) = ed.build.run.as_ref().filter(|r| !r.phone) {
            ui.add_space(space::S4);
            thin_bar(ui, r.progress, 120.0);
            ui.label(RichText::new(format!("{}%", (r.progress * 100.0).round() as u32)).font(mono()).color(c::TEXT_PRIMARY));
            ui.label(RichText::new(time(r.started.elapsed().as_secs())).font(mono()).color(c::TEXT_MUTED));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        // Modo de teste, da direita para a esquerda: botoes, depois o estado.
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let on = phone_on(ed);
            let ctl_busy = ed.build.phone.ctl.is_some();
            let other_build = ed.build.run.as_ref().is_some_and(|r| !r.phone);
            if let Some(r) = ed.build.run.as_ref().filter(|r| r.phone) {
                ui.label(RichText::new(time(r.started.elapsed().as_secs())).font(mono()).color(c::TEXT_MUTED));
                thin_bar(ui, r.progress, 96.0);
                ui.spinner();
                // Gerando o app de teste: so na primeira vez ou quando o motor muda.
                let tip = if matches!(r.stage.as_str(), "" | "install" | "connect" | "done") { r.label.clone() } else { format!("{}\n{}", r.label, cel::INSTALAR_TEXTO) };
                status_dot(ui, cel::PROCURANDO.get(), Tone::Info).on_hover_text(tip);
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
            } else if on {
                if ui.add(Button::new(cel::PARAR.get()).icon(icons::STOP).variant(Variant::Ghost).enabled(!ctl_busy)).clicked() { click = Some(Click::Stop); }
                if ui.add(Button::new(cel::REINICIAR.get()).icon(icons::ARROW_CLOCKWISE).enabled(!ctl_busy)).clicked() { click = Some(Click::Restart); }
                let (tone, state, tip) = match crate::panels::status::phone_state() {
                    Some(p) => (p.tone, p.text, p.tip),
                    // Ligado, mas o app ainda nao conectou (abrindo ou baixando o projeto).
                    None => (Tone::Info, cel::PROCURANDO.to_string(), cel::NAO_E_O_APP.to_string()),
                };
                status_dot(ui, &state, tone).on_hover_text(tip);
            } else if ed.build.phone.offer_close {
                if ui.add(Button::new(cel::DEIXAR_ABERTO.get()).variant(Variant::Ghost)).clicked() { click = Some(Click::Keep); }
                if ui.add(Button::new(cel::FECHAR_EMULADOR.get()).icon(icons::CLOSE).enabled(!ctl_busy)).on_hover_text(cel::FECHAR_EMULADOR_DICA).clicked() { click = Some(Click::Close); }
            } else {
                if ui.add(Button::new(cel::VER.get()).icon(icons::PLAY).enabled(ed.doc.is_some() && !other_build && !ctl_busy)).on_hover_text(cel::VER_DICA).clicked() { click = Some(Click::See); }
                if let Some(e) = &ed.build.phone.error { ui.label(icon(icons::WARNING_CIRCLE).color(c::DANGER)).on_hover_text(e); }
            }
            ui.label(RichText::new(cel::TITULO).size(text::SMALL).color(c::TEXT_MUTED));
            divider(ui);
            // A etapa do build ocupa o que sobra no meio, cortada se nao couber.
            if let Some(r) = ed.build.run.as_ref().filter(|r| !r.phone) {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| { ui.add(egui::Label::new(RichText::new(&r.label).size(text::SMALL).color(c::TEXT_SECONDARY)).truncate()); });
            }
        });
    });
    match click {
        Some(Click::Build(t)) => start(ed, t),
        Some(Click::See) => see_on_phone(ed),
        Some(Click::Restart) => restart_phone(ed),
        Some(Click::Stop) => stop_phone(ed),
        Some(Click::Close) => { ed.build.phone.offer_close = false; close_emulator(ed); }
        Some(Click::Keep) => ed.build.phone.offer_close = false,
        None => {}
    }
    if ed.build.phone.ctl.is_some() { ui.ctx().request_repaint_after(std::time::Duration::from_millis(250)); }
}

/// Lista de checagem do alvo escolhido, uma linha por ferramenta; o que falta vem com o conserto.
/// Devolve se a pessoa pediu para conferir de novo.
fn environment(ui: &mut egui::Ui, ed: &Ed) -> bool {
    let (t, _) = TARGETS[ed.build.target];
    let t = env_target(t);
    let busy = ed.build.env_rx.is_some();
    let mut again = false;
    ui.horizontal(|ui| {
        ui.set_min_height(size::CONTROL_SM);
        section(ui, tx::AMBIENTE_TITULO.get());
        if let Some(env) = env_of(ed) {
            if env["ready"][t] == true { chip(ui, tx::AMBIENTE_OK.get(), Tone::Success); } else { chip(ui, tx::AMBIENTE_FALTA.get(), Tone::Danger); }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            again = ui.add(icon_button(icons::ARROW_CLOCKWISE, tx::AMBIENTE_CONFERIR_DE_NOVO.get()).size(Size::Sm).enabled(!busy)).on_hover_text(tx::AMBIENTE_CONFERIR_DICA).clicked();
        });
    });
    ui.add_space(space::S4);
    let Some(env) = env_of(ed) else { ui.horizontal(|ui| { ui.spinner(); ui.label(muted(tx::AMBIENTE_CHECANDO)); }); return again };
    egui::ScrollArea::vertical().id_salt("build-env").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = space::S2;
        for ch in env["checks"].as_array().into_iter().flatten().filter(|ch| ch["target"] == t || ch["target"] == "all") {
            let (ok, required) = (ch["ok"] == true, ch["required"] == true);
            let (glyph, ink) = if ok { (icons::CHECK_CIRCLE, c::SUCCESS) } else if required { (icons::X_CIRCLE, c::DANGER) } else { (icons::WARNING_CIRCLE, c::WARNING) };
            ui.horizontal(|ui| {
                ui.set_min_height(size::ROW);
                ui.spacing_mut().item_spacing.x = space::S8;
                ui.label(icon(glyph).color(ink));
                ui.label(RichText::new(crate::engine::cli(ch["label"].as_str().unwrap_or(""))).color(c::TEXT_PRIMARY));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let d = crate::engine::cli(ch["detail"].as_str().unwrap_or(""));
                    let detail = if !required && !ok { format!("{d} · {}", tx::AMBIENTE_OPCIONAL) } else { d.into_owned() };
                    ui.add(egui::Label::new(RichText::new(detail).font(mono()).color(c::TEXT_MUTED)).truncate());
                });
            });
            if !ok && let Some(fix) = ch["fix"].as_str().map(crate::engine::cli) {
                ui.horizontal(|ui| {
                    ui.add_space(size::ICON + space::S8);
                    ui.add(egui::Label::new(RichText::new(preencher(tx::CONSERTO, &[("conserto", &fix)])).size(text::SMALL).color(c::TEXT_SECONDARY)).wrap());
                });
                ui.add_space(space::S4);
            }
        }
    });
    again
}

/// Resultado do ultimo build (uma linha, com as acoes) e o registro, que rola sozinho. Com o Modo de
/// teste ligado e nada gerando, o registro mostra as mensagens do jogo no celular.
fn result_and_log(ui: &mut egui::Ui, ed: &Ed) {
    let phone_log = phone_on(ed) && ed.build.run.is_none();
    ui.horizontal(|ui| {
        ui.set_min_height(size::CONTROL_SM);
        if phone_log {
            section(ui, cel::TITULO.get());
            return;
        }
        let Some(d) = ed.build.last.as_ref().filter(|d| d.v["device"].is_null()) else { section(ui, tx::TITULO.get()); return };
        let v = &d.v;
        let name = TARGETS[d.target].1;
        if v["ok"] == true {
            let file = v["apk"].as_str().or(v["aab"].as_str()).or(v["app"].as_str()).or(v["archive"].as_str()).or(v["folder"].as_str()).unwrap_or("");
            // O AAB e os alvos de computador nao se instalam com um comando: o "next" e uma orientacao, mostrada como dica.
            let pc = desktop(TARGETS[d.target].0);
            let store = v["aab"].is_string() || pc;
            chip(ui, tx::CHIP_PRONTO.get(), Tone::Success);
            let r = ui.label(RichText::new(preencher(tx::RESULTADO, &[("alvo", &name), ("tamanho", &mb(v)), ("tempo", &time(d.secs))])).size(text::SMALL).color(c::TEXT_PRIMARY));
            if store && let Some(next) = v["next"].as_str() { r.on_hover_text(crate::engine::cli(next)); }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = space::S2;
                if let Some(next) = v["next"].as_str().filter(|_| !store) && ui.add(icon_button(icons::COPY, tx::COPIAR_INSTALAR.get()).size(Size::Sm)).on_hover_text(next).clicked() { ui.ctx().copy_text(next.into()); }
                if let Some(log) = v["log"].as_str() && ui.add(icon_button(icons::FILE_TEXT, tx::ABRIR_REGISTRO.get()).size(Size::Sm)).clicked() { open(log); }
                if ui.add(Button::new(tx::ABRIR_PASTA.get()).icon(icons::FOLDER_OPEN).variant(Variant::Ghost).size(Size::Sm)).clicked() { reveal(file); }
                // O app de Mac roda neste computador: abre direto.
                if cfg!(target_os = "macos") && let Some(app) = v["app"].as_str().filter(|_| pc) && ui.add(Button::new(tx::ABRIR_JOGO.get()).icon(icons::PLAY).size(Size::Sm)).clicked() { open(app); }
            });
        } else {
            chip(ui, tx::CHIP_FALHOU.get(), Tone::Danger);
            ui.label(RichText::new(preencher(tx::PAROU_NA_ETAPA, &[("alvo", &name), ("etapa", &stage_name(v["stage"].as_str().unwrap_or("")))])).size(text::SMALL).color(c::TEXT_PRIMARY));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(log) = v["log"].as_str() && ui.add(icon_button(icons::FILE_TEXT, tx::ABRIR_REGISTRO.get()).size(Size::Sm)).clicked() { open(log); }
            });
        }
    });
    // O que impediu o build, com o conserto, logo acima do registro.
    if !phone_log && let Some(v) = ed.build.last.as_ref().filter(|d| d.v["device"].is_null() && d.v["ok"] != true).map(|d| &d.v) {
        ui.add_space(space::S4);
        for i in v["issues"].as_array().into_iter().flatten() {
            let s = |k: &str| i[k].as_str().unwrap_or("");
            // Scene problems (with `code`) use the catalog; the rest are fixed CLI sentences.
            let (line, fix) = if let Some(code) = i["code"].as_str() { crate::engine::problema_de(code, s("object"), s("message"), s("fix")) } else {
                let what = i["label"].as_str().or(i["field"].as_str()).or(i["object"].as_str()).unwrap_or("");
                let msg = i["detail"].as_str().or(i["message"].as_str()).unwrap_or("");
                (format!("{}: {}", crate::engine::cli(what), crate::engine::cli(msg)), crate::engine::cli(s("fix")).into_owned())
            };
            ui.add(egui::Label::new(RichText::new(line).size(text::SMALL).color(c::DANGER)).wrap());
            if !fix.is_empty() { ui.add(egui::Label::new(muted(preencher(tx::CONSERTO, &[("conserto", &fix)]))).wrap()); }
        }
        if let Some(e) = v["error"].as_str() { ui.label(RichText::new(crate::engine::cli(e.lines().next().unwrap_or(""))).size(text::SMALL).color(c::DANGER)); }
    }
    ui.add_space(space::S6);
    // 2.0: area preenchida, sem contorno.
    let frame = egui::Frame::new().fill(c::BG_INPUT).corner_radius(radius::SM).inner_margin(space::S8);
    frame.show(ui, |ui| {
        egui::ScrollArea::both().id_salt(if phone_log { "build-log-celular" } else { "build-log" }).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = space::S2;
            let line = |ui: &mut egui::Ui, l: &str, ink| { ui.add(egui::Label::new(RichText::new(l).font(mono()).color(ink)).extend()); };
            if phone_log {
                let lines: Vec<&(Level, String)> = ed.log.iter().filter(|(_, m)| m.starts_with("[phone]")).collect();
                if lines.is_empty() { ui.label(muted(cel::VER_DICA)); }
                for (l, m) in lines {
                    line(ui, m, match l { Level::Error => c::DANGER, Level::Warn => c::WARNING, _ => c::TEXT_SECONDARY });
                }
                return;
            }
            if ed.build.lines.is_empty() { ui.label(muted(tx::REGISTRO_VAZIO)); }
            for l in &ed.build.lines {
                let low = l.to_lowercase();
                // Sem quebra de linha: o log rola na horizontal, e linhas longas nao saem com letras espacadas.
                line(ui, l, if low.starts_with("error") || low.contains("falhou") || low.contains("failed") { c::DANGER } else if low.starts_with("warning") || low.starts_with("aviso") { c::WARNING } else { c::TEXT_SECONDARY });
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
        assert_eq!(env_target("android_release"), "android");
        let mut ed = Ed::default();
        see_on_phone(&mut ed);
        assert!(ed.build.run.is_none(), "sem projeto aberto nao roda nada");
        assert_eq!(TARGETS.iter().map(|t| t.0).collect::<Vec<_>>(), ["android", "android_release", "ios_simulator", "mac", "windows", "linux", "web"]);
        assert_eq!((doctor_of("mac"), doctor_of("android_release"), doctor_of("web")), ("", "", "web"));
        assert!(desktop("linux") && !desktop("ios_simulator"));
    }

    /// `FORJA_FOTOS=pasta cargo test -p forja_editor fotos_do_build` grava o painel gerando, o AAB
    /// barrado pela chave e o item da barra de status, para conferir o visual sem abrir a janela.
    #[test]
    fn fotos_do_build() {
        use crate::ds::photo::{foto, gravar, pasta};
        let Some(dir) = pasta() else { return };
        let mut ed = Ed::default();
        ed.build.env.insert(String::new(), json!({"ready": {"android": true}, "checks": [
            {"id": "rust", "target": "all", "label": "Rust", "required": true, "ok": true, "detail": "rustc 1.100.1"},
            {"id": "android_ndk", "target": "android", "label": "Android NDK", "required": true, "ok": true, "detail": "28.2"},
            {"id": "adb", "target": "android", "label": "adb", "required": false, "ok": false, "detail": "nenhum aparelho", "fix": "ligue a depuracao USB"}]}));
        ed.build.lines = ["> Task :app:compileReleaseKotlin", "warning: campo nao usado", "> Task :app:bundleRelease"].map(String::from).into();
        let (_keep, rx) = channel();
        ed.build.run = Some(Run { target: 1, phone: false, label: "Montando o AAB assinado para a Play (Gradle)".into(), stage: "gradle".into(), progress: 0.42, started: Instant::now(), rx: rx.into() });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-gerando.png"));
        gravar(&foto(260.0, 24.0, 4, |ui| { status_item(ui, &mut ed); }), &dir.join("build-status.png"));
        ed.build.run = None;
        ed.build.target = 1;
        ed.build.last = Some(Done { target: 1, secs: 3, v: json!({"ok": false, "stage": "environment", "issues": [
            {"label": "Senha da chave", "detail": "nao achada no Chaves do macOS", "fix": "security add-generic-password -s forja-android -a com.forja.meujogo -w"}]}) });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-aab-sem-chave.png"));
        ed.build.last = Some(Done { target: 1, secs: 110, v: json!({"ok": true, "aab": "/tmp/app-release.aab", "bytes": 29_642_463, "next": "Envie o .aab na Play Console (teste interno). O Forja nao publica sozinho."}) });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-aab-pronto.png"));
        // Computador (U10): o app de Mac pronto e o Windows esperando as ferramentas.
        ed.build.target = 3;
        ed.build.env.get_mut("").unwrap()["ready"]["mac"] = json!(true);
        ed.build.last = Some(Done { target: 3, secs: 95, v: json!({"ok": true, "app": "/tmp/.forja/mac/Meu Jogo.app", "bytes": 48_100_000, "archs": ["arm64"], "next": "Open it with a double click."}) });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-mac-pronto.png"));
        ed.build.target = 4;
        ed.build.env.insert("windows".into(), json!({"ready": {"windows": false}, "checks": [
            {"id": "rust", "target": "all", "label": "Rust", "required": true, "ok": true, "detail": "rustc 1.100.1"},
            {"id": "zig", "target": "windows", "label": "zig (linker)", "required": true, "ok": false, "detail": "not installed", "fix": "brew install zig"}]}));
        ed.build.last = None;
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-windows-falta.png"));
        // Modo de teste: procurando (primeira vez, gerando o app de teste), ligado e parado com a oferta de fechar.
        ed.build.target = 0;
        ed.build.last = None;
        let (_keep2, rx2) = channel();
        ed.build.run = Some(Run { target: 0, phone: true, label: "Preparando o app de teste (so na primeira vez ou quando o motor muda)".into(), stage: "compile".into(), progress: 0.3, started: Instant::now(), rx: rx2.into() });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-celular-procurando.png"));
        ed.build.run = None;
        ed.build.phone.on = true;
        ed.say(Level::Info, "[phone] [script] moeda pegou: 3");
        ed.say(Level::Warn, "[phone] textura nao achada: sprites/fundo.png");
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-celular-ligado.png"));
        ed.build.phone.on = false;
        ed.build.phone.offer_close = true;
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-celular-parado.png"));
    }
}
