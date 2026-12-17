// Textura com luz: a imagem repete pelo objeto, tingida por uma cor, com o sol, a sombra do sol e o ambiente.
// Ponto de partida para chao, parede ou pedra com imagem propria. Sem imagem, fica so a cor.
// @param imagem texture = white Imagem da superficie (textures/arquivo.png); repete nas bordas
// @param cor color = #ffffff Cor que tinge a imagem
// @param repetir vec2 = 4 4 Quantas vezes a imagem repete em cada direcao
// @param brilho float = 0.1 0..1 Brilho do sol na superficie

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let c = tex_imagem(s.uv * p.repetir).rgb * p.cor.rgb;
    return vec4(forja_light(s, c, p.brilho), 1.0);
}
