//! Camera de cinema (`camera_rig`, docs/EFFECTS.md): segue com suavidade, folga, adianto e limites, olha para
//! um objeto, treme, faz zoom suave, passa para o ponto de vista de outro objeto e cobre a tela com uma cor (fade).
//!
//! A camera guarda a pose "de casa" (a que seguir e olhar calculam) separada da que aparece: a tremida e a
//! troca de camera se somam por cima e nunca entram na conta do seguir. Quem mexe na camera por fora (script,
//! move_to) vira a nova casa. No editor parado nada disto roda.
//!
//! O trilho (`camera_rail`) leva a camera por pontos numa curva suave (Catmull-Rom), com velocidade igual em
//! todo o caminho; no fim volta para casa em `blend_time` segundos.
//!
//! `screenshot()` grava um PNG do proximo quadro (no `forja run`, na pasta de saida; no jogo, em `captures`).
//!
//! Cameras virtuais (`virtual_camera`, estilo Cinemachine): a ativa de maior prioridade leva a camera do jogo, com
//! troca suave de `blend` segundos; `camera_use` e a timeline passam na frente das prioridades. Sem nenhuma, nada roda.
use crate::*;
use crate::see_through::{self, SeeThrough};
use forja_core::curve::Curve as Curva;
use std::time::Duration;
use bevy::platform::time::Instant;

/// Pedido de script para a camera.
pub enum Order {
    /// Segue este objeto ("" para de seguir), com a distancia dada ou a atual.
    Follow(String, Option<Vec3>),
    /// Olha para este objeto ("" para de olhar).
    Look(String),
    Shake(f32, f32),
    Zoom(f32, f32),
    /// Vai para o ponto de vista deste objeto em tantos segundos; o id da propria camera volta para casa.
    To(String, f32, Curva),
    /// Cor, alfa final e segundos.
    Fade([f32; 3], f32, f32),
    /// Passeio pelo trilho deste objeto.
    Rail(String),
    /// Para o passeio e volta para casa.
    RailStop,
    /// Plano da lista `shots` ou de `camera_shot`: tipo pronto, objeto, trilho ou a propria camera.
    Plan(core::CameraShot),
    /// Camera lenta: 1 = normal.
    TimeScale(f32),
    /// Tremida pronta pelo nome (explosao, passo, terremoto, batida, leve).
    ShakeKind(String),
    /// Congela o jogo por tantos segundos (do video) no impacto.
    HitStop(f32),
    /// Diretor automatico: escolhe os cortes sozinho. None desliga.
    Director(Option<DirectorSpec>),
    /// Objeto em foco ("" = automatico).
    Focus(String),
    /// Grava o proximo quadro neste arquivo PNG.
    Screenshot(std::path::PathBuf),
    /// Muda a prioridade desta camera virtual.
    Priority(String, i32),
    /// Leva a camera para esta camera virtual, na frente das prioridades ("" volta para elas), com outro blend.
    Use(String, Option<f32>),
    /// Tremida que nasce num objeto: forte perto da camera, nada alem do raio.
    ShakeAt { at: String, shake: Shake, radius: f32 },
    /// Deslocamento de lente da camera do jogo ou de uma camera virtual, em tantos segundos (0 = na hora).
    LensShift(String, Vec2, f32),
}
/// Tremida de `shake_at`: forca e segundos, ou uma pronta pelo nome.
pub enum Shake { Force(f32, f32), Kind(String) }
/// Camera virtual na cena e a prioridade dela agora (o script muda).
#[derive(Component)]
pub struct VCam { def: core::VirtualCamera, priority: i32 }
impl VCam { pub fn new(def: core::VirtualCamera) -> Self { Self { priority: def.priority, def } } }
/// Fotos da tela (screenshot) esperando o quadro.
#[derive(Resource, Default)]
pub struct Captures { queue: Vec<(std::path::PathBuf, u8)> }
impl Captures {
    /// Ha foto pedida que ainda nao saiu: o `forja run` desenha esses quadros.
    pub fn pending(&self) -> bool { !self.queue.is_empty() }
}
/// Pedido do diretor automatico.
pub struct DirectorSpec { pub target: String, pub kinds: Vec<String>, pub min: f32, pub max: f32, pub slow_motion: bool, pub rivals: Vec<String> }
/// Tremidas prontas: forca, segundos, ritmo (1 = normal) e se segura a forca ate o fim.
fn shake_kind(name: &str) -> Option<(f32, f32, f32, bool)> {
    Some(match name {
        "explosao" | "explosão" | "explosion" => (1.0, 0.8, 0.7, false),
        "passo" | "step" => (0.22, 0.15, 1.4, false),
        "terremoto" | "earthquake" => (0.45, 3.0, 0.5, true),
        "batida" | "hit" | "crash" => (0.75, 0.35, 1.2, false),
        "leve" | "light" => (0.2, 0.3, 1.0, false),
        _ => return None,
    })
}
pub const SHAKES: &str = "explosao, passo, terremoto, batida, leve";

/// Tipo pronto de plano: a pose sai do alvo a cada quadro, sem objeto na cena.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { Chase, Side, Top, Low, Orbit, Fixed, Dolly, Crane, Mount, Free }
impl Kind {
    fn parse(s: &str) -> Option<Self> {
        Some(match s { "chase" => Self::Chase, "side" => Self::Side, "top" => Self::Top, "low" => Self::Low, "orbit" => Self::Orbit,
            "fixed" => Self::Fixed, "dolly" => Self::Dolly, "crane" => Self::Crane, "mount" => Self::Mount, "free" => Self::Free, _ => return None })
    }
    /// Distancia, altura e lente (graus) de cada tipo.
    fn defaults(self) -> (f32, f32, f32) {
        match self { Self::Chase => (7.0, 2.4, 60.0), Self::Side => (6.0, 1.2, 50.0), Self::Top => (0.0, 20.0, 50.0), Self::Low => (5.0, 0.35, 75.0),
            Self::Orbit => (8.0, 3.0, 55.0), Self::Fixed => (14.0, 3.0, 40.0), Self::Dolly => (10.0, 1.5, 50.0), Self::Crane => (8.0, 1.0, 55.0),
            // mount: sem `point`, (0, altura, -distancia) no alvo. free: altura so da a inclinacao do comeco.
            Self::Mount => (0.0, 0.0, 60.0), Self::Free => (6.0, 2.0, 55.0) }
    }
}
struct Plan { kind: Kind, target: Entity, d: f32, h: f32, to: Option<f32>, speed: Option<f32>, point: Option<Vec3>, yaw: Option<f32>, clock: f32, theta: Option<f32>, anchor: Option<Vec3>, roll: f32,
    /// orbit e free: dedo deste quadro (fracao da largura da tela), pinca, giro solto (inercia), tempo sem mexer,
    /// inclinacao (ou subida, no orbit) e aproximacao. free: joystick deste quadro.
    drag: Vec2, pinch: f32, spin: f32, idle: f32, pitch: Option<f32>, zoom: f32, walk: Vec2, action: Option<String>, tilt: f32 }
