// Troca as 6 pinturas do carro, uma a cada 0,75 s, sem recarregar nada.
fn on_start() { this.t = 0.0; this.i = 0; }

fn on_update(dt) {
    this.t += dt;
    let i = (this.t / 0.75).floor().to_int();
    if i != this.i && i < 6 { this.i = i; pintura(i); }
}

fn pintura(i) {
    switch i {
        1 => set_paint("carro", #{color: "#1f4fd8", metallic: 0.9, roughness: 0.3}),
        2 => { set_paint("carro", #{color: "#f2f2ee", metallic: 0.2, roughness: 0.35}); set_part_color("carro", "capo", "#111111"); set_part_color("carro", "teto", "#111111"); }
        3 => { set_paint("carro", #{color: "#2a2a2c", clearcoat: 0.0, roughness: 0.85, metallic: 0.0, parts: #{capo: (), teto: ()}}); set_tint("carro", 0.95); }
        4 => { set_paint("carro", #{color: "#f0c020", clearcoat: 1.0, roughness: 0.35, metallic: 0.3}); set_tint("carro", 0.3); set_headlights("carro", true); }
        5 => { set_paint("carro", "#7a20c0"); set_neon("carro", "#00e0ff"); }
    }
}
