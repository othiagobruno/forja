# Trazer personagem do Mixamo (e outros modelos 3D)

O jogo le so glTF (.glb), leve e bom para o celular. Os outros formatos viram .glb na hora de entrar no projeto,
no computador: `model_import` (MCP) ou `forja import` (linha de comando). Nada disso vai para o celular.

## Formatos
- FBX (Mixamo, Unity Asset Store, a maioria dos pacotes): malha, textura, esqueleto e animacoes.
- OBJ (com o .mtl do lado) e STL: so a forma, sem animacao.
- glTF (.glb, .gltf): entra como esta.
- .blend, .dae, .3ds e .ply: so com o Blender instalado no computador (o Forja chama ele em segundo plano). Sem o
  Blender, o erro explica como exportar em FBX ou glTF.
- A unidade do arquivo vira metro sozinha (o Mixamo vem em centimetros). Quem tem esqueleto ganha meia volta para
  olhar para -Z, a frente do Forja (`turn_around: false` desliga).

## Personagem do Mixamo com varias animacoes
1. No mixamo.com, baixe o personagem em FBX "With Skin" e cada animacao em FBX "Without Skin" (correr, pular,
   parado, dancar). Marque "In Place" nas que andam, ou use `in_place: true` aqui.
2. `model_import` com todos os arquivos juntos (caminhos completos no computador ou enderecos https://):
```json
{"files": ["/Users/voce/Downloads/heroi.fbx", "/Users/voce/Downloads/parado.fbx", "/Users/voce/Downloads/correr.fbx", "/Users/voce/Downloads/pular.fbx"], "to": "models/heroi.glb", "in_place": true}
```
   Vira UM .glb com uma animacao por arquivo, com o nome do arquivo (correr.fbx -> "correr"). A resposta traz
   `clips` (nome e segundos), `size` (largura, altura e profundidade em metros), `bones`, `root_motion` (animacoes
   que andam sozinhas, se nao prendeu) e `ms` (tempo da conversao). A pose parada de 1 quadro que o Mixamo poe
   no personagem sai, com aviso.
3. Na cena, o modelo num objeto e as animacoes no script:
```json
{"id": "heroi", "components": {"model": {"path": "models/heroi.glb"}, "script": {"path": "scripts/heroi.rhai"}}}
```
```rust
fn on_start() { play_animation(this.id, "parado"); }
fn on_update(dt) {
    let a = axis("mover");
    if a.y > 0.1 { play_animation(this.id, "correr"); } else { play_animation(this.id, "parado"); }
    if just_pressed("pular") { play_once(this.id, "pular"); }
}
```
   `play_animation` repete com 0,2 s de mistura entre as poses; `play_once` toca uma vez e chama
   `on_animation_end(nome)`. Repetir o pedido nao recomeca, entao pode ficar no `on_update`.
4. Confira com `run`: `screenshots` e `expect` com `animation("heroi") == "correr"`.

## Um arquivo so
- `file_add` com `path: "models/barril.fbx"` (ou .obj, .stl) e `from` (caminho ou https) ja grava
  `models/barril.glb`.
- Linha de comando: `forja import barril.obj`, `forja import heroi.fbx parado.fbx correr.fbx --to models/heroi.glb --in-place`.
