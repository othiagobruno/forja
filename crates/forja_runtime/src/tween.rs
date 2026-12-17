//! Movimento suave pedido por script: vai ate um lugar, giro ou tamanho em alguns segundos.
use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind { Move, Turn, Size }
struct Track { from: Transform, to: Transform, at: f32, secs: f32, ease: Ease }
/// Um movimento por tipo; pedir outro do mesmo tipo troca o anterior.
#[derive(Component, Default)]
pub struct Tween([Option<Track>; 3]);

pub const EASES: &str = "linear, smooth, in, out, back, bounce, elastic";
pub type Ease = fn(f32) -> f32;
pub fn smooth(k: f32) -> f32 { k * k * (3.0 - 2.0 * k) }
/// Curva de 0 a 1 pelo nome.
pub fn ease(name: &str) -> Option<Ease> {
    Some(match name {
        "linear" => |k| k,
        "smooth" => smooth,
        "in" => |k| k * k,
        "out" => |k| k * (2.0 - k),
        "back" => |k| { let x = k - 1.0; 1.0 + x * x * (2.70158 * x + 1.70158) },
        "bounce" => |k| {
            let hop = |c: f32, base: f32| 7.5625 * (k - c / 2.75) * (k - c / 2.75) + base;
            match k * 2.75 { x if x < 1.0 => hop(0.0, 0.0), x if x < 2.0 => hop(1.5, 0.75), x if x < 2.5 => hop(2.25, 0.9375), _ => hop(2.625, 0.984375) }
        },
        "elastic" => |k| if k <= 0.0 || k >= 1.0 { k } else { 2f32.powf(-10.0 * k) * ((10.0 * k - 0.75) * std::f32::consts::TAU / 3.0).sin() + 1.0 },
        _ => return None,
    })
}

pub fn plugin(app: &mut App) { app.add_systems(FixedUpdate, run.after(script::run).run_if(running)); }

pub fn start(world: &mut World, e: Entity, kind: Kind, to: Vec3, secs: f32, ease: Ease) {
    let Some(from) = world.get::<Transform>(e).copied() else { return };
    let mut end = from;
    match kind {
        Kind::Move => end.translation = to,
        Kind::Turn => {
            end.rotation = spawn::rotation(to.into());
            // Os dois sinais dizem o mesmo giro; este e o caminho mais curto.
            if from.rotation.dot(end.rotation) < 0.0 { end.rotation = -end.rotation; }
        }
        Kind::Size => end.scale = to.max(Vec3::splat(0.001)),
    }
    let mut w = world.entity_mut(e);
    if !w.contains::<Tween>() { w.insert(Tween::default()); }
    w.get_mut::<Tween>().unwrap().0[kind as usize] = Some(Track { from, to: end, at: 0.0, secs: secs.max(0.0), ease });
}
/// Interrompe no lugar em que esta.
pub fn stop(world: &mut World, e: Entity, kind: Kind) {
    let Some(mut t) = world.get_mut::<Tween>(e) else { return };
    if t.0[kind as usize].take().is_none() { return; }
    if kind == Kind::Move && let Some(mut v) = world.get_mut::<LinearVelocity>(e) { v.0 = Vec3::ZERO; }
    if kind == Kind::Turn && let Some(mut v) = world.get_mut::<AngularVelocity>(e) { v.0 = Vec3::ZERO; }
}

/// `k` pode passar de 1 (back, elastic), por isso nao usa slerp limitado.
fn mix(t: &Track, at: f32) -> Transform {
    let k = if t.secs <= 0.0 { 1.0 } else { (t.ease)((at / t.secs).clamp(0.0, 1.0)) };
    let turn = (t.to.rotation * t.from.rotation.inverse()).to_scaled_axis();
    Transform {
        translation: t.from.translation + (t.to.translation - t.from.translation) * k,
        rotation: Quat::from_scaled_axis(turn * k) * t.from.rotation,
        scale: (t.from.scale + (t.to.scale - t.from.scale) * k).max(Vec3::splat(0.001)),
    }
}

type Item<'a> = (&'a mut Tween, &'a mut Transform, Option<&'a RigidBody>, Option<&'a mut LinearVelocity>, Option<&'a mut AngularVelocity>, Has<ChildOf>);
pub fn run(mut q: Query<Item>, time: Res<Time<Fixed>>) {
    let dt = time.timestep().as_secs_f32();
    for (mut tw, mut t, body, mut lin, mut ang, child) in &mut q {
        if tw.0.iter().all(Option::is_none) { continue; }
        // Um corpo anda por velocidade, para empurrar e carregar o que encosta nele.
        let dynamic = matches!(body, Some(RigidBody::Dynamic));
        let moves = !child && matches!(body, Some(RigidBody::Dynamic | RigidBody::Kinematic));
        for (i, slot) in tw.0.iter_mut().enumerate() {
            let Some(tr) = slot else { continue };
            let done = tr.at >= tr.secs - dt * 0.01;
            let before = mix(tr, tr.at);
            tr.at += dt;
            let now = mix(tr, tr.at);
            match i {
                0 if moves => if let Some(v) = &mut lin {
                    // Um corpo dinamico barrado no caminho empurra com forca limitada em vez de atravessar.
                    let late = before.translation - t.translation;
                    let late = if dynamic { late.clamp_length_max(0.05) } else { late };
                    v.0 = if done { Vec3::ZERO } else { (now.translation - before.translation + late) / dt };
                    if done && !dynamic { t.translation = tr.to.translation; }
                },
                1 if moves => if let Some(v) = &mut ang {
                    let d = now.rotation * t.rotation.inverse();
                    v.0 = if done { Vec3::ZERO } else { (if d.w < 0.0 { -d } else { d }).to_scaled_axis() / dt };
                    if done && !dynamic { t.rotation = tr.to.rotation; }
                },
                0 => t.translation = now.translation,
                1 => t.rotation = now.rotation,
                _ => t.scale = now.scale,
            }
            if done { *slot = None; }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn eases_start_at_zero_and_end_at_one() {
        for n in super::EASES.split(", ") {
            let e = super::ease(n).unwrap();
            assert!(e(0.0).abs() < 1e-4 && (e(1.0) - 1.0).abs() < 1e-3, "{n}: {} {}", e(0.0), e(1.0));
            // Sem saltos no caminho.
            for i in 0..1000 { let k = i as f32 / 1000.0; assert!((e(k + 0.001) - e(k)).abs() < 0.02, "{n} em {k}"); }
        }
    }
}