impl Plan {
    /// Pose do plano neste quadro, a partir da pose do alvo `p`. `from` e onde a camera estava (orbit comeca dali).
    fn pose(&mut self, p: Transform, from: Vec3, dt: f32) -> Transform {
        self.clock += dt;
        let f = p.rotation * Vec3::NEG_Z;
        let want = if f.xz().length() > 1e-3 { (-f.x).atan2(-f.z) } else { self.yaw.unwrap_or(0.0) };
        // Os planos que andam com o alvo viram com atraso, como um cinegrafista de verdade.
        let lag = if self.kind == Kind::Chase { 0.35 } else { 0.6 };
        let old = *self.yaw.get_or_insert(want);
        let d = (want - old + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let yaw = old + d * ease_k(dt, lag);
        self.yaw = Some(yaw);
        // Seguindo por tras, inclina ate 5 graus para dentro da curva.
        let rate = if dt > 0.0 { (yaw - old) / dt } else { 0.0 };
        self.roll += (5f32.to_radians() * (rate * 0.8).tanh() - self.roll) * ease_k(dt, 0.2);
        let r = Quat::from_rotation_y(yaw);
        let c = p.translation;
        let look = |pos: Vec3, at: Vec3| { let dir = at - pos; if dir.length() < 1e-4 || dir.normalize().y.abs() > 0.999 { Transform::from_translation(pos) } else { Transform::from_translation(pos).looking_at(at, Vec3::Y) } };
        let ramp = |secs: f32| tween::smooth((self.clock / secs.max(0.01)).clamp(0.0, 1.0));
        match self.kind {
            Kind::Chase => { let mut t = look(c + r * Vec3::new(0.0, self.h, self.d), c + Vec3::Y); t.rotation *= Quat::from_rotation_z(self.roll); t }
            Kind::Side => look(c + r * Vec3::new(self.d, self.h, 0.0), c + Vec3::Y * 0.8),
            Kind::Top => { let mut t = Transform::from_translation(c + Vec3::Y * self.h); t.look_to(Vec3::NEG_Y, r * Vec3::NEG_Z); t }
            Kind::Low => look(c + r * Vec3::new(self.d * 0.5, self.h, -self.d), c + Vec3::Y * 0.5),
            Kind::Orbit => {
                // Gira sozinho em `speed`; arrastar gira e sobe, solto continua um pouco e para, e depois de um tempo
                // sem mexer volta a girar sozinho. Pinca aproxima.
                let spin = self.spin(dt, from, c);
                let lift = self.pitch.get_or_insert(0.0);
                *lift = (*lift + self.drag.y * self.d * 1.5).clamp(0.3 - self.h, self.d * 3.0);
                let (th, d) = (spin, self.d * self.zoom);
                look(c + Vec3::new(th.sin() * d, self.h + *lift, th.cos() * d), c + Vec3::Y * 0.8)
            }
            Kind::Fixed => {
                let a = *self.anchor.get_or_insert(self.point.unwrap_or(c + r * Vec3::new(self.d * 0.35, self.h, -self.d)));
                look(a, c + Vec3::Y * 0.8)
            }
            Kind::Dolly => {
                let dist = self.d + (self.to.unwrap_or(self.d * 0.35) - self.d) * ramp(self.speed.unwrap_or(4.0));
                look(c + r * (Vec3::new(0.35, 0.0, 1.0).normalize() * dist) + Vec3::Y * self.h, c + Vec3::Y * 0.8)
            }
            Kind::Crane => {
                let h = self.h + (self.to.unwrap_or(self.h + 10.0) - self.h) * ramp(self.speed.unwrap_or(5.0));
                look(c + r * Vec3::new(0.0, h, self.d), c + Vec3::Y * 0.8)
            }
            // Presa no alvo: sem atraso, anda, sobe e inclina junto.
            Kind::Mount => Transform { translation: c + p.rotation * self.point.unwrap_or(Vec3::new(0.0, self.h, -self.d)), rotation: p.rotation, scale: Vec3::ONE },
            Kind::Free => {
                // Comeca olhando o alvo; depois o centro so anda pelo joystick: arrastar gira e inclina, pinca aproxima.
                let pivot = self.anchor.get_or_insert(c + Vec3::Y * 0.6);
                let th = self.theta.get_or_insert((from.x - pivot.x).atan2(from.z - pivot.z));
                *th -= self.drag.x * std::f32::consts::PI;
                let pitch = self.pitch.get_or_insert(self.h.atan2(self.d.max(0.1)));
                *pitch = (*pitch + self.drag.y * std::f32::consts::PI * 0.6).clamp(-10f32.to_radians(), 85f32.to_radians());
                let (th, pitch) = (*th, *pitch);
                if self.walk != Vec2::ZERO {
                    let fwd = Vec3::new(-th.sin(), 0.0, -th.cos());
                    let right = Vec3::new(th.cos(), 0.0, -th.sin());
                    *pivot += (right * self.walk.x + fwd * self.walk.y) * 6.0 * dt;
                }
                self.zoom = (self.zoom * self.pinch).clamp(0.15, 5.0);
                let at = *pivot;
                look(at + Vec3::new(th.sin() * pitch.cos(), pitch.sin(), th.cos() * pitch.cos()) * self.d * self.zoom, at)
            }
        }
    }
}

impl Plan {
    /// Giro do orbit em volta do alvo: dedo, inercia e giro sozinho em `speed` quando ninguem mexe ha 2,5 s.
    fn spin(&mut self, dt: f32, from: Vec3, c: Vec3) -> f32 {
        let auto = self.speed.unwrap_or(25.0).to_radians();
        let th = self.theta.get_or_insert((from.x - c.x).atan2(from.z - c.z));
        if self.drag != Vec2::ZERO {
            let d = -self.drag.x * std::f32::consts::PI;
            *th += d;
            if dt > 0.0 { self.spin = d / dt; }
            self.idle = 0.0;
        } else {
            *th += self.spin * dt;
            self.spin -= self.spin * ease_k(dt, 0.8);
            // Sem ninguem mexer desde o comeco, ja gira; depois de um toque, espera e volta aos poucos.
            self.idle += dt;
            *th += auto * ((self.idle - 2.5) / 1.5).clamp(0.0, 1.0) * dt;
        }
        self.zoom = (self.zoom * self.pinch).clamp(0.3, 3.0);
        *th
    }
}

/// Diretor automatico: troca de plano de tempos em tempos sem repetir, e faz camera lenta nas curvas fechadas
/// e quando um rival passa raspando. Conta o tempo do video (sem a camera lenta).
struct Director { target: Entity, kinds: Vec<Kind>, min: f32, max: f32, slow: bool, rivals: Vec<Entity>, clock: f32, next: f32, n: u32, last: Option<Kind>,
    slow_left: f32, cooldown: f32, last_pos: Option<Vec3>, yaw: Option<f32>, rate: f32 }
impl Director {
    /// Sorteio repetivel: mesma cena, mesmos cortes.
    fn roll(&mut self) -> f32 { self.n = self.n.wrapping_add(1); let mut x = self.n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B; x ^= x >> 15; x = x.wrapping_mul(0x2C1B_3C6D); x ^= x >> 12; (x % 10_000) as f32 / 10_000.0 }
    fn pick(&mut self) -> Kind {
        let i = (self.roll() * self.kinds.len() as f32) as usize % self.kinds.len();
        let mut k = self.kinds[i];
        if Some(k) == self.last && self.kinds.len() > 1 { k = self.kinds[(self.kinds.iter().position(|x| *x == k).unwrap_or(0) + 1) % self.kinds.len()]; }
        self.last = Some(k);
        k
    }
}
/// Plano pronto com os valores de cada tipo, ou os pedidos.
#[allow(clippy::too_many_arguments)]
fn make_shot(kind: Kind, target: Entity, id: String, secs: f32, d: Option<f32>, h: Option<f32>, fov: Option<f32>, to: Option<f32>, speed: Option<f32>, point: Option<Vec3>) -> Shot {
    let (dd, hh, ff) = kind.defaults();
    // O orbit gira sozinho desde o comeco (idle alto); os outros contam do zero.
    let pl = Plan { kind, target, d: d.unwrap_or(dd), h: h.unwrap_or(hh), to, speed, point, yaw: None, clock: 0.0, theta: None, anchor: None, roll: 0.0,
        drag: Vec2::ZERO, pinch: 1.0, spin: 0.0, idle: if kind == Kind::Orbit { 99.0 } else { 0.0 }, pitch: None, zoom: 1.0, walk: Vec2::ZERO, action: None, tilt: 0.0 };
    Shot { id, to: None, plan: Some(pl), from: None, lens: Some((false, fov.unwrap_or(ff).to_radians())), lens_from: f32::NAN, lens_to: f32::NAN, shift: None, shift_from: None, at: 0.0, secs, ease: Curva::Smooth, aim: None, walls: None, prev: None }
}

/// Congelar no impacto: velocidade do tempo antes e segundos (do video) que faltam.
#[derive(Resource, Default)]
pub struct HitStop { left: f32, speed: f32, fresh: bool }

/// Objeto com trilho que comeca sozinho quando o jogo roda.
#[derive(Component)]
pub struct PendingRail;

/// O que `camera_info()` le no script.
#[derive(Clone, Default)]
pub struct Info { pub zoom: f32, pub shake: f32, pub fade: f32, pub view: String, pub follow: String, pub look: String, pub rail: String, pub time_scale: f32,
    pub director: bool, pub focus: f32, pub orbit: f32, pub pulled: bool,
    /// Camera virtual no comando ("" = nenhuma) e quantos objetos estao transparentes na frente do alvo.
    pub live: String, pub see_through: u32,
    /// Deslocamento de lente mostrado agora (unidades de tela).
    pub lens_shift: [f32; 2],
    /// Pasta onde screenshot() grava.
    pub shot_dir: String }

#[derive(Clone, Copy, PartialEq)]
enum Lens { Fov, Ortho, Other }

/// Troca de camera. Comeco e lente se acertam no primeiro quadro, com a camera ja medida.
struct Shot { id: String, to: Option<Entity>, plan: Option<Plan>, from: Option<Transform>, lens: Option<(bool, f32)>, lens_from: f32, lens_to: f32,
    /// Deslocamento de lente desta camera (None = o da camera do jogo) e de onde a troca saiu (medido no 1o quadro).
    shift: Option<Vec2>, shift_from: Option<Vec2>,
    at: f32, secs: f32, ease: Curva,
    /// Ponto de vista que gira para olhar este objeto (camera virtual sem tipo).
    aim: Option<Entity>,
    /// Parede da camera virtual: (chega perto, fica transparente, quanto). None = a do camera_rig.
    walls: Option<(bool, bool, f32)>,
    /// Camera que estava na tela, ainda andando: a troca sai de onde ela esta a cada quadro.
    prev: Option<Box<Shot>> }

/// Passeio pelo trilho: o caminho vira uma lista de pontos com a distancia acumulada, medida uma vez.
struct Ride { id: String, samples: Vec<Vec3>, dist: Vec<f32>, look: Option<String>, curve: Curva, secs: f32, looped: bool, blend: f32, at: f32, turn: Option<Quat> }
impl Ride {
    fn new(id: String, pts: &[Vec3], d: &core::CameraRail) -> Self {
        let raw: Vec<core::V3> = pts.iter().map(|p| p.to_array()).collect();
        let samples: Vec<Vec3> = core::catmull_rom(&raw, SEG).into_iter().map(Vec3::from).collect();
        let mut dist = vec![0.0];
        for w in samples.windows(2) { dist.push(dist.last().unwrap() + w[0].distance(w[1])); }
        Self { id, samples, dist, look: d.look_at.clone(), curve: d.curve, secs: d.duration.max(0.01), looped: d.looped, blend: d.blend_time.max(0.0), at: 0.0, turn: None }
    }
    /// Ponto a uma fracao `f` (0 a 1) do comprimento do trilho.
    fn at_frac(&self, f: f32) -> Vec3 {
        let total = *self.dist.last().unwrap_or(&0.0);
        if self.samples.len() < 2 || total <= 0.0 { return self.samples.first().copied().unwrap_or_default(); }
        let d = f.clamp(0.0, 1.0) * total;
        let i = self.dist.partition_point(|x| *x < d).clamp(1, self.samples.len() - 1);
        let k = (d - self.dist[i - 1]) / (self.dist[i] - self.dist[i - 1]).max(1e-6);
        self.samples[i - 1].lerp(self.samples[i], k)
    }
    fn done(&self) -> bool { !self.looped && self.at >= self.secs }
}
/// Pontos por trecho entre dois pontos do trilho.
const SEG: usize = 24;

#[derive(Component)]
pub struct Rig {
    pub def: core::CameraRig,
    offset: Option<Vec3>,
    /// Pose sem tremida nem troca de camera.
    home: Option<Transform>,
    /// O que foi escrito no Transform no ultimo quadro: se mudou, alguem mexeu na camera por fora.
    written: Option<Transform>,
    /// Pose mostrada sem a tremida: comeco de uma troca de camera.
    view: Option<Transform>,
    /// Onde o alvo estava, para o adianto.
    last_target: Option<Vec3>,
    lead: Vec3,
    /// Com behind: para onde a camera aponta (giro em Y, suavizado), a rapidez da virada e a inclinacao atual.
    yaw: Option<f32>,
    turn_rate: f32,
    roll: f32,
    lens: Option<(Lens, f32)>,
    /// Lente antes do zoom (fov em radianos ou altura da camera 2D).
    now_lens: f32,
    /// Deslocamento de lente da camera do jogo (o de casa) e o mostrado agora.
    base_shift: Option<Vec2>,
    now_shift: Vec2,
    /// set_lens_shift com segundos: sai do mostrado (de, tempo, segundos) ate o novo.
    shift_ease: Option<(Vec2, f32, f32)>,
    zoom: (f32, f32, f32, f32),
    shake: (f32, f32, f32),
    /// Ritmo da tremida (1 = normal) e se ela segura a forca ate o fim (terremoto).
    shake_freq: f32,
    shake_hold: bool,
    clock: f32,
    /// Camera do jogador: giro em volta do alvo, inclinacao, aproximacao, tempo parado e dedos do quadro passado.
    orbit_yaw: f32,
    orbit_pitch: f32,
    orbit_zoom: f32,
    idle: f32,
    fingers: Vec<(i64, Vec2)>,
    speed: f32,
    /// Distancia que a parede deixa (None = livre).
    pull: Option<f32>,
    director: Option<Director>,
    focus_d: Option<f32>,
    shot: Option<Shot>,
    ride: Option<Ride>,
    started: bool,
    /// Camera virtual no comando, a que `camera_use` forcou, o blend da proxima troca e o da que esta no comando.
    live: Option<Entity>,
    forced: Option<Entity>,
    next_blend: Option<f32>,
    live_blend: f32,
    /// see_through: quem estava no caminho na ultima olhada e quanto falta para a proxima.
    blockers: Vec<Entity>,
    see_clock: f32,
}
impl Rig {
    pub fn new(def: core::CameraRig) -> Self {
        Self { offset: def.offset.map(Vec3::from), def, home: None, written: None, view: None, last_target: None, lead: Vec3::ZERO, yaw: None, turn_rate: 0.0, roll: 0.0, lens: None, now_lens: 0.0, base_shift: None, now_shift: Vec2::ZERO, shift_ease: None,
            zoom: (1.0, 1.0, 0.0, 0.0), shake: (0.0, 0.0, 0.0), shake_freq: 1.0, shake_hold: false, clock: 0.0,
            orbit_yaw: 0.0, orbit_pitch: 0.0, orbit_zoom: 1.0, idle: 0.0, fingers: vec![], speed: 0.0, pull: None, director: None, focus_d: None, shot: None, ride: None, started: false,
            live: None, forced: None, next_blend: None, live_blend: 0.0, blockers: vec![], see_clock: 0.0 }
    }
    fn zoom_now(&self) -> f32 { let (from, to, at, secs) = self.zoom; if secs <= 0.0 || at >= secs { to } else { from + (to - from) * tween::smooth(at / secs) } }
    /// Forca da tremida agora: cai ate zero no tempo pedido.
    fn shake_now(&self) -> f32 {
        let (force, left, secs) = self.shake;
        if left <= 0.0 || secs <= 0.0 { 0.0 } else if self.shake_hold { force * (left / 0.4).min(1.0) } else { force * (left / secs).powi(2) }
    }
    /// Uma tremida por cima de outra fica com a mais forte; `extend` guarda o tempo que faltava, se for maior.
    fn add_shake(&mut self, force: f32, secs: f32, freq: f32, hold: bool, extend: bool) {
        let force = force.max(self.shake_now());
        let secs = if extend { secs.max(self.shake.1) } else { secs };
        self.shake = (force, secs, secs);
        (self.shake_freq, self.shake_hold) = (freq, hold);
    }
}

/// Cor que cobre a tela, por cima de tudo, e passa de uma cena para outra.
#[derive(Resource, Default)]
pub struct Curtain { rgb: [f32; 3], from: f32, to: f32, at: f32, secs: f32, pub alpha: f32, node: Option<Entity> }

/// Tempo gasto pela camera, para o relatorio do `forja run`.
#[derive(Resource, Default)]
pub struct Cost { pub total: Duration, pub frames: u32 }

/// Sistemas da camera de cinema (quem escreve depois dela, como o deslocamento de lente, vem depois).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct RigSystems;

pub fn plugin(app: &mut App) {
    crate::lens_shift::plugin(app);
    app.init_resource::<Curtain>().init_resource::<Cost>().init_resource::<HitStop>().init_resource::<Captures>().init_resource::<SeeThrough>()
        .add_systems(Startup, shot_dir)
        // No editor o projeto abre depois do Startup (e pode trocar): refaz a pasta quando a raiz muda.
        .add_systems(PreUpdate, shot_dir.run_if(resource_exists_and_changed::<DiskRoot>))
        .add_systems(PostUpdate, (autoplay.run_if(any_with_component::<PendingRail>), vcam_rig.run_if(any_with_component::<VCam>).run_if(not(any_with_component::<Rig>)).run_if(not(resource_exists::<EditMode>)), run, curtain).chain().in_set(RigSystems).before(TransformSystems::Propagate))
        .add_systems(PostUpdate, see_through::fade.after(run).before(TransformSystems::Propagate).run_if(|s: Res<SeeThrough>| s.busy()))
        .add_systems(PostUpdate, capture.run_if(|p: Res<Captures>| p.pending()).after(TransformSystems::Propagate));
}

/// Liga os trilhos com `autoplay` quando o jogo roda (no editor parado esperam o Jogar).
fn autoplay(world: &mut World) {
    if world.contains_resource::<EditMode>() { return; }
    let list: Vec<(Entity, String)> = world.query_filtered::<(Entity, &Obj), With<PendingRail>>().iter(world).map(|(e, o)| (e, o.def.id.clone())).collect();
    for (e, id) in list { world.entity_mut(e).remove::<PendingRail>(); order(world, Order::Rail(id)); }
}

/// Com camera virtual na cena, a camera do jogo precisa da camera de cinema mesmo sem pedido de script.
fn vcam_rig(world: &mut World) { ensure(world); }

/// Liga a camera de cinema no objeto da camera, se ainda nao tiver. Herda o `camera.follow` antigo.
fn ensure(world: &mut World) -> Option<Entity> {
    let cam = world.query_filtered::<Entity, (With<Camera3d>, With<Obj>)>().iter(world).next()?;
    if world.get::<Rig>(cam).is_some() { return Some(cam); }
    let mut def = world.get::<Obj>(cam).and_then(|o| o.def.components.camera_rig.clone()).unwrap_or_default();
    let mut offset = None;
    if let Some(f) = world.entity_mut(cam).take::<fx::Follow>() {
        def.follow = Some(f.target);
        def.smooth = 3.0 / f.speed.max(0.01);
        offset = f.offset;
    }
    let mut r = Rig::new(def);
    r.offset = r.offset.or(offset);
    world.entity_mut(cam).insert(r);
    Some(cam)
}

pub fn order(world: &mut World, o: Order) {
    if let Order::Fade(rgb, to, secs) = o {
        let mut c = world.resource_mut::<Curtain>();
        let from = c.alpha;
        (c.rgb, c.from, c.to, c.at, c.secs) = (rgb, from, to.clamp(0.0, 1.0), 0.0, secs.max(0.0));
        return;
    }
    // 0 = pausa do mundo (as telas e os scripts seguem, screen.rs).
    if let Order::TimeScale(v) = o { world.resource_mut::<Time<Virtual>>().set_relative_speed(if v <= 0.0 { 0.0 } else { v.clamp(0.05, 4.0) }); return; }
    if let Order::Plan(p) = o { return plan(world, p); }
    if let Order::Screenshot(path) = o {
        // Dois quadros de espera: o `forja run` liga o desenho, e o que o script escondeu ja sai da imagem.
        world.resource_mut::<Captures>().queue.push((path, 2));
        return;
    }
    if let Order::Priority(id, n) = &o {
        match world.resource::<Index>().0.get(id).copied().and_then(|e| world.get_mut::<VCam>(e)) {
            Some(mut v) => v.priority = *n,
            None => script::error(world, format!("camera_priority: '{id}' has no virtual_camera")),
        }
        return;
    }
    if let Order::LensShift(id, v, secs) = &o {
        let Some(e) = world.resource::<Index>().0.get(id).copied() else { script::error(world, format!("set_lens_shift: '{id}' doesn't exist")); return };
        let is_vcam = match world.get_mut::<VCam>(e) { Some(mut c) => { c.def.lens_shift = Some(v.to_array()); true } None => false };
        if !is_vcam && world.get::<Camera3d>(e).is_none() { script::error(world, format!("set_lens_shift: '{id}' has no camera or virtual_camera")); return; }
        let Some(cam) = ensure(world) else { return };
        let mut r = world.get_mut::<Rig>(cam).expect("ensure just turned it on");
        if is_vcam {
            // Na tela agora: muda ja; senao vale na proxima troca para ela.
            if r.live == Some(e) && let Some(s) = r.shot.as_mut() { s.shift = Some(*v); } else { return; }
        } else if e == cam {
            r.base_shift = Some(*v);
        } else { script::error(world, format!("set_lens_shift: '{id}' is not the game camera")); return; }
        let from = r.now_shift;
        r.shift_ease = (*secs > 0.0).then_some((from, 0.0, *secs));
        return;
    }
    if let Order::HitStop(secs) = o {
        let speed = world.resource::<Time<Virtual>>().relative_speed();
        let mut h = world.resource_mut::<HitStop>();
        // Um congelamento por cima de outro guarda a velocidade de antes do primeiro.
        if h.left <= 0.0 { h.speed = speed; }
        h.left = h.left.max(secs.max(0.0));
        // O tempo deste quadro ainda e o da velocidade antiga: a conta comeca no proximo.
        h.fresh = true;
        world.resource_mut::<Time<Virtual>>().set_relative_speed(0.02);
        return;
    }
    let dir_spec = match &o {
        Order::Director(Some(d)) => {
            let ix = world.resource::<Index>().0.clone();
            let Some(&target) = ix.get(&d.target) else { script::error(world, format!("director: target '{}' doesn't exist", d.target)); return };
            let mut kinds = vec![];
            for k in &d.kinds { match Kind::parse(k) { Some(x) => kinds.push(x), None => { script::error(world, format!("director: shot type '{k}' doesn't exist; use {}", core::SHOT_KINDS.join(", "))); return } } }
            if kinds.is_empty() { kinds = vec![Kind::Chase, Kind::Side, Kind::Low, Kind::Chase, Kind::Top, Kind::Orbit, Kind::Fixed, Kind::Dolly]; }
            let rivals = d.rivals.iter().filter_map(|r| ix.get(r).copied()).collect();
            Some(Director { target, kinds, min: d.min.max(0.5), max: d.max.max(d.min.max(0.5)), slow: d.slow_motion, rivals, clock: 0.0, next: 0.0, n: 0, last: None,
                slow_left: 0.0, cooldown: 2.0, last_pos: None, yaw: None, rate: 0.0 })
        }
        _ => None,
    };
    let Some(cam) = ensure(world) else { script::error(world, "the scene has no camera".into()); return };
    let found = |w: &World, id: &str| w.resource::<Index>().0.get(id).copied();
    // Camera virtual forcada: tem de existir e ter virtual_camera.
    let forced = match &o {
        Order::Use(id, _) if !id.is_empty() => match found(world, id).filter(|e| world.get::<VCam>(*e).is_some()) {
            Some(e) => Some(e),
            None => { script::error(world, format!("camera_use: '{id}' has no virtual_camera")); return }
        },
        _ => None,
    };
    // Tremida com origem: 1 colada na camera, 0 no raio (suave entre os dois).
    let near = match &o {
        Order::ShakeAt { at, radius, .. } => {
            let Some(p) = found(world, at).and_then(|e| world.get::<GlobalTransform>(e)).map(|g| g.translation()) else { return };
            let c = world.get::<GlobalTransform>(cam).map_or(Vec3::ZERO, |g| g.translation());
            tween::smooth((1.0 - c.distance(p) / radius.max(0.01)).clamp(0.0, 1.0))
        }
        _ => 0.0,
    };
    let lens_of = |w: &World, id: &str| -> Option<(bool, f32)> {
        let c = w.resource::<Current>().scene.as_ref()?.objects.iter().find(|o| o.id == id)?.components.camera.clone()?;
        Some(match c.orthographic { Some(h) => (true, h), None => (false, c.fov.to_radians()) })
    };
    let view = match &o { Order::To(id, ..) if found(world, id) != Some(cam) => lens_of(world, id), _ => None };
    let view_shift = match &o {
        Order::To(id, ..) if found(world, id) != Some(cam) => world.resource::<Current>().scene.as_ref()
            .and_then(|s| s.objects.iter().find(|x| &x.id == id)).and_then(|x| x.components.camera.as_ref()?.lens_shift).map(Vec2::from),
        _ => None,
    };
    let target = match &o { Order::To(id, ..) | Order::Rail(id) => found(world, id), _ => None };
    // Pontos do trilho no mundo, a partir do objeto que tem o trilho.
    let ride = match (&o, target) {
        (Order::Rail(id), Some(e)) => {
            let Some(d) = world.get::<Obj>(e).and_then(|x| x.def.components.camera_rail.clone()) else { script::error(world, format!("'{id}' has no camera_rail")); return };
            let t = if world.get::<ChildOf>(e).is_some() { world.get::<GlobalTransform>(e).map(|g| g.compute_transform()) } else { world.get::<Transform>(e).copied() }.unwrap_or_default();
            let pts: Vec<Vec3> = d.points.iter().map(|p| t.transform_point(Vec3::from(*p))).collect();
            if pts.is_empty() { script::error(world, format!("the rail of '{id}' has no points")); return; }
            Some(Ride::new(id.clone(), &pts, &d))
        }
        _ => None,
    };
    let mut r = world.get_mut::<Rig>(cam).expect("ensure just turned it on");
    match o {
        Order::Follow(id, off) => {
            r.def.follow = (!id.is_empty()).then_some(id);
            r.offset = off;
            (r.last_target, r.yaw) = (None, None);
        }
        Order::Look(id) => r.def.look_at = (!id.is_empty()).then_some(id),
        Order::Shake(force, secs) => r.add_shake(force, secs, 1.0, false, true),
        Order::ShakeKind(name) => { let Some((force, secs, freq, hold)) = shake_kind(&name) else { return }; r.add_shake(force, secs, freq, hold, false); }
        Order::ShakeAt { shake, .. } => {
            let (force, secs, freq, hold, extend) = match shake { Shake::Force(f, s) => (f, s, 1.0, false, true), Shake::Kind(n) => { let Some((f, s, q, h)) = shake_kind(&n) else { return }; (f, s, q, h, false) } };
            if near > 0.0 { r.add_shake(force * near, secs, freq, hold, extend); }
        }
        Order::Use(_, blend) => { r.forced = forced; r.next_blend = blend; }
        Order::Director(_) => { r.director = dir_spec; if r.director.is_some() { r.ride = None; } }
        Order::Focus(id) => r.def.focus = (!id.is_empty()).then_some(id),
        Order::Zoom(to, secs) => { let from = r.zoom_now(); r.zoom = (from, to.max(0.01), 0.0, secs.max(0.0)); }
        Order::To(id, secs, ease) => {
            let Some(e) = target else { return };
            let to = (e != cam).then_some(e);
            (r.ride, r.director) = (None, None);
            r.shot = Some(Shot { id: if to.is_some() { id } else { String::new() }, to, plan: None, from: None, lens: view, lens_from: f32::NAN, lens_to: f32::NAN, shift: view_shift, shift_from: None, at: 0.0, secs: secs.max(0.0), ease, aim: None, walls: None, prev: None });
        }
        Order::Rail(_) => { (r.shot, r.director) = (None, None); r.ride = ride; }
        Order::RailStop => if let Some(ride) = r.ride.take() { r.shot = Some(back_home(ride.blend)); },
        Order::Fade(..) | Order::Plan(_) | Order::TimeScale(_) | Order::HitStop(_) | Order::Screenshot(_) | Order::Priority(..) | Order::LensShift(..) => unreachable!(),
    }
}

/// Um plano: tipo pronto, trilho, ponto de vista ou a propria camera (volta ao normal).
fn plan(world: &mut World, p: core::CameraShot) {
    if let Some(v) = p.time_scale { order(world, Order::TimeScale(v)); }
    let secs = if p.transition == core::Transition::Cut { 0.0 } else { p.secs.max(0.0) };
    let found = world.resource::<Index>().0.get(&p.camera).copied();
    if p.camera == "director" {
        let target = p.target.clone().unwrap_or_default();
        let spec = DirectorSpec { target, kinds: vec![], min: 2.5, max: 4.5, slow_motion: true, rivals: vec![] };
        return order(world, Order::Director(Some(spec)));
    }
    let Some(kind) = Kind::parse(&p.camera) else {
        match found {
            Some(e) if world.get::<Obj>(e).is_some_and(|o| o.def.components.camera_rail.is_some()) => order(world, Order::Rail(p.camera)),
            Some(_) => order(world, Order::To(p.camera, secs, Curva::Smooth)),
            None => script::error(world, format!("shot: '{}' is not a type ({}) or an object of the scene", p.camera, core::SHOT_KINDS.join(", "))),
        }
        return;
    };
    let Some(t) = p.target.as_deref() else { script::error(world, format!("shot {}: the target is missing", p.camera)); return };
    let Some(target) = world.resource::<Index>().0.get(t).copied() else { script::error(world, format!("shot {}: target '{t}' doesn't exist", p.camera)); return };
    let Some(cam) = ensure(world) else { script::error(world, "the scene has no camera".into()); return };
    let mut r = world.get_mut::<Rig>(cam).expect("ensure just turned it on");
    (r.ride, r.director) = (None, None);
    let mut shot = make_shot(kind, target, p.camera, secs, p.distance, p.height, p.fov, p.to, p.speed, p.point.map(Vec3::from));
    if let Some(pl) = &mut shot.plan { (pl.tilt, pl.action) = (p.roll.unwrap_or(0.0).to_radians(), p.action); }
    r.shot = Some(shot);
}

/// Pasta das fotos da tela: a de saida no `forja run`; no jogo, `captures` ao lado do progresso gravado.
fn shot_dir(world: &mut World) {
    let dir = auto::out_dir(world).or_else(|| {
        #[cfg(target_os = "android")]
        { return bevy::android::ANDROID_APP.get()?.internal_data_path().map(|p| p.join("captures")); }
        #[cfg(target_os = "ios")]
        { return Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join("Documents/captures")); }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        { Some(world.get_resource::<DiskRoot>().map(|d| d.0.join(".forja")).or_else(|| std::env::var_os("FORJA_SAVE_DIR").map(Into::into))?.join("captures")) }
    });
    if let (Some(d), Some(sc)) = (dir, world.get_resource::<script::Scripts>()) { sc.shared.lock().unwrap().cam.shot_dir = d.to_string_lossy().into(); }
}

