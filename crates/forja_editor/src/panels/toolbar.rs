//! Barra de cima (EDITOR_THEME §2.4) e a fileira de abas da area central.
//! `[● ● ●]  Projeto ▾ / cena ▾   ↶ ↷        [ ▶ ❚❚ ■ ]        Gerar app ▾   ✦ IA`
//! A area vazia da barra arrasta a janela (a barra de titulo do macOS fica por baixo dela).
use super::viewport;
use super::build;
use crate::{app::pick, doc::*, ds::{controls::Select, fields::{transport, Transport}, icons::{self, icon}, texts::{aba, barra as tx, cena, jogo}, tokens::{color as c, size, space}, widgets::{Segmented, Variant, editor_tab, icon_button}}};
use bevy::{prelude::*, window::PrimaryWindow};
use bevy_egui::{EguiContext, PrimaryEguiContext, egui::{self, Align, Layout, RichText}};

/// Pedido da toolbar para a janela, guardado na memoria do egui e cumprido por `drag_window`.
#[derive(Clone, Copy, PartialEq)]
enum WindowAsk { Move, Zoom }
const ASK: &str = "forja_janela";

/// Botoes da toolbar sem fundo: so o hover pinta.
fn ghost<R>(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        w.inactive.bg_fill = egui::Color32::TRANSPARENT;
        w.hovered.bg_stroke = egui::Stroke::NONE;
        w.active.bg_stroke = egui::Stroke::NONE;
        body(ui)
    }).inner
}

