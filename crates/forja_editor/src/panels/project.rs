//! Configuracoes do projeto (pedido do usuario, 17/12: "um painel para configurar Firebase, Analytics,
//! AdMob, Crashlytics, compras, as chaves de assinatura do Android e da Apple... tudo"). Janela grande
//! com navegacao a esquerda, como os Ajustes do macOS:
//! ```text
//! PROJETO   Geral · Android · iPhone
//! LOJAS     Assinatura
//! SERVICOS  Firebase · Anuncios · Compras · Notificacoes · Login   (ponto: pronto, modo teste, falta)
//! ```
//! - Geral, Android e iPhone editam o forja.json (conferido por `forja_core::project` enquanto a pessoa
//!   digita; nada e gravado com problema);
//! - Servicos editam o bloco `services` do forja.json (formato em docs/MOBILE_SERVICES.md §5);
//! - Assinatura fica fora do projeto: o `forja signing` guarda caminhos em ~/.forja/signing e a senha
//!   nas Chaves do macOS. O editor nunca guarda senha.
use crate::{doc::*, ds::{controls::Select, dialog::{Dialog, Note, field, footer, group, page_title, pair, switch_row}, fields::{TextField, mono, section}, fonts::icons_family, icons, texts::{comum, opcao, proj as tx, servicos as sv, toast}, tokens::{color as c, radius, size, space, text}, widgets::{Button, Segmented, Size, Variant, icon_button}}};
use bevy_egui::egui::{self, RichText};
use egui_phosphor::regular as ph;
use forja_core::{Orientation, Project, native::Device, project::{self, Issue}};
use serde_json::{Map, Value, json};
use std::{path::{Path, PathBuf}, sync::{Mutex, mpsc::{Receiver, channel}}};

/// Paginas da janela.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Page { #[default] General, Android, Ios, Signing, Firebase, Ads, Store, Push, Login }
/// Estado de cada pagina na navegacao.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mark { Ready, Test, Missing, Off }

/// Para onde vai o arquivo escolhido no seletor.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Target { Icon, Keystore, FirebaseAndroid, FirebaseIos, AppleKey }

/// Estado do dialogo: rascunho do forja.json, do bloco `services` e da assinatura, e os problemas.
#[derive(Default)]
pub struct Form {
    pub open: bool,
    pub page: Page,
    draft: Option<Project>,
    /// Bloco `services` do forja.json (JSON livre: o formato e do forja_core)
    services: Value,
    services_saved: Value,
    issues: Vec<Issue>,
    /// Rascunho da ultima conferencia, para so conferir de novo quando algo muda
    checked: String,
    pick: Option<(Target, Mutex<Receiver<PathBuf>>)>,
    error: Option<String>,
    /// Resposta do `forja signing` (o que ja esta guardado e o que falta) e o pedido em andamento
    signing: Option<Value>,
    signing_rx: Option<Mutex<Receiver<Value>>>,
    keystore: String,
    alias: String,
    password: String,
    apple: [String; 4],
}

