//! Toque, mouse e teclado viram acoes com nome. O mesmo caminho serve para celular, computador e testes.
use crate::{core::ui_rect, *};
use bevy::input::touch::{TouchInput, TouchPhase};
use std::collections::{BTreeMap, BTreeSet};

/// A finger on the screen. `key` is the number that the system gives it, in any order (an iPhone uses a memory address, and
/// Android gives the number of a finger that left to the next one); `id` counts up as the fingers arrive.
#[derive(Clone, Debug)]
pub struct Touch { key: u64, pub id: i64, pub start: Vec2, pub pos: Vec2, owner: Option<String> }
#[derive(Resource, Default)]
pub struct Input {
    pub held: BTreeSet<String>,
    /// Acoes que comecaram desde o ultimo passo do jogo
    pub just: BTreeSet<String>,
    pub axes: BTreeMap<String, Vec2>,
    /// Fingers down, in the order they arrived: the first one stays the first while it is on the screen
    pub touches: Vec<Touch>,
    /// Number of the last finger that arrived
    last_id: i64,
    /// Toques novos fora dos controles, na posicao da tela
    pub taps: Vec<Vec2>,
    /// Entradas do roteiro de teste
    pub forced_held: BTreeSet<String>,
    pub forced_axes: BTreeMap<String, Vec2>,
    /// Toques para as telas (lista, campo, aba): screen.rs le e esvazia
    pub ui: Vec<UiTouch>,
    /// Letras digitadas desde o ultimo quadro (roteiro do run); "\n" confirma
    pub typed: String,
    /// Um campo de texto esta aberto: o teclado e dele, nao do joystick nem dos botoes
    pub typing: bool,
    /// Roda do mouse desde o ultimo quadro: ponto da tela e pontos a rolar (positivo = desce)
    pub wheel: Vec<(Vec2, f32)>,
    /// Pinch since the script last read it (pinch() in scripts)
    pub pinch: Pinch,
    /// The two free fingers of the last frame, to measure the pinch
    pub(crate) fingers: Vec<(i64, Vec2)>,
}
/// Two-finger pinch since the script last read it. `scale` > 1 = fingers apart (zoom in), < 1 = together;
/// `moved` = how the fingers' middle moved, as a fraction of the screen (like touch()); `active` = two fingers down,
/// or a wheel or trackpad pinch since then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pinch { pub scale: f32, pub moved: Vec2, pub active: bool }
impl Default for Pinch { fn default() -> Self { Self { scale: 1.0, moved: Vec2::ZERO, active: false } } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase { Start, Move, End }
/// Um toque e o item de tela embaixo dele quando comecou.
#[derive(Clone, Debug)]
pub struct UiTouch { pub id: u64, pub phase: Phase, pub pos: Vec2, pub(crate) hit: Option<crate::screen::Hit> }
impl Input {
    /// Free fingers (that did not start on a control), in the order they arrived: touch() and touches() of the scripts, the
    /// drag and the pinch of the camera.
    pub fn free_touches(&self) -> impl Iterator<Item = &Touch> + '_ { self.touches.iter().filter(|t| t.owner.is_none()) }
    fn press(&mut self, key: u64, pos: Vec2, owner: Option<String>) {
        self.touches.retain(|t| t.key != key);
        self.last_id += 1;
        self.touches.push(Touch { key, id: self.last_id, start: pos, pos, owner });
    }
    /// Mouse wheel at a screen point: scrolls the list under it (screen.rs); anywhere else it is a pinch, one line
    /// (40 points) = 10%, up = zoom in.
    pub fn scroll(&mut self, pos: Vec2, dy: f32, hits: &crate::screen::Hits) {
        self.wheel.push((pos, dy));
        if hits.ready && matches!(hits.pick(pos), Some(crate::screen::Hit::List(_))) { return; }
        self.pinch.scale *= 1.1f32.powf(-dy / 40.0);
        self.pinch.active = true;
    }
    /// The script read the pinch: it starts again, still active while two fingers are down.
    pub fn take_pinch(&mut self) -> Pinch {
        let p = std::mem::take(&mut self.pinch);
        self.pinch.active = self.fingers.len() == 2;
        p
    }
    /// Two free fingers (not on a control): how far apart they moved and where their middle went.
    fn two_fingers(&mut self, screen: Vec2) {
        let now: Vec<(i64, Vec2)> = self.free_touches().take(2).map(|t| (t.id, t.pos)).collect();
        if now.len() == 2 {
            self.pinch.active = true;
            if self.fingers.len() == 2 && self.fingers[0].0 == now[0].0 && self.fingers[1].0 == now[1].0 {
                let gap = |v: &[(i64, Vec2)]| v[0].1.distance(v[1].1);
                let mid = |v: &[(i64, Vec2)]| (v[0].1 + v[1].1) / 2.0;
                if gap(&self.fingers) > 1.0 { self.pinch.scale *= gap(&now) / gap(&self.fingers); }
                self.pinch.moved += (mid(&now) - mid(&self.fingers)) / screen.max(Vec2::ONE);
            }
        }
        self.fingers = now;
    }
}

pub fn plugin(app: &mut App) {
    // The trackpad pinch (Mac) is a pinch too; registered here for runs without the input plugin.
    app.init_resource::<Input>().init_resource::<Controls>().add_message::<bevy::input::gestures::PinchGesture>()
        .add_systems(PreUpdate, (controls, gather).chain().after(bevy::input::InputSystems).after(screen_size));
}

/// The objects with a control (tilt, button, joystick). A big scene has thousands of objects and a few controls: the
/// list is made again only when an object changes, is born or goes away, not every frame.
#[derive(Resource, Default)]
struct Controls { list: Vec<Entity>, made: bool }
fn controls(mut c: ResMut<Controls>, changed: Query<(), Changed<Obj>>, mut gone: RemovedComponents<Obj>, objs: Query<(Entity, &Obj)>) {
    let left = gone.read().count() > 0;
    if c.made && !left && changed.is_empty() { return; }
    c.made = true;
    c.list = objs.iter().filter(|(_, o)| { let k = &o.def.components; k.tilt.is_some() || k.button.is_some() || k.joystick.is_some() }).map(|(e, _)| e).collect();
}

const MOUSE: u64 = u64::MAX;

#[allow(clippy::too_many_arguments)] // sistema do Bevy: cada parametro e um recurso
fn gather(mut inp: ResMut<Input>, mut msgs: MessageReader<TouchInput>, mut wheel: MessageReader<bevy::input::mouse::MouseWheel>, mut gesture: MessageReader<bevy::input::gestures::PinchGesture>, mouse: Option<Res<ButtonInput<MouseButton>>>, keys: Option<Res<ButtonInput<KeyCode>>>,
    windows: Query<&Window>, objs: Query<&Obj>, screen: Res<Screen>, flow: Res<Flow>, off: Option<Res<OffscreenTarget>>, hits: Res<crate::screen::Hits>,
    pads: Query<&bevy::input::gamepad::Gamepad>, controls: Res<Controls>) {
    if !matches!(*flow, Flow::Running) { msgs.clear(); inp.touches.clear(); inp.just.clear(); inp.taps.clear(); inp.ui.clear(); inp.typed.clear(); inp.wheel.clear(); wheel.clear(); gesture.clear(); inp.pinch = Pinch::default(); inp.fingers.clear(); crate::device::want_tilt(false); return; }
    for g in gesture.read() { inp.pinch.scale *= (1.0 + g.0).max(0.1); inp.pinch.active = true; }
    let mut ev: Vec<(u64, TouchPhase, Vec2)> = msgs.read().map(|m| (m.id, m.phase, m.position)).collect();
    if let (Some(m), Ok(w)) = (mouse, windows.single()) && off.is_none() && let Some(p) = w.cursor_position() {
        if m.just_pressed(MouseButton::Left) { ev.push((MOUSE, TouchPhase::Started, p)); }
        else if m.pressed(MouseButton::Left) { ev.push((MOUSE, TouchPhase::Moved, p)); }
        if m.just_released(MouseButton::Left) { ev.push((MOUSE, TouchPhase::Ended, p)); }
        // Roda: uma linha = 40 pontos. Para cima (y positivo) volta ao comeco da lista.
        let k = (screen.0.min_element() / core::UI_SHORT_SIDE).max(1e-3);
        for w in wheel.read() {
            let dy = match w.unit { bevy::input::mouse::MouseScrollUnit::Line => -w.y * 40.0, bevy::input::mouse::MouseScrollUnit::Pixel => -w.y / k };
            inp.scroll(p, dy, &hits);
        }
    }
    wheel.clear();
    let scr = [screen.0.x, screen.0.y];
    let rect = |r: [f32; 4]| Rect::new(r[0], r[1], r[0] + r[2], r[1] + r[3]);
    let mut held = inp.forced_held.clone();
    for (id, phase, pos) in ev {
        match phase {
            TouchPhase::Started => {
                // Com a tela montada, vale o item que esta por cima (painel na frente segura o toque; botao dentro
                // de painel ou de lista acha o lugar certo). Sem layout (testes sem tela), a conta pelo componente.
                let hit = if hits.ready { hits.pick(pos).cloned() } else { None };
                inp.ui.push(UiTouch { id, phase: Phase::Start, pos, hit: hit.clone() });
                let owner = if hits.ready { hit.map(|h| match h { crate::screen::Hit::Action(a) => a, _ => String::new() }) } else { controls.list.iter().filter_map(|e| objs.get(*e).ok()).find_map(|o| {
                    let c = &o.def.components;
                    if let Some(b) = &c.button && !b.disabled && rect(ui_rect(b.anchor, b.offset, b.size, scr)).contains(pos) { return Some(b.action.clone()); }
                    if let Some(j) = &c.joystick && rect(ui_rect(j.anchor, j.offset, [j.size; 2], scr)).inflate(16.0).contains(pos) { return Some(j.action.clone()); }
                    None
                }) };
                if owner.is_none() { inp.taps.push(pos); }
                // Conta mesmo que o dedo saia antes do proximo passo do jogo.
                if let Some(a) = &owner && !a.is_empty() && !inp.held.contains(a) { inp.just.insert(a.clone()); }
                inp.press(id, pos, owner);
            }
            TouchPhase::Moved => if let Some(t) = inp.touches.iter_mut().find(|t| t.key == id) { t.pos = pos; inp.ui.push(UiTouch { id, phase: Phase::Move, pos, hit: None }); },
            TouchPhase::Ended | TouchPhase::Canceled => { inp.touches.retain(|t| t.key != id); inp.ui.push(UiTouch { id, phase: Phase::End, pos, hit: None }); }
        }
    }
    inp.two_fingers(screen.0);
    let mut axes = BTreeMap::new();
    // Campo de texto aberto: as letras nao andam com o jogador.
    let keys = keys.filter(|_| !inp.typing);
    let down = |k: KeyCode| keys.as_ref().is_some_and(|x| x.pressed(k)) as i32 as f32;
    // Controle de videogame (jogo exportado para computador, feature gamepad do forja_player): o analogico esquerdo
    // e o direcional andam como o WASD; South (A/X) aperta os botoes de Space ou Enter, East (B/O) os de Escape ou
    // Backspace, Start os de Enter ou Escape. Sem controle ligado a lista e vazia e nada disso custa.
    let (mut pad, mut pad_keys) = (Vec2::ZERO, Vec::<&str>::new());
    if !inp.typing {
        use bevy::input::gamepad::GamepadButton as B;
        for g in &pads {
            pad += g.left_stick() + g.dpad();
            for (b, k) in [(B::South, ["Space", "Enter"]), (B::East, ["Escape", "Backspace"]), (B::Start, ["Enter", "Escape"])] {
                if g.pressed(b) { pad_keys.extend(k); }
            }
        }
    }
    let mut tilting = false;
    for o in controls.list.iter().filter_map(|e| objs.get(*e).ok()) {
        // Inclinacao do aparelho: um eixo como o do joystick. No computador, I J K L.
        if let Some(t) = &o.def.components.tilt {
            tilting = true;
            let [x, y] = crate::device::tilt(t.sensitivity, t.dead_zone);
            let mut v = Vec2::new(x + down(KeyCode::KeyL) - down(KeyCode::KeyJ), y + down(KeyCode::KeyI) - down(KeyCode::KeyK));
            if let Some(f) = inp.forced_axes.get(&t.action) { v += *f; }
            axes.insert(t.action.clone(), v.clamp_length_max(1.0));
        }
        if let Some(b) = &o.def.components.button {
            let key = b.key.as_ref().is_some_and(|n| keys.as_ref().is_some_and(|k| k.get_pressed().any(|p| format!("{p:?}") == *n)) || pad_keys.contains(&n.as_str()));
            if !b.disabled && (key || inp.touches.iter().any(|t| t.owner.as_ref() == Some(&b.action))) { held.insert(b.action.clone()); }
        }
        if let Some(j) = &o.def.components.joystick {
            let mut v = Vec2::new(down(KeyCode::KeyD) + down(KeyCode::ArrowRight) - down(KeyCode::KeyA) - down(KeyCode::ArrowLeft),
                down(KeyCode::KeyW) + down(KeyCode::ArrowUp) - down(KeyCode::KeyS) - down(KeyCode::ArrowDown)) + pad;
            if let Some(t) = inp.touches.iter().find(|t| t.owner.as_ref() == Some(&j.action)) {
                // From where it is drawn: inside a panel, moved or resized. Without a layout (tests without a screen), by the component.
                let (middle, radius) = hits.stick(&j.action).unwrap_or_else(|| { let r = rect(ui_rect(j.anchor, j.offset, [j.size; 2], scr)); (r.center(), r.width() / 2.0) });
                let d = (t.pos - middle) / radius.max(1e-3);
                v += Vec2::new(d.x, -d.y);
            }
            if let Some(f) = inp.forced_axes.get(&j.action) { v += *f; }
            let v = v.clamp_length_max(1.0);
            axes.insert(j.action.clone(), if v.length() < 0.1 { Vec2::ZERO } else { v });
        }
    }
    crate::device::want_tilt(tilting);
    for a in held.difference(&inp.held.clone()) { inp.just.insert(a.clone()); }
    inp.held = held;
    inp.axes = axes;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::gamepad::{Gamepad, GamepadAxis, GamepadButton, GamepadInput};

    /// Controle de videogame: o analogico anda no joystick e o A aperta o botao de Space; sem controle, nada muda.
    #[test]
    fn gamepad_drives_joystick_and_buttons() {
        let mut app = App::new();
        app.insert_resource(Screen(Vec2::new(390.0, 844.0))).insert_resource(Flow::Running).init_resource::<crate::screen::Hits>()
            .add_message::<TouchInput>().add_message::<bevy::input::mouse::MouseWheel>();
        plugin(&mut app);
        let def: core::GameObject = serde_json::from_value(serde_json::json!({"id": "pad", "components": {
            "joystick": {"action": "move"}, "button": {"action": "jump", "key": "Space"}}})).unwrap();
        app.world_mut().spawn(Obj { def: def.into() });
        app.update();
        let inp = app.world().resource::<Input>();
        assert_eq!(inp.axes.get("move"), Some(&Vec2::ZERO));
        assert!(!inp.held.contains("jump"), "sem controle, nada apertado");
        let mut g = Gamepad::default();
        g.analog_mut().set(GamepadInput::Axis(GamepadAxis::LeftStickX), 1.0);
        g.digital_mut().press(GamepadButton::South);
        app.world_mut().spawn(g);
        app.update();
        let inp = app.world().resource::<Input>();
        assert_eq!(inp.axes.get("move"), Some(&Vec2::X));
        assert!(inp.held.contains("jump") && inp.just.contains("jump"));
    }
}
