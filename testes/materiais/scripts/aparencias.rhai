// Troca 6 aparencias da luminaria, uma a cada 0,75 s, so com set_material e reset_material por parte do modelo
// (nome do no ou do material no .glb) e a forca de uma luz normal. Nada recarrega.
fn on_start() { this.t = 0.0; this.i = 0; }

fn on_update(dt) {
    this.t += dt;
    let i = (this.t / 0.75).floor().to_int();
    if i != this.i && i < 6 { this.i = i; aparencia(i); }
}

fn aparencia(i) {
    switch i {
        // 1: cupula azul metalica, com verniz (o "pintura" e o material da cupula).
        1 => set_material("luminaria", "pintura", #{color: "#2050d0", metallic: 0.9, roughness: 0.3}),
        // 2: tudo mais fosco ("*") e a cupula, pelo nome do no, branca por cima.
        2 => { set_material("luminaria", "*", #{roughness: 0.8}); set_material("luminaria", "cupula", #{color: "#f0f0ea", clearcoat: 0.0}); }
        // 3: volta ao original e o vidro fica quase preto e transparente.
        3 => { reset_material("luminaria", "*"); reset_material("luminaria", "cupula"); set_material("luminaria", "vidro", #{color: "#0a0c10", opacity: 0.9}); }
        // 4: lampada acesa: brilho proprio no material e a luz presa ao objeto.
        4 => { reset_material("luminaria", "vidro"); set_material("luminaria", "lampada", #{emissive: 8.0}); tween("luminaria_luz", "intensity", 40000.0, 0.2); }
        // 5: metal dourado e a cupula verde-agua sem luz (unlit).
        5 => { set_material("luminaria", "metal", #{color: "#d8b060", metallic: 1.0, roughness: 0.25}); set_material("luminaria", "pintura", #{color: "#30c0a0", unlit: true}); }
    }
}