/// Abre o dialogo com a configuracao atual do projeto.
pub fn open(ed: &mut Ed) { open_at(ed, Page::General); }
/// Abre direto numa pagina (o menu Gerar app abre na Assinatura, por exemplo).
pub fn open_at(ed: &mut Ed, page: Page) {
    let Some(d) = &ed.doc else { return };
    // O bloco `services` vem do arquivo: o forja.json pode ter campos que este editor ainda nao conhece.
    let services = std::fs::read(d.root.join("forja.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).map(|v| v["services"].clone()).filter(|v| v.is_object()).unwrap_or_else(|| json!({}));
    let rx = super::build::spawn(vec!["-p".into(), d.root.display().to_string(), "signing".into()]);
    ed.project = Form { open: true, page, draft: Some(d.project.clone()), services_saved: services.clone(), services, signing_rx: Some(rx.into()), ..Default::default() };
}

/// Para as fotos: servicos ja preenchidos.
#[cfg(test)]
pub fn set_services(ed: &mut Ed, v: Value) { ed.project.services = v; }

/// O arquivo escolhido fica dentro do projeto: se veio de fora, e copiado para `pasta`.
fn inside(root: &Path, file: &Path, pasta: &str) -> Result<String, String> {
    if let Ok(rel) = file.strip_prefix(root) { return Ok(rel.to_string_lossy().replace('\\', "/")); }
    let name = file.file_name().ok_or("arquivo sem nome")?.to_string_lossy().to_string();
    std::fs::create_dir_all(root.join(pasta)).map_err(|e| e.to_string())?;
    std::fs::copy(file, root.join(pasta).join(&name)).map_err(|e| e.to_string())?;
    Ok(format!("{pasta}/{name}"))
}

/// Campos que mudaram, no formato do `project::update`; `icon: null` tira o icone.
fn patch(draft: &Project) -> Map<String, Value> {
    let mut m = serde_json::to_value(draft).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default();
    if draft.icon.is_none() { m.insert("icon".into(), Value::Null); }
    m
}

// ---- leitura e escrita no bloco `services` por caminho ("/admob/units/banner/android") ----
fn get_str(v: &Value, path: &str) -> String { v.pointer(path).and_then(Value::as_str).unwrap_or("").to_string() }
fn get_bool(v: &Value, path: &str) -> bool { v.pointer(path).and_then(Value::as_bool).unwrap_or(false) }
/// Grava no caminho, criando os objetos do meio. Texto vazio ou `false` tira a chave (o forja.json fica curto).
fn set(v: &mut Value, path: &str, x: Value) {
    let keys: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let mut cur = v;
    for k in &keys[..keys.len() - 1] {
        if !cur.is_object() { *cur = json!({}); }
        cur = cur.as_object_mut().unwrap().entry(k.to_string()).or_insert_with(|| json!({}));
    }
    if !cur.is_object() { *cur = json!({}); }
    let o = cur.as_object_mut().unwrap();
    let last = keys[keys.len() - 1].to_string();
    if x.is_null() || x == json!("") || x == json!(false) { o.remove(&last); } else { o.insert(last, x); }
}
/// Tira objetos vazios que sobraram (`"admob": {}`).
fn prune(v: &mut Value) {
    if let Some(o) = v.as_object_mut() {
        for x in o.values_mut() { prune(x); }
        o.retain(|_, x| !(x.is_object() && x.as_object().unwrap().is_empty()));
    }
}

/// Pagina onde fica o campo de um problema (`services.admob.units.banner` -> Anuncios).
fn page_of(field_: &str) -> Page {
    let f = field_.strip_prefix("services.").unwrap_or(field_);
    if f.starts_with("firebase") || f.starts_with("remote_defaults") { Page::Firebase }
    else if f.starts_with("admob") { Page::Ads }
    else if f.starts_with("store") { Page::Store }
    else if f.starts_with("push") { Page::Push }
    else if f.starts_with("login") { Page::Login }
    else if f.starts_with("android") { Page::Android }
    else if f.starts_with("ios") { Page::Ios }
    else { Page::General }
}

/// Estado de cada pagina, para o ponto da navegacao.
pub fn mark(page: Page, s: &Value, signing: Option<&Value>, issues: &[Issue]) -> Option<Mark> {
    let has = |p: &str| !get_str(s, p).is_empty();
    if page != Page::Signing && issues.iter().any(|i| page_of(i.field) == page) { return Some(Mark::Missing); }
    Some(match page {
        Page::General | Page::Android | Page::Ios => return None,
        Page::Signing => match signing { Some(v) if v["ok"] == true => Mark::Ready, Some(_) => Mark::Missing, None => return None },
        Page::Firebase => if has("/firebase/android") || has("/firebase/ios") { Mark::Ready } else { Mark::Test },
        Page::Ads => match (has("/admob/android_app_id"), has("/admob/ios_app_id")) { (false, false) => Mark::Test, _ => Mark::Ready },
        Page::Store => if s.pointer("/store/products").and_then(Value::as_array).is_some_and(|a| !a.is_empty()) { Mark::Ready } else { Mark::Test },
        Page::Push => if get_bool(s, "/push/local") || get_bool(s, "/push/remote") { Mark::Ready } else { Mark::Off },
        Page::Login => if has("/login/google_web_client_id") || get_bool(s, "/login/apple") { Mark::Ready } else { Mark::Off },
    })
}

const NAV: [(Option<crate::ds::texts::Txt>, Page, &str, crate::ds::texts::Txt); 9] = [
    (Some(tx::NAV_GRUPO_PROJETO), Page::General, ph::SLIDERS_HORIZONTAL, tx::NAV_GERAL),
    (None, Page::Android, ph::ANDROID_LOGO, tx::NAV_ANDROID),
    (None, Page::Ios, ph::APPLE_LOGO, tx::NAV_IPHONE),
    (Some(tx::NAV_GRUPO_LOJAS), Page::Signing, ph::SEAL_CHECK, tx::NAV_ASSINATURA),
    (Some(tx::NAV_GRUPO_SERVICOS), Page::Firebase, ph::FIRE, tx::NAV_FIREBASE),
    (None, Page::Ads, ph::MEGAPHONE, tx::NAV_ANUNCIOS),
    (None, Page::Store, ph::SHOPPING_CART, tx::NAV_COMPRAS),
    (None, Page::Push, ph::BELL, tx::NAV_NOTIFICACOES),
    (None, Page::Login, ph::USER_CIRCLE, tx::NAV_LOGIN),
];

/// Item da navegacao: icone, nome e o ponto de estado a direita.
fn nav_item(ui: &mut egui::Ui, glyph: &str, name: &str, on: bool, mark: Option<Mark>) -> bool {
    let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::click());
    let p = ui.painter();
    if on { p.rect_filled(rect, radius::SM, c::BG_SELECTED); } else if r.hovered() { p.rect_filled(rect, radius::SM, c::BG_HOVER); }
    let ink = if on { c::ON_SELECTED } else { c::TEXT_SECONDARY };
    p.text(egui::pos2(rect.left() + space::S8 + 7.0, rect.center().y), egui::Align2::CENTER_CENTER, glyph, egui::FontId::new(size::ICON, icons_family()), if on { c::ON_SELECTED } else { c::ICON });
    p.text(egui::pos2(rect.left() + space::S8 + 14.0 + space::S8, rect.center().y), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(text::BODY), if on { ink } else if r.hovered() { c::TEXT_PRIMARY } else { ink });
    let dot = match mark { Some(Mark::Ready) => Some(c::SUCCESS), Some(Mark::Missing) => Some(c::WARNING), Some(Mark::Test) => Some(c::TEXT_MUTED), _ => None };
    if let Some(d) = dot { p.circle_filled(egui::pos2(rect.right() - space::S12, rect.center().y), 3.5, if on { c::ON_SELECTED } else { d }); }
    let tip = match mark { Some(Mark::Ready) => sv::ESTADO_PRONTO.get(), Some(Mark::Missing) => sv::ESTADO_FALTA.get(), Some(Mark::Test) => sv::ESTADO_TESTE.get(), Some(Mark::Off) => sv::ESTADO_DESLIGADO.get(), None => "" };
    let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
    r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Seletor de arquivo sem travar a janela: o resultado chega em `Form::pick`.
fn ask_file(f: &mut Form, target: Target, title: &str, filter: (&str, &[&str]), dir: &Path) {
    if f.pick.is_some() { return; }
    let (tx_, rx) = channel();
    let (title, name, exts, dir) = (title.to_string(), filter.0.to_string(), filter.1.iter().map(|e| e.to_string()).collect::<Vec<_>>(), dir.to_path_buf());
    crate::app::on_main(move || {
        let d = rfd::AsyncFileDialog::new().set_title(&title).add_filter(&name, &exts).set_directory(&dir).pick_file();
        bevy::tasks::IoTaskPool::get().spawn(async move { if let Some(h) = d.await { let _ = tx_.send(h.path().to_path_buf()); } crate::doc::wake(); }).detach();
    });
    f.pick = Some((target, rx.into()));
}

/// Campo de arquivo: caminho em mono (ou o que falta) e o botao de escolher.
fn file_row(ui: &mut egui::Ui, path: &str, empty: &str) -> bool {
    let mut pick = false;
    egui::Frame::new().fill(c::BG_INPUT).corner_radius(radius::SM).inner_margin(egui::Margin { left: space::S8 as i8, right: space::S2 as i8, top: space::S2 as i8, bottom: space::S2 as i8 }).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.set_min_height(size::CONTROL_MD - 4.0);
            ui.spacing_mut().item_spacing.x = space::S8;
            ui.label(RichText::new(ph::FILE).family(icons_family()).color(c::ICON));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                pick = ui.add(Button::new(if path.is_empty() { comum::ESCOLHER_ARQUIVO.get() } else { comum::TROCAR.get() }).variant(Variant::Ghost).size(Size::Sm)).clicked();
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if path.is_empty() { ui.label(RichText::new(empty).color(c::TEXT_MUTED)); } else { ui.add(egui::Label::new(RichText::new(path).font(mono()).color(c::TEXT_PRIMARY)).truncate()); }
                });
            });
        });
    });
    pick
}

