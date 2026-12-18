// De proposito com erro (cena "error"): a linha 6 usa um nome que nao existe.
// @param cor color = #ff8800 Cor

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let luz = forja_light(s, p.cor.rgb, 0.3);
    return vec4(luz * brilho_que_nao_existe, 1.0);
}
