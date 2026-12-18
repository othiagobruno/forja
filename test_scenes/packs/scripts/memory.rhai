// Prova da memoria (peca 22): um segundo sem o pacote, depois baixa o pacote grande e abre a cena com as fotos dele.
fn on_update(dt) {
    if !get_var("pediu_grande", false) && time() > 1.0 {
        set_var("pediu_grande", true);
        pack_load("grande");
    }
}
fn on_pack(nome, estado) {
    if estado == "ready" { load_scene("big"); }
}