/// Campo de texto ligado a um caminho do bloco `services`.
fn svc_text(ui: &mut egui::Ui, s: &mut Value, path: &str, label: &str, hint: &str, note: Note) {
    let mut v = get_str(s, path);
    if field(ui, label, note, |ui| ui.add(TextField::new(&mut v).hint(hint)).changed()) { set(s, path, json!(v.trim())); }
}
fn svc_switch(ui: &mut egui::Ui, s: &mut Value, path: &str, title: &str, help: Option<&str>) {
    let mut on = get_bool(s, path);
    if switch_row(ui, title, help, &mut on) { set(s, path, json!(on)); }
}

/// Erro solto (de uma lista ou de uma chave), em vermelho com o icone.
fn error_line(ui: &mut egui::Ui, t_: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = space::S4;
        ui.label(RichText::new(icons::WARNING_CIRCLE).family(icons_family()).color(c::DANGER));
        ui.label(RichText::new(t_).size(text::SMALL).color(c::DANGER));
    });
    ui.add_space(space::S12);
}

/// Aviso de modo teste no topo de um servico (o jogo funciona sem configurar nada).
fn test_note(ui: &mut egui::Ui, t_: &str) {
    egui::Frame::new().fill(c::BG_INPUT).corner_radius(radius::SM).inner_margin(space::S12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = space::S8;
            ui.label(RichText::new(ph::INFO).family(icons_family()).color(c::INFO));
            ui.label(RichText::new(t_).size(text::SMALL).color(c::TEXT_SECONDARY));
        });
    });
    ui.add_space(space::S20);
}

pub fn show(ctx: &egui::Context, ed: &mut Ed) {
    if !ed.project.open { return; }
    let Some((root, scenes, saved)) = ed.doc.as_ref().map(|d| (d.root.clone(), d.scenes.clone(), d.project.clone())) else { ed.project.open = false; return };
    let f = &mut ed.project;
    if f.draft.is_none() { f.open = false; return; }
    // Respostas que chegaram: arquivo escolhido e o estado da assinatura.
    let picked = f.pick.as_ref().and_then(|(t_, rx)| rx.lock().unwrap().try_recv().ok().map(|p| (*t_, p)));
    if let Some((target, file)) = picked {
        f.pick = None;
        let draft = f.draft.as_mut().unwrap();
        match target {
            Target::Icon => match inside(&root, &file, "images") { Ok(rel) => draft.icon = Some(rel), Err(e) => f.error = Some(e) },
            Target::FirebaseAndroid => match inside(&root, &file, "config") { Ok(rel) => set(&mut f.services, "/firebase/android", json!(rel)), Err(e) => f.error = Some(e) },
            Target::FirebaseIos => match inside(&root, &file, "config") { Ok(rel) => set(&mut f.services, "/firebase/ios", json!(rel)), Err(e) => f.error = Some(e) },
            // Chaves ficam fora do projeto: so o caminho.
            Target::Keystore => f.keystore = file.display().to_string(),
            Target::AppleKey => f.apple[1] = file.display().to_string(),
        }
    }
    let got = f.signing_rx.as_ref().and_then(|rx| rx.lock().unwrap().try_recv().ok());
    if let Some(v) = got {
        f.signing_rx = None;
        f.keystore = v["android"]["android_keystore"].as_str().unwrap_or("").to_string();
        f.alias = v["android"]["android_alias"].as_str().unwrap_or("").to_string();
        for (i, k) in ["team", "key", "issuer", "key_id"].iter().enumerate() { f.apple[i] = v["apple"][k].as_str().unwrap_or("").to_string(); }
        f.signing = Some(v);
    }
    if f.signing_rx.is_some() || f.pick.is_some() { ctx.request_repaint_after(std::time::Duration::from_millis(200)); }
    {
        let draft = f.draft.as_ref().unwrap();
        let key = format!("{}{}", serde_json::to_string(draft).unwrap_or_default(), f.services);
        if key != f.checked {
            let mut v = serde_json::to_value(draft).unwrap_or_default();
            v["services"] = f.services.clone();
            // Com o forja_core que ja conhece `services`, a conferencia cobre os servicos tambem.
            f.issues = match serde_json::from_value::<Project>(v) { Ok(p) => project::check(&root, &p), Err(_) => project::check(&root, draft) };
            f.checked = key;
        }
    }

    let mut save = false;
    let lead = super::welcome::short_path(&root);
    let signing_saved = f.signing.as_ref().map(|v| (v["android"]["android_keystore"].as_str().unwrap_or("").to_string(), v["android"]["android_alias"].as_str().unwrap_or("").to_string()));
    let apple_saved: [String; 4] = ["team", "key", "issuer", "key_id"].map(|k| f.signing.as_ref().and_then(|v| v["apple"][k].as_str()).unwrap_or("").to_string());
    let signing_changed = signing_saved.as_ref().is_some_and(|(k, a)| *k != f.keystore || *a != f.alias) || !f.password.is_empty() || (f.signing.is_some() && apple_saved != f.apple);
    let changed = serde_json::to_value(f.draft.as_ref().unwrap()).ok() != serde_json::to_value(&saved).ok() || f.services != f.services_saved || signing_changed;
    let shown = Dialog::new("forja_config_projeto", tx::TITULO.get()).glyph(icons::GEAR).lead(&lead).width(860.0).show(ctx, |ui| {
        let h = (ctx.content_rect().height() - 260.0).clamp(320.0, 560.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // Navegacao
            ui.allocate_ui_with_layout(egui::vec2(200.0, h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(200.0);
                ui.set_min_height(h);
                ui.spacing_mut().item_spacing.y = space::S2;
                for (i, (grp, page, glyph, name)) in NAV.iter().enumerate() {
                    if let Some(g) = grp {
                        if i > 0 { ui.add_space(space::S12); }
                        ui.horizontal(|ui| { ui.add_space(space::S8); section(ui, g); });
                        ui.add_space(space::S4);
                    }
                    if nav_item(ui, glyph, name, f.page == *page, mark(*page, &f.services, f.signing.as_ref(), &f.issues)) { f.page = *page; }
                }
            });
            // Linha entre a navegacao e a pagina
            let (line, _) = ui.allocate_exact_size(egui::vec2(space::S20 * 2.0 + 1.0, h), egui::Sense::hover());
            ui.painter().vline(line.center().x, line.y_range(), egui::Stroke::new(1.0, c::BORDER_SUBTLE));
            // Pagina
            let w = ui.available_width();
            ui.allocate_ui_with_layout(egui::vec2(w, h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(w);
                egui::ScrollArea::vertical().id_salt(("cfg-pagina", f.page as u8)).max_height(h).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(w - space::S12);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    page(ui, f, &root, &scenes);
                });
            });
        });
        ui.add_space(space::S16);
        footer(ui, |ui| {
            save |= ui.add(Button::primary(comum::SALVAR.get()).enabled(changed && f.issues.is_empty())).clicked();
            if ui.add(Button::new(comum::CANCELAR.get()).variant(Variant::Ghost)).clicked() { f.open = false; }
            // Problema que nao e de um campo da pagina (o forja.json inteiro): aparece aqui, a esquerda.
            // Problema de outra pagina (ou do forja.json inteiro): aparece aqui, e o clique leva ate ele.
            let here = f.issues.iter().any(|i| page_of(i.field) == f.page && i.field != "forja.json");
            if let Some(i) = f.issues.iter().find(|i| i.field == "forja.json" || (!here && page_of(i.field) != f.page)).cloned() {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = space::S6;
                    ui.label(RichText::new(icons::WARNING_CIRCLE).family(icons_family()).color(c::DANGER));
                    let r = ui.add(egui::Label::new(RichText::new(sentence(&i)).size(text::SMALL).color(c::DANGER)).truncate().sense(egui::Sense::click()));
                    if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && i.field != "forja.json" { f.page = page_of(i.field); }
                });
            }
        });
    });
    if shown.close { f.open = false; }
    if save { save_all(ed, &root, signing_changed); }
}

