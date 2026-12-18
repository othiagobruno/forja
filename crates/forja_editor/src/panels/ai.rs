//! Painel da IA: como conectar o Claude Code ou o Codex, se a IA esta conectada e a linha do tempo do
//! que ela mudou (lida de `.forja/history.jsonl`), com "Ver" e "Desfazer".
use super::code::open_code;
use crate::{app::cli, doc::*, ds::{dialog::{Dialog, footer}, fields::{mono, section}, fonts::semibold, icons::icon, texts::{comum, ia as tx, plural, preencher}, tokens::{color, radius, space, text}, widgets::{Button, Size, Variant, icon_button}}};
use bevy_egui::egui::{self, RichText};
use egui_phosphor::regular as ph;
use forja_core::history::{self, Brief, What};
use std::{path::Path, time::{Duration, Instant, SystemTime}};

/// Janela provisoria ate a casca do F1 ter a coluna da direita; o conteudo e `panel`.
pub fn ai_window(ctx: &egui::Context, ed: &mut Ed) {
    let mut open = true;
    egui::Window::new("IA").open(&mut open).collapsible(false).resizable(true).default_width(380.0)
        .anchor(egui::Align2::RIGHT_TOP, [-space::S12, 56.0]).show(ctx, |ui| panel(ui, ed));
    if !open { ed.show_ai = false; }
}

/// O que o painel le do disco; relido no maximo duas vezes por segundo.
#[derive(Clone)]
struct Cache { at: Instant, stamp: Option<SystemTime>, items: Vec<(Brief, bool)>, seen: Option<(u64, String)> }

/// Pedido de confirmacao: desfazer `seq` e as `n` que vieram depois.
#[derive(Clone, Copy)]
struct Ask { seq: u64, n: usize }