pub fn toolbar(ui: &mut egui::Ui, ed: &mut Ed) {
    let d = ed.doc.as_ref().unwrap();
    let (name, scene, scenes) = (d.project.name.clone(), d.name.clone(), d.scenes.clone());
    let full = ui.max_rect();
    // Fundo inteiro arrastavel; os botoes por cima ficam com o clique.
    let drag = ui.interact(full, ui.id().with("arrastar"), egui::Sense::click_and_drag());
    if drag.drag_started() { ui.ctx().data_mut(|m| m.insert_temp(egui::Id::new(ASK), WindowAsk::Move)); }
    if drag.double_clicked() { ui.ctx().data_mut(|m| m.insert_temp(egui::Id::new(ASK), WindowAsk::Zoom)); }
    ui.horizontal_centered(|ui| {
        // Os 3 botoes do macOS ficam aqui, dentro da barra.
        if cfg!(target_os = "macos") { ui.add_space(size::TRAFFIC_LIGHTS - ui.spacing().item_spacing.x); }
        ghost(ui, |ui| {
            ui.spacing_mut().item_spacing.x = space::S2;
            ui.menu_button(RichText::new(name.as_str()).font(crate::ds::fonts::semibold(crate::ds::tokens::text::BODY)), |ui| {
                if ui.button(tx::PROJETO_CONFIGURACOES).clicked() { super::project::open(ed); }
                if ui.button(tx::PROJETO_ABRIR_OUTRO).clicked() { pick(ed, false); }
                if ui.button(tx::PROJETO_TELA_INICIAL).clicked() { ed.commit(true); ed.acts.push(Act::Stop); ed.doc = None; }
            }).response.on_hover_text(tx::TRILHA_PROJETO_DICA);
            if ed.doc.is_none() { return; }
            ui.label(RichText::new("/").color(c::TEXT_DISABLED));
            let molds: Vec<String> = ed.doc.as_ref().map(|d| d.mold_path().into_iter().map(String::from).collect()).unwrap_or_default();
            if molds.is_empty() {
                ui.menu_button(RichText::new(scene.as_str()).color(c::TEXT_SECONDARY), |ui| {
                    for s in scenes { if ui.selectable_label(s == scene, &s).clicked() && s != scene { ed.acts.push(Act::Scene(s)); } }
                }).response.on_hover_text(tx::TRILHA_CENA_DICA);
            } else {
                // Modo molde (§1.6): a trilha ganha um nivel por molde aberto; clicar na cena ou num molde de fora volta ate ele.
                if ui.button(RichText::new(scene.as_str()).color(c::TEXT_SECONDARY)).clicked() { ed.close_mold(true); }
                let n = molds.len();
                for (k, m) in molds.iter().enumerate() {
                    ui.label(RichText::new("/").color(c::TEXT_DISABLED));
                    let t = RichText::new(format!("{} {m}", crate::ds::icons::CUBE)).color(if k + 1 == n { c::TEXT_PRIMARY } else { c::TEXT_SECONDARY });
                    if ui.button(t).clicked() && k + 1 < n { for _ in k + 1..n { ed.close_mold(false); } }
                }
            }
        });
        if ed.doc.is_none() { return; }
        ui.add_space(space::S8);
        let (u, r) = ed.can();
        let edit = ed.mode == Mode::Edit;
        if ui.add(icon_button(icons::UNDO, tx::DESFAZER_DICA.get()).enabled(u && edit)).clicked() { ed.step(true); }
        if ui.add(icon_button(icons::REDO, tx::REFAZER_DICA.get()).enabled(r && edit)).clicked() { ed.step(false); }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(space::S4);
            ghost(ui, |ui| {
                // A IA tem a cor dela, sem contorno; o laranja fica so para a acao principal.
                if ui.button((icon(icons::AI).color(c::AI), RichText::new(tx::IA).color(c::AI))).clicked() { ed.show_ai = !ed.show_ai; }
                // Icone e seta: sem eles o "Gerar app" parecia rotulo, nao botao (UI_AUDIT item 7).
                ui.add_enabled_ui(build::status(ed).is_none(), |ui| ui.menu_button((icon(icons::EXPORT).color(c::ICON), tx::GERAR_APP, icon(icons::CARET_DOWN).size(10.0).color(c::TEXT_MUTED)), |ui| {
                    for (i, (_, name)) in build::TARGETS.iter().enumerate() { if ui.button(*name).clicked() { build::start(ed, i); } }
                }));
            });
        });
    });
    if ed.doc.is_none() { return; }
    // Jogar/Pausar/Parar fica no meio da janela, sempre no mesmo lugar. O progresso do build foi
    // para a barra de status.
    let c = egui::Rect::from_center_size(full.center(), egui::vec2(120.0, size::CONTROL_MD));
    let group = ui.scope_builder(egui::UiBuilder::new().max_rect(c).layout(Layout::left_to_right(Align::Center)), |ui| {
        let keys = [tx::JOGAR_DICA.get(), if ed.mode == Mode::Paused { tx::CONTINUAR_DICA.get() } else { tx::PAUSAR_DICA.get() }, tx::PARAR_DICA.get()];
        match transport(ui, ed.mode != Mode::Edit, ed.mode == Mode::Paused, keys) {
            Some(Transport::Play) if ed.mode == Mode::Edit => ed.acts.push(Act::Play),
            Some(Transport::Play) if ed.mode == Mode::Paused => ed.acts.push(Act::Pause),
            Some(Transport::Pause) => ed.acts.push(Act::Pause),
            Some(Transport::Stop) => ed.acts.push(Act::Stop),
            _ => {}
        }
    }).response.rect;
    // Alto-falante logo a direita do Jogar/Pausar/Parar: silencia o jogo so no editor (Mute Audio do Unity).
    let m = egui::Rect::from_min_size(egui::pos2(group.right() + space::S4, c.top()), egui::vec2(size::CONTROL_MD, size::CONTROL_MD));
    ui.scope_builder(egui::UiBuilder::new().max_rect(m).layout(Layout::left_to_right(Align::Center)), |ui| {
        let (glyph, tip) = if ed.muted { (egui_phosphor::regular::SPEAKER_SLASH, tx::SOM_LIGAR_DICA) } else { (egui_phosphor::regular::SPEAKER_HIGH, tx::SOM_SILENCIAR_DICA) };
        if ui.add(icon_button(glyph, tip.get()).selected(ed.muted)).clicked() { ed.muted = !ed.muted; crate::panels::prefs::set_muted(ed.muted); }
    });
}

/// Cumpre o pedido da toolbar: arrastar a janela pela area vazia ou ampliar com dois cliques, como
/// a barra de titulo do macOS (EDITOR_THEME §2.1; sem `movable_by_window_background`, que arrastaria a
/// janela junto com a cena).
pub fn drag_window(mut ctx: Single<&mut EguiContext, With<PrimaryEguiContext>>, mut win: Single<&mut Window, With<PrimaryWindow>>, mut zoomed: Local<bool>) {
    let ctx = ctx.get_mut();
    let id = egui::Id::new(ASK);
    let Some(ask) = ctx.data_mut(|m| { let a = m.get_temp::<WindowAsk>(id); m.remove::<WindowAsk>(id); a }) else { return };
    match ask {
        WindowAsk::Move => win.start_drag_move(),
        WindowAsk::Zoom => { *zoomed = !*zoomed; win.set_maximized(*zoomed); }
    }
}