/// Grava o forja.json (com `services`) e, se mudou, a assinatura pelo `forja signing`.
fn save_all(ed: &mut Ed, root: &Path, signing_changed: bool) {
    let f = &mut ed.project;
    let Some(draft) = f.draft.clone() else { return };
    let mut m = patch(&draft);
    let mut services = f.services.clone();
    prune(&mut services);
    if services != f.services_saved { m.insert("services".into(), if services.as_object().is_some_and(|o| o.is_empty()) { Value::Null } else { services.clone() }); }
    match project::update(root, &m) {
        Ok(p) => {
            if signing_changed {
                let mut args = vec!["-p".to_string(), root.display().to_string(), "signing".into()];
                if !f.keystore.is_empty() { args.extend(["--keystore".into(), f.keystore.clone()]); }
                if !f.alias.is_empty() { args.extend(["--alias".into(), f.alias.trim().to_string()]); }
                // Apple: os quatro campos vao sempre juntos (texto vazio apaga no `forja signing`).
                if f.signing.as_ref().is_some_and(|v| v.get("apple").is_some()) {
                    for (flag, v) in ["--apple-team", "--apple-key", "--apple-issuer", "--apple-key-id"].iter().zip(&f.apple) { args.extend([flag.to_string(), v.trim().to_string()]); }
                }
                // A senha vai pela entrada padrao (nunca nos argumentos) e o forja grava nas Chaves do macOS.
                let password = std::mem::take(&mut f.password);
                f.signing_rx = Some(signing_run(args, (!password.is_empty()).then_some(password)).into());
            }
            if let Some(d) = &mut ed.doc { d.project = p; }
            ed.project.open = false;
            super::viewport::orientation(ed);
            ed.say(Level::Ok, format!("{} · {}", tx::TITULO, toast::SALVO));
        }
        Err(issues) => ed.project.issues = issues,
    }
}

