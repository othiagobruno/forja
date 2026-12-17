//! Preferencias do editor (⌘, ou a engrenagem no pe da barra de atividades). Ficam em
//! ~/.forja/prefs.json, do editor e nao do projeto do jogo. Por enquanto: o idioma da interface.
//! Parado, nada se mexe (LEVE): a janela so existe enquanto esta aberta.
use crate::ds::{controles::Select, dialogo::{Dialog, Note, field, footer}, icons, textos::{self, comum, prefs as t}, tokens::size, widgets::Button};
use bevy_egui::egui;
use std::path::PathBuf;

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
struct Prefs { idioma: String, som_mudo: bool }

/// Codigo gravado de cada idioma, na ordem de `textos::Txt` (0 = portugues, 1 = ingles).
const IDIOMAS: [&str; 2] = ["pt", "en"];

fn file() -> PathBuf { PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".forja/prefs.json") }
fn read() -> Prefs { std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }

/// Antes do primeiro quadro: aplica o idioma salvo (sem arquivo, portugues).
pub fn load() { textos::trocar_idioma(IDIOMAS.iter().position(|i| *i == read().idioma).unwrap_or(0)); }

/// Som do jogo desligado no editor, como ficou da ultima vez.
pub fn muted() -> bool { read().som_mudo }
/// Grava o alto-falante da barra.
pub fn set_muted(on: bool) { let mut p = read(); p.som_mudo = on; save(&p); }
fn save(p: &Prefs) { let _ = forja_core::ops::write(&file(), &serde_json::to_string_pretty(p).unwrap()); }

fn open_id() -> egui::Id { egui::Id::new("preferencias") }
pub fn open(ctx: &egui::Context) { ctx.data_mut(|d| d.insert_temp(open_id(), true)); }
fn is_open(ctx: &egui::Context) -> bool { ctx.data(|d| d.get_temp(open_id())).unwrap_or(false) }

/// Dica da engrenagem, com o atalho.
pub fn tip() -> String { format!("{} (⌘,)", t::TITULO) }

/// Atalho ⌘, e a janela. Vale na tela inicial e com projeto aberto.
pub fn frame(ctx: &egui::Context) {
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Comma)) { open(ctx); }
    if is_open(ctx) { show(ctx); }
}

fn show(ctx: &egui::Context) {
    let mut lang = IDIOMAS[textos::idioma()].to_string();
    let opts = [(IDIOMAS[0], t::IDIOMA_PT.get()), (IDIOMAS[1], t::IDIOMA_EN.get())];
    let shown = Dialog::new(open_id(), &t::TITULO).glyph(icons::GEAR).width(400.0).show(ctx, |ui| {
        ui.label(egui::RichText::new(t::GERAL).strong());
        ui.add_space(crate::ds::tokens::space::S8);
        field(ui, &t::IDIOMA, Note::pick(None, Some(t::IDIOMA_DICA.get())), |ui| { Select::new("prefs-idioma", &mut lang, &opts).height(size::CONTROL_MD).show(ui); });
        footer(ui, |ui| ui.add(Button::primary(comum::OK.get())).clicked())
    });
    if lang != IDIOMAS[textos::idioma()] {
        let i = IDIOMAS.iter().position(|x| *x == lang).unwrap_or(0);
        textos::trocar_idioma(i);
        let mut p = read();
        p.idioma = IDIOMAS[i].into();
        save(&p);
        ctx.request_repaint();
    }
    if shown.close || shown.inner { ctx.data_mut(|d| d.insert_temp(open_id(), false)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn idioma_salvo_vira_indice() {
        let p: Prefs = serde_json::from_str(r#"{"idioma":"en"}"#).unwrap();
        assert_eq!(IDIOMAS.iter().position(|i| *i == p.idioma), Some(1));
        let vazio: Prefs = serde_json::from_str("{}").unwrap();
        assert_eq!(IDIOMAS.iter().position(|i| *i == vazio.idioma).unwrap_or(0), 0);
    }
}
