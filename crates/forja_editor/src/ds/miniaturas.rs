//! Miniaturas das galerias (estilos de particulas, materiais): a imagem so e lida quando a galeria
//! aparece e sai da memoria no quadro seguinte ao que ela deixou de aparecer (componente fechado,
//! outro objeto selecionado). Nada roda por quadro com o editor parado (LEVE): `fim_do_quadro` so
//! acontece quando a interface e redesenhada, e e uma conferida de booleano por grupo.
//! Duas origens: a imagem embutida no editor (`pegar`) e a imagem do projeto, lida do disco (`pegar_arquivo`),
//! com uma entrada por caminho e tamanho. A imagem e reduzida para o lado pedido (em pixels) antes de ir para a
//! placa: o quadradinho de 56 do inspetor guarda 112 px, nao os 224 do cartao da janela (4x menos memoria).
use bevy_egui::egui;
use std::collections::HashMap;

#[derive(Clone, Default)]
struct Grupo { tex: HashMap<String, Option<egui::TextureHandle>>, usado: bool }

fn id(grupo: &'static str) -> egui::Id { egui::Id::new(("miniaturas", grupo)) }

/// Textura da miniatura `nome` do `grupo`, lida de `png` na primeira vez que aparece, com no maximo `lado` px.
pub fn pegar(ctx: &egui::Context, grupo: &'static str, nome: &str, png: &[u8], lado: u32) -> Option<egui::TextureHandle> {
    guardada(ctx, grupo, &format!("{nome}@{lado}"), lado, || image::load_from_memory_with_format(png, image::ImageFormat::Png).ok())
}

/// Textura da imagem do projeto em `caminho` (PNG ou JPG), lida do disco na primeira vez que aparece. Arquivo que
/// falta ou nao le fica lembrado como vazio ate a galeria sumir: nao tenta de novo a cada quadro.
pub fn pegar_arquivo(ctx: &egui::Context, grupo: &'static str, caminho: &std::path::Path, lado: u32) -> Option<egui::TextureHandle> {
    guardada(ctx, grupo, &format!("{}@{lado}", caminho.to_string_lossy()), lado, || image::open(caminho).ok())
}

fn guardada(ctx: &egui::Context, grupo: &'static str, chave: &str, lado: u32, ler: impl FnOnce() -> Option<image::DynamicImage>) -> Option<egui::TextureHandle> {
    if let Some(achou) = ctx.data_mut(|d| { let g = d.get_temp_mut_or_default::<Grupo>(id(grupo)); g.usado = true; g.tex.get(chave).cloned() }) { return achou; }
    let t = ler().map(|i| {
        let i = if i.width().max(i.height()) > lado { i.resize(lado, lado, image::imageops::FilterType::Triangle) } else { i }.to_rgba8();
        ctx.load_texture(format!("{grupo}-{chave}"), egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw()), egui::TextureOptions::LINEAR)
    });
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Grupo>(id(grupo)).tex.insert(chave.to_string(), t.clone()));
    t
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

/// Bytes das texturas do grupo na placa (RGBA, para os testes e a medida do LEVE).
#[cfg(test)]
pub fn bytes(ctx: &egui::Context, grupo: &'static str) -> usize { ctx.data(|d| d.get_temp::<Grupo>(id(grupo)).map_or(0, |g| g.tex.values().flatten().map(|t| t.size()[0] * t.size()[1] * 4).sum())) }
/// Quantas texturas do grupo estao na memoria (para os testes).
#[cfg(test)]
pub fn carregadas(ctx: &egui::Context, grupo: &'static str) -> usize { ctx.data(|d| d.get_temp::<Grupo>(id(grupo)).map_or(0, |g| g.tex.values().flatten().count())) }

#[cfg(test)]
mod tests {
    use super::*;
    const PNG: &[u8] = include_bytes!("../../assets/particulas/fire.png");
    /// Aparece: le uma vez; some por um quadro: solta.
    #[test]
    fn solta_quando_a_galeria_some() {
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| { assert!(pegar(ui.ctx(), "particulas", "fire", PNG, 112).is_some()); fim_do_quadro(ui.ctx()); }).textures_delta.clear();
        assert_eq!(carregadas(&ctx, "particulas"), 1);
        ctx.run_ui(Default::default(), |ui| { pegar(ui.ctx(), "particulas", "fire", PNG, 112); fim_do_quadro(ui.ctx()); }).textures_delta.clear();
        assert_eq!(carregadas(&ctx, "particulas"), 1, "continua aberta: nao rele nem solta");
        ctx.run_ui(Default::default(), |ui| fim_do_quadro(ui.ctx())).textures_delta.clear();
        assert_eq!(carregadas(&ctx, "particulas"), 0, "galeria fechada: textura solta");
    }
    /// Imagem do projeto: le do disco uma vez; arquivo que falta nao e relido a cada quadro.
    #[test]
    fn imagem_do_projeto_le_do_disco_uma_vez() {
        let dir = std::env::temp_dir().join(format!("forja-miniatura-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("minha.png");
        std::fs::write(&f, PNG).unwrap();
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            assert!(pegar_arquivo(ui.ctx(), "particulas", &f, 112).is_some());
            assert!(pegar_arquivo(ui.ctx(), "particulas", &dir.join("falta.png"), 112).is_none());
            std::fs::remove_file(&f).unwrap();
            assert!(pegar_arquivo(ui.ctx(), "particulas", &f, 112).is_some(), "segunda vez vem da memoria, sem ler o disco");
            fim_do_quadro(ui.ctx());
        }).textures_delta.clear();
        assert_eq!(carregadas(&ctx, "particulas"), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