/// Grava as fotos pedidas quando chega a vez delas: da imagem do jogo (run e editor) ou da janela.
fn capture(world: &mut World) {
    use bevy::render::view::screenshot::{Screenshot, save_to_disk};
    let due: Vec<std::path::PathBuf> = {
        let mut ph = world.resource_mut::<Captures>();
        for q in &mut ph.queue { q.1 = q.1.saturating_sub(1); }
        let (now, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut ph.queue).into_iter().partition(|q| q.1 == 0);
        ph.queue = wait;
        now.into_iter().map(|q| q.0).collect()
    };
    if !due.is_empty() && auto::start_over(world) { return; }
    for path in due {
        if let Some(d) = path.parent() && let Err(e) = std::fs::create_dir_all(d) { script::error(world, format!("screenshot: couldn't create {}: {e}", d.display())); continue; }
        let shot = match world.get_resource::<OffscreenTarget>() { Some(t) => Screenshot::image(t.image.clone()), None => Screenshot::primary_window() };
        world.spawn(shot).observe(save_to_disk(path.clone()));
        auto::note_capture(world, &path);
    }
}

/// Volta para a pose de casa a partir do que aparece agora.
fn back_home(secs: f32) -> Shot { Shot { id: String::new(), to: None, plan: None, from: None, lens: None, lens_from: f32::NAN, lens_to: f32::NAN, shift: None, shift_from: None, at: 0.0, secs, ease: Curva::Smooth, aim: None, walls: None, prev: None } }

