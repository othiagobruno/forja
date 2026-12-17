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
// Idiomas: textos em idiomas/<codigo>.json.
fn on_start() { set_text("titulo", t("fase.n", #{n: 3})); }
```

Numa funcao sua, `this` so existe se voce chamar `this.minha_funcao()`; chamando `minha_funcao()`, passe `this.id` como argumento. As funcoes marcadas com `after` e `every` ja recebem `this`. Variaveis soltas fora de funcoes nao sao vistas; constantes sim, como `global::NOME`.

{{FUNCOES}}
Nomes proibidos para funcoes e variaveis (reservados): spawn, go, goto, sync, async, await, yield, thread, var, static, shared, with, is, new, match, case, default, void, null, nil, public, protected, super, use, package.
Inteiro com inteiro divide sem casas: escreva `a / 3.0`. `()` significa "sem valor".
