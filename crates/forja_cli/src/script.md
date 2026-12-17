# Scripts Rhai

Funcoes chamadas pelo motor (todas opcionais). `this` guarda o estado do objeto; `this.id` e `this.params` ja existem.

```rust
fn on_start() { this.score = 0; }
fn on_update(dt) {
    let a = axis("move");
    let v = velocity(this.id);
    set_velocity(this.id, a.x * 5.0, v.y, -a.y * 5.0);
    if just_pressed("jump") && grounded(this.id) { impulse(this.id, 0, 6, 0); }
}
fn on_collision(other) { if has_tag(other, "coin") { destroy(other); } }
fn on_tap() { log("tocaram em " + this.id); }   // precisa de collider
```

Exemplos curtos:
```rust
// Inimigo com nav_agent: persegue o jogador e avisa quando alcanca.
fn on_start() { follow(this.id, "player"); }
fn on_arrive() { set_var("state", "lose"); }
fn on_no_path() { log("sem caminho ate o jogador"); }
```
```rust
// Mapa de blocos: quebra o bloco embaixo do ponto tocado e cria uma moeda no lugar.
fn quebrar(x, y) {
    let c = tile_at("mapa", x, y);
    if c.tile >= 0 { set_tile("mapa", c.column, c.row, -1); let p = tile_center("mapa", c.column, c.row); create("moeda", p.x, p.y, p.z); }
}
```
```rust
// Camera de cinema: treme ao pular, aproxima no tesouro e troca de cena com fade.
fn on_update(dt) { if just_pressed("jump") && grounded(this.id) { impulse(this.id, 0, 6, 0); shake(0.3, 0.25); } }
fn on_collision(other) {
    if other == "tesouro" { camera_zoom(1.6, 0.8); camera_to("cam_tesouro", 1.0); fade_screen("#000000", 1.0, 1.5); after(1.6, "proxima"); }
}
fn proxima() { load_scene("fase2"); }   // na fase2: fade_screen("#000000", 0.0, 0.8) ou camera_rig com fade_in
```
```rust
// Trilho de camera: abertura que passeia pela fase e so depois libera o jogador.
fn on_start() { play_rail("passeio"); after(6.0, "comecar"); }
fn on_tap() { stop_rail(); }   // tocar pula a abertura
fn comecar() { set_var("state", "play"); }
```
```rust
// Rede: nada trava o jogo; a resposta chega no proximo passo. JSON vira mapa sozinho.
fn on_start() {
    this.placar = http_get("https://api.exemplo.com/placar", #{"Authorization": "Bearer " + load("token", "")});
    this.sala = ws_connect("wss://jogo.exemplo.com/sala");   // reconecta sozinho se cair; fecha ao trocar de cena
}
fn on_http(pedido, status, corpo) {
    if pedido == this.placar && status == 200 { set_text("lider", corpo.top[0].nome); }
    if status == 0 { log("sem internet: " + corpo); }   // 0 = nao chegou ao servidor
}
fn on_update(dt) {
    // Posicao do carro em 12 bytes (blob), 20 vezes por segundo.
    this.envio = (this.envio ?? 0.0) + dt;
    if ws_connected(this.sala) && this.envio >= 0.05 {
        this.envio = 0.0;
        let p = position(this.id); let b = blob(12);
        b.write_le(0, 4, p.x); b.write_le(4, 4, p.y); b.write_le(8, 4, p.z);
        ws_send(this.sala, b);
    }
}
fn on_ws(c, tipo, dados) {
    if tipo == "message" && type_of(dados) == "map" && dados.tipo == "chegou" { log(dados.nome + " entrou na sala"); }
    if tipo == "error" { log("caiu, tentando de novo: " + dados); }
}
```
```rust
// Dados do jogo: data/itens.json (lista com id) e data/grupos.json (objeto: cada chave e um id).
// Premio do dia: uma vez por dia do calendario, maior a cada dia seguido.
fn on_start() {
    let item = data("itens", "item_07");          // () se o id nao existe
    set_text("nome", item.nome + " - " + data("grupos", item.grupo).nome);
    let ultimo = load("ultimo_premio", 0);
    let dias = if ultimo == 0 { 1 } else { days_between(ultimo, now()) };
    if dias >= 1 {
        let seguidos = if dias == 1 { load("seguidos", 0) + 1 } else { 1 };
        save("seguidos", seguidos);
        save("ultimo_premio", now());
        set_var("premio", 10 + 5 * seguidos);
    }
    let fim = time_at(2026, 12, 31, 23, 59);           // fim de um evento, na hora do aparelho
    set_text("evento", `faltam ${(fim - now()) / 3600} horas`);
}
```
```rust
// Servicos do celular: anuncio premiado, loja e login. No computador e no run, o modo teste responde
// (anuncio entrega o premio, loja aprova, jogador de teste); no run, bot_ad e bot_purchase escolhem outra resposta.
fn on_start() {
    set_var("vidas", remote("vidas", 3));            // config remota, com o padrao do forja.json
    if !owns("sem_anuncios") && ad_ready("banner") { show_ad("banner"); }
    track("menu_aberto", #{fase: get_var("fase", 1)});
}
fn on_tap() { if ad_ready("rewarded") { show_ad("rewarded"); } }
fn on_ad(tipo, resultado) {
    if tipo == "rewarded" && resultado == "rewarded" { set_var("vidas", get_var("vidas", 0) + 1); }
}
fn on_purchase(id, resultado) {
    if id == "moedas_100" && resultado == "ok" { save("moedas", load("moedas", 0) + 100); }
    if id == "sem_anuncios" && (resultado == "ok" || resultado == "restored") { hide_banner(); }
}
fn on_login(jogador) { set_text("nome", if jogador == () { "Entrar" } else { jogador.name }); }
```
```rust
// Pacote extra de arquivos (android.asset_packs, mode on_demand): baixa a fase grande, mostra o progresso e abre
// quando chega. No computador e no run a descida e simulada; bot_pack("fase2", 2.0) faz levar 2 segundos.
fn on_start() { pack_load("fase2"); }
fn on_update(dt) {
    let p = pack_state("fase2");
    set_text("carregando", `baixando ${(p.progress * 100.0).to_int()}%`);
}
fn on_pack(nome, estado) {
    if estado == "ready" { load_scene("fase2"); }
    else { set_text("carregando", "Sem internet? Toque para tentar de novo"); }
}
fn on_tap() { pack_load("fase2"); }
// Na saida de vez da fase: pack_unload("fase2") libera o espaco no aparelho.
```
```rust
// Plano de cinema: corta entre planos prontos e mostra a curva em camera lenta.
fn on_start() { camera_shot("carro", "chase"); after(4.0, "lado"); after(7.0, "alto"); after(10.0, "replay"); }
fn lado() { camera_shot("carro", "side"); }
fn alto() { camera_shot("carro", "top", 1.0, #{height: 22}); }
fn replay() { camera_shot("carro", "low"); set_time_scale(0.3); after(1.5, "normal"); }
fn normal() { set_time_scale(1.0); camera_shot("carro", "chase", 0.8); }
```
```rust
// Impacto com peso e diretor automatico: a camera corta sozinha e faz camera lenta quando a policia passa raspando.
fn on_start() { camera_director("carro", #{shots: ["chase", "side", "low", "top"], min: 2.0, max: 4.0, rivals: ["policia1"]}); }
fn on_collision(other) { if has_tag(other, "parede") { shake("batida"); hit_stop(0.08); } }
fn explodir() { shake("explosao"); camera_focus("tanque"); }
```
```rust
// Luz e visual: anoitece ao entrar na caverna, tochas piscam e o menu baixa a qualidade.
fn on_collision(other) {
    if other == "caverna" { set_visual("noite"); light_flicker("tocha", 0.4, 3); }
    if other == "saida" { set_visual("por_do_sol"); light_flicker("lampada", 0.9, 1.5, "falhando"); }
}
fn on_update(dt) { if time_of_day() > 19 && time_of_day() < 19.1 { log("anoiteceu"); } }
fn qualidade_baixa() { set_quality("baixa"); }
```
```rust
// Particulas: tocha com fogo continuo, poeira no pouso e explosao avulsa no inimigo.
fn on_start() { set_emitter("tocha", "fogo"); }
fn on_collision(other) {
    if has_tag(other, "chao") { emit(this.id, "poeira"); }
    if has_tag(other, "inimigo") { emit(other, "explosao"); emitter_on("tocha", false); }
}
// Tiro: clarao na arma e impacto onde bateu; vento forte leva fumaca, folhas e neve para o lado.
fn atirar(alvo) { emit("arma", "muzzle_flash"); emit(alvo, "impacto"); }
fn tempestade() { set_wind(6, 0, 1); set_emitter("ceu", "neve"); }
```
```rust
// Animacao: moeda pulsando sem fim, porta que abre em sequencia e luz que acende devagar.
fn on_start() {
    tween("moeda", "scale", 1.3, 0.4, #{curve: "in_out", repeat: 0, yoyo: true});
    sequence("porta", [#{field: "scale", to: [1.1, 1.1, 1.1], secs: 0.15, curve: "back"}, #{wait: 0.2},
        [#{field: "position", to: [0, 4, 0], secs: 1, curve: "out"}, #{field: "alpha", to: 0.0, secs: 1}]]);
    light_to("lanterna", 80000, 2.0, "elastic"); color_to("lanterna", "#ffb347", 2.0);
}
fn on_tween_end(nome) { if nome == "sequence" { play_timeline("camera"); } }   // camera com o componente timeline
```
```rust
// Idiomas: textos em idiomas/<codigo>.json.
fn on_start() { set_text("titulo", t("fase.n", #{n: 3})); }
```
```rust
// Veiculo mudado pelo script: rodas, forca, freio por roda, painel. Duas rodas em linha: vehicle com balance 45.
fn on_start() { this.reserva = 3.0; set_wheel(this.id, "todas", #{radius: 0.42, camber: -6}); }
fn on_update(dt) {
    let a = axis("dirigir");
    drive(this.id, a.y, a.x, 0);
    set_wheel(this.id, "tras", #{brake: if pressed("freio") { 1 } else { 0 }});           // so as de tras: a traseira solta
    let mais = pressed("turbo") && this.reserva > 0.0;                                     // empurrao por tempo
    if mais { this.reserva -= dt; }
    set_vehicle(this.id, #{engine_force: if mais { 15000 } else { 9000 }});
    let p = vehicle_info(this.id);                                                          // rpm, gear, slip, wheels, pressure, throttle
    set_text("marcha", p.gear.to_string()); set_bar("giro", p.rpm / 7000.0);
}
// Subir e descer de qualquer coisa: some a fisica, entra como filho; depois solta e a fisica volta.
fn subir() { set_physics("pessoa", false); set_parent("pessoa", this.id); set_position("pessoa", 0, 1, 0); }
fn descer() { set_parent("pessoa", ""); set_physics("pessoa", true); }
// Parte do modelo pelo nome dela no arquivo.
fn abrir() { set_part(this.id, "porta", #{rotation: [0, 65, 0], secs: 0.5}); }
```

Numa funcao sua, `this` so existe se voce chamar `this.minha_funcao()`; chamando `minha_funcao()`, passe `this.id` como argumento. As funcoes marcadas com `after` e `every` ja recebem `this`. Variaveis soltas fora de funcoes nao sao vistas; constantes sim, como `global::NOME`.

{{FUNCOES}}
Nomes proibidos para funcoes e variaveis (reservados): spawn, go, goto, sync, async, await, yield, thread, var, static, shared, with, is, new, match, case, default, void, null, nil, public, protected, super, use, package.
Inteiro com inteiro divide sem casas: escreva `a / 3.0`. `()` significa "sem valor".
