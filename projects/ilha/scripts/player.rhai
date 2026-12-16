// Anda com o joystick, pula, coleta moedas e volta ao inicio quando cai.
fn on_start() {
    this.start = position(this.id);
    this.hurt = 0.0;
    set_var("score", 0);
    set_var("lives", 3);
    set_var("state", "play");
    set_text("best", "Recorde: " + load("best", 0));
}
fn on_update(dt) {
    if get_var("state") != "play" {
        if just_pressed("jump") { load_scene("main"); }
        return;
    }
    let a = axis("move");
    let v = velocity(this.id);
    let k = if grounded(this.id) { 0.22 } else { 0.10 };
    let s = this.params.speed;
    set_velocity(this.id, v.x + (a.x * s - v.x) * k, v.y, v.z + (-a.y * s - v.z) * k);
    if just_pressed("jump") && grounded(this.id) {
        impulse(this.id, 0, this.params.jump, 0);
        emit("dust", 10);
        play_sound("sounds/jump.wav", 0.5);
    }
    this.hurt -= dt;
    if position(this.id).y < -6.0 { damage(this.id, this.start); }
}
fn damage(id, start) {
    let lives = get_var("lives") - 1;
    set_var("lives", lives);
    set_bar("life", lives / 3.0);
    play_sound("sounds/hit.wav", 0.6);
    set_position(id, start.x, start.y, start.z);
    set_velocity(id, 0, 0, 0);
    if lives <= 0 { finish("Fim de jogo", "lose"); }
}
fn finish(msg, state) {
    set_var("state", state);
    set_text("message", msg + "\nToque em Pular para jogar de novo");
    set_visible("message", true);
    let score = get_var("score");
    if score > load("best", 0) { save("best", score); }
}
fn on_collision(other) {
    if get_var("state") != "play" { return; }
    if has_tag(other, "coin") {
        let p = position(other);
        destroy(other);
        set_position("sparkle", p.x, p.y, p.z);
        emit("sparkle", 18);
        play_sound("sounds/coin.wav", 0.6);
        let score = get_var("score") + 1;
        set_var("score", score);
        set_text("score", score + " / " + get_var("total"));
        if score == get_var("total") { finish("Você venceu!", "win"); }
    } else if has_tag(other, "hazard") && this.hurt <= 0.0 {
        this.hurt = 1.0;
        damage(this.id, this.start);
    }
}
