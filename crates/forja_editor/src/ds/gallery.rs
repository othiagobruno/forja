//! Galeria do design system: `forja_editor --galeria`. Cada componente aparece em todos os estados,
//! lado a lado, para conferir na tela e nas fotos de teste sem depender do mouse.
use super::{controls::*, fields::*, fonts, icons::{self, icon}, tokens::{color as c, space, text}, widgets::*};
use bevy_egui::egui::{self, RichText, Ui};

/// Abre a galeria quando o app recebe `--galeria`.
pub fn wanted() -> bool { std::env::args().any(|a| a == "--galeria") }

pub fn show(ui: &mut Ui) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(c::BG_APP).inner_margin(space::S24)).show(ui, |ui| {
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            ui.label(RichText::new("Brasa · galeria de componentes").font(fonts::semibold(text::HEADING)));
            ui.label(RichText::new("Cada linha é um componente; cada coluna, um estado forçado.").color(c::TEXT_SECONDARY));
            ui.add_space(space::S16);
            group(ui, "Ações", |ui, s| {
                row(ui, "Button primary", s, |ui, s| { ui.add(Button::primary("Jogar").icon(icons::PLAY).shortcut("⌘P").force(s)); });
                row(ui, "Button secondary", s, |ui, s| { ui.add(Button::new("Abrir projeto").force(s)); });
                row(ui, "Button ghost", s, |ui, s| { ui.add(Button::new("Cancelar").variant(Variant::Ghost).force(s)); });
                row(ui, "Button danger", s, |ui, s| { ui.add(Button::new("Excluir").icon(icons::CLOSE).variant(Variant::Danger).force(s)); });
                row(ui, "IconButton", s, |ui, s| { ui.add(icon_button(icons::UNDO, "Desfazer").force(s)); ui.add(icon_button(icons::REDO, "Refazer").force(s)); });
            });
            group(ui, "Campos", |ui, s| {
                row(ui, "TextField", s, |ui, s| { let mut t = if s == State::Normal { String::new() } else { "Meu Jogo".into() }; ui.add(TextField::new(&mut t).hint("Nome do jogo").width(170.0).force(s)); });
                row(ui, "Switch", s, |ui, s| { let (mut a, mut b) = (true, false); ui.add(Switch::new(&mut a, "Ligado").force(s)); ui.add(Switch::new(&mut b, "Desligado").force(s)); });
            });
            group(ui, "Valores", |ui, s| {
                row(ui, "NumberField", s, |ui, s| { let mut v = 1.5; ui.add(NumberField::new(&mut v).unit("s").width(90.0).force(s)); let mut x = -0.35; ui.add(NumberField::new(&mut x).prefix("X", c::AXIS[0]).width(76.0).force(s)); });
                row(ui, "Slider", s, |ui, s| { let mut v = 0.4; ui.set_width(180.0); ui.add(Slider::new(&mut v, 0.0..=1.0).force(s)); });
                row(ui, "Slider com unidade", s, |ui, s| { let mut v = 80.0; ui.set_width(180.0); ui.add(Slider::new(&mut v, 0.0..=100.0).step(5.0).decimals(0).unit("%").force(s)); });
            });
            group(ui, "Escolhas", |ui, _| {
                line(ui, "Select", |ui| { let mut f = "sphere".to_string(); ui.allocate_ui(egui::vec2(170.0, 28.0), |ui| Select::new(egui::Id::new("galeria-forma"), &mut f, &[("box", "Caixa"), ("sphere", "Esfera"), ("capsule", "Cápsula")]).show(ui)); });
                line(ui, "Select com ícone", |ui| { let mut f = "ease_out".to_string(); ui.allocate_ui(egui::vec2(170.0, 28.0), |ui| Select::new(egui::Id::new("galeria-curva"), &mut f, &[("linear", "Reta"), ("ease_out", "Suave"), ("bounce", "Quique")]).glyphs(&[egui_phosphor::regular::LINE_SEGMENT, egui_phosphor::regular::WAVE_SINE, egui_phosphor::regular::WAVE_SQUARE]).show(ui)); });
                line(ui, "Picker", |ui| { let mut a = "player".to_string(); let mut b = String::new(); ui.allocate_ui(egui::vec2(170.0, 28.0), |ui| Picker::new(egui::Id::new("galeria-objeto"), &mut a, || vec!["player".into(), "camera".into()]).placeholder("Escolher…").hint("Buscar objeto").none("Nenhum").empty("Nenhum objeto").no_match("Nada encontrado").width(170.0).show(ui)); ui.add_space(space::S16); ui.allocate_ui(egui::vec2(170.0, 28.0), |ui| Picker::new(egui::Id::new("galeria-arquivo"), &mut b, Vec::new).file(true).placeholder("Escolher…").show(ui)); });
                line(ui, "ColorField", |ui| { let (mut a, mut b) = ("#2f6feb".to_string(), "#ff7a3dzz".to_string()); ui.allocate_ui(egui::vec2(180.0, 28.0), |ui| ColorField::new(&mut a).show(ui)); ui.add_space(space::S16); ui.allocate_ui(egui::vec2(180.0, 28.0), |ui| ColorField::new(&mut b).show(ui)); });
            });
            group(ui, "Ações largas", |ui, s| {
                // Componentes largos: tres estados por linha, cada um com o nome do estado.
                for half in s.chunks(3) {
                    wide(ui, "Button sm / md / lg", half, |ui, s| { for z in [Size::Sm, Size::Md, Size::Lg] { ui.add(Button::new("Salvar").size(z).force(s)); } });
                }
                for half in s.chunks(3) {
                    wide(ui, "Segmented", half, |ui, s| {
                        let mut pick = 0;
                        ui.add(Segmented::new(&mut pick, &[(icons::PLAY, "Mover", "W"), (icons::REDO, "Girar", "E"), (icons::ROTATE_SCREEN, "Escala", "R")]).force(s));
                    });
                }
            });
            group(ui, "Estrutura", |ui, _| {
                line(ui, "Cabeçalho de seção", |ui| { section(ui, "Hierarquia"); ui.add_space(space::S24); section(ui, "Transformação"); });
                line(ui, "Números em mono", |ui| { for n in ["0.00", "-0.35", "-6.00", "#c99a62", "100%"] { ui.label(RichText::new(n).font(mono())); } });
                line(ui, "Abas de painel", |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    tab(ui, Some(egui_phosphor::regular::TERMINAL_WINDOW), "Console", None, true);
                    tab(ui, Some(egui_phosphor::regular::WARNING_CIRCLE), "Problemas", Some((2, Tone::Danger)), false);
                    tab(ui, Some(egui_phosphor::regular::HAMMER), "Gerar app", None, false);
                });
                line(ui, "Escolha (azul da marca)", |ui| { let _ = ui.selectable_label(true, "Cena"); let _ = ui.selectable_label(false, "Jogo"); });
                line(ui, "Jogar · Pausar · Parar", |ui| {
                    for (playing, paused) in [(false, false), (true, false), (true, true)] { transport(ui, playing, paused, ["Jogar (⌘P)", "Pausar (⌘⇧P)", "Parar (⌘P)"]); ui.add_space(space::S16); }
                });
            });
            group(ui, "Feedback", |ui, _| {
                line(ui, "Vazio", |ui| { ui.allocate_ui(egui::vec2(320.0, 90.0), |ui| empty_state(ui, egui_phosphor::regular::CHECK_CIRCLE, c::SUCCESS, "Nenhum problema nesta cena", "Tudo certo para jogar e gerar o app.")); });
                line(ui, "Button de verdade", |ui| { ui.add(Button::new("Desativado").enabled(false)); ui.add(Button::new("Com erro").error(true)); });
                line(ui, "Kbd", |ui| { for k in ["⌘K", "⌘P", "⇧⌘Z", "F2"] { kbd(ui, k); } });
                line(ui, "Badge", |ui| { for (i, t) in Tone::ALL.into_iter().enumerate() { badge(ui, [0, 2, 12, 7, 3, 1, 140][i], t); } });
                line(ui, "Estado", |ui| { status_dot(ui, "Parado", Tone::Neutral); status_dot(ui, "Abrindo…", Tone::Info); status_dot(ui, "Conectado · 42 ms", Tone::Success); status_dot(ui, "Reconectando…", Tone::Warning); });
                line(ui, "Card", |ui| { ui.allocate_ui(egui::vec2(420.0, 120.0), |ui| card(ui, icons::DEVICE_MOBILE, "Modo de teste", true, |ui| { status_dot(ui, "Conectado · 42 ms", Tone::Success); }, |ui| { ui.horizontal(|ui| { ui.add(Button::new("Reiniciar jogo").icon(icons::ARROW_CLOCKWISE)); ui.add(Button::new("Parar").icon(icons::STOP).variant(Variant::Ghost)); }); })); });
                line(ui, "Chip", |ui| { for (t, n) in Tone::ALL.into_iter().zip(["molde", "selecionado", "ok", "aviso", "erro", "info", "IA mudou"]) { chip(ui, n, t); } });
                line(ui, "Ícones", |ui| { for g in [icons::PLAY, icons::PAUSE, icons::STOP, icons::UNDO, icons::REDO, icons::AI, icons::ROTATE_SCREEN, icons::CLOSE] { ui.label(icon(g).size(16.0)); } });
            });
            group(ui, "Grafo", |ui, _| {
                line(ui, "Canvas de grafo", super::graph::demo);
                line(ui, "Caixa de marcar", |ui| {
                    let (mut a, mut b) = (true, false);
                    super::graph::checkbox(ui, &mut a, "Marcada");
                    super::graph::checkbox(ui, &mut b, "Desmarcada");
                    ui.add_enabled_ui(false, |ui| { let (mut x, mut y) = (true, false); super::graph::checkbox(ui, &mut x, "Desligada"); super::graph::checkbox(ui, &mut y, "Desligada"); });
                });
            });
        });
    });
}

