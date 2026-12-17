//! Barra de status (BRASA_2 §2.1): 24 px no rodape, fundo bg.sidebar. A esquerda o modo e a cena;
//! a direita o celular do Modo de teste, o build em andamento, os problemas e os fps do jogo.
use crate::{doc::*, ds::{icons::{self, icon}, textos::{preencher, plural, status as st}, tokens::{color as c, space, text}}};
use bevy_egui::egui::{self, Align, Layout, RichText};

pub fn bar(ui: &mut egui::Ui, ed: &mut Ed) {
    ui.spacing_mut().item_spacing.x = space::S12;
    let small = |t: String| RichText::new(t).size(text::CAPTION).color(c::TEXT_MUTED);
    ui.horizontal_centered(|ui| {
        let (dot, mode) = match ed.mode { Mode::Edit => (c::ICON, st::EDITANDO), Mode::Play => (c::SUCCESS, st::JOGANDO), Mode::Paused => (c::WARNING, st::PAUSADO) };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = space::S6;
            let (r, _) = ui.allocate_exact_size(egui::vec2(6.0, 6.0), egui::Sense::hover());
            ui.painter().circle_filled(r.center(), 3.0, dot);
            ui.label(small(mode.into()));
        });
        if let Some(d) = ed.doc.as_ref() {
            let n = d.scene.objects.len();
            ui.label(small(preencher(plural(n, st::OBJETOS_UM, st::OBJETOS_VARIOS), &[("cena", &d.name), ("n", &n)])));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ed.mode == Mode::Play {
                let fps = (1.0 / ui.input(|i| i.stable_dt).max(1e-3)).round() as u32;
                ui.label(small(preencher(st::FPS, &[("n", &fps)])));
            }
            problems(ui, ed);
            super::build::status_item(ui, ed);
            phone(ui);
        });
    });
}

/// Celular do Modo de teste: conectado (com a latencia) ou reconectando. Quando ele conecta, cai, volta
/// ou a latencia muda, o hub publica Change::Peer e acorda o editor parado (app::wake_on_hub).
fn phone(ui: &mut egui::Ui) {
    use forja_core::live::net::{PeerState, peers};
    let Some(p) = peers().into_iter().find(|p| p.name == "celular") else { return };
    let ms = p.ping_ms.map_or("–".to_string(), |m| m.to_string());
    let (col, t) = match p.state {
        PeerState::Connected => (c::SUCCESS, preencher(st::CELULAR_CONECTADO, &[("ms", &ms)])),
        PeerState::Reconnecting => (c::WARNING, st::CELULAR_RECONECTANDO.to_string()),
    };
    // Na barra da direita (direita para a esquerda): o texto entra primeiro e o icone fica a esquerda dele.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = space::S4;
        ui.label(RichText::new(t).size(text::CAPTION).color(c::TEXT_MUTED));
        ui.label(icon(icons::DEVICE_MOBILE).size(text::CAPTION).color(col));
    }).response.on_hover_text(preencher(st::CELULAR_CONECTADO_DICA, &[("aparelho", &p.device), ("ms", &ms)]));
}

/// Contagem de problemas da cena; clicar abre a aba Problemas.
fn problems(ui: &mut egui::Ui, ed: &mut Ed) {
    let Some(d) = ed.doc.as_ref() else { return };
    let e = d.issues.iter().filter(|i| i.level == "error").count();
    let a = d.issues.len() - e;
    if e + a == 0 { return; }
    let (glyph, col) = if e > 0 { (icons::X_CIRCLE, c::DANGER) } else { (icons::WARNING_CIRCLE, c::WARNING) };
    let r = ui.add(egui::Button::new((icon(glyph).size(text::CAPTION).color(col), RichText::new((e + a).to_string()).size(text::CAPTION).color(c::TEXT_MUTED))).frame(false))
        .on_hover_text(preencher(st::PROBLEMAS_DICA, &[("e", &e), ("a", &a)]));
    if r.clicked() { ed.problems = true; ed.build.open = false; }
}