/// Fileira de abas da area central: Cena, Jogo e cada script aberto, todas com a mesma aba do ds
/// (`editor_tab`). A direita, as ferramentas da aba ativa: so icones, para a fileira caber em 32 px.
pub fn tabs(ui: &mut egui::Ui, ed: &mut Ed) {
    ui.spacing_mut().item_spacing.x = 0.0;
    for (t, g, n) in [(Tab::Scene, icons::CUBE, aba::CENA.get()), (Tab::Game, icons::GAME, aba::JOGO.get())] {
        if editor_tab(ui, Some(g), n, "", ed.tab == t, false, false).0.clicked() { ed.tab = t; }
    }
    super::code::tab_strip(ui, ed);
    super::image_view::tab_strip(ui, ed);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = space::S4;
        ui.add_space(space::S8);
        match ed.tab {
            Tab::Scene => {
                // Da direita para a esquerda: na tela fica Mover, Girar, Escala (W, E, R).
                let tools = [Tool::Scale, Tool::Rotate, Tool::Move];
                let mut i = tools.iter().position(|t| *t == ed.tool).unwrap_or(2);
                let opts = [(icons::SCALE, cena::FERRAMENTA_ESCALA.get(), "R"), (icons::ROTATE, cena::FERRAMENTA_GIRAR.get(), "E"), (icons::MOVE, cena::FERRAMENTA_MOVER.get(), "W")];
                ui.add(Segmented::new(&mut i, &opts).compact());
                ed.tool = tools[i];
            }
            Tab::Game => {
                // Jogando: liga o mouse nas telas (parado e em pausa ele ja mexe nelas).
                if ed.mode == Mode::Play {
                    let b = icon_button(icons::MONTAR, jogo::MONTAR.get()).variant(if ed.montar { Variant::Primary } else { Variant::Secondary });
                    if ui.add(b).on_hover_text(if ed.montar { jogo::MONTAR_DESLIGAR_DICA } else { jogo::MONTAR_LIGAR_DICA }).clicked() { ed.montar = !ed.montar; }
                }
                if ui.add(icon_button(icons::ROTATE_SCREEN, jogo::GIRAR.get())).clicked() { ed.landscape = !ed.landscape; }
                // Idioma do jogo na aba Jogo (so com dois ou mais): troca na hora, parado ou jogando, sem mudar o projeto.
                if ed.idiomas.todos.len() > 1 {
                    // Primeira opcao, "Do aparelho" (valor vazio): o idioma do Mac ou o que o jogador gravou.
                    let mut names: Vec<(&str, &str)> = vec![("", jogo::IDIOMA_APARELHO.get())];
                    names.extend(ed.idiomas.todos.iter().map(|c| (c.as_str(), c.as_str())));
                    let mut v = ed.idiomas.escolhido.clone().unwrap_or_default();
                    let antes = v.clone();
                    Select::new("idioma", &mut v, &names).width(120.0).show(ui).on_hover_text(jogo::IDIOMA_DICA);
                    if v != antes { ed.idiomas.escolhido = (!v.is_empty()).then_some(v); }
                    ui.label(egui::RichText::new(egui_phosphor::regular::TRANSLATE).color(c::ICON)).on_hover_text(jogo::IDIOMA);
                }
                let names: Vec<(&str, &str)> = viewport::DEVICES.iter().map(|d| (d.0, d.0)).collect();
                let mut v = viewport::DEVICES[ed.device].0.to_string();
                Select::new("aparelho", &mut v, &names).width(160.0).show(ui);
                ed.device = viewport::DEVICES.iter().position(|d| d.0 == v).unwrap_or(0);
            }
            Tab::Code => {}
            Tab::Image => super::image_view::tools(ui, ed),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Doc;
    /// Para conferir o visual: FORJA_FOTOS=pasta cargo test -p forja_editor fotos_da_barra
    #[test]
    fn fotos_da_barra() {
        use crate::ds::photo::{foto, gravar, pasta};
        let Some(dir) = pasta() else { return };
        let basico = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/basic");
        let mut ed = Ed { recent: vec![], doc: Some(Doc::open(&basico, None).unwrap()), ..Default::default() };
        let frame = || egui::Frame::new().fill(c::BG_SIDEBAR).inner_margin(egui::Margin::symmetric(8, 0));
        for (mode, name) in [(Mode::Edit, "editando"), (Mode::Play, "jogando"), (Mode::Paused, "pausado")] {
            ed.mode = mode;
            gravar(&foto(1200.0, size::TOOLBAR, 4, |ui| { frame().show(ui, |ui| { ui.set_min_size(ui.available_size()); toolbar(ui, &mut ed) }); }), &dir.join(format!("toolbar-{name}.png")));
            gravar(&foto(1200.0, size::STATUS_BAR, 4, |ui| { frame().show(ui, |ui| { ui.set_min_size(ui.available_size()); super::super::status::bar(ui, &mut ed) }); }), &dir.join(format!("status-{name}.png")));
        }
        gravar(&foto(1500.0, 1500.0, 4, crate::ds::gallery::show), &dir.join("galeria.png"));
    }
}