const NAME_W: f32 = 170.0;
const CELL_W: f32 = 196.0;
const WIDE_W: f32 = 400.0;

fn group(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui, &[State])) {
    ui.label(RichText::new(title).font(fonts::semibold(text::TITLE)));
    ui.add_space(space::S8);
    // So os grupos de controles com estados ganham o cabecalho de estados.
    if !matches!(title, "Feedback" | "Estrutura" | "Escolhas" | "Grafo") && !title.ends_with("largas") { ui.horizontal(|ui| {
        ui.add_space(NAME_W);
        for s in State::ALL { ui.allocate_ui(egui::vec2(CELL_W, 18.0), |ui| { ui.set_width(CELL_W); ui.label(RichText::new(s.label()).size(text::CAPTION).color(c::TEXT_MUTED)); }); }
    }); }
    body(ui, &State::ALL);
    ui.add_space(space::S32);
}
/// Uma linha da grade: o mesmo componente em cada estado.
fn row(ui: &mut Ui, name: &str, states: &[State], cell: impl Fn(&mut Ui, State)) {
    ui.horizontal(|ui| {
        name_cell(ui, name);
        for &s in states { ui.allocate_ui(egui::vec2(CELL_W, 36.0), |ui| { ui.set_width(CELL_W); ui.horizontal_centered(|ui| cell(ui, s)); }); }
    });
    ui.add_space(space::S8);
}
/// Linha para componentes largos: poucos estados, cada um com o nome em cima.
fn wide(ui: &mut Ui, name: &str, states: &[State], cell: impl Fn(&mut Ui, State)) {
    ui.horizontal(|ui| {
        name_cell(ui, name);
        for &s in states {
            ui.allocate_ui(egui::vec2(WIDE_W, 52.0), |ui| { ui.set_width(WIDE_W); ui.vertical(|ui| {
                ui.label(RichText::new(s.label()).size(text::CAPTION).color(c::TEXT_MUTED));
                ui.horizontal(|ui| cell(ui, s));
            }); });
        }
    });
    ui.add_space(space::S8);
}
/// Componentes sem estados de interacao: uma linha com as variantes.
fn line(ui: &mut Ui, name: &str, body: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| { name_cell(ui, name); body(ui); });
    ui.add_space(space::S12);
}
fn name_cell(ui: &mut Ui, name: &str) {
    ui.allocate_ui(egui::vec2(NAME_W, 28.0), |ui| { ui.set_width(NAME_W); ui.label(RichText::new(name).color(c::TEXT_SECONDARY)); });
}
