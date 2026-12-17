// Garagem: 6 pinturas trocadas pelo script, uma a cada 0,75 s, sem recarregar nada.
// Tudo aqui e do jogo: a engine so da set_material (material por parte do modelo), luzes e malhas normais.
fn on_start() { this.t = 0.0; this.i = 0; set_visible("carro_neon", false); }

fn on_update(dt) {
    this.t += dt;
    let i = (this.t / 0.75).floor().to_int();
    if i != this.i && i < 6 { this.i = i; pintura(i); }
}

// Lataria: o material "tinta" do modelo, com verniz.
fn pintar(cor, metal, aspero, verniz) {
    set_material("carro", "tinta", #{color: cor, metallic: metal, roughness: aspero, clearcoat: verniz, clearcoat_roughness: 0.06});
}
// Insulfilm: o material "vidro" fica transparente na medida (0 = claro, 1 = preto).
fn insulfilm(v) { set_material("carro", "vidro", #{color: "#0a0d12", opacity: 0.3 + 0.65 * v, roughness: 0.05, metallic: 0.0}); }
// Farois: brilho nos materiais e o spot preso ao carro.
fn farois(ligado) {
    set_material("carro", "farol", #{emissive: if ligado { 14.0 } else { 0.0 }});
    set_material("carro", "lanterna", #{emissive: if ligado { 5.0 } else { 0.0 }});
    tween("carro_farol", "intensity", if ligado { 400000.0 } else { 0.0 }, 0.2);
}
// Neon: placa que brilha embaixo e a luz no chao.
fn neon(ligado) {
    set_visible("carro_neon", ligado);
    tween("carro_neon_luz", "intensity", if ligado { 80000.0 } else { 0.0 }, 0.3);
}

fn pintura(i) {
    switch i {
        1 => pintar("#1f4fd8", 0.9, 0.3, 1.0),
        2 => { pintar("#f2f2ee", 0.2, 0.35, 1.0); set_material("carro", "capo", #{color: "#111111"}); set_material("carro", "teto", #{color: "#111111"}); }
        3 => { pintar("#2a2a2c", 0.0, 0.85, 0.0); reset_material("carro", "capo"); reset_material("carro", "teto"); insulfilm(1.0); }
        4 => { pintar("#f0c020", 0.3, 0.35, 1.0); insulfilm(0.3); farois(true); }
        5 => { pintar("#7a20c0", 0.5, 0.4, 1.0); neon(true); }
    }
}
