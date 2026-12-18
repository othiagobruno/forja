// Ragdoll + animator com root motion: anda, cai com um empurrao em 1,5 s, levanta em 3,5 s e volta a andar.
// passos_caido: eventos de passo com o boneco caido (o animator fica parado); andou_depois: metros andados depois de levantar.
fn on_start() { set_var("passos", 0); set_var("passos_caido", 0); set_var("foi_ragdoll", false); set_var("andou_depois", 0.0); set_var("estado", ""); }
fn on_update(dt) {
    let t = time();
    let me = "caminhante";
    if t > 1.5 && !get_var("caiu", false) { set_var("caiu", true); ragdoll_hit(me, "chest", 0, 20, -90); }
    if t > 3.5 && !get_var("levantou", false) { set_var("levantou", true); ragdoll(me, false); }
    if is_ragdoll(me) { set_var("foi_ragdoll", true); }
    if t > 4.0 && !get_var("marcou", false) { set_var("marcou", true); set_var("x0", position(me).x); }
    if t > 6.0 { set_var("andou_depois", get_var("x0", 0.0) - position(me).x); set_var("estado", state(me)); }
}
fn footstep() {
    if is_ragdoll("caminhante") { set_var("passos_caido", get_var("passos_caido", 0) + 1); } else { set_var("passos", get_var("passos", 0) + 1); }
}
