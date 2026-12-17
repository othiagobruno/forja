//! Painel Build (aba do painel de baixo): escolher o alvo, gerar o app com progresso e log ao vivo,
//! conferir as ferramentas do computador (`forja doctor`) e abrir o resultado.
//! O trabalho pesado roda no `forja build --stream`, fora da janela; aqui so chegam os eventos.
use crate::{app::cli, doc::*, ds::{fields::{mono, section}, icons::{self, icon}, textos::{barra, build as tx, celular as cel, plural, preencher, status as st}, tokens::{color as c, radius, size, space, text}, widgets::{Button, Segmented, Tone, chip}}};
use bevy_egui::egui::{self, Align, Layout, RichText};
use serde_json::{Value, json};
use std::{collections::VecDeque, io::{BufRead, BufReader}, process::{Command, Stdio}, sync::{Mutex, mpsc::{Receiver, channel}}, time::Instant};

/// Alvos: (nome na CLI, nome na tela). O AAB e o pacote da Play, assinado com a chave de envio
/// registrada em `forja signing`; o Forja nao envia nada a loja.
pub const TARGETS: [(&str, &str); 3] = [("android", tx::ALVO_ANDROID), ("android_release", barra::GERAR_APP_ANDROID_LOJA), ("ios_simulator", tx::ALVO_IOS)];
/// Alvo do `forja doctor` para cada alvo de build (o AAB usa as ferramentas do Android).
fn env_target(t: &str) -> &str { if t == "android_release" { "android" } else { t } }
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
/// `phone`: "Ver no celular" (gera, instala no emulador ou simulador e liga ao editor), em vez de so gerar.
pub struct Run { pub target: usize, pub phone: bool, pub label: String, pub progress: f32, started: Instant, rx: Mutex<Receiver<Value>> }
pub struct Done { pub target: usize, pub v: Value, pub secs: u64 }

/// Alvo e progresso do build em andamento. Curto de proposito: a etapa inteira
/// ("Compilando o jogo para Android (a primeira vez...)") nao cabe numa barra.
pub fn status(ed: &Ed) -> Option<(String, f32)> { ed.build.run.as_ref().map(|r| ((if r.phone { cel::VER } else { TARGETS[r.target].1 }).to_string(), r.progress)) }

/// Item da barra de status (BRASA_2 §2.4): "APK de Android · 42%" com uma barra fina do acento.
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
pub fn start(ed: &mut Ed, target: usize) { launch(ed, target, false); }

/// "Ver no celular" no alvo escolhido (o AAB da loja vira o APK de teste): gera o app de teste,
/// instala no emulador Android ou no simulador de iPhone e liga ao editor. Dai em diante a cena e
/// os scripts mudam no celular ao vivo. Para a toolbar chamar tambem.
pub fn see_on_phone(ed: &mut Ed, target: usize) { launch(ed, if TARGETS[target].0 == "android_release" { 0 } else { target }, true); }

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
    b.run = Some(Run { target, phone, label: if phone { cel::TITULO.into() } else { preencher(tx::GERANDO, &[("alvo", &name)]) }, progress: 0.0, started: Instant::now(),
        rx: spawn(vec!["-p".into(), root.display().to_string(), (if phone { "device" } else { "build" }).into(), t.into(), "--stream".into()]).into() });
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
        let opts = [(icons::ANDROID_LOGO, TARGETS[0].1, ""), (icons::ANDROID_LOGO, TARGETS[1].1, ""), (icons::APPLE_LOGO, TARGETS[2].1, "")];
        let mut t = ed.build.target;
        ui.add_enabled_ui(!running, |ui| ui.add(Segmented::new(&mut t, &opts)));
        ed.build.target = t;
        if ui.add(Button::primary(tx::GERAR).icon(icons::HAMMER).enabled(!running && ed.doc.is_some())).clicked() { start(ed, t); }
        if ui.add(Button::new(cel::VER).icon(icons::DEVICE_MOBILE).enabled(!running && ed.doc.is_some())).on_hover_text(cel::VER_DICA).clicked() { see_on_phone(ed, t); }
        if let Some(r) = &ed.build.run {
            thin_bar(ui, r.progress, 180.0);
            ui.label(RichText::new(format!("{}%", (r.progress * 100.0).round() as u32)).font(mono()).color(c::TEXT_PRIMARY));
            ui.label(RichText::new(&r.label).size(text::SMALL).color(c::TEXT_SECONDARY));
            ui.label(RichText::new(time(r.started.elapsed().as_secs())).font(mono()).color(c::TEXT_MUTED));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let busy = ed.build.env_rx.is_some();
            if ui.add(Button::new(if busy { tx::AMBIENTE_CHECANDO } else { tx::AMBIENTE_CONFERIR_DE_NOVO }).icon(icons::ARROW_CLOCKWISE).enabled(!busy)).on_hover_text(tx::AMBIENTE_CONFERIR_DICA).clicked() { check_env(ed); }
        });
    });
    ui.add_space(space::S8);
    // As colunas do egui justificam o texto (letras espacadas nas linhas que quebram): cada coluna
    // volta ao layout normal, alinhado a esquerda.
    ui.columns(2, |cols| {
        cols[0].with_layout(Layout::top_down(Align::Min), |ui| environment(ui, ed));
        let again = cols[1].with_layout(Layout::top_down(Align::Min), |ui| result_and_log(ui, ed)).inner;
        if let Some(t) = again { see_on_phone(ed, t); }
    });
}

