// Camera a 3 m do chao, onde quer que ela esteja no terreno, olhando para o horizonte.
fn on_start() {
    let p = position(this.id);
    let y = terrain_height("chao", p.x, p.z) + 3.0;
    set_position(this.id, p.x, y, p.z);
    set_var("camera_y", y);
}
