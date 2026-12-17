// Prova da imagem de dados: mostra o valor que o shader recebeu, sem luz. Com "linear", o valor do arquivo.
// @param dado texture linear = white Imagem lida como dado
// @param cor texture = white A mesma imagem lida como cor (para comparar)
// @param usar_cor float = 0 0..1 0 mostra o dado, 1 mostra a cor

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let d = tex_dado_level(s.uv, 0.0).rgb;
    let c = tex_cor_level(s.uv, 0.0).rgb;
    return vec4(mix(d, c, p.usar_cor), 1.0);
}