/// Roda o `forja signing` e devolve a resposta (JSON). Com senha, ela vai so pela entrada padrao
/// (`--password-stdin`): nao aparece em argumento de processo nem volta na resposta.
fn signing_run(mut args: Vec<String>, password: Option<String>) -> Receiver<Value> {
    use std::{io::Write, process::{Command, Stdio}};
    if password.is_some() { args.push("--password-stdin".into()); }
    let (tx_, rx) = channel();
    std::thread::spawn(move || {
        let child = Command::new(crate::app::cli()).args(&args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
        let Ok(mut child) = child else { let _ = tx_.send(json!({"ok": false, "error": comum::TENTAR_DE_NOVO})); return };
        if let (Some(mut i), Some(p)) = (child.stdin.take(), password) { let _ = i.write_all(p.as_bytes()); }
        let out = child.wait_with_output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        let v = out.lines().rev().find_map(|l| serde_json::from_str::<Value>(l).ok()).unwrap_or_else(|| json!({"ok": false}));
        let _ = tx_.send(v);
    });
    rx
}

/// Problema de um campo (o que esta errado e como resolver).
fn problem(issues: &[Issue], field_: &str) -> Option<String> { issues.iter().find(|i| i.field == field_).map(sentence) }
/// "o que esta errado. Como resolver" numa frase so, com ponto entre as partes.
fn sentence(i: &Issue) -> String {
    // Fixed CLI and engine sentences come in English; the catalog (`cli.*`) gives the Portuguese.
    let (m, fix) = (crate::engine::cli(i.message.trim()), crate::engine::cli(i.fix.trim()));
    let dot = if m.ends_with(['.', '!', '?', ':']) { "" } else { "." };
    format!("{m}{dot} {fix}")
}

fn page(ui: &mut egui::Ui, f: &mut Form, root: &Path, scenes: &[String]) {
    match f.page {
        Page::General => general(ui, f, root, scenes),
        Page::Android => android(ui, f),
        Page::Ios => ios(ui, f),
        Page::Signing => signing(ui, f, root),
        Page::Firebase => firebase(ui, f, root),
        Page::Ads => ads(ui, f),
        Page::Store => store(ui, f),
        Page::Push => {
            page_title(ui, sv::PUSH.get(), None);
            svc_switch(ui, &mut f.services, "/push/local", sv::PUSH_LOCAL.get(), None);
            let pr = problem(&f.issues, "services.push.remote").or(problem(&f.issues, "services.push"));
            svc_switch(ui, &mut f.services, "/push/remote", sv::PUSH_REMOTO.get(), None);
            if let Some(b) = pr { error_line(ui, &b); }
        }
        Page::Login => {
            page_title(ui, sv::LOGIN.get(), None);
            let issues = f.issues.clone();
            let pw = problem(&issues, "services.login.google_web_client_id").or(problem(&issues, "services.login"));
            svc_text(ui, &mut f.services, "/login/google_web_client_id", sv::LOGIN_GOOGLE_WEB.get(), "….apps.googleusercontent.com", Note::pick(pw.as_deref(), None));
            let pi = problem(&issues, "services.login.google_ios_client_id");
            svc_text(ui, &mut f.services, "/login/google_ios_client_id", sv::LOGIN_GOOGLE_IOS.get(), "….apps.googleusercontent.com", Note::pick(pi.as_deref(), None));
            svc_switch(ui, &mut f.services, "/login/apple", sv::LOGIN_APPLE.get(), Some(sv::LOGIN_APPLE_OBRIGATORIO.get()));
            if let Some(b) = problem(&issues, "services.login.apple") { error_line(ui, &b); }
        }
    }
}

fn general(ui: &mut egui::Ui, f: &mut Form, root: &Path, scenes: &[String]) {
    page_title(ui, tx::NAV_GERAL.get(), None);
    let issues = f.issues.clone();
    let draft = f.draft.as_mut().unwrap();
    let mut pick = false;
    let icon_problem = problem(&issues, "icon").or(f.error.clone());
    field(ui, tx::ICONE.get(), Note::pick(icon_problem.as_deref(), None), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = space::S12;
            let (tile, r) = ui.allocate_exact_size(egui::vec2(64.0, 64.0), egui::Sense::click());
            let tex = draft.icon.as_ref().and_then(|i| super::welcome::texture(ui.ctx(), &root.join(i).display().to_string(), || std::fs::read(root.join(i)).ok(), 128));
            match tex {
                Some(t_) => { egui::Image::from_texture(&t_).corner_radius(radius::MD).paint_at(ui, tile); }
                None => {
                    ui.painter().rect(tile, radius::MD, c::BG_INPUT, egui::Stroke::new(1.0, if r.hovered() { c::BORDER_INPUT } else { c::BORDER_SUBTLE }), egui::StrokeKind::Inside);
                    ui.painter().text(tile.center(), egui::Align2::CENTER_CENTER, icons::IMAGE, egui::FontId::new(22.0, icons_family()), c::TEXT_MUTED);
                }
            }
            if r.hovered() { ui.painter().rect_stroke(tile, radius::MD, egui::Stroke::new(1.0, c::FOCUS_RING), egui::StrokeKind::Inside); }
            pick |= r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(comum::ESCOLHER).clicked();
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = space::S6;
                ui.add_space(space::S6);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = space::S6;
                    pick |= ui.add(Button::new(comum::ESCOLHER.get()).icon(icons::IMAGE).size(Size::Sm)).clicked();
                    if draft.icon.is_some() && ui.add(Button::new(comum::EXCLUIR.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { draft.icon = None; }
                });
                match &draft.icon {
                    Some(i) => { ui.add(egui::Label::new(RichText::new(i).font(mono()).color(c::TEXT_MUTED)).truncate()); }
                    None => { ui.add(egui::Label::new(RichText::new(tx::ICONE_DICA).size(text::SMALL).color(c::TEXT_MUTED)).wrap()); }
                }
            });
        });
    });
    let p = problem(&issues, "name");
    field(ui, tx::NOME.get(), Note::pick(p.as_deref(), None), |ui| ui.add(TextField::new(&mut draft.name).error(p.is_some())));
    let (pb, pv) = (problem(&issues, "bundle_id"), problem(&issues, "version"));
    pair(ui, 0.66,
        |ui| { field(ui, tx::ID_PACOTE.get(), Note::pick(pb.as_deref(), Some(tx::ID_PACOTE_DICA.get())), |ui| ui.add(TextField::new(&mut draft.bundle_id).hint("com.estudio.jogo").error(pb.is_some()))); },
        |ui| { field(ui, tx::VERSAO.get(), Note::pick(pv.as_deref(), None), |ui| ui.add(TextField::new(&mut draft.version).hint("1.0.0").error(pv.is_some()))); });
    let ps = problem(&issues, "start_scene");
    pair(ui, 0.5,
        |ui| {
            field(ui, tx::ORIENTACAO.get(), Note::None, |ui| {
                let opts = [(icons::DEVICE_MOBILE, opcao::PORTRAIT.get(), ""), (icons::ROTATE_SCREEN, opcao::LANDSCAPE.get(), "")];
                let mut o = usize::from(draft.orientation == Orientation::Landscape);
                ui.add(Segmented::new(&mut o, &opts));
                draft.orientation = if o == 1 { Orientation::Landscape } else { Orientation::Portrait };
            });
        },
        |ui| {
            field(ui, tx::CENA_INICIAL.get(), Note::pick(ps.as_deref(), None), |ui| {
                let opts: Vec<(&str, &str)> = scenes.iter().map(|s| (s.as_str(), s.as_str())).collect();
                Select::new("proj-cena", &mut draft.start_scene, &opts).height(size::CONTROL_MD).show(ui);
            });
        });
    if pick { ask_file(f, Target::Icon, tx::ICONE.get(), ("PNG", &["png"]), root); }
}

/// Versoes do Android (API, nome) aceitas pelo Forja.
const ANDROID_APIS: [(&str, &str); 11] = [("26", "Android 8.0 (API 26)"), ("27", "Android 8.1 (API 27)"), ("28", "Android 9 (API 28)"), ("29", "Android 10 (API 29)"), ("30", "Android 11 (API 30)"),
    ("31", "Android 12 (API 31)"), ("32", "Android 12L (API 32)"), ("33", "Android 13 (API 33)"), ("34", "Android 14 (API 34)"), ("35", "Android 15 (API 35)"), ("36", "Android 16 (API 36)")];

fn android(ui: &mut egui::Ui, f: &mut Form) {
    page_title(ui, tx::NAV_ANDROID.get(), None);
    let issues = f.issues.clone();
    let a = &mut f.draft.as_mut().unwrap().android;
    let mut min = a.min_sdk.to_string();
    let pm = problem(&issues, "android.min_sdk");
    pair(ui, 0.5,
        |ui| { field(ui, tx::ANDROID_VERSAO_MINIMA.get(), Note::pick(pm.as_deref(), Some(tx::ANDROID_VERSAO_MINIMA_DICA.get())), |ui| Select::new("cfg-android-min", &mut min, &ANDROID_APIS).height(size::CONTROL_MD).show(ui)); },
        |_| {});
    a.min_sdk = min.parse().unwrap_or(a.min_sdk);
    switch_row(ui, tx::ANDROID_TELA_LIGADA.get(), Some(tx::ANDROID_TELA_LIGADA_DICA.get()), &mut a.keep_screen_on);
}

const IOS_VERSIONS: [(&str, &str); 4] = [("15.0", "iOS 15"), ("16.0", "iOS 16"), ("17.0", "iOS 17"), ("18.0", "iOS 18")];

