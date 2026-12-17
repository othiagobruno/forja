// A fase que usa os arquivos do pacote. Ao sair de vez, solta o pacote e libera espaco no aparelho.
fn on_start() {
    set_var("na_fase2", true);
    pack_unload("fase2");
    set_var("depois", pack_state("fase2").state);
}
