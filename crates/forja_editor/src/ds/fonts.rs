//! Fontes embutidas no binario (licenca OFL, arquivos em assets/fonts): Inter na interface,
//! JetBrains Mono no codigo e nos numeros, e os icones Phosphor misturados ao texto.
use bevy_egui::egui::{FontData, FontDefinitions, FontFamily, FontId};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

const INTER: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");
// Versao NL (sem ligaduras): o egui 0.36 aplica ligaduras e "!=" virava "≠", o que confunde quem
// esta aprendendo e copia o codigo.
const MONO: &[u8] = include_bytes!("../../assets/fonts/JetBrainsMonoNL-Regular.ttf");

/// Familia do peso semibold (titulos e secoes).
pub const SEMIBOLD: &str = "semibold";
/// Familia so com os icones. A Inter tem simbolos proprios em alguns codigos dos icones e venceria a disputa.
pub const ICONS: &str = "icons";

static LOADED: AtomicBool = AtomicBool::new(false);
/// Avisa que as fontes de `definitions` ja estao no egui (elas valem um quadro depois de set_fonts).
pub fn loaded() { LOADED.store(true, Ordering::Relaxed); }
/// Familia nomeada so existe depois que as fontes carregam; antes disso, cai na fonte padrao.
fn family(name: &str) -> FontFamily { if LOADED.load(Ordering::Relaxed) { FontFamily::Name(name.into()) } else { FontFamily::Proportional } }
pub fn icons_family() -> FontFamily { family(ICONS) }

/// Texto em semibold no tamanho pedido.
pub fn semibold(size: f32) -> FontId { FontId::new(size, family(SEMIBOLD)) }

/// Fontes do editor. As fontes padrao do egui ficam como reserva para simbolos que faltarem.
pub fn definitions() -> FontDefinitions {
    let mut f = FontDefinitions::default();
    for (k, b) in [("inter", INTER), ("inter-semibold", INTER_SEMIBOLD), ("jetbrains-mono", MONO)] {
        f.font_data.insert(k.into(), Arc::new(FontData::from_static(b)));
    }
    f.families.entry(FontFamily::Proportional).or_default().insert(0, "inter".into());
    f.families.entry(FontFamily::Monospace).or_default().insert(0, "jetbrains-mono".into());
    // Icones tambem como reserva no texto comum, logo depois da Inter. Para desenhar um icone, use ds::icons::icon.
    egui_phosphor::add_to_fonts(&mut f, egui_phosphor::Variant::Regular);
    let mut strong = vec!["inter-semibold".to_string()];
    strong.extend(f.families[&FontFamily::Proportional].iter().filter(|k| *k != "inter").cloned());
    f.families.insert(FontFamily::Name(SEMIBOLD.into()), strong);
    f.families.insert(FontFamily::Name(ICONS.into()), vec!["phosphor".into()]);
    f
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn familias_comecam_pelas_fontes_do_forja() {
        let f = definitions();
        assert_eq!(f.families[&FontFamily::Proportional][0], "inter");
        assert_eq!(f.families[&FontFamily::Proportional][1], "phosphor");
        assert_eq!(f.families[&FontFamily::Monospace][0], "jetbrains-mono");
        let s = &f.families[&FontFamily::Name(SEMIBOLD.into())];
        assert_eq!(s[0], "inter-semibold");
        assert!(s.iter().any(|k| k == "phosphor"), "icones tambem no semibold");
        assert_eq!(f.families[&FontFamily::Name(ICONS.into())], vec!["phosphor".to_string()]);
    }
}