pub fn panel(ui: &mut egui::Ui, ed: &mut Ed) {
    let Some(root) = ed.doc.as_ref().map(|d| d.root.clone()) else { return };
    let id = egui::Id::new("forja_ai").with(&root);
    let mut cache: Option<Cache> = ui.ctx().data(|d| d.get_temp(id));
    let stamp = std::fs::metadata(root.join(history::FILE)).and_then(|m| m.modified()).ok();
    match &mut cache {
        // So rele quando o arquivo muda, e so o resumo: as cenas inteiras do historico ficam no disco.
        Some(c) if c.at.elapsed() < Duration::from_millis(500) => {}
        Some(c) if c.stamp == stamp => { c.at = Instant::now(); c.seen = history::mcp_seen(&root); }
        _ => cache = Some(Cache { at: Instant::now(), stamp, items: history::timeline(&root), seen: history::mcp_seen(&root) }),
    }
    let c = cache.clone().unwrap();
    // Bateria (docs/LIGHTWEIGHT.md): o que a IA muda acorda o editor pelo hub. Aqui so o relogio: esperando a
    // conexao, confere a cada 2 s; conectada, a cada 30 s para o "ha X min" e o ponto verde.
    ui.ctx().request_repaint_after(Duration::from_secs(if c.seen.is_some() { 30 } else { 2 }));
    let now = history::now_ms();

    // Estado da conexao.
    match &c.seen {
        Some((t, _)) => {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, if now.saturating_sub(*t) < 120_000 { color::SUCCESS } else { color::TEXT_MUTED });
                ui.label(RichText::new(tx::CONECTADA.replace("{quando}", &when(now.saturating_sub(*t)))).size(text::SMALL).color(color::TEXT_SECONDARY));
            });
            ui.add_space(space::S4);
            egui::CollapsingHeader::new(RichText::new("Conectar outra IA").size(text::SMALL).color(color::TEXT_SECONDARY)).id_salt(id.with("outra")).show(ui, |ui| connect(ui, &root));
        }
        None => {
            ui.label(RichText::new(tx::CONECTAR_TITULO).font(semibold(text::TITLE)).color(color::TEXT_PRIMARY));
            ui.add_space(space::S4);
            ui.label(RichText::new(tx::CONECTAR_TEXTO).color(color::TEXT_SECONDARY));
            connect(ui, &root);
            ui.add_space(space::S12);
            ui.label(RichText::new(tx::CONECTAR_PASSO4).color(color::TEXT_SECONDARY));
            ui.add_space(space::S4);
            // Icone parado no lugar do spinner: o spinner redesenha a tela sem parar enquanto espera.
            ui.horizontal(|ui| { ui.label(icon(ph::HOURGLASS_MEDIUM).color(color::TEXT_MUTED)); ui.label(RichText::new(tx::AGUARDANDO).size(text::SMALL).color(color::TEXT_MUTED)); });
        }
    }
    ui.add_space(space::S12);
    hairline(ui);
    ui.add_space(space::S8);

    // Linha do tempo.
    section(ui, tx::LINHA_DO_TEMPO.get());
    ui.add_space(space::S4);
    let mut ask: Option<Ask> = ui.ctx().data(|d| d.get_temp(id.with("ask")));
    let mut go: Option<u64> = None;
    if c.items.is_empty() {
        ui.label(RichText::new(tx::LINHA_DO_TEMPO_VAZIA).color(color::TEXT_SECONDARY));
        ideas(ui);
    }
    egui::ScrollArea::vertical().id_salt(id.with("lista")).auto_shrink([false, true]).show(ui, |ui| {
        for (e, undone) in c.items.iter().rev() {
            // Linhas planas separadas por um fio (Brasa 2.0: sem cartao).
            egui::Frame::new().inner_margin(egui::Margin::symmetric(0, space::S8 as i8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let fg = if *undone { color::TEXT_MUTED } else { color::TEXT_PRIMARY };
                ui.horizontal_wrapped(|ui| {
                    ui.label(icon(ph::SPARKLE).color(if *undone { color::TEXT_MUTED } else { color::AI }));
                    let mut t = RichText::new(summary(e)).color(fg);
                    if *undone { t = t.strikethrough(); }
                    ui.label(t);
                });
                ui.horizontal(|ui| {
                    let who = if e.by == "cli" { " · linha de comando" } else { "" };
                    ui.label(RichText::new(format!("{}{who}{}", when(now.saturating_sub(e.time)), if *undone { " · desfeito" } else { "" })).size(text::CAPTION).color(color::TEXT_MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !*undone && ui.add(Button::new(tx::DESFAZER.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() {
                            let n = history::newer(&root, e.seq).len();
                            if n == 0 { go = Some(e.seq); } else { ask = Some(Ask { seq: e.seq, n }); }
                        }
                        if ui.add(Button::new(tx::VER.get()).variant(Variant::Ghost).size(Size::Sm)).clicked() { show(ed, e); }
                    });
                });
            });
            hairline(ui);
        }
    });

    if let Some(a) = ask {
        let mut keep = true;
        let q = preencher(plural(a.n, tx::DESFAZER_PERGUNTA_UM, tx::DESFAZER_PERGUNTA_VARIOS), &[("n", &a.n)]);
        let shown = Dialog::new(id.with("confirma"), tx::DESFAZER.get()).glyph(ph::ARROW_U_UP_LEFT).danger().width(400.0).show(ui.ctx(), |ui| {
            ui.add(egui::Label::new(RichText::new(&q).color(color::TEXT_SECONDARY)).wrap());
            ui.add_space(space::S16);
            footer(ui, |ui| {
                if ui.add(Button::new(tx::DESFAZER.get()).variant(Variant::Danger)).clicked() { go = Some(a.seq); keep = false; }
                if ui.add(Button::new(comum::CANCELAR.get()).variant(Variant::Ghost)).clicked() { keep = false; }
            });
        });
        if shown.close { keep = false; }
        if !keep { ask = None; }
    }
    if let Some(seq) = go {
        match history::undo_to(&root, seq, "editor") {
            Ok(n) => ed.say(Level::Info, preencher(plural(n, tx::DESFAZER_FEITO_UM, tx::DESFAZER_FEITO_VARIOS), &[("n", &n)])),
            Err((0, e)) => ed.say(Level::Warn, preencher(tx::DESFAZER_FALHOU, &[("erro", &crate::engine::cli(&e))])),
            Err((n, e)) => ed.say(Level::Warn, preencher(plural(n, tx::DESFAZER_PARCIAL_UM, tx::DESFAZER_PARCIAL_VARIOS), &[("n", &n), ("erro", &crate::engine::cli(&e))])),
        }
        cache = None;
    }
    ui.ctx().data_mut(|d| {
        match cache { Some(c) => { d.insert_temp(id, c); } None => d.remove::<Cache>(id) }
        match ask { Some(a) => { d.insert_temp(id.with("ask"), a); } None => d.remove::<Ask>(id.with("ask")) }
    });
}

/// Passos com o comando pronto para cada IA.
fn connect(ui: &mut egui::Ui, root: &Path) {
    let q = |p: &Path| format!("'{}'", p.display().to_string().replace('\'', "'\\''"));
    let cmd = format!("{} -p {} mcp", q(&cli()), q(root));
    ui.add_space(space::S12);
    for (step, t) in [(tx::CONECTAR_PASSO1, ""), (tx::CONECTAR_PASSO2, ""), (tx::CONECTAR_PASSO3, "")] {
        let _ = t;
        ui.label(RichText::new(step).size(text::SMALL).color(color::TEXT_MUTED));
    }
    for (n, c) in [(tx::CLAUDE_CODE, format!("claude mcp add forja -- {cmd}")), (tx::CODEX, format!("codex mcp add forja -- {cmd}"))] {
        ui.add_space(space::S8);
        ui.horizontal(|ui| {
            ui.label(RichText::new(n).font(semibold(text::BODY)).color(color::TEXT_PRIMARY));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(Button::new(tx::COPIAR_COMANDO.get()).icon(ph::COPY).size(Size::Sm)).clicked() { ui.ctx().copy_text(c.clone()); }
            });
        });
        egui::Frame::new().fill(color::BG_INPUT).corner_radius(radius::SM).inner_margin(space::S8).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(&c).font(mono()).color(color::TEXT_SECONDARY)).wrap());
        });
    }
}