type Cams<'a> = (Entity, &'a mut Rig, &'a mut Transform, &'a mut Projection, Option<&'a mut bevy::post_process::dof::DepthOfField>, Option<&'a mut crate::lens_shift::LensShift>);
type Poses<'a> = (&'a Transform, Option<&'a ChildOf>);
type VCams<'a> = (Entity, &'a VCam, Option<&'a Visibility>, &'a Obj);

#[allow(clippy::too_many_arguments)] // sistema do Bevy: cada parametro e um recurso
fn run(mut cams: Query<Cams>, others: Query<Poses, Without<Rig>>, ix: Res<Index>, mut time: ResMut<Time<Virtual>>, edit: Option<Res<EditMode>>,
    mut curtain: ResMut<Curtain>, mut cost: ResMut<Cost>, sc: Option<Res<script::Scripts>>, (inp, screen): (Res<crate::input::Input>, Res<Screen>),
    (space, sensors, objs): (SpatialQuery, Query<(), With<Sensor>>, Query<&Obj>), (vcams, mut see, cur, mut cmd): (Query<VCams>, ResMut<SeeThrough>, Res<Current>, Commands)) {
    if edit.is_some() || cams.is_empty() { return; }
    let t0 = Instant::now();
    let dt = time.delta_secs();
    // Pose no mundo com os Transform deste quadro (o GlobalTransform ainda e o do quadro passado): uma camera presa
    // num carro rapido nao fica um quadro atras dele.
    let pose_of = |e: Entity| -> Option<Transform> {
        let (t, up) = others.get(e).ok()?;
        let (mut out, mut up) = (*t, up.map(|c| c.parent()));
        for _ in 0..16 {
            let Some(p) = up else { break };
            let Ok((pt, pu)) = others.get(p) else { break };
            out = *pt * out;
            up = pu.map(|c| c.parent());
        }
        Some(out)
    };
    let pose = |id: &str| -> Option<Transform> { pose_of(*ix.0.get(id)?) };
    // Tempo do video: sem a camera lenta (o diretor e o congelamento contam por ele).
    let real_dt = if time.relative_speed() > 0.0 { dt / time.relative_speed() } else { 0.0 };
    for (cam_e, mut r, mut t, mut proj, mut dof, mut shift_c) in &mut cams {
        let r = &mut *r;
        if !r.started {
            r.started = true;
            if r.def.fade_in > 0.0 && curtain.alpha <= 0.0 {
                *curtain = Curtain { rgb: [0.0; 3], from: 1.0, to: 0.0, at: 0.0, secs: r.def.fade_in, alpha: 1.0, node: curtain.node };
            }
        }
        if r.lens.is_none() {
            r.lens = Some(match &*proj {
                Projection::Perspective(p) => (Lens::Fov, p.fov),
                Projection::Orthographic(o) => match o.scaling_mode { bevy::camera::ScalingMode::FixedVertical { viewport_height } => (Lens::Ortho, viewport_height), _ => (Lens::Other, 1.0) },
                _ => (Lens::Other, 1.0),
            });
            r.now_lens = r.lens.unwrap().1;
        }
        let base_shift = *r.base_shift.get_or_insert(shift_c.as_deref().map_or(Vec2::ZERO, |l| l.0));
        let mut shift = base_shift;
        let (kind, base) = r.lens.unwrap();
        // Alguem mexeu na camera por fora: o que ficou e a nova casa.
        let ours = r.written == Some(*t);
        let mut home = match r.home { Some(h) if ours => h, _ => *t };
        let shown = if ours { r.view.unwrap_or(home) } else { home };

        // Dedos fora dos controles: um arrasta (fracao da largura da tela), dois fazem pinca. Servem a camera do
        // jogador e os planos orbit e free; o joystick de look_action vale como arrasto.
        let touch = r.shot.as_ref().and_then(|s| s.plan.as_ref()).is_some_and(|p| matches!(p.kind, Kind::Orbit | Kind::Free));
        let (mut drag, mut pinch, mut pinched) = (Vec2::ZERO, 1.0, false);
        if r.def.player_orbit || touch {
            let now: Vec<(i64, Vec2)> = inp.free_touches().map(|t| (t.id, t.pos)).collect();
            let w = screen.0.x.max(1.0);
            if now.len() == 1 && let Some((_, b)) = r.fingers.iter().find(|(k, _)| *k == now[0].0) { drag = (now[0].1 - *b) / w; }
            if now.len() >= 2 {
                let gap = |v: &[(i64, Vec2)]| v[0].1.distance(v[1].1);
                if r.fingers.len() >= 2 && r.fingers[0].0 == now[0].0 && r.fingers[1].0 == now[1].0 && gap(&now) > 1.0 { pinch = gap(&r.fingers) / gap(&now); pinched = true; }
            }
            r.fingers = now;
        }
        let stick = r.def.look_action.as_deref().and_then(|a| inp.axes.get(a)).copied().filter(|v| v.length() > 0.05);
        let mut touched = false;
        if touch {
            if let Some(v) = stick { drag += Vec2::new(v.x * 0.7, -v.y * 0.4) * dt; }
            if let Some(pl) = r.shot.as_mut().and_then(|s| s.plan.as_mut()) {
                pl.walk = pl.action.as_deref().and_then(|a| inp.axes.get(a)).copied().filter(|v| v.length() > 0.05).unwrap_or_default();
                (pl.drag, pl.pinch) = (drag, pinch);
            }
        } else {
            if r.def.player_orbit {
                r.orbit_yaw -= drag.x * std::f32::consts::PI;
                r.orbit_pitch += drag.y * std::f32::consts::PI * 0.6;
                touched = drag.length() > 0.0;
                if pinched { r.orbit_zoom = (r.orbit_zoom * pinch).clamp(0.5, 2.0); touched = true; }
            }
            if let Some(v) = stick {
                r.orbit_yaw -= v.x * 2.2 * dt;
                r.orbit_pitch += v.y * 1.2 * dt;
                touched = true;
            }
        }
        r.idle = if touched { 0.0 } else { r.idle + dt };
        // Parado de mexer e com o alvo andando, volta devagar para tras dele.
        if r.def.recenter > 0.0 && r.idle > r.def.recenter && r.speed > 0.5 {
            let k = ease_k(dt, 0.8);
            r.orbit_yaw -= r.orbit_yaw * k;
            r.orbit_pitch -= r.orbit_pitch * k;
        }

        if let Some(pt) = r.def.follow.as_deref().and_then(&pose) {
            let p = pt.translation;
            // Atras do alvo: a distancia gira com ele, com atraso, e a rapidez da virada vira inclinacao.
            let turn = if r.def.behind {
                let f = pt.rotation * Vec3::NEG_Z;
                let want = if f.xz().length() > 1e-3 { (-f.x).atan2(-f.z) } else { r.yaw.unwrap_or(0.0) };
                let old = *r.yaw.get_or_insert(want);
                let d = (want - old + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                let now = if r.def.turn_smooth <= 0.0 { old + d } else { old + d * ease_k(dt, r.def.turn_smooth) };
                if dt > 0.0 { r.turn_rate = r.turn_rate + ((now - old) / dt - r.turn_rate) * ease_k(dt, 0.15); }
                r.yaw = Some(now);
                Quat::from_rotation_y(now)
            } else { Quat::IDENTITY };
            if dt > 0.0 {
                let v = r.last_target.map_or(Vec3::ZERO, |l| (p - l) / dt);
                r.speed = v.length();
                let want = v * r.def.look_ahead;
                r.lead = r.lead.lerp(want, ease_k(dt, 0.5));
                r.last_target = Some(p);
            }
            let mut off = turn * *r.offset.get_or_insert(turn.inverse() * (home.translation - p));
            if r.orbit_yaw != 0.0 || r.orbit_pitch != 0.0 || r.orbit_zoom != 1.0 {
                // Sobe ou desce sem passar de quase em cima nem de baixo do chao.
                let base = (off.y / off.length().max(1e-4)).asin();
                r.orbit_pitch = r.orbit_pitch.clamp(-base - 5f32.to_radians(), 80f32.to_radians() - base);
                off = Quat::from_rotation_y(r.orbit_yaw) * off;
                let axis = Vec3::Y.cross(off);
                if axis.length() > 1e-3 { off = Quat::from_axis_angle(axis.normalize(), -r.orbit_pitch) * off; }
                off *= r.orbit_zoom;
            }
            let mut goal = p + off + r.lead;
            let d = goal - home.translation;
            let dz = r.def.dead_zone.max(0.0);
            let len = d.length();
            if dz > 0.0 { goal = home.translation + if len > dz { d * ((len - dz) / len) } else { Vec3::ZERO }; }
            home.translation = if r.def.smooth <= 0.0 { goal } else { home.translation.lerp(goal, ease_k(dt, r.def.smooth)) };
        }
        if let Some(lo) = r.def.min { home.translation = home.translation.max(Vec3::from(lo)); }
        if let Some(hi) = r.def.max { home.translation = home.translation.min(Vec3::from(hi)); }
        // Camera atras de quem segue (behind) e sem look_at olha para esse mesmo alvo: senao ela anda
        // atras do carro, mas fica apontada para onde comecou e o carro some na curva.
        let aim = r.def.look_at.as_deref().or(if r.def.behind { r.def.follow.as_deref() } else { None });
        if let Some(p) = aim.and_then(&pose).map(|p| p.translation + Vec3::Y * r.def.look_height) {
            let dir = p - home.translation;
            if dir.length() > 1e-4 && dir.normalize().y.abs() < 0.999 {
                let want = Transform::IDENTITY.looking_to(dir, Vec3::Y).rotation;
                home.rotation = if r.def.look_smooth <= 0.0 { want } else { home.rotation.slerp(want, ease_k(dt, r.def.look_smooth)) };
            }
        }

        // Balanco na curva: inclina para dentro da virada, ate `lean` graus.
        let lean = if r.def.behind && r.def.follow.is_some() { r.def.lean.to_radians() * (r.turn_rate * 0.8).tanh() } else { 0.0 };
        r.roll += (lean - r.roll) * ease_k(dt, 0.2);
        let mut home_view = home;
        if r.roll.abs() > 1e-5 { home_view.rotation = home.rotation * Quat::from_rotation_z(r.roll); }

        // Trilho e troca de camera por cima da casa.
        let mut view = home_view;
        let mut lens = base;
        if let Some(ride) = &mut r.ride {
            ride.at += dt;
            let k = if ride.looped { (ride.at / ride.secs).fract() } else { (ride.at / ride.secs).min(1.0) };
            let f = ride.curve.at(k);
            view.translation = ride.at_frac(f);
            let aim = match ride.look.as_deref().and_then(&pose) {
                Some(p) => Some(p.translation - view.translation),
                // Sem alvo, olha para onde o trilho vai; no fim, para onde vinha.
                None => { let (a, b) = if f < 0.99 { (view.translation, ride.at_frac(f + 0.01)) } else { (ride.at_frac(f - 0.01), view.translation) }; Some(b - a) }
            };
            if let Some(d) = aim.filter(|d| d.length() > 1e-4 && d.normalize().y.abs() < 0.999) {
                let want = Transform::IDENTITY.looking_to(d, Vec3::Y).rotation;
                ride.turn = Some(match ride.turn { Some(q) if ride.look.is_none() => q.slerp(want, ease_k(dt, 0.25)), _ => want });
            }
            view.rotation = ride.turn.unwrap_or(home.rotation);
        }
        if r.ride.as_ref().is_some_and(|x| x.done() && x.blend > 0.0) {
            let blend = r.ride.take().map_or(0.0, |x| x.blend);
            let mut s = back_home(blend);
            s.from = Some(view);
            r.shot = Some(s);
        }
        // Diretor automatico: corta sozinho e faz camera lenta nos momentos fortes.
        if let Some(d) = &mut r.director && let Some(p) = pose_of(d.target) {
            d.clock += real_dt;
            d.cooldown -= real_dt;
            let (pos, f) = (p.translation, p.rotation * Vec3::NEG_Z);
            let speed = d.last_pos.map_or(0.0, |l| if dt > 0.0 { (pos - l).length() / dt } else { 0.0 });
            let yaw = (-f.x).atan2(-f.z);
            if let Some(y) = d.yaw && dt > 0.0 {
                let dy = (yaw - y + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                d.rate += (dy / dt - d.rate) * ease_k(dt, 0.2);
            }
            (d.last_pos, d.yaw) = (Some(pos), Some(yaw));
            let near = d.rivals.iter().filter_map(|e| pose_of(*e)).any(|q| q.translation.distance(pos) < 4.0);
            let mut cut: Option<(Kind, f32)> = None;
            if d.slow_left > 0.0 {
                d.slow_left -= real_dt;
                if d.slow_left <= 0.0 { time.set_relative_speed(1.0); cut = Some((Kind::Chase, 0.0)); d.next = d.clock + d.min; }
            } else if d.slow && d.cooldown <= 0.0 && speed > 6.0 && (d.rate.abs() > 0.9 || near) {
                // Curva fechada ou rival raspando: replay em camera lenta.
                d.slow_left = 1.5;
                d.cooldown = 7.0;
                time.set_relative_speed(0.35);
                cut = Some((if near { Kind::Orbit } else { Kind::Low }, 0.0));
            } else if d.clock >= d.next {
                let k = d.pick();
                let wait = d.min + (d.max - d.min) * d.roll();
                d.next = d.clock + wait;
                cut = Some((k, if k == Kind::Top { 0.8 } else { 0.0 }));
            }
            if let Some((k, secs)) = cut {
                let id = format!("{k:?}").to_lowercase();
                r.shot = Some(make_shot(k, d.target, id, secs, None, None, None, None, None, None));
            }
        }

        // Cameras virtuais: a forcada, ou a ativa de maior prioridade (empate fica com a que ja manda). So mexe na
        // camera quando quem manda muda; um pedido do script (camera_to, camera_shot) vale ate a proxima troca.
        if r.forced.is_some_and(|e| vcams.get(e).is_err()) { r.forced = None; }
        if r.live.is_some() || r.forced.is_some() || !vcams.is_empty() {
            let live = r.live;
            let follow = r.def.follow.as_deref().and_then(|t| ix.0.get(t).copied());
            // Zona: so vale com o alvo (ou quem a camera segue) dentro da caixa do objeto da zona.
            let inside = |c: &VCam| c.def.zone.as_deref().is_none_or(|z| {
                let who = c.def.target.as_deref().and_then(|t| ix.0.get(t).copied()).or(follow);
                match (ix.0.get(z).copied().and_then(pose_of), who.and_then(pose_of)) {
                    (Some(zt), Some(p)) => zt.compute_affine().inverse().transform_point3(p.translation).abs().max_element() <= 0.5,
                    _ => false,
                }
            });
            // Prioridade 0 ou menos fica de reserva: so camera_use e a timeline chamam.
            let best = r.forced.or_else(|| vcams.iter().filter(|(_, c, v, _)| c.priority > 0 && *v != Some(&Visibility::Hidden) && inside(c))
                .max_by_key(|(e, c, ..)| (c.priority, Some(*e) == live, std::cmp::Reverse(*e))).map(|(e, ..)| e));
            if best != live {
                let blend = r.next_blend.take();
                let set = cur.scene.as_ref().map(|s| (s.settings.camera_blend, s.settings.camera_curve)).unwrap_or((1.0, Curva::Smooth));
                // Quem estava na tela segue andando durante a troca: a nova parte de onde ele esta a cada quadro.
                let prev = if r.ride.is_some() { None } else {
                    let mut o = r.shot.take().unwrap_or_else(|| back_home(0.0));
                    (o.secs, o.at, o.from, o.prev) = ((o.secs - o.at).max(0.0), 0.0, Some(shown), None);
                    Some(Box::new(o))
                };
                match best.and_then(|e| vcams.get(e).ok()) {
                    Some((e, c, _, o)) => {
                        let d = &c.def;
                        let (secs, ease) = (blend.or(d.blend).unwrap_or(set.0).max(0.0), d.curve.unwrap_or(set.1));
                        let target = d.target.as_deref().and_then(|t| ix.0.get(t).copied());
                        let mut s = match (d.kind.as_deref().and_then(Kind::parse), target) {
                            (Some(k), Some(t)) => make_shot(k, t, o.def.id.clone(), secs, d.distance, d.height, d.fov, None, None, None),
                            _ => Shot { lens: d.fov.map(|f| (false, f.to_radians())), aim: target, ..back_home(secs) },
                        };
                        (s.id, s.to, s.ease, s.prev) = (o.def.id.clone(), s.to.or(s.plan.is_none().then_some(e)), ease, prev);
                        s.walls = Some((d.collide, d.see_through, d.see_through_alpha));
                        s.shift = d.lens_shift.map(Vec2::from);
                        (r.ride, r.director, r.shot, r.live_blend) = (None, None, Some(s), secs);
                    }
                    // Nenhuma ativa: volta para casa, se quem estava na tela era a camera virtual.
                    None => match prev {
                        Some(p) if p.walls.is_some() => r.shot = Some(Shot { prev: Some(p), ..back_home(blend.unwrap_or(r.live_blend)) }),
                        p => r.shot = p.map(|b| *b).filter(|s| s.to.is_some() || s.plan.is_some() || s.secs > 0.0),
                    },
                }
                r.live = best;
            }
        }

        let mut back = false;
        if let Some(s) = &mut r.shot {
            // Com a camera anterior ainda andando, o comeco da troca e onde ela esta agora.
            let from = match s.prev.as_deref_mut() {
                Some(p) => {
                    let f = *p.from.get_or_insert(shown);
                    p.at += dt;
                    let g = shot_goal(p, f.translation, dt, &pose_of, home_view);
                    mix(f, g, shot_k(p))
                }
                None => *s.from.get_or_insert(shown),
            };
            if s.lens_from.is_nan() {
                s.lens_from = r.now_lens;
                s.lens_to = match (kind, s.lens) { (Lens::Fov, Some((false, f))) | (Lens::Ortho, Some((true, f))) => f, _ => base };
            }
            s.at += dt;
            let goal = shot_goal(s, from.translation, dt, &pose_of, home_view);
            let k = shot_k(s);
            let m = mix(from, goal, k);
            (view.translation, view.rotation) = (m.translation, m.rotation);
            lens = s.lens_from + (s.lens_to - s.lens_from) * k;
            let sf = *s.shift_from.get_or_insert(r.now_shift);
            shift = sf.lerp(s.shift.unwrap_or(base_shift), k);
            if s.at >= s.secs { s.prev = None; }
            // De volta em casa, a troca acabou; num ponto de vista, fica nele.
            back = s.to.is_none() && s.plan.is_none() && s.at >= s.secs;
        }
        if back { r.shot = None; }
        if r.lens.is_some() { r.now_lens = lens; }
        if let Some((from, at, secs)) = &mut r.shift_ease {
            *at += dt;
            shift = from.lerp(shift, tween::smooth((*at / *secs).min(1.0)));
            if *at >= *secs { r.shift_ease = None; }
        }
        // Deslocamento de lente: so existe o componente quando alguma camera pede (custo zero sem uso).
        // try_insert: uma troca de cena no mesmo passo pode apagar a camera antes de o comando chegar.
        r.now_shift = shift;
        match shift_c.as_deref_mut() {
            Some(l) => if l.0 != shift { l.0 = shift; },
            None => if shift != Vec2::ZERO { cmd.entity(cam_e).try_insert(crate::lens_shift::LensShift(shift)); },
        }

        // Quem a camera acompanha agora: o alvo do plano, ou o de follow/look_at.
        let plan_target = r.shot.as_ref().and_then(|s| s.plan.as_ref()).map(|p| (p.target, p.kind));
        let subject = match (&r.shot, plan_target) {
            (_, Some((e, _))) => Some(e),
            (Some(s), None) if s.to.is_some() => s.aim,
            _ if r.ride.is_some() => None,
            _ => r.def.follow.as_deref().or(r.def.look_at.as_deref()).and_then(|id| ix.0.get(id).copied()),
        };
        // Nao atravessa parede: um raio do alvo ate a camera; se bater, chega mais perto na hora e volta devagar.
        // Com see_through, quem esta no caminho fica transparente e a camera nao se mexe.
        let (collide, see_thru, alpha) = r.shot.as_ref().and_then(|s| s.walls).unwrap_or((r.def.collide, r.def.see_through, r.def.see_through_alpha));
        let aimed = r.shot.as_ref().is_some_and(|s| s.aim.is_some());
        let walls = (collide || see_thru) && match plan_target {
            Some((_, k)) => if see_thru { k != Kind::Mount } else { !matches!(k, Kind::Top | Kind::Fixed | Kind::Mount) },
            None => subject.is_some() && (r.def.follow.is_some() || aimed || see_thru),
        };
        let mut pulled = false;
        if !see.want.is_empty() { see.want.clear(); }
        if walls && let Some(e) = subject && let Some(p) = pose_of(e) {
            let eye = p.translation + Vec3::Y * if plan_target.is_some() || aimed { 1.0 } else { r.def.look_height.max(0.5) };
            let to = view.translation - eye;
            let full = to.length();
            let skip = |x: Entity| x == e || others.get(x).is_ok_and(|(_, up)| up.is_some_and(|c| c.parent() == e)) || sensors.contains(x);
            if see_thru && let Ok(dir) = Dir3::new(to) {
                // Todos no caminho (ate 8), subindo do colisor ate o objeto da cena que o tem; 10 vezes por segundo.
                r.see_clock -= real_dt;
                if r.see_clock <= 0.0 {
                    r.see_clock = SEE_EVERY;
                    let mut found = std::mem::take(&mut r.blockers);
                    found.clear();
                    space.ray_hits_callback(eye, dir, full, true, &SpatialQueryFilter::default(), |h| {
                        if !skip(h.entity) {
                            let mut x = h.entity;
                            for _ in 0..8 { if objs.contains(x) { break; } match others.get(x) { Ok((_, Some(up))) => x = up.parent(), _ => break } }
                            let solid = objs.get(x).is_ok_and(|o| o.def.tags.iter().any(|t| t == core::NEVER_FADE_TAG));
                            if objs.contains(x) && x != e && !solid && !found.contains(&x) { found.push(x); }
                        }
                        found.len() < 8
                    });
                    r.blockers = found;
                }
                see.want.extend(r.blockers.iter().map(|x| (*x, alpha.clamp(0.0, 1.0))));
                r.pull = None;
            } else if let Ok(dir) = Dir3::new(to) && full > 0.6 {
                let hit = space.cast_ray_predicate(eye, dir, full, true, &SpatialQueryFilter::default(), &|x| !skip(x)).map(|h| (h.distance - 0.35).max(0.4));
                let allowed = match (hit, r.pull) {
                    (Some(h), _) => h,
                    (None, Some(d)) => d + (full - d) * ease_k(dt, 0.5),
                    (None, None) => full,
                };
                r.pull = (allowed < full - 0.01).then_some(allowed.min(full));
                if let Some(d) = r.pull { view.translation = eye + dir * d; pulled = true; }
            }
        } else { r.pull = None; }
        if !see_thru && !r.blockers.is_empty() { (r.blockers, r.see_clock) = (vec![], 0.0); }

        // Tremida: ruido suave de ~15 Hz, igual em toda execucao.
        let mut out = view;
        let force = r.shake_now();
        if force > 0.0 {
            r.clock += dt * r.shake_freq;
            let n = |f: f32, ph: f32| { let c = r.clock; (c * f + ph).sin() * 0.6 + (c * f * 1.73 + ph * 2.1).sin() * 0.4 };
            let size = if kind == Lens::Ortho { lens * 0.04 } else { 0.25 };
            out.translation += (view.rotation * Vec3::new(n(83.0, 0.0), n(97.0, 1.3), 0.0)) * size * force;
            out.rotation = view.rotation * Quat::from_euler(EulerRot::YXZ, n(71.0, 2.9) * 0.02 * force, n(89.0, 4.1) * 0.02 * force, n(61.0, 5.3) * 0.015 * force);
        }
        if r.shake.1 > 0.0 { r.shake.1 = (r.shake.1 - dt).max(0.0); }
        if r.zoom.2 < r.zoom.3 { r.zoom.2 += dt; }

        let z = r.zoom_now();
        match (&mut *proj, kind) {
            (Projection::Perspective(p), Lens::Fov) => { let f = 2.0 * ((lens / 2.0).tan() / z).atan(); if (p.fov - f).abs() > 1e-6 { p.fov = f; } }
            (Projection::Orthographic(o), Lens::Ortho) => {
                let h = lens / z;
                let same = matches!(o.scaling_mode, bevy::camera::ScalingMode::FixedVertical { viewport_height } if (viewport_height - h).abs() < 1e-6);
                if !same { o.scaling_mode = bevy::camera::ScalingMode::FixedVertical { viewport_height: h }; }
            }
            _ => {}
        }
        // Foco de cinema: a distancia de foco acompanha o alvo e muda suave nos cortes.
        if r.def.auto_focus && let Some(dof) = dof.as_deref_mut() {
            let who = r.def.focus.as_deref().and_then(|id| ix.0.get(id).copied()).or(subject)
                .or_else(|| r.shot.as_ref().and_then(|s| s.to)).or_else(|| r.def.look_at.as_deref().and_then(|id| ix.0.get(id).copied()));
            if let Some(p) = who.and_then(pose_of) {
                let want = out.translation.distance(p.translation).max(0.3);
                let f = *r.focus_d.get_or_insert(want);
                let f = f + (want - f) * ease_k(dt, 0.25);
                r.focus_d = Some(f);
                if (dof.focal_distance - f).abs() > 1e-3 { dof.focal_distance = f; }
            }
        }
        if *t != out { *t = out; }
        (r.written, r.home, r.view) = (Some(out), Some(home), Some(view));
        if let Some(sc) = &sc {
            let mut s = sc.shared.lock().unwrap();
            let info = &mut s.cam;
            info.zoom = z;
            info.shake = force;
            info.fade = curtain.alpha;
            info.view.clone_from(r.shot.as_ref().map_or(&String::new(), |s| &s.id));
            info.follow = r.def.follow.clone().unwrap_or_default();
            info.look = r.def.look_at.clone().unwrap_or_default();
            info.rail.clone_from(r.ride.as_ref().map_or(&String::new(), |x| &x.id));
            info.time_scale = time.relative_speed();
            info.director = r.director.is_some();
            info.focus = r.focus_d.unwrap_or(0.0);
            info.orbit = r.orbit_yaw.to_degrees();
            info.pulled = pulled;
            info.live = r.live.and_then(|e| vcams.get(e).ok()).map(|(.., o)| o.def.id.clone()).unwrap_or_default();
            info.see_through = see.shown() as u32;
            info.lens_shift = r.now_shift.to_array();
        }
    }
    cost.total += t0.elapsed();
    cost.frames += 1;
}

/// Segundos entre duas olhadas de quem esta entre a camera e o alvo (see_through).
const SEE_EVERY: f32 = 0.1;

/// Pose que a troca de camera busca neste quadro: o plano pronto, o ponto de vista (olhando o alvo) ou a casa.
fn shot_goal(s: &mut Shot, from: Vec3, dt: f32, pose_of: &dyn Fn(Entity) -> Option<Transform>, home: Transform) -> Transform {
    match (&mut s.plan, s.to) {
        (Some(pl), _) => match pose_of(pl.target) {
            Some(p) => { let mut g = pl.pose(p, from, dt); if pl.tilt != 0.0 { g.rotation *= Quat::from_rotation_z(pl.tilt); } g }
            None => home,
        },
        (None, Some(e)) => match (pose_of(e), s.aim.and_then(pose_of)) {
            // Ponto de vista que olha para o alvo da camera virtual.
            (Some(p), Some(a)) => { let dir = a.translation + Vec3::Y * 0.8 - p.translation; if dir.length() > 1e-4 && dir.normalize().y.abs() < 0.999 { p.looking_to(dir, Vec3::Y) } else { p } }
            (p, _) => p.unwrap_or(home),
        },
        (None, None) => home,
    }
}
/// Quanto da troca ja andou (0 a 1), pela curva.
fn shot_k(s: &Shot) -> f32 { if s.secs <= 0.0 { 1.0 } else { s.ease.at((s.at / s.secs).clamp(0.0, 1.0)) } }
/// Pose entre duas, sem escala: posicao em linha reta e giro pelo caminho mais curto.
fn mix(from: Transform, goal: Transform, k: f32) -> Transform {
    let to = if from.rotation.dot(goal.rotation) < 0.0 { -goal.rotation } else { goal.rotation };
    Transform { translation: from.translation + (goal.translation - from.translation) * k,
        rotation: (Quat::from_scaled_axis((to * from.rotation.inverse()).to_scaled_axis() * k) * from.rotation).normalize(), scale: Vec3::ONE }
}

/// Quanto andar neste quadro para chegar a ~95% em `secs` segundos, igual em qualquer taxa de quadros.
fn ease_k(dt: f32, secs: f32) -> f32 { if secs <= 0.0 { 1.0 } else { 1.0 - (-3.0 * dt / secs).exp() } }

/// Cortina por cima da tela: so existe depois do primeiro fade e some de vez quando fica transparente.
#[allow(clippy::too_many_arguments)] // sistema do Bevy: cada parametro e um recurso
fn curtain(mut cmd: Commands, mut c: ResMut<Curtain>, mut nodes: Query<(&mut BackgroundColor, &mut Visibility)>, mut time: ResMut<Time<Virtual>>, edit: Option<Res<EditMode>>, sc: Option<Res<script::Scripts>>,
    mut hit: ResMut<HitStop>) {
    // Congelar no impacto conta o tempo do video e depois devolve a velocidade de antes.
    if hit.left > 0.0 && !std::mem::take(&mut hit.fresh) {
        let speed = time.relative_speed();
        hit.left -= if speed > 0.0 { time.delta_secs() / speed } else { 0.0 };
        if hit.left <= 0.0 || edit.is_some() { hit.left = 0.0; time.set_relative_speed(if hit.speed > 0.0 { hit.speed } else { 1.0 }); }
    }
    if edit.is_some() {
        // No editor parado a tela fica limpa e o tempo volta ao normal.
        if c.alpha > 0.0 || c.to > 0.0 { (c.alpha, c.to, c.from, c.secs) = (0.0, 0.0, 0.0, 0.0); }
        if time.relative_speed() != 1.0 { time.set_relative_speed(1.0); }
    } else if c.alpha != c.to {
        c.at += time.delta_secs();
        let k = if c.secs <= 0.0 { 1.0 } else { tween::smooth((c.at / c.secs).clamp(0.0, 1.0)) };
        c.alpha = c.from + (c.to - c.from) * k;
        if let Some(sc) = &sc { sc.shared.lock().unwrap().cam.fade = c.alpha; }
    }
    let color = Color::srgba(c.rgb[0], c.rgb[1], c.rgb[2], c.alpha);
    match c.node.and_then(|n| nodes.get_mut(n).ok()) {
        Some((mut bg, mut vis)) => {
            if bg.0 != color { bg.0 = color; }
            let want = if c.alpha > 0.0 { Visibility::Inherited } else { Visibility::Hidden };
            if *vis != want { *vis = want; }
        }
        None if c.alpha > 0.0 => {
            let n = cmd.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                BackgroundColor(color), GlobalZIndex(i32::MAX - 1), Name::new("cortina"))).id();
            c.node = Some(n);
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use forja_core::{RunPlan, ops};
    use serde_json::{Value, json};

    fn run(name: &str, objs: &[Value], script: &str, plan: Value) -> Value { run_with(name, objs, script, plan, json!({})) }
    /// O mesmo, com configuracoes da cena (settings).
    fn run_with(name: &str, objs: &[Value], script: &str, plan: Value, settings: Value) -> Value { run_setup(name, objs, script, plan, settings, |_| {}) }
    /// O mesmo, com sistemas a mais no jogo (para provocar uma situacao).
    fn run_setup(name: &str, objs: &[Value], script: &str, plan: Value, settings: Value, setup: impl FnOnce(&mut bevy::prelude::App)) -> Value {
        let root = std::env::temp_dir().join(format!("forja-rig-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.rig").unwrap();
        let mut s = ops::load_scene(&root, "main").unwrap();
        let mut set = serde_json::to_value(&s.settings).unwrap();
        for (k, v) in settings.as_object().unwrap() { set[k] = v.clone(); }
        s.settings = serde_json::from_value(set).unwrap();
        ops::upsert(&mut s, objs).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        ops::write(&root.join("scripts/dono.rhai"), script).unwrap();
        let out = root.join("out");
        crate::auto::run_with(&root, serde_json::from_value::<RunPlan>(plan).unwrap(), &out, setup);
        let rep: Value = serde_json::from_str(&std::fs::read_to_string(out.join("report.json")).unwrap()).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(rep["errors"], json!([]), "{:#}", rep["errors"]);
        assert!(rep["expect"].as_array().unwrap().iter().all(|c| c["pass"] == true), "{:#}", rep["expect"]);
        rep
    }

    /// Segue com a distancia do comeco, sem passar do limite, e olha para o alvo.
    #[test]
    fn follows_with_limits_and_looks() {
        run("segue", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}, "camera_rig": {"follow": "bola", "smooth": 0.2, "max": [6, 10, 20], "look_at": "bola"}}}),
            json!({"id": "bola", "components": {"mesh": {"shape": "sphere"}, "script": {"path": "scripts/dono.rhai"}}}),
        ], "fn on_update(dt) { translate(\"bola\", 6.0 * dt, 0, 0); }\n", json!({"frames": 120, "expect": [
            // 2 s a 6 m/s: a bola foi a x = 12, a camera parou no limite x = 6 e vira para a bola.
            "position(\"bola\").x > 11.9", "position(\"camera\").x > 5.99 && position(\"camera\").x < 6.01",
            "position(\"camera\").y > 3.99 && position(\"camera\").y < 4.01", "rotation(\"camera\").y < -10.0",
            "camera_info().follow == \"bola\"",
        ]}));
    }

    /// Tremida passa, zoom chega ao fim, a tela escurece e a camera vai para outro ponto de vista e volta.
    #[test]
    fn shake_zoom_fade_and_cut() {
        run("efeitos", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "alto", "position": [0, 20, 0], "rotation": [-90, 0, 0], "components": {"camera": {"fov": 30}}}),
        ], "fn on_start() { shake(1.0, 0.5); camera_zoom(2.0, 0.5); fade_screen(\"#000000\", 1.0, 0.25); camera_to(\"alto\", 0.5, \"linear\"); after(0.9, \"volta\"); }\n\
            fn volta() { set_var(\"no_alto\", position(\"camera\").y); set_var(\"info\", camera_info()); camera_to(\"camera\", 0.4); fade_screen(\"#ffffff\", 0.0, 0.1); }\n\
            fn on_update(dt) { if time() < 0.2 && camera_info().shake > 0.0 { set_var(\"tremeu\", true); } }\n",
            json!({"frames": 120, "expect": [
                "get_var(\"tremeu\") == true", "camera_info().shake == 0.0", "camera_info().zoom == 2.0",
                "get_var(\"no_alto\") > 19.99", "get_var(\"info\").view == \"alto\"", "get_var(\"info\").fade == 1.0",
                "camera_info().view == \"\"", "camera_info().fade == 0.0",
                "position(\"camera\").y > 3.99 && position(\"camera\").y < 4.01",
            ]}));
    }

    /// O trilho comeca sozinho, passa pelos pontos (a partir do objeto do trilho) e volta para casa no fim.
    #[test]
    fn rail_rides_and_comes_back() {
        run("trilho", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "passeio", "position": [0, 2, 0], "components": {"camera_rail": {"points": [[-10, 0, 0], [0, 6, -5], [10, 0, 0]], "duration": 1.0, "curve": "linear", "blend_time": 0.5}}}),
            json!({"id": "alvo", "components": {"mesh": {"shape": "box"}}}),
        ], "fn on_update(dt) {\n  if time() > 0.02 && time() < 0.04 { set_var(\"comeco\", position(\"camera\")); set_var(\"no_trilho\", camera_info().rail); }\n              if time() > 0.5 && time() < 0.52 { set_var(\"meio\", position(\"camera\")); }\n}\n",
            json!({"frames": 120, "expect": [
                "get_var(\"no_trilho\") == \"passeio\"",
                // Comeca perto do primeiro ponto (-10, 2, 0), passa pelo alto do meio e volta para (0, 4, 9).
                "get_var(\"comeco\").x < -8.5 && get_var(\"comeco\").y < 3.0",
                "get_var(\"meio\").y > 7.0 && get_var(\"meio\").x > -2.5 && get_var(\"meio\").x < 2.5",
                "camera_info().rail == \"\"", "position(\"camera\").z > 8.99 && position(\"camera\").y > 3.99 && position(\"camera\").y < 4.01",
            ]}));
    }

    /// Carro andando em circulo: o script poe na posicao e vira a frente para onde vai.
    const CIRCLE: &str = "fn on_update(dt) {\n  let a = time() * 0.8;\n  set_position(this.id, 12.0 * a.cos(), 0.5, 12.0 * a.sin());\n  set_rotation(this.id, 0, 180.0 - a * 57.2958, 0);\n";

    /// Seguir por tras: a camera fica atras do carro na curva, com atraso, e inclina para dentro.
    #[test]
    fn chase_stays_behind_and_leans() {
        let script = format!("{CIRCLE}  if time() > 3.0 && this.ok == () {{\n    this.ok = true;\n    let c = position(\"camera\"); let p = position(this.id); let f = forward(this.id);\n\
            let dx = c.x - p.x; let dz = c.z - p.z; let n = (dx * dx + dz * dz).sqrt();\n    set_var(\"atras\", -(dx * f.x + dz * f.z) / n); set_var(\"dist\", n); set_var(\"roll\", rotation(\"camera\").z);\n  }}\n}}\n");
        run("seguir_por_tras", &[
            json!({"id": "camera", "components": {"camera": {}, "camera_rig": {"follow": "carro", "behind": true, "offset": [0, 2.5, 7], "smooth": 0.1, "turn_smooth": 0.3, "lean": 6, "look_at": "carro", "look_smooth": 0}}}),
            json!({"id": "carro", "position": [12, 0.5, 0], "components": {"mesh": {"shape": "box", "size": [1.8, 1, 4]}, "script": {"path": "scripts/dono.rhai"}}}),
        ], &script, json!({"frames": 200, "expect": [
            // Atras do carro (com o atraso da curva, nao exatamente), perto dos 7 m e inclinada.
            "get_var(\"atras\") > 0.8", "get_var(\"dist\") > 5.0 && get_var(\"dist\") < 8.5", "get_var(\"roll\").abs() > 1.0 && get_var(\"roll\").abs() < 6.5",
        ]}));
    }

    /// Sem look_at, a camera por tras gira junto e continua olhando para o carro na curva (pedido do usuario:
    /// seguindo por tras ela ficava apontada para a frente e o carro sumia ao dobrar).
    #[test]
    fn chase_without_look_at_aims_at_the_car() {
        let script = format!("{CIRCLE}  if time() > 3.0 && this.ok == () {{\n    this.ok = true;\n    let c = position(\"camera\"); let p = position(this.id); let f = forward(\"camera\");\n\
            let dx = p.x - c.x; let dz = p.z - c.z; let n = (dx * dx + dz * dz).sqrt();\n    set_var(\"mira\", (dx * f.x + dz * f.z) / n);\n  }}\n}}\n");
        run("seguir_por_tras_sem_mira", &[
            json!({"id": "camera", "components": {"camera": {}, "camera_rig": {"follow": "carro", "behind": true, "offset": [0, 2.5, 7], "smooth": 0.1, "turn_smooth": 0.3, "look_smooth": 0}}}),
            json!({"id": "carro", "position": [12, 0.5, 0], "components": {"mesh": {"shape": "box", "size": [1.8, 1, 4]}, "script": {"path": "scripts/dono.rhai"}}}),
        ], &script, json!({"frames": 200, "expect": ["get_var(\"mira\") > 0.9"]}));
    }

    /// Lista de planos do run: corta entre tipos prontos, passa suave para o de cima e entra em camera lenta.
    #[test]
    fn shot_list_cuts_blends_and_slows_down() {
        let script = format!("{CIRCLE}  if time() > 1.5 && this.ok == () {{ this.ok = true; set_var(\"plano\", camera_info().view); set_var(\"altura\", position(\"camera\").y); }}\n}}\n");
        run("planos", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "carro", "position": [12, 0.5, 0], "components": {"mesh": {"shape": "box"}, "script": {"path": "scripts/dono.rhai"}}}),
        ], &script, json!({"frames": 180, "shots": [
            {"at": 0, "camera": "chase", "target": "carro"},
            {"at": 0.6, "camera": "side", "target": "carro"},
            {"at": 1.0, "camera": "top", "target": "carro", "transition": "blend", "secs": 0.4, "height": 18},
            {"at": 2.0, "camera": "orbit", "target": "carro", "time_scale": 0.5},
        ], "expect": [
            "get_var(\"plano\") == \"top\"", "get_var(\"altura\") > 17.9",
            "camera_info().view == \"orbit\"", "camera_info().time_scale == 0.5", "time() < 2.6",
        ]}));
    }

    /// Os mesmos planos pelo script, com opcoes, e erro claro para tipo que nao existe.
    #[test]
    fn camera_shot_from_script() {
        run("plano_script", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "carro", "components": {"mesh": {"shape": "box"}, "script": {"path": "scripts/dono.rhai"}}}),
        ], "fn on_start() { camera_shot(this.id, \"crane\", 0, #{height: 1, to: 9, speed: 0.5}); set_var(\"ruim\", \"\"); }\n\
            fn on_update(dt) { if time() > 0.2 && this.e == () { this.e = 1; try { camera_shot(this.id, \"voando\"); } catch (err) { set_var(\"ruim\", `${err}`); } } }\n",
            json!({"frames": 60, "expect": ["camera_info().view == \"crane\"", "position(\"camera\").y > 8.9", "get_var(\"ruim\").contains(\"voando\")"]}));
    }

    /// Parede entre o alvo e a camera: a camera chega mais perto e nao fica atras do muro.
    #[test]
    fn walls_pull_the_camera_in() {
        run("parede", &[
            json!({"id": "camera", "position": [0, 2, 10], "components": {"camera": {}, "camera_rig": {"follow": "bola", "look_at": "bola", "smooth": 0}}}),
            json!({"id": "bola", "components": {"mesh": {"shape": "sphere"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "muro", "position": [0, 2, 5], "components": {"mesh": {"shape": "box", "size": [12, 6, 0.5]}, "collider": {}}}),
        ], "fn on_update(dt) {}\n", json!({"frames": 30, "expect": ["camera_info().pulled", "position(\"camera\").z < 4.8 && position(\"camera\").z > 0.3"]}));
    }

    /// Tremida pronta segura a forca (terremoto) e congelar no impacto para o jogo um instante e volta ao normal.
    #[test]
    fn shake_presets_and_hit_stop() {
        run("impacto", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "bola", "components": {"mesh": {"shape": "sphere"}, "script": {"path": "scripts/dono.rhai"}}}),
        ], "fn on_start() { shake(\"terremoto\"); hit_stop(0.5); }\n\
            fn on_update(dt) { if time() > 1.2 && this.t == () { this.t = 1; set_var(\"forca\", camera_info().shake); } }\n",
            json!({"frames": 120, "expect": [
                // 2 s de video, 0,5 s congelado: o jogo andou so ~1,5 s; e o terremoto ainda segura a forca em 1,2 s.
                "time() > 1.35 && time() < 1.6", "camera_info().time_scale == 1.0", "get_var(\"forca\") > 0.4",
            ]}));
    }

    /// Camera do jogador: arrastar o dedo gira em volta do alvo; parado de mexer e com o alvo andando, volta para tras.
    #[test]
    fn player_orbit_and_recenter() {
        run("orbita", &[
            json!({"id": "camera", "position": [0, 3, 8], "components": {"camera": {}, "camera_rig": {"follow": "heroi", "look_at": "heroi", "behind": true, "player_orbit": true, "recenter": 0.6, "smooth": 0.1}}}),
            json!({"id": "heroi", "components": {"mesh": {"shape": "capsule"}, "script": {"path": "scripts/dono.rhai"}}}),
        ], "fn on_update(dt) {\n  if time() > 0.9 && this.t == () { this.t = 1; set_var(\"girou\", camera_info().orbit); }\n  if time() > 1.5 { translate(this.id, 0, 0, -4.0 * dt); }\n}\n",
            json!({"frames": 240, "inputs": [{"do": "touch", "frame": 10, "x": 0.3, "y": 0.5, "to": [0.7, 0.5], "frames": 20}], "expect": [
                "get_var(\"girou\") < -30.0", "camera_info().orbit.abs() < 5.0",
            ]}));
    }

    /// Diretor automatico: troca de plano sozinho, sem repetir o mesmo seguido.
    #[test]
    fn director_cuts_by_itself() {
        let script = format!("{CIRCLE}  let v = camera_info().view;\n  if v != this.last {{ this.last = v; set_var(\"cortes\", get_var(\"cortes\", 0) + 1); }}\n}}\n");
        run("diretor", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "carro", "position": [12, 0.5, 0], "components": {"mesh": {"shape": "box"}, "script": {"path": "scripts/dono.rhai"}}}),
        ], &script, json!({"frames": 300, "shots": [{"at": 0, "camera": "director", "target": "carro"}], "expect": [
            "camera_info().director", "get_var(\"cortes\") >= 3", "camera_info().view != \"\"",
        ]}));
    }

    /// Foco de cinema: com desfoque no visual, a distancia de foco vai para a do alvo.
    #[test]
    fn focus_follows_the_subject() {
        run("foco", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}, "visual": {"depth_of_field": 0.6}, "camera_rig": {"look_at": "bola", "look_smooth": 0}}}),
            json!({"id": "bola", "components": {"mesh": {"shape": "sphere"}}}),
        ], "", json!({"frames": 60, "quality": "high", "expect": ["camera_info().focus > 9.6 && camera_info().focus < 10.1"]}));
    }

    /// mount: a camera vai presa no objeto, no deslocamento pedido, olhando para onde ele aponta, sem atraso.
    #[test]
    fn mount_rides_with_the_object() {
        let script = format!("{CIRCLE}  if time() > 2.0 && this.ok == () {{\n    this.ok = true;\n    let c = position(\"camera\"); let p = position(this.id); let f = forward(this.id); let g = forward(\"camera\");\n\
            let dx = c.x - p.x - 0.6 * f.x; let dy = c.y - p.y - 0.95; let dz = c.z - p.z - 0.6 * f.z;\n    set_var(\"longe\", (dx * dx + dy * dy + dz * dz).sqrt()); set_var(\"mira\", f.x * g.x + f.z * g.z);\n  }}\n}}\n");
        run("presa", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "caixa", "position": [12, 0.5, 0], "components": {"mesh": {"shape": "box", "size": [1.8, 1, 4]}, "script": {"path": "scripts/dono.rhai"}}}),
        ], &script, json!({"frames": 150, "shots": [{"at": 0, "camera": "mount", "target": "caixa", "point": [0, 0.95, -0.6]}], "expect": [
            "camera_info().view == \"mount\"", "get_var(\"longe\") < 0.35", "get_var(\"mira\") > 0.99",
        ]}));
    }

    /// orbit por toque: arrastar gira em volta do alvo; solto, continua um pouco e para; parado um tempo, volta a girar.
    #[test]
    fn orbit_turns_with_the_finger_and_alone() {
        let script = "fn on_start() { camera_shot(this.id, \"orbit\", 0, #{speed: 10}); }\n\
            fn on_update(dt) {\n  let t = time();\n  let c = position(\"camera\");\n\
              if t > 0.1 && this.a == () { this.a = 1; set_var(\"a\", c); }\n  if t > 0.75 && this.b == () { this.b = 1; set_var(\"b\", c); }\n\
              if t > 2.0 && this.c == () { this.c = 1; set_var(\"c\", c); }\n  if t > 2.4 && this.d == () { this.d = 1; set_var(\"d\", c); }\n\
              if t > 4.5 && this.e == () { this.e = 1; set_var(\"e\", c); }\n  if t > 5.5 && this.f == () { this.f = 1; set_var(\"f\", c); }\n}\n";
        // cos do angulo entre duas posicoes da camera em volta do alvo (na origem).
        let cos = |a: &str, b: &str| format!("(get_var(\"{a}\").x * get_var(\"{b}\").x + get_var(\"{a}\").z * get_var(\"{b}\").z) / ((get_var(\"{a}\").x * get_var(\"{a}\").x + get_var(\"{a}\").z * get_var(\"{a}\").z).sqrt() * (get_var(\"{b}\").x * get_var(\"{b}\").x + get_var(\"{b}\").z * get_var(\"{b}\").z).sqrt())");
        run("orbita_toque", &[
            json!({"id": "camera", "position": [0, 2, 6], "components": {"camera": {}}}),
            json!({"id": "caixa", "components": {"mesh": {"shape": "box"}, "script": {"path": "scripts/dono.rhai"}}}),
        ], script, json!({"frames": 360, "inputs": [{"do": "touch", "frame": 12, "x": 0.3, "y": 0.5, "to": [0.7, 0.5], "frames": 20}], "expect": [
            "camera_info().view == \"orbit\"",
            // O arrasto de 40% da tela gira ~72 graus; a inercia ja parou aos 2 s; aos 5 s gira sozinho (~10 graus por segundo).
            format!("{} < 0.5", cos("a", "b")), format!("{} > 0.9998", cos("c", "d")), format!("{} < 0.995 && {} > 0.95", cos("e", "f"), cos("e", "f")),
        ]}));
    }

    /// free: a camera livre comeca no alvo e anda pelo joystick; screenshot grava o PNG do quadro.
    #[test]
    fn free_camera_walks_and_screenshot_saves_a_png() {
        let rep = run("livre", &[
            json!({"id": "camera", "position": [0, 4, 12], "components": {"camera": {}}}),
            json!({"id": "bola", "components": {"mesh": {"shape": "sphere"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "controle", "components": {"joystick": {"action": "andar"}}}),
        ], "fn on_start() { camera_shot(this.id, \"free\", 0, #{distance: 5, roll: 8, action: \"andar\"}); }\n\
            fn on_update(dt) {\n  if time() > 0.3 && this.a == () { this.a = 1; set_var(\"x0\", position(\"camera\").x); set_var(\"foto\", screenshot(\"teste\")); }\n}\n",
            json!({"frames": 90, "inputs": [{"do": "axis", "frame": 30, "action": "andar", "x": 1, "y": 0, "frames": 40}], "expect": [
                "camera_info().view == \"free\"", "get_var(\"foto\").ends_with(\"teste.png\")",
                // 40 quadros a 6 m/s para a direita, e a camera inclinada 8 graus.
                "position(\"camera\").x - get_var(\"x0\") > 3.0", "rotation(\"camera\").z.abs() > 7.0",
            ]}));
        assert!(rep["screenshots"].as_array().unwrap().iter().any(|s| s.as_str().unwrap().ends_with("teste.png")), "{:#}", rep["screenshots"]);
    }

    /// Editor: o projeto abre depois do Startup e pode trocar; a pasta das fotos segue a raiz do projeto.
    #[test]
    fn shot_dir_follows_project_opened_later() {
        use super::*;
        let mut app = App::new();
        script::plugin(&mut app);
        let mut tick = Schedule::default();
        tick.add_systems(shot_dir.run_if(resource_exists_and_changed::<DiskRoot>));
        let dir = |w: &World| w.resource::<script::Scripts>().shared.lock().unwrap().cam.shot_dir.clone();
        let w = app.world_mut();
        tick.run(w);
        assert_eq!(dir(w), "", "sem projeto aberto, sem pasta");
        for p in ["/tmp/a", "/tmp/b"] {
            w.insert_resource(DiskRoot(p.into()));
            tick.run(w);
            assert_eq!(dir(w), std::path::Path::new(p).join(".forja/captures").to_string_lossy());
        }
    }

    /// Cameras virtuais: a de maior prioridade leva a camera; camera_use passa na frente e "" devolve as prioridades;
    /// todas desligadas, a camera volta para casa.
    #[test]
    fn virtual_cameras_by_priority_and_use() {
        let at = |t: f64, name: &str| format!("  if time() > {t} && this.{name} == () {{ this.{name} = 1; set_var(\"{name}\", position(\"camera\")); set_var(\"{name}_live\", camera_info().live); }}\n");
        let script = format!("fn on_update(dt) {{\n{}{}{}{}  if time() > 0.6 && this.p == () {{ this.p = 1; camera_priority(\"alto\", 20); }}\n\
              if time() > 1.0 && this.u == () {{ this.u = 1; camera_use(\"lado\", 0); }}\n  if time() > 1.4 && this.v == () {{ this.v = 1; camera_use(\"\"); }}\n\
              if time() > 1.8 && this.w == () {{ this.w = 1; set_visible(\"alto\", false); set_visible(\"lado\", false); }}\n}}\n",
            at(0.5, "a"), at(0.9, "b"), at(1.3, "c"), at(1.7, "d"));
        run("virtuais", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "heroi", "components": {"mesh": {"shape": "capsule"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "lado", "position": [10, 2, 0], "components": {"virtual_camera": {"priority": 10, "blend": 0.3, "target": "heroi"}}}),
            json!({"id": "alto", "position": [0, 20, 0.1], "components": {"virtual_camera": {"priority": 5, "blend": 0, "target": "heroi", "fov": 30}}}),
        ], &script, json!({"frames": 150, "expect": [
            "get_var(\"a\").x > 9.99 && get_var(\"a_live\") == \"lado\"",
            "get_var(\"b\").y > 19.99 && get_var(\"b_live\") == \"alto\"",
            "get_var(\"c\").x > 9.99 && get_var(\"c_live\") == \"lado\"",
            "get_var(\"d\").y > 19.99 && get_var(\"d_live\") == \"alto\"",
            // Olhando para o heroi, e no fim de volta em casa, sem camera virtual no comando.
            "camera_info().live == \"\"", "position(\"camera\").y > 3.99 && position(\"camera\").y < 4.01 && position(\"camera\").z > 8.99",
        ]}));
    }

    /// lens_shift: o da camera do jogo vale em casa; a camera virtual traz o seu, misturado na troca como a lente; ao
    /// sair, volta para o da camera do jogo.
    #[test]
    fn lens_shift_blends_between_cameras() {
        let at = |t: f64, name: &str| format!("  if time() > {t} && this.{name} == () {{ this.{name} = 1; set_var(\"{name}\", camera_info().lens_shift); }}\n");
        let script = format!("fn on_update(dt) {{\n{}{}{}{}  if time() > 0.4 && this.p == () {{ this.p = 1; camera_priority(\"lado\", 20); }}\n\
              if time() > 1.6 && this.q == () {{ this.q = 1; set_visible(\"lado\", false); }}\n}}\n",
            at(0.3, "a"), at(0.65, "b"), at(1.5, "c"), at(2.4, "d"));
        run("lens_shift", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {"lens_shift": [0, 0.3]}}}),
            json!({"id": "heroi", "components": {"mesh": {"shape": "capsule"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "lado", "position": [10, 2, 0], "components": {"virtual_camera": {"priority": 0, "blend": 0.5, "curve": "linear", "target": "heroi", "lens_shift": [0.2, -0.1]}}}),
        ], &script, json!({"frames": 180, "expect": [
            "get_var(\"a\")[0] == 0.0 && get_var(\"a\")[1] > 0.299 && get_var(\"a\")[1] < 0.301",
            // No meio da troca (0,25 s de 0,5): metade do caminho entre [0, 0.3] e [0.2, -0.1].
            "get_var(\"b\")[0] > 0.05 && get_var(\"b\")[0] < 0.15 && get_var(\"b\")[1] > 0.0 && get_var(\"b\")[1] < 0.2",
            "get_var(\"c\")[0] > 0.199 && get_var(\"c\")[1] < -0.099",
            "get_var(\"d\")[0] < 0.001 && get_var(\"d\")[1] > 0.299",
        ]}));
    }

    /// set_lens_shift: na camera do jogo, na hora e suave (sai do mostrado); numa camera virtual na tela, muda ja.
    #[test]
    fn set_lens_shift_from_script() {
        let at = |t: f64, name: &str| format!("  if time() > {t} && this.{name} == () {{ this.{name} = 1; set_var(\"{name}\", camera_info().lens_shift); }}\n");
        let script = format!("fn on_update(dt) {{\n{}{}{}{}  if time() > 0.2 && this.p == () {{ this.p = 1; set_lens_shift(\"camera\", 0, 0.3); }}\n\
              if time() > 0.5 && this.q == () {{ this.q = 1; set_lens_shift(\"camera\", 0.2, 0.0, 1.0); }}\n\
              if time() > 1.8 && this.u == () {{ this.u = 1; camera_use(\"lado\", 0); }}\n\
              if time() > 2.0 && this.v == () {{ this.v = 1; set_lens_shift(\"lado\", 0, -0.2); }}\n}}\n",
            at(0.3, "a"), at(1.0, "b"), at(1.7, "c"), at(2.2, "d"));
        run("set_lens_shift", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "heroi", "components": {"mesh": {"shape": "capsule"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "lado", "position": [10, 2, 0], "components": {"virtual_camera": {"priority": 0, "target": "heroi"}}}),
        ], &script, json!({"frames": 150, "expect": [
            "get_var(\"a\")[0] == 0.0 && get_var(\"a\")[1] > 0.299",
            // Meio da troca suave de 1 s: entre [0, 0.3] e [0.2, 0].
            "get_var(\"b\")[0] > 0.02 && get_var(\"b\")[0] < 0.18 && get_var(\"b\")[1] > 0.02 && get_var(\"b\")[1] < 0.28",
            "get_var(\"c\")[0] > 0.199 && get_var(\"c\")[1].abs() < 0.001",
            "get_var(\"d\")[0].abs() < 0.001 && get_var(\"d\")[1] < -0.199",
        ]}));
    }

    /// Trocar de cena no mesmo passo em que a camera ganha o deslocamento de lente nao pode fechar o motor: o
    /// componente chegava depois de a camera sumir ("Entity despawned" no insert<LensShift>). O script troca de cena
    /// a cada poucos quadros, e o editor (Jogar) e o celular (mudancas chegando) reabrem a cena direto no mundo, no
    /// meio do passo, logo depois de a camera pedir o componente.
    #[test]
    fn reloading_the_scene_while_lens_shift_changes_does_not_crash() {
        use bevy::prelude::*;
        use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
        let script = "fn on_update(dt) { let n = (get_var(\"t_n\") ?? 0) + 1; set_var(\"t_n\", n);\n\
              set_lens_shift(\"lado\", 0, if n % 2 == 0 { 0.3 } else { -0.2 }); set_lens_shift(\"camera\", 0.1, 0, 0.2);\n\
              if n < 80 && n % 3 == 2 { load_scene(\"main\"); } }\n";
        let reopened = Arc::new(AtomicUsize::new(0));
        let count = reopened.clone();
        // Cada camera nova vive um quadro a mais antes da troca (0, 1, 2...): uma delas cai no quadro em que a
        // camera pede o componente, com a troca na fila antes do pedido.
        let reopen = move |mut cmd: Commands, cams: Query<Entity, (With<Camera3d>, With<crate::Obj>)>, mut st: Local<(Option<Entity>, usize)>| {
            let Some(cam) = cams.iter().next() else { return };
            let n = count.load(Ordering::Relaxed);
            if n >= 10 { return; }
            if st.0 != Some(cam) { *st = (Some(cam), 0); } else { st.1 += 1; }
            if st.1 == n { count.fetch_add(1, Ordering::Relaxed); cmd.queue(|w: &mut World| crate::open_scene(w, "main")); }
        };
        run_setup("reload_lens_shift", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "heroi", "components": {"mesh": {"shape": "capsule"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "lado", "position": [10, 2, 0], "components": {"virtual_camera": {"priority": 10, "target": "heroi", "lens_shift": [0, 0.2]}}}),
        ], script, json!({"frames": 600, "expect": ["get_var(\"t_n\") > 21", "camera_info().live == \"lado\""]}), json!({}),
            |app| { app.add_systems(PostUpdate, reopen.before_ignore_deferred(super::run)); });
        assert_eq!(reopened.load(Ordering::Relaxed), 10, "a cena nao foi reaberta em todos os quadros");
    }

    /// A timeline escolhe a camera virtual na hora marcada e depois devolve para as prioridades.
    #[test]
    fn timeline_picks_the_camera() {
        run("timeline_camera", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "heroi", "components": {"mesh": {"shape": "capsule"}, "script": {"path": "scripts/dono.rhai"},
                "timeline": {"cameras": [{"time": 0.3, "camera": "lado", "blend": 0}, {"time": 0.8, "camera": ""}]}}}),
            json!({"id": "lado", "position": [10, 2, 0], "components": {"virtual_camera": {"priority": 0, "target": "heroi"}}}),
        ], "fn on_update(dt) { if time() > 0.5 && this.a == () { this.a = 1; set_var(\"x\", position(\"camera\").x); set_var(\"f\", forward(\"camera\")); set_var(\"live\", camera_info().live); } }\n",
            json!({"frames": 150, "expect": [
                // Na marca: no lado, olhando para o heroi (-x). Prioridade 0 e reserva: solta pela timeline, a camera volta para casa.
                "get_var(\"x\") > 9.99", "get_var(\"f\").x < -0.95", "get_var(\"live\") == \"lado\"",
                "camera_info().live == \"\"", "position(\"camera\").z > 8.99 && position(\"camera\").y > 3.99 && position(\"camera\").y < 4.01",
            ]}));
    }

    /// see_through: o muro entre a camera virtual e o alvo fica transparente, a camera nao se mexe, e volta quando sai.
    #[test]
    fn see_through_fades_what_is_in_between() {
        run("transparente", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "bola", "components": {"mesh": {"shape": "sphere"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "fixa", "position": [0, 2, 10], "components": {"virtual_camera": {"target": "bola", "blend": 0, "see_through": true, "see_through_alpha": 0.1}}}),
            json!({"id": "muro", "position": [0, 2, 5], "components": {"mesh": {"shape": "box", "size": [12, 6, 0.5]}, "collider": {}}}),
            // Marcado para nunca sumir (como o chao): continua solido no caminho.
            json!({"id": "grade", "position": [0, 2, 7], "tags": ["never_fade"], "components": {"mesh": {"shape": "box", "size": [12, 6, 0.1]}, "collider": {}}}),
        ], "fn on_update(dt) {\n  if time() > 0.5 && this.a == () { this.a = 1; set_var(\"n\", camera_info().see_through); set_var(\"z\", position(\"camera\").z); set_position(\"muro\", 40, 2, 5); }\n}\n",
            json!({"frames": 90, "expect": [
                "get_var(\"n\") == 1", "get_var(\"z\") > 9.99", "!camera_info().pulled", "camera_info().see_through == 0",
            ]}));
    }

    /// Zona: a camera virtual so vale com o alvo dentro da caixa do objeto da zona; entra, troca; sai, volta.
    #[test]
    fn zone_switches_the_camera() {
        let at = |t: f64, n: &str| format!("  if time() > {t} && this.{n} == () {{ this.{n} = 1; set_var(\"{n}\", camera_info().live); }}\n");
        let script = format!("fn on_update(dt) {{\n  translate(this.id, 6.0 * dt, 0, 0);\n{}{}{}}}\n", at(1.0, "antes"), at(1.7, "dentro"), at(2.6, "depois"));
        run("zona", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "heroi", "components": {"mesh": {"shape": "capsule"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "area", "position": [10, 0, 0], "scale": [4, 4, 4]}),
            json!({"id": "porta", "position": [10, 6, 6], "components": {"virtual_camera": {"target": "heroi", "zone": "area", "blend": 0.2}}}),
        ], &script, json!({"frames": 180, "expect": [
            "get_var(\"antes\") == \"\"", "get_var(\"dentro\") == \"porta\"", "get_var(\"depois\") == \"\"",
        ]}));
    }

    /// A troca sai da camera anterior andando: no meio da troca, a camera ja levou o movimento da anterior junto.
    /// O blend padrao vem da cena (camera_blend).
    #[test]
    fn blend_leaves_a_moving_camera() {
        run_with("troca_andando", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "heroi", "components": {"mesh": {"shape": "capsule"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "a", "parent": "heroi", "position": [0, 2, 6], "components": {"virtual_camera": {"target": "heroi", "blend": 0}}}),
            json!({"id": "b", "position": [0, 10, 0.1], "components": {"virtual_camera": {"priority": 0, "target": "heroi", "curve": "linear"}}}),
        ], "fn on_update(dt) {\n  translate(this.id, 4.0 * dt, 0, 0);\n  if time() > 1.0 && this.u == () { this.u = 1; camera_use(\"b\"); }\n\
              if time() > 1.5 && this.m == () { this.m = 1; set_var(\"meio\", position(\"camera\").x); }\n}\n",
            // Parada no comeco (x = 4), a meia troca daria x = 2; andando junto (a em x = 6), da x = 3.
            json!({"frames": 150, "expect": ["get_var(\"meio\") > 2.6 && get_var(\"meio\") < 3.4", "position(\"camera\").y > 9.99"]}),
            json!({"camera_blend": 1.0, "camera_curve": "smooth"}));
    }

    /// shake_at: a tremida nasce no objeto; longe alem do raio, nada; perto da camera, quase toda a forca.
    #[test]
    fn shake_at_fades_with_distance() {
        run("tremida_longe", &[
            json!({"id": "camera", "position": [0, 4, 9], "components": {"camera": {}}}),
            json!({"id": "perto", "position": [0, 4, 8], "components": {"mesh": {"shape": "sphere"}, "script": {"path": "scripts/dono.rhai"}}}),
            json!({"id": "longe", "position": [100, 0, 0], "components": {"mesh": {"shape": "sphere"}}}),
        ], "fn on_start() { shake_at(\"longe\", \"explosion\", 30); }\n\
            fn on_update(dt) {\n  if time() > 0.1 && this.a == () { this.a = 1; set_var(\"longe\", camera_info().shake); shake_at(this.id, 0.8, 0.5, 30); }\n\
              else if this.a == 1 && this.b == () { this.b = 1; set_var(\"perto\", camera_info().shake); }\n}\n",
            json!({"frames": 30, "expect": ["get_var(\"longe\") == 0.0", "get_var(\"perto\") > 0.6"]}));
    }

    /// fade_in abre a cena do preto.
    #[test]
    fn scene_opens_from_black() {
        run("abre", &[json!({"id": "camera", "components": {"camera": {}, "camera_rig": {"fade_in": 0.5}, "script": {"path": "scripts/dono.rhai"}}})],
            "fn on_update(dt) { if time() < 0.1 { set_var(\"comeco\", camera_info().fade); } }\n",
            json!({"frames": 60, "expect": ["get_var(\"comeco\") > 0.85", "camera_info().fade == 0.0"]}));
    }
}