fn ios(ui: &mut egui::Ui, f: &mut Form) {
    page_title(ui, tx::NAV_IPHONE.get(), None);
    let issues = f.issues.clone();
    let i = &mut f.draft.as_mut().unwrap().ios;
    let pm = problem(&issues, "ios.min_ios");
    pair(ui, 0.5,
        |ui| { field(ui, tx::IOS_VERSAO_MINIMA.get(), Note::pick(pm.as_deref(), Some(tx::IOS_VERSAO_MINIMA_DICA.get())), |ui| Select::new("cfg-ios-min", &mut i.min_ios, &IOS_VERSIONS).height(size::CONTROL_MD).show(ui)); },
        |ui| {
            field(ui, tx::IOS_APARELHOS.get(), Note::None, |ui| {
                let both = format!("{} + {}", opcao::IPHONE.get(), opcao::IPAD.get());
                let opts = [(icons::DEVICE_MOBILE, opcao::IPHONE.get(), ""), (ph::DEVICE_TABLET, both.as_str(), "")];
                let mut k = usize::from(i.devices.contains(&Device::Ipad));
                ui.add(Segmented::new(&mut k, &opts));
                i.devices = if k == 1 { vec![Device::Iphone, Device::Ipad] } else { vec![Device::Iphone] };
            });
        });
    switch_row(ui, tx::IOS_ESCONDER_BARRA.get(), None, &mut i.status_bar_hidden);
}

fn signing(ui: &mut egui::Ui, f: &mut Form, root: &Path) {
    page_title(ui, tx::ASSINATURA.get(), Some(tx::ASSINATURA_DICA.get()));
    let Some(v) = f.signing.clone() else { ui.horizontal(|ui| { ui.spinner(); ui.label(RichText::new(comum::CARREGANDO).color(c::TEXT_MUTED)); }); return };
    let issue = |id: &str| v["issues"].as_array().into_iter().flatten().find(|i| i["id"] == id).map(|i| sentence(&Issue { field: "", message: i["detail"].as_str().unwrap_or("").into(), fix: i["fix"].as_str().unwrap_or("").into() }));
    section(ui, tx::NAV_ANDROID.get());
    ui.add_space(space::S12);
    let pk = issue("android_keystore").filter(|_| !f.keystore.is_empty());
    let mut pick = false;
    field(ui, tx::ASSINATURA_ANDROID_CHAVE.get(), Note::pick(pk.as_deref(), Some(tx::ASSINATURA_SO_NESTE_MAC.get())), |ui| pick = file_row(ui, &f.keystore, ".jks / .keystore"));
    if pick { ask_file(f, Target::Keystore, tx::ASSINATURA_ANDROID_CHAVE.get(), ("Keystore", &["jks", "keystore"]), root.parent().unwrap_or(root)); }
    let pa = issue("android_alias").filter(|_| !f.alias.is_empty());
    let has_pw = v["android_password"] == true;
    pair(ui, 0.5,
        |ui| { field(ui, tx::ASSINATURA_ANDROID_ALIAS.get(), Note::pick(pa.as_deref(), None), |ui| ui.add(TextField::new(&mut f.alias).hint("upload").error(pa.is_some()))); },
        |ui| {
            field(ui, tx::ASSINATURA_ANDROID_SENHA.get(), Note::Help(tx::ASSINATURA_ANDROID_SENHA_DICA.get()), |ui| {
                if has_pw && f.password.is_empty() {
                    ui.horizontal(|ui| { ui.set_min_height(size::CONTROL_MD); ui.label(RichText::new(icons::CHECK_CIRCLE).family(icons_family()).color(c::SUCCESS)); ui.label(RichText::new(tx::ASSINATURA_SENHA_GUARDADA).size(text::SMALL).color(c::TEXT_SECONDARY)); });
                } else {
                    // Ainda sem `forja signing --password-stdin`: a senha vai pelo Terminal (dica embaixo).
                    if v["password_stdin"] == true { ui.add(TextField::new(&mut f.password).password(true).hint("••••••••")); }
                    else { ui.horizontal(|ui| { ui.set_min_height(size::CONTROL_MD); ui.label(RichText::new(icons::WARNING_CIRCLE).family(icons_family()).color(c::WARNING)); ui.label(RichText::new(tx::ASSINATURA_SENHA_FALTA).size(text::SMALL).color(c::TEXT_SECONDARY)); }); }
                }
            });
        });
    group(ui, tx::NAV_IPHONE.get());
    // Os campos da Apple valem quando o `forja signing` souber guarda-los (resposta com "apple").
    let apple = v.get("apple").is_some();
    ui.add_enabled_ui(apple, |ui| {
        let ap = |id: &str| v["apple"]["issues"].as_array().into_iter().flatten().find(|i| i["id"] == id || i["field"] == id).map(|i| sentence(&Issue { field: "", message: i["detail"].as_str().or(i["message"].as_str()).unwrap_or("").into(), fix: i["fix"].as_str().unwrap_or("").into() }));
        // So aponta problema de campo preenchido: vazio ja tem a dica, e o app pode ser so Android.
        let typed = |i: usize, p: Option<String>| p.filter(|_| !f.apple[i].trim().is_empty());
        let (pt, pk, pi, pd) = (typed(0, ap("apple_team_id")), typed(1, ap("apple_key_p8")), typed(2, ap("apple_issuer_id")), typed(3, ap("apple_key_id")));
        let [team, key, issuer, key_id] = &mut f.apple;
        field(ui, tx::ASSINATURA_APPLE_TIME.get(), Note::pick(pt.as_deref(), None), |ui| ui.add(TextField::new(team).hint("ABCDE12345").error(pt.is_some())));
        section(ui, tx::ASSINATURA_APPLE_ENVIO.get());
        ui.add_space(space::S12);
        let mut pick = false;
        field(ui, tx::ASSINATURA_APPLE_CHAVE.get(), Note::pick(pk.as_deref(), Some(tx::ASSINATURA_FORA_DO_PROJETO.get())), |ui| pick = file_row(ui, key, "AuthKey_XXXX.p8"));
        pair(ui, 0.5,
            |ui| { field(ui, tx::ASSINATURA_APPLE_ISSUER.get(), Note::pick(pi.as_deref(), None), |ui| ui.add(TextField::new(issuer).hint("xxxxxxxx-xxxx-…").error(pi.is_some()))); },
            |ui| { field(ui, tx::ASSINATURA_APPLE_KEY_ID.get(), Note::pick(pd.as_deref(), None), |ui| ui.add(TextField::new(key_id).hint("XXXXXXXXXX").error(pd.is_some()))); });
        if pick { ask_file(f, Target::AppleKey, tx::ASSINATURA_APPLE_CHAVE.get(), ("p8", &["p8"]), root.parent().unwrap_or(root)); }
    });
}

