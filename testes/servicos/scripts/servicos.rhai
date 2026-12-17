// Usa os servicos do celular como um jogo usaria: no computador e no run responde o modo teste.
fn on_start() {
    set_var("vidas", remote("vidas", 1));
    set_var("sem_config", remote("nao_tem", "padrao"));
    set_var("produtos", products().len());
    set_var("pronto_antes", ad_ready("rewarded"));
    track("jogo_aberto", #{fase: 1});
    crash_key("fase", 1);
    crash_log("abriu o menu");
    notify("Vidas", "Suas vidas voltaram", 3600);
    show_ad("rewarded");
    buy("sem_anuncios");
    buy("moedas_100");
    login("google");
}
fn on_ad(tipo, resultado) { set_var("ad_" + tipo, resultado); }
fn on_purchase(id, resultado) {
    set_var("compra_" + id, resultado);
    set_var("dono_sem_anuncios", owns("sem_anuncios"));
    set_var("dono_moedas", owns("moedas_100"));
}
fn on_login(jogador) { set_var("jogador", if jogador == () { "" } else { jogador.name }); }
