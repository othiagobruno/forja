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

Dentro de funcoes auxiliares `this` nao existe: passe `this.id` como argumento. Variaveis soltas fora de funcoes nao sao vistas; constantes sim, como `global::NOME`.

| Funcao | O que faz |
|---|---|
| position(id), rotation(id), velocity(id) | devolve #{x, y, z} |
| set_position(id,x,y,z), translate(id,x,y,z) | move sem fisica |
| set_rotation(id,x,y,z), set_scale(id,x,y,z) | graus; fator |
| set_velocity(id,x,y,z), impulse(id,x,y,z) | corpo dinamico ou cinematico |
| set_spin(id,x,y,z) | giro em graus por segundo |
| grounded(id) | ha chao logo abaixo (so objetos com script e corpo) |
| drive(id,acelerador,volante,freio) | carro (`vehicle`): acelerador -1 a 1 (negativo = ré), volante -1 a 1 (positivo = direita), freio 0 a 1. Vale até a próxima chamada |
| speed(id) | metros por segundo para a frente do objeto; negativo = de ré |
| set_ride_height(id,m) | levanta (positivo) ou rebaixa (negativo) o carro |
| exists(id), has_tag(id,tag), find_tag(tag) | busca; find_tag devolve lista de ids |
| distance(a,b) | metros entre dois objetos |
| create(molde,x,y,z), destroy(id) | create devolve o id novo |
| set_text(id,v), set_color(id,"#rrggbb"), set_bar(id,0..1), set_visible(id,bool) | aparencia |
| emit(id,n) | solta n particulas do objeto |
| play_sound(arquivo), play_sound(arquivo,volume) | efeito sonoro |
| axis(acao) | joystick: #{x, y} de -1 a 1 |
| pressed(acao), just_pressed(acao) | botoes |
| touch() | dedo livre: #{x, y, down}, x e y de 0 a 1 |
| set_var(nome,v), get_var(nome), get_var(nome,padrao) | valores globais do jogo, mantidos entre cenas |
| save(nome,v), load(nome,padrao) | progresso gravado no aparelho |
| load_scene(nome) | troca de cena |
| time(), random(a,b), log(v) | tempo em segundos, sorteio, registro |
| bot_axis(acao,x,y), bot_press(acao) | so no `bot` de `run`: segura o controle neste passo |

Nomes proibidos para funcoes e variaveis (reservados): spawn, go, goto, sync, async, await, yield, thread, var, static, shared, with, is, new, match, case, default, void, null, nil, public, protected, super, use, package.
Inteiro com inteiro divide sem casas: escreva `a / 3.0`. `()` significa "sem valor".
