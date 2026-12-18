// Alvo: da voltas devagar no mesmo lugar, sempre com o pe no chao.
fn on_start() { let p = position(this.id); this.x = p.x; this.z = p.z; }
fn on_update(dt) {
    let a = time() * 0.3;
    let x = this.x + 8.0 * a.sin();
    let z = this.z + 8.0 * a.cos();
    set_position(this.id, x, terrain_height("chao", x, z) + 0.9, z);
}