fn ideas(ui: &mut egui::Ui) {
    ui.add_space(space::S8);
    section(ui, tx::SUGESTOES_TITULO.get());
    for s in [tx::SUGESTOES_1, tx::SUGESTOES_2, tx::SUGESTOES_3, tx::SUGESTOES_4] {
        // Botao antes do texto: o texto quebra linha sem empurrar o botao para baixo sozinho.
        ui.horizontal(|ui| {
            if ui.add(icon_button(ph::COPY, comum::COPIAR.get())).clicked() { ui.ctx().copy_text(s.into()); }
            ui.add(egui::Label::new(RichText::new(s).color(color::TEXT_SECONDARY)).wrap());
        });
    }
}

/// Fio de 1 px entre itens (`border.subtle`).
fn hairline(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 0, color::BORDER_SUBTLE);
}

/// "Ver": seleciona o que mudou na cena, ou abre o script.
fn show(ed: &mut Ed, e: &Brief) {
    match &e.what {
        What::Scene { scene, created, changed, .. } => {
            if ed.doc.as_ref().is_some_and(|d| &d.name != scene) { ed.acts.push(Act::Scene(scene.clone())); }
            let exists = |id: &String| ed.doc.as_ref().is_some_and(|d| d.scene.objects.iter().any(|o| &o.id == id));
            if let Some(id) = created.iter().chain(changed).find(|id| exists(id)) { ed.selected = Some(id.clone()); }
            ed.tab = Tab::Scene;
        }
        What::Script { path, deleted, .. } => {
            if !deleted { open_code(ed, path); } else { ed.say(Level::Info, format!("{path} foi removido")); }
        }
    }
}

