// Prova do animator: a velocidade sobe de parado a correndo, um pulo por gatilho, o braco acena numa camada
// de cima e a figura anda de lado e de costas (blend 2D). Guarda os estados por onde passou e conta os eventos.
fn on_update(dt) {
    let t = time();
    let me = "heroi";
    if t < 2.0 { set_param(me, "speed", t * 2.0); }
    if t >= 2.2 && get_var("pulou", false) == false { set_var("pulou", true); set_trigger(me, "jump"); }
    if t >= 3.5 && t < 5.5 { set_param(me, "speed", 0.0); set_param(me, "wave", true); }
    if t >= 4.0 && t < 5.5 { set_param(me, "strafe", true); set_param(me, "side", (t * 2.0).sin()); set_param(me, "forward", (t * 2.0).cos()); }
    if t >= 5.5 { set_param(me, "strafe", false); set_param(me, "wave", false); }
    let s = state(me);
    if s != get_var("ultimo", "") { set_var("ultimo", s); set_var("estados", get_var("estados", "") + s + ","); }
    // Cabeca do script: pisca pelo set_blend_shape (o sorriso de partida vem da cena).
    set_blend_shape("rosto_script", "blink", 0.5 + 0.5 * (t * 3.0).sin());
}
// Eventos do animator: a funcao com o nome do evento.
fn footstep() { set_var("passos", get_var("passos", 0) + 1); }
fn takeoff() { set_var("pulos", get_var("pulos", 0) + 1); }
fn on_animation_end(a) { set_var("fim", a); }