fn firebase(ui: &mut egui::Ui, f: &mut Form, root: &Path) {
    page_title(ui, sv::FIREBASE.get(), Some(sv::DICA.get()));
    let issues = f.issues.clone();
    let (pa, pi) = (problem(&issues, "services.firebase.android"), problem(&issues, "services.firebase.ios"));
    let (a, i) = (get_str(&f.services, "/firebase/android"), get_str(&f.services, "/firebase/ios"));
    // Problema do Firebase como um todo (ligado sem arquivo, por exemplo): vai no primeiro campo.
    let pa = pa.or(problem(&issues, "services.firebase"));
    let mut which = None;
    field(ui, sv::FIREBASE_ARQUIVO_ANDROID.get(), Note::pick(pa.as_deref(), None), |ui| if file_row(ui, &a, "google-services.json") { which = Some(Target::FirebaseAndroid) });
    field(ui, sv::FIREBASE_ARQUIVO_IOS.get(), Note::pick(pi.as_deref(), None), |ui| if file_row(ui, &i, "GoogleService-Info.plist") { which = Some(Target::FirebaseIos) });
    match which {
        Some(Target::FirebaseAndroid) => ask_file(f, Target::FirebaseAndroid, sv::FIREBASE_ARQUIVO_ANDROID.get(), ("JSON", &["json"]), root),
        Some(_) => ask_file(f, Target::FirebaseIos, sv::FIREBASE_ARQUIVO_IOS.get(), ("plist", &["plist"]), root),
        None => {}
    }
    group(ui, sv::FIREBASE.get());
    svc_switch(ui, &mut f.services, "/firebase/analytics", sv::ANALYTICS.get(), Some(sv::ANALYTICS_DICA.get()));
    svc_switch(ui, &mut f.services, "/firebase/crashlytics", sv::CRASHLYTICS.get(), Some(sv::CRASHLYTICS_DICA.get()));
    svc_switch(ui, &mut f.services, "/firebase/remote_config", sv::REMOTE.get(), Some(sv::REMOTE_DICA.get()));
    if get_bool(&f.services, "/firebase/remote_config") || f.services.get("remote_defaults").is_some() {
        if let Some(b) = problem(&issues, "services.remote_defaults") { error_line(ui, &b); }
        remote_defaults(ui, &mut f.services);
    }
}

/// Valores padrao do Remote Config: chave e valor (numero, sim/nao ou texto).
fn remote_defaults(ui: &mut egui::Ui, s: &mut Value) {
    ui.label(RichText::new(sv::REMOTE_PADROES).size(text::SMALL).color(c::TEXT_SECONDARY));
    ui.add_space(space::S6);
    let mut rows: Vec<(String, String)> = s.pointer("/remote_defaults").and_then(Value::as_object).map(|o| o.iter().map(|(k, v)| (k.clone(), match v { Value::String(x) => x.clone(), x => x.to_string() })).collect()).unwrap_or_default();
    let mut dirty = false;
    let mut del = None;
    for (n, (k, v)) in rows.iter_mut().enumerate() {
        ui.push_id(("remoto", n), |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = space::S8;
            let w = (ui.available_width() - 28.0 - space::S8 * 2.0) / 2.0;
            dirty |= ui.add(TextField::new(k).hint("vidas_max").width(w)).changed();
            dirty |= ui.add(TextField::new(v).hint("5").width(w)).changed();
            if ui.add(icon_button(ph::TRASH, comum::EXCLUIR.get()).size(Size::Sm)).clicked() { del = Some(n); }
        }));
        ui.add_space(space::S6);
    }
    if let Some(n) = del { rows.remove(n); dirty = true; }
    if ui.add(Button::new(sv::REMOTE_ADD.get()).icon(ph::PLUS).variant(Variant::Ghost).size(Size::Sm)).clicked() { rows.push((format!("valor_{}", rows.len() + 1), String::new())); dirty = true; }
    if dirty {
        let mut o = Map::new();
        for (k, v) in rows {
            let x = if let Ok(n) = v.replace(',', ".").parse::<f64>() { json!(n) } else if v == "sim" || v == "true" { json!(true) } else if v == "não" || v == "nao" || v == "false" { json!(false) } else { json!(v) };
            o.insert(k, x);
        }
        if let Some(obj) = s.as_object_mut() { obj.insert("remote_defaults".into(), Value::Object(o)); }
    }
    ui.add_space(space::S16);
}

fn ads(ui: &mut egui::Ui, f: &mut Form) {
    page_title(ui, sv::ANUNCIOS.get(), Some(sv::CONSENTIMENTO_DICA.get()));
    test_note(ui, sv::ANUNCIOS_TESTE_AVISO.get());
    let issues = f.issues.clone();
    let s = &mut f.services;
    section(ui, sv::ANUNCIOS_ID_APP.get());
    ui.add_space(space::S12);
    let (pa, pi) = (problem(&issues, "services.admob.android_app_id"), problem(&issues, "services.admob.ios_app_id"));
    let (mut a, mut i) = (get_str(s, "/admob/android_app_id"), get_str(s, "/admob/ios_app_id"));
    let (mut ca, mut ci) = (false, false);
    pair(ui, 0.5,
        |ui| { ca = field(ui, tx::NAV_ANDROID.get(), Note::pick(pa.as_deref(), None), |ui| ui.add(TextField::new(&mut a).hint("ca-app-pub-…~…").error(pa.is_some())).changed()); },
        |ui| { ci = field(ui, tx::NAV_IPHONE.get(), Note::pick(pi.as_deref(), None), |ui| ui.add(TextField::new(&mut i).hint("ca-app-pub-…~…").error(pi.is_some())).changed()); });
    if ca { set(s, "/admob/android_app_id", json!(a.trim())); }
    if ci { set(s, "/admob/ios_app_id", json!(i.trim())); }
    for (unit, name) in [("banner", sv::ANUNCIOS_BANNER.get()), ("interstitial", sv::ANUNCIOS_INTERSTICIAL.get()), ("rewarded", sv::ANUNCIOS_PREMIADO.get())] {
        group(ui, name);
        let pu = problem(&issues, &format!("services.admob.units.{unit}"));
        let (pa, pi) = (pu.or(problem(&issues, &format!("services.admob.units.{unit}.android"))), problem(&issues, &format!("services.admob.units.{unit}.ios")));
        let (pa_, pi_) = (format!("/admob/units/{unit}/android"), format!("/admob/units/{unit}/ios"));
        let mut a = get_str(s, &pa_);
        let mut i = get_str(s, &pi_);
        let (mut ca, mut ci) = (false, false);
        pair(ui, 0.5,
            |ui| { ca = field(ui, tx::NAV_ANDROID.get(), Note::pick(pa.as_deref(), None), |ui| ui.add(TextField::new(&mut a).hint("ca-app-pub-…/…")).changed()); },
            |ui| { ci = field(ui, tx::NAV_IPHONE.get(), Note::pick(pi.as_deref(), None), |ui| ui.add(TextField::new(&mut i).hint("ca-app-pub-…/…")).changed()); });
        if ca { set(s, &pa_, json!(a.trim())); }
        if ci { set(s, &pi_, json!(i.trim())); }
    }
}