/// Frase curta da mudanca, como "criou moeda, mudou player".
pub fn summary(e: &Brief) -> String {
    let names = |l: &[String]| if l.len() > 3 { format!("{} e mais {}", l[..3].join(", "), l.len() - 3) } else { l.join(", ") };
    match &e.what {
        What::Scene { scene, new, deleted, created, changed, removed } => {
            if *deleted { return format!("removeu a cena {scene}"); }
            let mut parts = vec![];
            if *new { parts.push(format!("criou a cena {scene}")); }
            if !created.is_empty() { parts.push(format!("criou {}", names(created))); }
            if !changed.is_empty() { parts.push(format!("mudou {}", names(changed))); }
            match removed.len() { 0 => {}, 1 => parts.push("removeu 1 objeto".into()), n => parts.push(format!("removeu {n} objetos")) }
            if parts.is_empty() { parts.push("mudou as configurações da cena".into()); }
            parts.join(", ")
        }
        What::Script { path, new, deleted } => {
            let f = path.rsplit('/').next().unwrap_or(path);
            if *new { format!("criou {f}") } else if *deleted { format!("removeu {f}") } else { format!("mudou {f}") }
        }
    }
}

/// "agora", "há 5 min", "há 2 h".
pub fn when(ms: u64) -> String {
    let s = ms / 1000;
    match s {
        0..10 => "agora".into(),
        10..60 => format!("há {s} s"),
        60..3600 => format!("há {} min", s / 60),
        3600..86400 => format!("há {} h", s / 3600),
        _ => { let d = s / 86400; if d == 1 { "há 1 dia".into() } else { format!("há {d} dias") } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use forja_core::{Scene, history::{Change, Entry}};

    fn entry(change: Change) -> Brief { Brief::from(&Entry { seq: 1, time: 0, by: "mcp".into(), undoes: None, change }) }
    fn scene() -> Option<Box<Scene>> { Some(Box::new(Scene { settings: Default::default(), objects: vec![] })) }

    #[test]
    fn says_what_changed() {
        let s = |c: &[&str], m: &[&str], r: usize| entry(Change::Scene { scene: "main".into(), before: scene(), after: scene(),
            created: c.iter().map(|x| x.to_string()).collect(), changed: m.iter().map(|x| x.to_string()).collect(), removed: (0..r).map(|i| i.to_string()).collect() });
        assert_eq!(summary(&s(&["moeda"], &["player"], 0)), "criou moeda, mudou player");
        assert_eq!(summary(&s(&["a", "b", "c", "d", "e"], &[], 1)), "criou a, b, c e mais 2, removeu 1 objeto");
        assert_eq!(summary(&s(&[], &[], 3)), "removeu 3 objetos");
        assert_eq!(summary(&s(&[], &[], 0)), "mudou as configurações da cena");
        let f = |b: Option<&str>, a: Option<&str>| entry(Change::Script { path: "scripts/player.rhai".into(), before: b.map(Into::into), after: a.map(Into::into) });
        assert_eq!(summary(&f(None, Some("x"))), "criou player.rhai");
        assert_eq!(summary(&f(Some("x"), Some("y"))), "mudou player.rhai");
        assert_eq!(summary(&f(Some("x"), None)), "removeu player.rhai");
    }
    #[test]
    fn says_when() {
        assert_eq!(when(3_000), "agora");
        assert_eq!(when(42_000), "há 42 s");
        assert_eq!(when(5 * 60_000), "há 5 min");
        assert_eq!(when(2 * 3_600_000), "há 2 h");
        assert_eq!(when(86_400_000), "há 1 dia");
    }
}
