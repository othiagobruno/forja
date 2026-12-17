// Fica sempre (etiqueta always) e conta as regioes que entram e saem.
fn on_region(regiao, evento) {
    if evento == "entrou" { set_var("entraram", get_var("entraram", 0) + 1); } else { set_var("sairam", get_var("sairam", 0) + 1); }
    set_var("ultima", regiao);
}

fn on_update(dt) { set_var("camera_z", position("camera").z); }
