// Fase 2, item 28: com o jogo rodando, o script troca a imagem do cubo pelo nome do arquivo (meio segundo depois).
fn on_update(dt) {
    if this.t == () { this.t = 0.0; }
    this.t += dt;
    if this.t > 0.5 && this.feito == () {
        this.feito = true;
        set_shader_param("sem_imagem", "imagem", "textures/tijolo.png");
    }
}
