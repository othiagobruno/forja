//! Medidor por fase do quadro (frente "1500 objetos"). Liga com `perf::plugin`; desligado nao custa nada.
//!
//! No mundo principal, marcas de relogio entre as etapas do Bevy:
//! - entrada: First e PreUpdate (janela, teclado, egui le a entrada);
//! - fixo: passos de 60 Hz (scripts, fisica, veiculo);
//! - update: Update (editor, live, efeitos);
//! - post: PostUpdate (Transform, visibilidade, fim do egui e o desenho dos paineis);
//! - fora: o que sobra do intervalo entre quadros (extracao para o render e espera pela thread do render).
//!
//! No mundo do render (outra thread): preparo (extract ate o Prepare), grafo (gravar os comandos) e a
//! espera pela placa de video no fim (no Mac o Bevy nao mede tempo de GPU; esperar a placa terminar da o
//! quanto a GPU passou da CPU). O preparo se divide em r_assets (formas, imagens), r_especializar (views e
//! pipelines), r_janela (pegar a imagem da janela no macOS: espera a tela ou a placa), r_fila (cada objeto em cada view),
//! r_ordenar e r_preparar (lotes e buffers). "paineis" e o tempo dos sistemas marcados com `ui_start`/`ui_end`.
use bevy::{app::MainScheduleOrder, ecs::schedule::ScheduleLabel, prelude::*, render::{Render, RenderApp, RenderSystems, renderer::RenderDevice, render_resource::PollType}};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use bevy::platform::time::Instant;

#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Marca(u8);

/// Nomes das fases, na ordem do relatorio.
pub const FASES: [&str; 18] = ["quadro", "entrada", "fixo", "update", "post", "fora", "render_preparo", "render_grafo", "gpu_espera", "paineis",
    "r_assets", "r_especializar", "r_fila", "r_ordenar", "r_preparar", "r_janela", "p_transform", "p_visibilidade"];

/// Amostras em ms, uma linha por quadro, na ordem de `FASES`.
#[derive(Resource, Default, Clone)]
pub struct Perf { pub rows: Vec<[f32; 18]>, marks: [Option<Instant>; 6], render: Shared, ui: Option<Instant>, ui_ms: f32, post: [Option<Instant>; 4] }

#[derive(Default, Clone)]
struct Shared(Arc<Mutex<[f32; 9]>>);

#[derive(Resource, Clone)]
struct RenderSide { shared: Shared, start: Option<Instant>, graph: Option<Instant>, steps: [Option<Instant>; 5] }

/// `wait_gpu`: no fim de cada quadro do render, espera a placa terminar (mede a GPU, mas tira o
/// paralelismo entre CPU e GPU; use so para medir).
pub fn plugin(app: &mut App, wait_gpu: bool) {
    let perf = Perf::default();
    let shared = perf.render.clone();
    app.insert_resource(perf);
    {
        let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
        order.insert_before(First, Marca(0));
        order.insert_after(PreUpdate, Marca(1));
        order.insert_after(RunFixedMainLoop, Marca(2));
        order.insert_after(Update, Marca(3));
        order.insert_after(PostUpdate, Marca(4));
        order.insert_after(Last, Marca(5));
    }
    for i in 0..6u8 { app.add_systems(Marca(i), move |mut p: ResMut<Perf>| mark(&mut p, i as usize)); }
    {
        use bevy::{camera::visibility::VisibilitySystems, transform::TransformSystems};
        let at = |k: usize| move |mut p: ResMut<Perf>| p.post[k] = Some(Instant::now());
        app.add_systems(PostUpdate, (at(0).before(TransformSystems::Propagate), at(1).after(TransformSystems::Propagate),
            at(2).before(VisibilitySystems::CheckVisibility), at(3).after(VisibilitySystems::CheckVisibility)));
    }
    if let Some(r) = app.get_sub_app_mut(RenderApp) {
        r.insert_resource(RenderSide { shared, start: None, graph: None, steps: [None; 5] });
        r.add_systems(Render, (
            (|mut s: ResMut<RenderSide>| s.start = Some(Instant::now())).in_set(RenderSystems::ExtractCommands),
            (|mut s: ResMut<RenderSide>| s.graph = Some(Instant::now())).in_set(RenderSystems::Render).before(bevy::render::renderer::render_system),
            (|mut s: ResMut<RenderSide>| s.steps[0] = Some(Instant::now())).after(RenderSystems::PrepareMeshes).before(RenderSystems::CreateViews),
            (|mut s: ResMut<RenderSide>| s.steps[1] = Some(Instant::now())).after(RenderSystems::Specialize).before(RenderSystems::PrepareViews),
            (|mut s: ResMut<RenderSide>| s.steps[4] = Some(Instant::now())).after(RenderSystems::PrepareViews).before(RenderSystems::Queue),
            (|mut s: ResMut<RenderSide>| s.steps[2] = Some(Instant::now())).after(RenderSystems::Queue).before(RenderSystems::PhaseSort),
            (|mut s: ResMut<RenderSide>| s.steps[3] = Some(Instant::now())).after(RenderSystems::PhaseSort).before(RenderSystems::Prepare),
            (move |mut s: ResMut<RenderSide>, d: Res<RenderDevice>| {
                let end = Instant::now();
                let gpu = if wait_gpu { let _ = d.poll(PollType::wait_indefinitely()); end.elapsed().as_secs_f32() * 1000.0 } else { 0.0 };
                let (Some(a), Some(g), [Some(m), Some(sp), Some(q), Some(o), Some(v)]) = (s.start, s.graph, s.steps) else { return };
                *s.shared.0.lock().unwrap() = [ms(g - a), ms(end - g), gpu, ms(m - a), ms(sp - m), ms(q - v), ms(o - q), ms(g - o), ms(v - sp)];
                s.start = None;
            }).in_set(RenderSystems::PostCleanup),
        ));
    }
}

