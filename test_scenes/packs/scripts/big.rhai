// Duas fotos do pacote grande. Depois de 1,5 s a foto A sai e o pacote e solto: a foto B ainda esta na cena e segura a
// sua imagem. Com 3 s a foto B sai e a memoria volta ao que era antes do pacote.
fn on_update(dt) {
    let t = get_var("t_fotos", 0.0) + dt;
    set_var("t_fotos", t);
    if t > 1.5 && !get_var("solto", false) {
        set_var("solto", true);
        destroy("photo_a");
        pack_unload("grande");
        set_var("estado_solto", pack_state("grande").state);
    }
    if t > 3.0 && !get_var("sem_fotos", false) {
        set_var("sem_fotos", true);
        destroy("photo_b");
    }
}
