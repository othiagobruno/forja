//! Rede de caminhos (`path_graph`) na aba Cena, com o objeto selecionado: pontos numerados (o numero e o
//! que os links usam, a partir de 0), ligacoes como linhas, com seta nas de mao unica. Arrastar um ponto
//! move no chao (Shift sobe e desce) e vira um passo de desfazer; clicar numa linha poe um ponto nela;
//! clicar num ponto escolhe e Delete apaga (com as ligacoes dele). Desenho parado: so existe com o objeto
//! selecionado e nada pede quadro (LEVE). As contas ficam separadas do desenho para os testes.
use crate::ds::{texts, tokens::{color as tk, text as tt}};
use bevy::{math::{Affine3A, Vec3}, prelude::Ray3d};
use bevy_egui::egui::{self, Align2, FontId, Pos2, Stroke};
use forja_core::{PathGraph, PathLink};

/// Escolha e arrasto na rede, guardados na memoria do egui (somem com o objeto).
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Estado {
    /// Objeto dono da rede
    pub id: String,
    /// Ponto escolhido (Delete apaga)
    pub sel: Option<usize>,
    /// Ponto sendo arrastado e onde ele esta no mundo
    pub drag: Option<(usize, Vec3)>,
}
fn eid() -> egui::Id { egui::Id::new("rede-caminhos") }
pub fn estado(ctx: &egui::Context) -> Estado { ctx.data(|d| d.get_temp(eid())).unwrap_or_default() }
fn guardar(ctx: &egui::Context, e: Estado) { ctx.data_mut(|d| d.insert_temp(eid(), e)); }

/// Ha um ponto escolhido na rede do objeto `id`? (Delete apaga o ponto, nao o objeto.)
pub fn tem_ponto(ctx: &egui::Context, id: Option<&str>) -> bool { let e = estado(ctx); e.sel.is_some() && id == Some(e.id.as_str()) }
/// Esquece o ponto escolhido (outro objeto, clique fora).
pub fn soltar(ctx: &egui::Context) { guardar(ctx, Estado::default()); }

/// O que a pessoa fez na rede neste quadro. Coordenadas locais do objeto, em metros.
#[derive(Debug, PartialEq)]
pub enum Mudanca {
    /// Arrastando: o ponto esta aqui agora (sem passo de desfazer ainda)
    Mover(usize, [f32; 3]),
    /// Soltou o ponto: fecha o passo de desfazer
    Soltou,
    /// Clique na ligacao: novo ponto nela
    Inserir(usize, [f32; 3]),
    /// Delete com um ponto escolhido
    Apagar(usize),
}

/// Poe um ponto novo no meio da ligacao `link`: ela vira duas, com o mesmo sentido, velocidade e prioridade.
pub fn inserir(net: &mut PathGraph, link: usize, at: [f32; 3]) -> Option<usize> {
    let l = net.links.get(link)?.clone();
    let n = net.points.len() as u32;
    net.points.push(at);
    net.links[link] = PathLink { b: n, ..l.clone() };
    net.links.insert(link + 1, PathLink { a: n, ..l });
    Some(n as usize)
}

/// Apaga o ponto e as ligacoes dele; os numeros dos pontos depois dele descem um.
pub fn apagar(net: &mut PathGraph, idx: usize) {
    if idx >= net.points.len() { return; }
    net.points.remove(idx);
    let i = idx as u32;
    net.links.retain(|l| l.a != i && l.b != i);
    for l in &mut net.links {
        if l.a > i { l.a -= 1; }
        if l.b > i { l.b -= 1; }
    }
}

fn round3(v: Vec3) -> [f32; 3] { v.to_array().map(|x| (x * 1000.0).round() / 1000.0) }

/// Distancia do ponto `p` ao segmento `a`-`b` na tela, e onde (0 = em a, 1 = em b).
fn seg(p: Pos2, a: Pos2, b: Pos2) -> (f32, f32) {
    let ab = b - a;
    let t = if ab.length_sq() < 1e-6 { 0.0 } else { ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0) };
    ((a + ab * t).distance(p), t)
}

