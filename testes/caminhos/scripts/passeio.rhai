// O centro da multidao anda pela cena; a camera vai atras dele.
fn on_start() { this.p = position(this.id); }
fn on_update(dt) {
    let t = time();
    set_position(this.id, this.p.x + sin(t * 0.07) * 180.0, 0, this.p.z - sin(t * 0.11) * 160.0);
}
