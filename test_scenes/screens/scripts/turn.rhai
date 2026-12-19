// Itens de tela girados: set_rotation, rotation no ui_to e o toque no item girado.
fn on_start() {
    set_rotation("wheel", 90);
    ui_to("dial", #{ rotation: 90 }, 0.2);
}

fn on_update(dt) {
    if just_pressed("knob") { set_var("knob", get_var("knob", 0) + 1); }
}