fn ms(d: std::time::Duration) -> f32 { d.as_secs_f32() * 1000.0 }
fn span(a: Option<Instant>, b: Option<Instant>) -> f32 { match (a, b) { (Some(a), Some(b)) if b > a => ms(b - a), _ => 0.0 } }

fn mark(p: &mut Perf, i: usize) {
    let now = Instant::now();
    if i == 0 && let (Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)) = (p.marks[0], p.marks[1], p.marks[2], p.marks[3], p.marks[4], p.marks[5]) {
        let r = *p.render.0.lock().unwrap();
        let row = [ms(now - a), ms(b - a), ms(c - b), ms(d - c), ms(e - d), ms(now - f) + ms(f - e), r[0], r[1], r[2], p.ui_ms, r[3], r[4], r[5], r[6], r[7], r[8], span(p.post[0], p.post[1]), span(p.post[2], p.post[3])];
        p.ui_ms = 0.0;
        p.rows.push(row);
        if p.rows.len() > 10_000 { p.rows.drain(..5_000); }
    }
    p.marks[i] = Some(now);
}

/// Media e p95 de cada fase desde o ultimo `reset`.
pub fn report(p: &Perf) -> Value {
    let mut out = serde_json::Map::new();
    for (k, name) in FASES.iter().enumerate() {
        let mut v: Vec<f32> = p.rows.iter().map(|r| r[k]).collect();
        if v.is_empty() { continue; }
        v.sort_by(f32::total_cmp);
        let avg = v.iter().sum::<f32>() / v.len() as f32;
        out.insert(name.to_string(), json!({"media": r2(avg), "p95": r2(v[v.len() * 95 / 100])}));
    }
    out.insert("quadros".into(), json!(p.rows.len()));
    Value::Object(out)
}

pub fn reset(p: &mut Perf) { p.rows.clear(); }

/// Em volta de um sistema de interface (paineis do editor): soma o tempo dele na coluna "paineis".
pub fn ui_start(p: Option<ResMut<Perf>>) { if let Some(mut p) = p { p.ui = Some(Instant::now()); } }
pub fn ui_end(p: Option<ResMut<Perf>>) { if let Some(mut p) = p && let Some(t) = p.ui.take() { p.ui_ms += ms(t.elapsed()); } }

fn r2(v: f32) -> f64 { (v as f64 * 100.0).round() / 100.0 }

/// Chaves de teste da frente "1500 objetos", desligadas por padrao ate a medida provar o ganho:
/// - `FORJA_X_RETIDO=1`: todo objeto com malha ganha `NoCpuCulling`. A visibilidade dele sai da checagem
///   de todo quadro e so e revista quando ela muda (o Bevy guarda numa tabela); o corte pela camera
///   fica com a placa, que hoje esta folgada.
/// - `FORJA_X_SEM_INDIRETO=1`: cameras com `NoIndirectDrawing` (lotes montados na CPU, sem o passo
///   de computacao na placa), para comparar o custo de "r_preparar".
pub fn switches(app: &mut App) {
    let on = |k: &str| std::env::var(k).is_ok_and(|v| v == "1");
    switches_with(app, on("FORJA_X_RETIDO"), on("FORJA_X_SEM_INDIRETO"));
}

fn switches_with(app: &mut App, retido: bool, sem_indireto: bool) {
    if retido {
        app.add_systems(PostUpdate, (|mut cmd: Commands, q: Query<Entity, (Added<Mesh3d>, Without<bevy::camera::visibility::NoCpuCulling>)>| {
            for e in &q { cmd.entity(e).try_insert(bevy::camera::visibility::NoCpuCulling); }
        }).before(bevy::camera::visibility::VisibilitySystems::CheckVisibility));
    }
    if sem_indireto {
        app.add_systems(PostUpdate, |mut cmd: Commands, q: Query<Entity, (Added<Camera3d>, Without<bevy::render::view::NoIndirectDrawing>)>| {
            for e in &q { cmd.entity(e).try_insert(bevy::render::view::NoIndirectDrawing); }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chave_retido_marca_so_quem_tem_malha() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        switches_with(&mut app, true, false);
        let malha = app.world_mut().spawn(Mesh3d(Handle::default())).id();
        let solto = app.world_mut().spawn(Transform::default()).id();
        app.update();
        assert!(app.world().get::<bevy::camera::visibility::NoCpuCulling>(malha).is_some());
        assert!(app.world().get::<bevy::camera::visibility::NoCpuCulling>(solto).is_none());
    }

    #[test]
    fn mede_as_fases_do_mundo_principal() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        plugin(&mut app, false);
        app.add_systems(Update, || std::thread::sleep(std::time::Duration::from_millis(3)));
        for _ in 0..5 { app.update(); }
        let p = app.world().resource::<Perf>();
        assert_eq!(p.rows.len(), 4, "o primeiro quadro so abre as marcas");
        let r = report(p);
        assert!(r["update"]["media"].as_f64().unwrap() >= 2.9, "{r}");
        assert!(r["quadro"]["media"].as_f64().unwrap() >= r["update"]["media"].as_f64().unwrap());
    }
}
