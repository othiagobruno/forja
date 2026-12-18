//! Desenha um painel do egui num PNG, sem janela nem placa de video. So para testes:
//! `FORJA_FOTOS=pasta cargo test -p forja_editor fotos` grava as imagens para conferir o visual.
use super::fonts;
use bevy_egui::egui::{self, Color32, ColorImage, TextureId, epaint::Primitive};
use std::collections::HashMap;

/// Pasta pedida em FORJA_FOTOS; sem ela nada e gravado.
pub fn pasta() -> Option<std::path::PathBuf> { std::env::var_os("FORJA_FOTOS").map(Into::into) }

/// Contexto com as fontes do editor prontas, para os testes que desenham um painel.
pub fn contexto() -> egui::Context {
    let ctx = egui::Context::default();
    ctx.set_fonts(fonts::definitions());
    ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
    ctx
}

/// Roda `quadros` quadros do painel e devolve a imagem do ultimo, com 2 pixels por ponto.
pub fn foto(w: f32, h: f32, quadros: usize, draw: impl FnMut(&mut egui::Ui)) -> ColorImage { foto_mouse(w, h, quadros, None, draw) }
/// Como `foto`, com o mouse parado em `mouse` (estados de hover: seta na linha, lugar de soltar destacado).
pub fn foto_mouse(w: f32, h: f32, quadros: usize, mouse: Option<egui::Pos2>, mut draw: impl FnMut(&mut egui::Ui)) -> ColorImage {
    const PPP: f32 = 2.0;
    let ctx = egui::Context::default();
    crate::theme::apply(&ctx);
    let mut tex: HashMap<TextureId, ColorImage> = HashMap::new();
    let mut last = vec![];
    for n in 0..quadros.max(2) {
        // As familias de fonte novas so valem a partir do segundo quadro.
        let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h))), time: Some(n as f64 * 0.1), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(PPP);
        if let Some(m) = mouse { input.events.push(egui::Event::PointerMoved(m)); }
        let mut out = ctx.run_ui(input, |ui| if n > 0 {
            fonts::loaded();
            ui.painter().rect_filled(ui.max_rect(), 0, super::tokens::color::BG_SIDEBAR);
            draw(ui);
        });
        for (id, list) in out.textures_delta.set.drain() {
            for d in list {
                let egui::ImageData::Color(new) = &d.image;
                match d.pos {
                    None => { tex.insert(id, new.as_ref().clone()); }
                    Some([x, y]) => if let Some(t) = tex.get_mut(&id) {
                        for (j, l) in new.pixels.chunks(new.size[0]).enumerate() { let at = (y + j) * t.size[0] + x; t.pixels[at..at + l.len()].copy_from_slice(l); }
                    },
                }
            }
        }
        out.textures_delta.clear();
        last = out.shapes;
    }
    let (pw, ph) = ((w * PPP) as usize, (h * PPP) as usize);
    let mut img = ColorImage::filled([pw, ph], Color32::BLACK);
    for c in ctx.tessellate(last, PPP) {
        let Primitive::Mesh(m) = &c.primitive else { continue };
        let Some(t) = tex.get(&m.texture_id) else { continue };
        let clip = c.clip_rect * PPP;
        for f in m.indices.as_chunks::<3>().0 {
            let v = f.map(|i| &m.vertices[i as usize]);
            let p = v.map(|v| v.pos * PPP);
            let side = |a: egui::Pos2, b: egui::Pos2, q: egui::Pos2| (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x);
            let area = side(p[0], p[1], p[2]);
            if area == 0.0 { continue; }
            let b = egui::Rect::from_points(&p).intersect(clip);
            for y in b.top().max(0.0) as usize..(b.bottom().ceil().max(0.0) as usize).min(ph) {
                for x in b.left().max(0.0) as usize..(b.right().ceil().max(0.0) as usize).min(pw) {
                    let q = egui::pos2(x as f32 + 0.5, y as f32 + 0.5);
                    if !clip.contains(q) { continue; }
                    let k = [side(p[1], p[2], q) / area, side(p[2], p[0], q) / area, side(p[0], p[1], q) / area];
                    if k.iter().any(|k| *k < 0.0) { continue; }
                    let uv = k.iter().zip(v).fold(egui::Vec2::ZERO, |s, (k, v)| s + v.uv.to_vec2() * *k);
                    let at = |u: f32, n: usize| ((u * n as f32) as usize).min(n - 1);
                    let texel = t.pixels[at(uv.y, t.size[1]) * t.size[0] + at(uv.x, t.size[0])];
                    let ink: [f32; 4] = std::array::from_fn(|i| k.iter().zip(v).map(|(k, v)| k * v.color[i] as f32).sum::<f32>() * texel[i] as f32 / 255.0);
                    let under = img.pixels[y * pw + x];
                    let mix = |i: usize| (ink[i] + under[i] as f32 * (1.0 - ink[3] / 255.0)).round().clamp(0.0, 255.0) as u8;
                    img.pixels[y * pw + x] = Color32::from_rgb(mix(0), mix(1), mix(2));
                }
            }
        }
    }
    img
}
pub fn gravar(img: &ColorImage, path: &std::path::Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let data: Vec<u8> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
    image::save_buffer(path, &data, img.size[0] as u32, img.size[1] as u32, image::ColorType::Rgba8).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{doc::*, panels};
    use super::super::tokens::{color as c, size, text};

    /// A janela inteira montada como em `app::ui`, sem janela nem Bevy. A cena 3D precisa da placa de
    /// video, entao o centro mostra so um aviso no lugar dela; o resto e o editor de verdade.
    fn janela(ui: &mut egui::Ui, ed: &mut Ed) {
        let bar = || egui::Frame::new().fill(c::BG_SIDEBAR).inner_margin(egui::Margin::symmetric(8, 0));
        egui::Panel::top("barra").exact_size(size::TOOLBAR).frame(bar()).show(ui, |ui| panels::toolbar::toolbar(ui, ed));
        egui::Panel::bottom("status").exact_size(size::STATUS_BAR).frame(bar()).show(ui, |ui| panels::status::bar(ui, ed));
        egui::Panel::bottom("console").resizable(true).default_size(140.0).show(ui, |ui| panels::console::console(ui, ed));
        egui::Panel::left("atividade").exact_size(size::ACTIVITY_BAR).resizable(false).frame(egui::Frame::new().fill(c::BG_SIDEBAR)).show(ui, |ui| panels::files::activity(ui, ed));
        if panels::files::left_open(ui.ctx()) { egui::Panel::left("arvore").resizable(true).default_size(240.0).show(ui, |ui| panels::files::left(ui, ed)); }
        egui::Panel::right("inspetor").resizable(true).default_size(300.0).show(ui, |ui| panels::inspector::inspect(ui, ed));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(c::BG_APP)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            egui::Frame::new().fill(c::BG_PANEL).show(ui, |ui| ui.horizontal(|ui| panels::toolbar::tabs(ui, ed)));
            if ed.tab == Tab::Code { return panels::code::code(ui, ed); }
            let r = ui.available_rect_before_wrap();
            ui.painter().rect_filled(r, 0, c::BG_APP.lerp_to_gamma(c::INFO, 0.08));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "cena 3D (só aparece com a placa de vídeo)", egui::FontId::proportional(text::SMALL), c::TEXT_MUTED);
        });
        if ed.show_ai { panels::ai::ai_window(&ui.ctx().clone(), ed); }
    }

    /// Pedido do usuario (17/12): "toda vez que entra num projeto, a lateral da direita cresce e toma a
    /// tela". A janela inteira, 60 quadros, com um objeto de cada tipo selecionado: as colunas ficam paradas.
    #[test]
    fn colunas_nao_crescem_sozinhas() {
        let basico = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/basic");
        let ctx = contexto();
        let mut ed = Ed { recent: vec![], doc: Some(Doc::open(&basico, None).unwrap()), ..Default::default() };
        let ids: Vec<String> = ed.doc.as_ref().unwrap().scene.objects.iter().map(|o| o.id.clone()).collect();
        for id in ids {
            ed.selected = Some(id.clone());
            let mut w = vec![];
            for n in 0..30 {
                let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1440.0, 900.0))), time: Some(n as f64 * 0.1), ..Default::default() };
                ctx.run_ui(input, |ui| janela(ui, &mut ed)).textures_delta.clear();
                w.push(egui::containers::panel::PanelState::load(&ctx, egui::Id::new("inspetor")).expect("estado da coluna da direita").size().x);
            }
            let ws = w;
            assert!(ws.last().unwrap() - ws[4] < 0.5, "a coluna da direita cresceu com {id}: {} -> {}", ws[4], ws.last().unwrap());
        }
    }

    /// Picker fechado (arquivo mostra so o nome), para conferir o visual: `fotos_do_picker`.
    #[test]
    fn fotos_do_picker() {
        let Some(dir) = pasta() else { return };
        let ids: Vec<String> = (0..10_000).map(|i| format!("inimigo_{i}")).collect();
        let mut v = "inimigo_3".to_string();
        let mut f = "models/robo.glb".to_string();
        gravar(&foto(340.0, 420.0, 6, |ui| {
            egui::Frame::new().inner_margin(12).show(ui, |ui| {
                ui.set_width(300.0);
                super::super::controls::Picker::new(egui::Id::new("foto-arquivo"), &mut f, || vec!["models/robo.glb".into(), "models/arvore.glb".into()]).file(true).placeholder("Escolher…").show(ui);
                ui.add_space(8.0);
                super::super::controls::Picker::new(egui::Id::new("foto-picker"), &mut v, || ids.clone()).placeholder("Escolher…").hint("Buscar objeto").none("Nenhum").empty("Nenhum objeto").show(ui);
            });
        }), &dir.join("picker.png"));
    }

    /// Proposta do painel Gerar app com o Modo de teste separado (pedido do usuario, 17/12): `fotos_do_modo_de_teste`.
    #[test]
    fn fotos_do_modo_de_teste() {
        use super::super::{icons, texts::{build as tb, celular as cel}, widgets::*};
        let Some(dir) = pasta() else { return };
        for (nome, ligado) in [("modo-teste-parado", false), ("modo-teste-ligado", true)] {
            gravar(&foto(1100.0, 230.0, 4, |ui| {
                egui::Frame::new().inner_margin(12).show(ui, |ui| {
                    ui.columns(2, |cols| {
                        card(&mut cols[0], icons::HAMMER, tb::TITULO.get(), false, |_| {}, |ui| {
                            ui.horizontal(|ui| {
                                let mut t = 0;
                                ui.add(Segmented::new(&mut t, &[(icons::ANDROID_LOGO, "APK de Android", ""), (icons::ANDROID_LOGO, "Para a loja (AAB)", ""), (icons::APPLE_LOGO, "iPhone", "")]));
                                ui.add(Button::primary("Gerar").icon(icons::HAMMER));
                            });
                            ui.label(egui::RichText::new("Gera o app final para instalar ou publicar.").size(12.0).color(super::super::tokens::color::TEXT_MUTED));
                        });
                        card(&mut cols[1], icons::DEVICE_MOBILE, cel::TITULO.get(), ligado, |ui| { if ligado { status_dot(ui, "Emulador conectado · 42 ms", Tone::Success); } else { status_dot(ui, cel::PARADO.get(), Tone::Neutral); } }, |ui| {
                            ui.horizontal(|ui| {
                                if ligado {
                                    ui.add(Button::new("Reiniciar jogo").icon(icons::ARROW_CLOCKWISE));
                                    ui.add(Button::new("Parar").icon(icons::STOP).variant(Variant::Ghost));
                                } else {
                                    ui.add(Button::new(cel::VER.get()).icon(icons::PLAY));
                                }
                            });
                            ui.label(egui::RichText::new(cel::VER_DICA).size(12.0).color(super::super::tokens::color::TEXT_MUTED));
                        });
                    });
                });
            }), &dir.join(format!("{nome}.png")));
        }
    }

    /// Auditoria visual (docs/UI_AUDIT.md): a janela inteira em cada tela principal.
    /// `FORJA_FOTOS=pasta cargo test -p forja_editor fotos_da_janela`
    #[test]
    fn fotos_da_janela() {
        let Some(dir) = pasta() else { return };
        let basico = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test_scenes/basic");
        let (w, h) = (1440.0, 900.0);
        // Tela inicial com tres jogos: o de teste, um com icone proprio e um sem.
        let tmp = std::env::temp_dir().join(format!("forja-fotos-inicio-{}", std::process::id()));
        let (segundo, terceiro) = (tmp.join("segundo"), tmp.join("terceiro"));
        forja_core::ops::create_project(&segundo, "Meu Jogo 2", "com.estudio.jogo2").unwrap();
        forja_core::ops::create_project(&terceiro, "Meu Jogo 3", "com.estudio.jogo3").unwrap();
        std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/icon-mobile.png"), segundo.join("images/icone.png")).unwrap();
        let mut pj = forja_core::ops::load_project(&segundo).unwrap();
        pj.icon = Some("images/icone.png".into());
        std::fs::write(segundo.join("forja.json"), serde_json::to_string_pretty(&pj).unwrap()).unwrap();
        let mut ed = Ed { recent: vec![basico.clone(), segundo.clone(), terceiro.clone()], ..Default::default() };
        gravar(&foto(w, h, 4, |ui| panels::welcome::welcome(ui, &mut ed)), &dir.join("janela-00-inicio.png"));
        gravar(&foto(w, h, 6, |ui| { ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("forja_novo_jogo"), true)); panels::welcome::welcome(ui, &mut ed) }), &dir.join("janela-00-novo-jogo.png"));
        let mut vazio = Ed { recent: vec![], ..Default::default() };
        gravar(&foto(w, h, 4, |ui| panels::welcome::welcome(ui, &mut vazio)), &dir.join("janela-00-primeira-vez.png"));
        gravar(&foto(1024.0, 640.0, 4, |ui| panels::welcome::welcome(ui, &mut ed)), &dir.join("janela-00-inicio-pequena.png"));
        // Ingles (Preferencias > Geral): tela inicial e a janela das Preferencias.
        crate::ds::texts::trocar_idioma(1);
        gravar(&foto(w, h, 4, |ui| panels::welcome::welcome(ui, &mut ed)), &dir.join("janela-00-inicio-en.png"));
        gravar(&foto(w, h, 6, |ui| { panels::prefs::open(ui.ctx()); panels::welcome::welcome(ui, &mut ed); panels::prefs::frame(&ui.ctx().clone()) }), &dir.join("janela-00-preferencias-en.png"));
        crate::ds::texts::trocar_idioma(0);
        let _ = std::fs::remove_dir_all(&tmp);
        let mut ed = Ed { recent: vec![], doc: Some(Doc::open(&basico, None).unwrap()), selected: Some("player".into()), ..Default::default() };
        ed.say(Level::Info, "Projeto aberto: Meu Jogo");
        ed.say(Level::Ai, "IA: criou moeda");
        ed.say(Level::Warn, "A câmera não segue ninguém");
        ed.say(Level::Error, "scripts/player.rhai:10: função set_postion não existe");
        gravar(&foto(w, h, 4, |ui| janela(ui, &mut ed)), &dir.join("janela-01-cena.png"));
        // Alto-falante ao lado do Jogar: som ligado e silenciado.
        for (mudo, nome) in [(false, "barra-som-ligado.png"), (true, "barra-som-mudo.png")] {
            ed.muted = mudo;
            gravar(&foto(w, crate::ds::tokens::size::TOOLBAR, 4, |ui| panels::toolbar::toolbar(ui, &mut ed)), &dir.join(nome));
        }
        ed.muted = false;
        ed.problems = true;
        gravar(&foto(w, h, 4, |ui| janela(ui, &mut ed)), &dir.join("janela-02-problemas.png"));
        ed.problems = false;
        ed.show_ai = true;
        gravar(&foto(w, h, 6, |ui| janela(ui, &mut ed)), &dir.join("janela-03-ia.png"));
        ed.show_ai = false;
        panels::code::open_code(&mut ed, "scripts/player.rhai");
        panels::code::open_code(&mut ed, "scripts/coin.rhai");
        ed.tab = Tab::Code;
        gravar(&foto(w, h, 4, |ui| { panels::files::set_files(ui.ctx(), true); janela(ui, &mut ed) }), &dir.join("janela-04-codigo.png"));
        ed.tab = Tab::Scene;
        ed.mode = Mode::Play;
        gravar(&foto(w, h, 4, |ui| { panels::files::set_files(ui.ctx(), false); janela(ui, &mut ed) }), &dir.join("janela-05-jogando.png"));
        ed.mode = Mode::Edit;
        ed.build.open = true;
        gravar(&foto(w, h, 4, |ui| janela(ui, &mut ed)), &dir.join("janela-06-build.png"));
        ed.build.open = false;
        panels::project::open(&mut ed);
        gravar(&foto(w, h, 6, |ui| { janela(ui, &mut ed); panels::project::show(&ui.ctx().clone(), &mut ed) }), &dir.join("janela-07-config.png"));
        // Cada pagina das Configuracoes, com alguns servicos preenchidos.
        panels::project::set_services(&mut ed, serde_json::json!({
            "firebase": {"android": "config/google-services.json", "analytics": true, "crashlytics": true, "remote_config": true},
            "remote_defaults": {"vidas_max": 5, "anuncio_a_cada_fases": 3},
            "admob": {"android_app_id": "ca-app-pub-3940256099942544~3347511713", "units": {"rewarded": {"android": "ca-app-pub-3940256099942544/5224354917"}}},
            "store": {"products": [{"id": "moedas_100", "kind": "consumable"}, {"id": "sem_anuncios", "kind": "permanent"}]},
            "push": {"local": true}}));
        use panels::project::Page;
        for (n, page) in [(1, Page::Android), (2, Page::Ios), (3, Page::Signing), (4, Page::Firebase), (5, Page::Ads), (6, Page::Store), (7, Page::Push), (8, Page::Login)] {
            ed.project.page = page;
            gravar(&foto(w, h, 6, |ui| { janela(ui, &mut ed); panels::project::show(&ui.ctx().clone(), &mut ed) }), &dir.join(format!("janela-07-config-{n}-{page:?}.png")));
        }
    }
}