/// Desenha a rede e trata o mouse. `to_world` leva do local do objeto ao mundo; `show` projeta na tela e
/// `ray_at` faz o raio de um ponto da tela. Devolve se o mouse esta em cima de algo da rede (para o clique
/// nao escolher outro objeto) e as mudancas.
#[allow(clippy::too_many_arguments)] // mesmo jeito do trilho: pintor, entrada, rede, projecao e teclas
pub fn rede(p: &egui::Painter, ui: &egui::Ui, r: &egui::Response, id: &str, net: &PathGraph, to_world: Affine3A, show: &impl Fn(Vec3) -> Option<Pos2>, ray_at: &impl Fn(Pos2) -> Option<Ray3d>, mouse: Option<Pos2>, shift: bool, edit: bool) -> (bool, Vec<Mudanca>) {
    let ctx = ui.ctx().clone();
    let mut e = estado(&ctx);
    if e.id != id { e = Estado { id: id.into(), ..Default::default() }; }
    let mut out = vec![];
    let col = tk::SUCCESS;
    let dragging = e.drag;
    let world = |i: usize| -> Vec3 { dragging.filter(|d| d.0 == i).map(|d| d.1).unwrap_or_else(|| to_world.transform_point3(Vec3::from(net.points[i]))) };
    let screen: Vec<Option<Pos2>> = (0..net.points.len()).map(|i| show(world(i))).collect();
    let near_point = |m: Pos2| screen.iter().enumerate().filter_map(|(i, q)| q.map(|q| (i, q.distance(m)))).filter(|x| x.1 < 9.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
    // Ligacoes: linha; mao unica ganha seta no meio, apontando de a para b.
    let mut link_hot = None;
    for (k, l) in net.links.iter().enumerate() {
        let (Some(Some(a)), Some(Some(b))) = (screen.get(l.a as usize), screen.get(l.b as usize)) else { continue };
        let (a, b) = (*a, *b);
        let near = edit && mouse.is_some_and(|m| near_point(m).is_none() && seg(m, a, b).0 < 6.0);
        if near && link_hot.is_none() { link_hot = Some(k); }
        let s = Stroke::new(if near { 3.5 } else { 2.0 }, if near { tk::WARNING } else { col });
        p.line_segment([a, b], s);
        if l.one_way && a.distance(b) > 24.0 {
            let dir = (b - a).normalized();
            let side = egui::vec2(-dir.y, dir.x);
            let tip = a + (b - a) * 0.5 + dir * 6.0;
            p.add(egui::Shape::convex_polygon(vec![tip, tip - dir * 12.0 + side * 6.0, tip - dir * 12.0 - side * 6.0], s.color, Stroke::NONE));
        }
    }
    // Pontos com o numero.
    let mut hot = link_hot.is_some();
    for (i, q) in screen.iter().enumerate() {
        let Some(q) = *q else { continue };
        let near = mouse.is_some_and(|m| m.distance(q) < 9.0);
        hot |= near;
        let on = e.sel == Some(i) || e.drag.is_some_and(|d| d.0 == i);
        p.circle(q, if near || on { 8.5 } else { 7.0 }, tk::BG_ELEVATED, Stroke::new(2.0, if on { tk::WARNING } else { col }));
        p.text(q, Align2::CENTER_CENTER, i.to_string(), FontId::proportional(tt::CAPTION), tk::TEXT_PRIMARY);
    }
    if let Some(q) = screen.iter().flatten().next() {
        let t = texts::cena::DICA_CAMINHOS.get();
        let g = p.layout(t.into(), FontId::proportional(tt::SMALL), tk::TEXT_PRIMARY, 260.0);
        let at = *q + egui::vec2(14.0, -14.0 - g.size().y);
        p.rect_filled(egui::Rect::from_min_size(at - egui::vec2(6.0, 3.0), g.size() + egui::vec2(12.0, 6.0)), 6.0, tk::BG_ELEVATED.gamma_multiply(0.92));
        p.galley(at, g, tk::TEXT_PRIMARY);
    }
    if !edit { guardar(&ctx, e); return (false, out); }
    // Comeca a arrastar um ponto.
    if r.drag_started_by(egui::PointerButton::Primary) && let Some(i) = ui.input(|x| x.pointer.press_origin()).and_then(near_point) {
        e.drag = Some((i, world(i)));
        e.sel = Some(i);
    }
    // Arrastando: no chao, na altura em que o ponto estava; com Shift, sobe e desce num plano em pe.
    if let Some((i, at)) = e.drag.as_mut() && r.dragged() && let Some(ray) = mouse.and_then(ray_at) {
        let (o, dir) = (ray.origin, *ray.direction);
        if shift {
            let n = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
            let den = dir.dot(n);
            if den.abs() > 1e-4 { let k = (*at - o).dot(n) / den; if k > 0.0 { at.y = (o + dir * k).y; } }
        } else if dir.y.abs() > 1e-4 {
            let k = (at.y - o.y) / dir.y;
            if k > 0.0 { let h = o + dir * k; (at.x, at.z) = (h.x, h.z); }
        }
        out.push(Mudanca::Mover(*i, round3(to_world.inverse().transform_point3(*at))));
    }
    if e.drag.is_some() && !r.dragged() { e.drag = None; out.push(Mudanca::Soltou); }
    // Clique: num ponto escolhe; numa ligacao poe um ponto ali; fora, esquece o ponto.
    if r.clicked() && let Some(m) = mouse {
        if let Some(i) = near_point(m) { e.sel = Some(i); }
        else if let Some(k) = link_hot {
            let l = &net.links[k];
            let (a, b) = (screen[l.a as usize].unwrap(), screen[l.b as usize].unwrap());
            let t = seg(m, a, b).1;
            let w = world(l.a as usize).lerp(world(l.b as usize), t);
            out.push(Mudanca::Inserir(k, round3(to_world.inverse().transform_point3(w))));
            e.sel = Some(net.points.len());
        } else { e.sel = None; }
    }
    // Delete com um ponto escolhido apaga o ponto (o app nao apaga o objeto nesse caso).
    if let Some(i) = e.sel && !ui.ctx().egui_wants_keyboard_input() && ui.input_mut(|x| x.consume_key(egui::Modifiers::NONE, egui::Key::Delete) || x.consume_key(egui::Modifiers::NONE, egui::Key::Backspace)) {
        out.push(Mudanca::Apagar(i));
        e.sel = None;
    }
    guardar(&ctx, e);
    (hot, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::Dir3;
    use bevy_egui::egui::{Event, PointerButton, RawInput, Rect, pos2, vec2};

    fn net() -> PathGraph {
        let mut g: PathGraph = serde_json::from_value(serde_json::json!({"points": [[0, 0, 0], [10, 0, 0], [10, 0, 10]], "links": [{"a": 0, "b": 1, "one_way": true, "priority": 2}, {"a": 1, "b": 2}]})).unwrap();
        g.side = 0.0;
        g
    }
    #[test]
    fn inserir_divide_a_ligacao_e_guarda_o_sentido() {
        let mut g = net();
        assert_eq!(inserir(&mut g, 0, [5.0, 0.0, 0.0]), Some(3));
        assert_eq!(g.points.len(), 4);
        assert_eq!((g.links[0].a, g.links[0].b, g.links[1].a, g.links[1].b), (0, 3, 3, 1));
        assert!(g.links[0].one_way && g.links[1].one_way && g.links[1].priority == 2, "mesmo sentido e prioridade");
        assert_eq!((g.links[2].a, g.links[2].b), (1, 2), "a outra ligacao nao muda");
    }
    #[test]
    fn apagar_tira_as_ligacoes_e_renumera() {
        let mut g = net();
        apagar(&mut g, 1);
        assert_eq!(g.points, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 10.0]]);
        assert!(g.links.is_empty(), "as duas ligacoes usavam o ponto 1");
        let mut g = net();
        apagar(&mut g, 0);
        assert_eq!((g.links.len(), g.links[0].a, g.links[0].b), (1, 0, 1), "o 1 virou 0 e o 2 virou 1");
    }

    /// Vista de cima: 1 m = 20 px, origem em (100, 100). O raio desce de 50 m de altura.
    const S: f32 = 20.0;
    fn show(v: Vec3) -> Option<Pos2> { Some(pos2(100.0 + v.x * S, 100.0 + v.z * S)) }
    fn ray(m: Pos2) -> Option<Ray3d> { Some(Ray3d::new(Vec3::new((m.x - 100.0) / S, 50.0, (m.y - 100.0) / S), Dir3::NEG_Y)) }

    /// Robo do egui: um quadro com os eventos dados; devolve as mudancas.
    fn quadro(ctx: &egui::Context, g: &PathGraph, ev: Vec<Event>, shift: bool) -> Vec<Mudanca> {
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0))), events: ev, ..Default::default() };
        let mut out = vec![];
        ctx.run_ui(input, |ui| {
            let r = ui.allocate_rect(ui.max_rect(), egui::Sense::click_and_drag());
            let mouse = ui.input(|i| i.pointer.interact_pos());
            out = rede(&ui.painter().clone(), ui, &r, "rede", g, Affine3A::IDENTITY, &show, &ray, mouse, shift, true).1;
        }).textures_delta.clear();
        out
    }
    fn mover(p: Pos2) -> Event { Event::PointerMoved(p) }
    fn botao(p: Pos2, down: bool) -> Event { Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: down, modifiers: Default::default() } }

    #[test]
    fn robo_arrasta_insere_e_apaga() {
        let ctx = egui::Context::default();
        let mut g = net();
        // Arrasta o ponto 1 (tela 300,100) para (300,200): 5 m para o lado no chao.
        quadro(&ctx, &g, vec![mover(pos2(300.0, 100.0))], false);
        quadro(&ctx, &g, vec![botao(pos2(300.0, 100.0), true)], false);
        let mut fim = None;
        for y in [120.0, 160.0, 200.0] {
            for m in quadro(&ctx, &g, vec![mover(pos2(300.0, y))], false) { if let Mudanca::Mover(i, at) = m { fim = Some((i, at)); } }
        }
        assert_eq!(fim, Some((1, [10.0, 0.0, 5.0])), "o ponto anda no chao com o mouse");
        let soltou = quadro(&ctx, &g, vec![botao(pos2(300.0, 200.0), false)], false);
        assert!(soltou.contains(&Mudanca::Soltou), "soltar fecha o passo de desfazer: {soltou:?}");
        g.points[1] = [10.0, 0.0, 5.0];
        // Clique no meio da ligacao 0 (de 0,0 a 10,5): poe um ponto ali.
        quadro(&ctx, &g, vec![mover(pos2(200.0, 150.0))], false);
        let ins = quadro(&ctx, &g, vec![botao(pos2(200.0, 150.0), true), botao(pos2(200.0, 150.0), false)], false);
        assert_eq!(ins, vec![Mudanca::Inserir(0, [5.0, 0.0, 2.5])]);
        assert_eq!(estado(&ctx).sel, Some(3), "o ponto novo fica escolhido");
        // Delete apaga o ponto escolhido.
        let del = quadro(&ctx, &g, vec![Event::Key { key: egui::Key::Delete, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }], false);
        assert_eq!(del, vec![Mudanca::Apagar(3)]);
        assert!(!tem_ponto(&ctx, Some("rede")));
    }

    /// Rede grande (500 pontos, como as calcadas de test_scenes/paths): o desenho de um quadro fica abaixo de 3 ms
    /// mesmo sem otimizar (so acontece quando a tela redesenha; parado, nada roda).
    #[test]
    fn rede_grande_desenha_rapido() {
        let pts: Vec<serde_json::Value> = (0..500).map(|i| serde_json::json!([(i % 25) as f32, 0.0, (i / 25) as f32])).collect();
        let links: Vec<serde_json::Value> = (0..499).map(|i| serde_json::json!({"a": i, "b": i + 1, "one_way": i % 2 == 0})).collect();
        let g: PathGraph = serde_json::from_value(serde_json::json!({"points": pts, "links": links})).unwrap();
        let ctx = egui::Context::default();
        quadro(&ctx, &g, vec![], false);
        let t = std::time::Instant::now();
        for _ in 0..10 { quadro(&ctx, &g, vec![mover(pos2(150.0, 150.0))], false); }
        let ms = t.elapsed().as_secs_f64() * 100.0;
        eprintln!("rede de 500 pontos: {ms:.2} ms por quadro ({})", if cfg!(debug_assertions) { "debug" } else { "release" });
        assert!(ms < if cfg!(debug_assertions) { 30.0 } else { 3.0 }, "{ms} ms");
    }
    /// Foto da rede (FORJA_FOTOS): pontos numerados, setas de mao unica e a dica.
    #[test]
    fn foto_da_rede() {
        let Some(dir) = crate::ds::photo::pasta() else { return };
        let g: PathGraph = serde_json::from_value(serde_json::json!({"points": [[0, 0, 0], [12, 0, 0], [12, 0, 8], [0, 0, 8], [6, 0, 14]], "links": [
            {"a": 0, "b": 1, "one_way": true}, {"a": 1, "b": 2, "one_way": true}, {"a": 2, "b": 3, "one_way": true}, {"a": 3, "b": 0, "one_way": true}, {"a": 2, "b": 4}, {"a": 3, "b": 4}]})).unwrap();
        let img = crate::ds::photo::foto(600.0, 420.0, 3, |ui| {
            let r = ui.allocate_rect(ui.max_rect(), egui::Sense::click_and_drag());
            ui.ctx().data_mut(|d| d.insert_temp(eid(), Estado { id: "rede".into(), sel: Some(2), drag: None }));
            rede(&ui.painter().clone(), ui, &r, "rede", &g, Affine3A::from_translation(Vec3::new(1.5, 0.0, 1.5)), &|v| show(v), &ray, None, false, true);
        });
        crate::ds::photo::gravar(&img, &dir.join("cena-rede-de-caminhos.png"));
    }
}
