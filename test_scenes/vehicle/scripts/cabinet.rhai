// A porta ja e um objeto na cena (model_part). A tampa vira um agora, presa por outra dobradica, e depois se solta.
fn on_start() { this.t = 0.0; }
fn on_update(dt) {
    this.t += dt;
    if this.t > 0.5 && this.t - dt <= 0.5 {
        this.tampa = split_part(this.id, "tampa", #{rigidbody: #{kind: "dynamic", mass: 4}, collider: #{}});
        set_var("tampa", this.tampa); set_var("tampa_y", position(this.tampa).y);
    }
    if this.t > 0.6 && this.t - dt <= 0.6 { attach(this.tampa, this.id, #{kind: "hinge", anchor: [0, 0, -0.45], axis: [1, 0, 0], min: -80, max: 0, motor_speed: -50, motor_force: 80}); }
    if this.t > 3.0 && this.t - dt <= 3.0 { set_var("tampa_giro", rotation(this.tampa).x); detach(this.tampa); impulse(this.tampa, 0, 8, 12); }
}