/// Lista de checagem do alvo escolhido: o que falta vem com o conserto.
fn environment(ui: &mut egui::Ui, ed: &Ed) {
    let (t, name) = TARGETS[ed.build.target];
    let t = env_target(t);
    let Some(env) = &ed.build.env else { ui.horizontal(|ui| { ui.spinner(); ui.label(muted(tx::AMBIENTE_CHECANDO)); }); return };
    ui.horizontal(|ui| {
        section(ui, &format!("{}: {name}", tx::AMBIENTE_TITULO));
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
/// Devolve o alvo quando a pessoa pede para reiniciar no celular.
fn result_and_log(ui: &mut egui::Ui, ed: &Ed) -> Option<usize> {
    let mut again = None;
    if let Some(d) = &ed.build.last {
        let v = &d.v;
        let name = TARGETS[d.target].1;
        if v["ok"] == true && let Some(dev) = v["device"].as_str() {
            ui.horizontal(|ui| {
                chip(ui, tx::CHIP_PRONTO, Tone::Success);
                ui.label(RichText::new(preencher(cel::CONECTADO, &[("aparelho", &dev)])).size(text::SMALL).color(c::TEXT_PRIMARY));
                if ui.add(Button::new(cel::REINICIAR).icon(icons::ARROW_CLOCKWISE)).clicked() { again = Some(d.target); }
            });
            if let Some(next) = v["next"].as_str() { ui.label(muted(next)); }
            // Ex.: sem o app Simulator, o iPhone roda sem janela. Nao e erro: so avisa.
            if let Some(w) = v["warning"].as_str() { ui.horizontal_top(|ui| { ui.label(icon(icons::WARNING_CIRCLE).color(c::WARNING)); ui.add(egui::Label::new(RichText::new(w).size(text::SMALL).color(c::TEXT_SECONDARY)).wrap()); }); }
        } else if v["ok"] == true {
            let file = v["apk"].as_str().or(v["aab"].as_str()).or(v["app"].as_str()).unwrap_or("");
            // O AAB nao se instala com um comando: o "next" e uma orientacao, mostrada como texto.
            let store = v["aab"].is_string();
            ui.horizontal(|ui| {
                chip(ui, tx::CHIP_PRONTO, Tone::Success);
                ui.label(RichText::new(preencher(tx::RESULTADO, &[("alvo", &name), ("tamanho", &mb(v)), ("tempo", &time(d.secs))])).size(text::SMALL).color(c::TEXT_PRIMARY));
            });
            ui.horizontal(|ui| {
                if ui.add(Button::new(tx::ABRIR_PASTA).icon(icons::FOLDER_OPEN)).clicked() { reveal(file); }
                if let Some(log) = v["log"].as_str() && ui.add(Button::new(tx::ABRIR_REGISTRO).icon(icons::FILE_TEXT)).clicked() { open(log); }
                if let Some(next) = v["next"].as_str().filter(|_| !store) && ui.add(Button::new(tx::COPIAR_INSTALAR).icon(icons::COPY)).on_hover_text(next).clicked() { ui.ctx().copy_text(next.into()); }
            });
            if store && let Some(next) = v["next"].as_str() { ui.label(muted(next)); }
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
    // 2.0: area preenchida, sem contorno.
    let frame = egui::Frame::new().fill(c::BG_INPUT).corner_radius(radius::SM).inner_margin(space::S8);
    frame.show(ui, |ui| {
        egui::ScrollArea::both().id_salt("build-log").auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            if ed.build.lines.is_empty() { ui.label(muted(tx::REGISTRO_VAZIO)); }
            for l in &ed.build.lines {
                let low = l.to_lowercase();
                let ink = if low.starts_with("error") || low.contains("falhou") { c::DANGER } else if low.starts_with("warning") || low.starts_with("aviso") { c::WARNING } else { c::TEXT_SECONDARY };
                // Sem quebra de linha: o log rola na horizontal, e linhas longas nao saem com letras espacadas.
                ui.add(egui::Label::new(RichText::new(l).font(mono()).color(ink)).extend());
            }
        });
    });
    again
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
        // "Ver no celular" com o AAB escolhido usa o APK de teste.
        let mut ed = Ed::default();
        see_on_phone(&mut ed, 1);
        assert!(ed.build.run.is_none(), "sem projeto aberto nao roda nada");
        assert_eq!(TARGETS.iter().map(|t| t.0).collect::<Vec<_>>(), ["android", "android_release", "ios_simulator"]);
    }

    /// `FORJA_FOTOS=pasta cargo test -p forja_editor fotos_do_build` grava o painel gerando, o AAB
    /// barrado pela chave e o item da barra de status, para conferir o visual sem abrir a janela.
    #[test]
    fn fotos_do_build() {
        use crate::ds::foto::{foto, gravar, pasta};
        let Some(dir) = pasta() else { return };
        let mut ed = Ed::default();
        ed.build.env = Some(json!({"ready": {"android": true}, "checks": [
            {"id": "rust", "target": "all", "label": "Rust", "required": true, "ok": true, "detail": "rustc 1.100.1"},
            {"id": "android_ndk", "target": "android", "label": "Android NDK", "required": true, "ok": true, "detail": "28.2"},
            {"id": "adb", "target": "android", "label": "adb", "required": false, "ok": false, "detail": "nenhum aparelho", "fix": "ligue a depuracao USB"}]}));
        ed.build.lines = ["> Task :app:compileReleaseKotlin", "warning: campo nao usado", "> Task :app:bundleRelease"].map(String::from).into();
        let (_keep, rx) = channel();
        ed.build.run = Some(Run { target: 1, phone: false, label: "Montando o AAB assinado para a Play (Gradle)".into(), progress: 0.42, started: Instant::now(), rx: rx.into() });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-gerando.png"));
        gravar(&foto(260.0, 24.0, 4, |ui| { status_item(ui, &mut ed); }), &dir.join("build-status.png"));
        ed.build.run = None;
        ed.build.target = 1;
        ed.build.last = Some(Done { target: 1, secs: 3, v: json!({"ok": false, "stage": "environment", "issues": [
            {"label": "Senha da chave", "detail": "nao achada no Chaves do macOS", "fix": "security add-generic-password -s forja-android -a com.forja.ilha -w"}]}) });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-aab-sem-chave.png"));
        ed.build.last = Some(Done { target: 1, secs: 110, v: json!({"ok": true, "aab": "/tmp/app-release.aab", "bytes": 29_642_463, "next": "Envie o .aab na Play Console (teste interno). O Forja nao publica sozinho."}) });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-aab-pronto.png"));
        ed.build.target = 2;
        ed.build.last = Some(Done { target: 2, secs: 70, v: json!({"ok": true, "device": "iPhone Duo", "port": 54958, "next": "Mude algo no editor: a cena e os scripts mudam no celular na hora.",
            "warning": "Para ver o iPhone na tela, instale o Simulator no Xcode (Settings > Components). O jogo ja esta rodando no simulador, sem janela."}) });
        gravar(&foto(900.0, 260.0, 4, |ui| { egui::Frame::new().inner_margin(8).show(ui, |ui| show(ui, &mut ed)); }), &dir.join("build-celular.png"));
    }
}
