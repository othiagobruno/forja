//! Miniaturas das galerias (estilos de particulas, materiais): a imagem so e lida quando a galeria
//! aparece e sai da memoria no quadro seguinte ao que ela deixou de aparecer (componente fechado,
//! outro objeto selecionado). Nada roda por quadro com o editor parado (LEVE): `fim_do_quadro` so
//! acontece quando a interface e redesenhada, e e uma conferida de booleano por grupo.
use bevy_egui::egui;
use std::collections::HashMap;

#[derive(Clone, Default)]
struct Grupo { tex: HashMap<&'static str, egui::TextureHandle>, usado: bool }

fn id(grupo: &'static str) -> egui::Id { egui::Id::new(("miniaturas", grupo)) }

/// Textura da miniatura `nome` do `grupo`, lida de `png` na primeira vez que aparece.
pub fn pegar(ctx: &egui::Context, grupo: &'static str, nome: &'static str, png: &[u8]) -> Option<egui::TextureHandle> {
    let achou = ctx.data_mut(|d| { let g = d.get_temp_mut_or_default::<Grupo>(id(grupo)); g.usado = true; g.tex.get(nome).cloned() });
    if achou.is_some() { return achou; }
    let i = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?.to_rgba8();
    let t = ctx.load_texture(format!("{grupo}-{nome}"), egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()), egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Grupo>(id(grupo)).tex.insert(nome, t.clone()));
    Some(t)
}

/// Grupos que existem. Cada galeria nova entra aqui.
pub const GRUPOS: [&str; 2] = ["particulas", "materiais"];

/// Fim do quadro da interface: grupo que nao apareceu neste quadro solta as texturas.
pub fn fim_do_quadro(ctx: &egui::Context) {
    ctx.data_mut(|d| for g in GRUPOS {
        let Some(mut x) = d.get_temp::<Grupo>(id(g)) else { continue };
        if !x.usado { x.tex.clear(); }
        x.usado = false;
        d.insert_temp(id(g), x);
    });
}

/// Quantas texturas do grupo estao na memoria (para os testes).
#[cfg(test)]
pub fn carregadas(ctx: &egui::Context, grupo: &'static str) -> usize { ctx.data(|d| d.get_temp::<Grupo>(id(grupo)).map_or(0, |g| g.tex.len())) }

#[cfg(test)]
mod tests {
    use super::*;
    const PNG: &[u8] = include_bytes!("../../assets/particulas/fire.png");
    /// Aparece: le uma vez; some por um quadro: solta.
    #[test]
    fn solta_quando_a_galeria_some() {
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| { assert!(pegar(ui.ctx(), "particulas", "fire", PNG).is_some()); fim_do_quadro(ui.ctx()); }).textures_delta.clear();
        assert_eq!(carregadas(&ctx, "particulas"), 1);
        ctx.run_ui(Default::default(), |ui| { pegar(ui.ctx(), "particulas", "fire", PNG); fim_do_quadro(ui.ctx()); }).textures_delta.clear();
        assert_eq!(carregadas(&ctx, "particulas"), 1, "continua aberta: nao rele nem solta");
        ctx.run_ui(Default::default(), |ui| fim_do_quadro(ui.ctx())).textures_delta.clear();
        assert_eq!(carregadas(&ctx, "particulas"), 0, "galeria fechada: textura solta");
    }
}