fn store(ui: &mut egui::Ui, f: &mut Form) {
    page_title(ui, sv::COMPRAS.get(), None);
    test_note(ui, sv::COMPRAS_LOJA_TESTE.get());
    let issues = f.issues.clone();
    let mut items: Vec<(String, String)> = f.services.pointer("/store/products").and_then(Value::as_array).map(|a| a.iter().map(|p| (p["id"].as_str().unwrap_or("").to_string(), p["kind"].as_str().unwrap_or("consumable").to_string())).collect()).unwrap_or_default();
    // So os tipos que o motor aceita: um tipo novo aparece aqui quando entra no core, nunca antes.
    let kinds: Vec<(&str, &str)> = [("consumable", sv::COMPRAS_TIPO_CONSUMIVEL.get()), ("permanent", sv::COMPRAS_TIPO_PERMANENTE.get()), ("subscription", sv::COMPRAS_TIPO_ASSINATURA.get())]
        .into_iter().filter(|(k, _)| serde_json::from_value::<forja_core::services::ProductKind>(json!(k)).is_ok()).collect();
    let (mut dirty, mut del) = (false, None);
    if !items.is_empty() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let w = (ui.available_width() - 28.0 - space::S8 * 2.0) / 2.0;
            ui.allocate_ui_with_layout(egui::vec2(w + space::S8, 16.0), egui::Layout::left_to_right(egui::Align::Center), |ui| { ui.set_width(w + space::S8); ui.label(RichText::new(sv::COMPRAS_ID).size(text::SMALL).color(c::TEXT_SECONDARY)); });
            ui.label(RichText::new(sv::COMPRAS_PRODUTO).size(text::SMALL).color(c::TEXT_SECONDARY));
        });
        ui.add_space(space::S6);
    }
    for (n, (id, kind)) in items.iter_mut().enumerate() {
        let bad = problem(&issues, &format!("services.store.products.{n}"));
        ui.push_id(("produto", n), |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = space::S8;
            let w = (ui.available_width() - 28.0 - space::S8 * 2.0) / 2.0;
            dirty |= ui.add(TextField::new(id).hint("coins_100").width(w).error(bad.is_some())).changed();
            dirty |= Select::new(egui::Id::new(("cfg-produto", n)), kind, &kinds).width(w).height(size::CONTROL_MD).show(ui).changed();
            if ui.add(icon_button(ph::TRASH, comum::EXCLUIR.get()).size(Size::Sm)).clicked() { del = Some(n); }
        }));
        if let Some(b) = bad { ui.add_space(space::S4); ui.label(RichText::new(b).size(text::SMALL).color(c::DANGER)); }
        ui.add_space(space::S6);
    }
    if let Some(n) = del { items.remove(n); dirty = true; }
    if let Some(b) = problem(&issues, "services.store.products").or(problem(&issues, "services.store")) { error_line(ui, &b); }
    ui.add_space(space::S4);
    if ui.add(Button::new(sv::COMPRAS_ADD.get()).icon(ph::PLUS).size(Size::Sm)).clicked() { items.push((String::new(), "consumable".into())); dirty = true; }
    if dirty {
        let list: Vec<Value> = items.into_iter().map(|(id, kind)| json!({"id": id.trim(), "kind": kind})).collect();
        set(&mut f.services, "/store/products", if list.is_empty() { Value::Null } else { json!(list) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icone_de_fora_e_copiado_para_images() {
        let root = std::env::temp_dir().join(format!("forja-proj-ui-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("images")).unwrap();
        std::fs::write(root.join("images/a.png"), b"x").unwrap();
        assert_eq!(inside(&root, &root.join("images/a.png"), "images").unwrap(), "images/a.png");
        let fora = std::env::temp_dir().join(format!("forja-icone-{}.png", std::process::id()));
        std::fs::write(&fora, b"y").unwrap();
        let rel = inside(&root, &fora, "images").unwrap();
        assert!(rel.starts_with("images/forja-icone-") && root.join(&rel).is_file());
        let _ = (std::fs::remove_dir_all(&root), std::fs::remove_file(&fora));
    }
    /// Todo problema que o forja_core aponta cai numa pagina da janela (nenhum fica escondido).
    #[test]
    fn cada_problema_tem_pagina() {
        for (f, p) in [("services.firebase", Page::Firebase), ("services.firebase.android", Page::Firebase), ("services.remote_defaults", Page::Firebase),
            ("services.admob.android_app_id", Page::Ads), ("services.admob.units.banner", Page::Ads), ("services.store.products", Page::Store),
            ("services.login.google_web_client_id", Page::Login), ("services.login.apple", Page::Login), ("services.push.remote", Page::Push),
            ("android.min_sdk", Page::Android), ("ios.min_ios", Page::Ios), ("bundle_id", Page::General), ("icon", Page::General)] {
            assert_eq!(page_of(f), p, "{f}");
        }
        let i = Issue { field: "services.admob.units.banner", message: "id do bloco sem /".into(), fix: "Copie o id do AdMob".into() };
        assert_eq!(mark(Page::Ads, &json!({}), None, std::slice::from_ref(&i)), Some(Mark::Missing));
        assert_eq!(sentence(&i), "id do bloco sem /. Copie o id do AdMob");
        let mut v = json!({});
        set(&mut v, "/admob/units/banner/android", json!("x"));
        set(&mut v, "/admob/units/banner/android", json!(""));
        prune(&mut v);
        assert_eq!(v, json!({}), "texto vazio tira a chave e os objetos vazios somem");
    }
    #[test]
    fn sem_icone_manda_null_para_tirar() {
        let p = Project { name: "J".into(), bundle_id: "com.a.b".into(), version: "1.0".into(), start_scene: "main".into(), orientation: Orientation::Portrait, icon: None, main_language: "pt".into(), splash: None, names: Default::default(), android: Default::default(), ios: Default::default(), services: Default::default(), lightmap: Default::default(), ui_blend: Default::default(), build: Default::default() };
        assert_eq!(patch(&p)["icon"], Value::Null);
    }
}
