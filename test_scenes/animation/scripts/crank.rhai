// Manivela girando em volta do eixo X: a mao da figura sentada vai junto (ik com target "punho").
fn on_update(dt) {
    set_rotation("manivela", (time() * 120.0) % 360.0, 0, 0);
}
