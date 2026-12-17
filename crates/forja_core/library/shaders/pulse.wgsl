// Cor que pulsa: o exemplo mais curto. A cor vai e volta entre duas com o tempo, com a luz do sol.
// @param cor_a color = #ff3366 Primeira cor
// @param cor_b color = #3366ff Segunda cor
// @param velocidade float = 1 0..10 Pulsos por segundo

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let k = 0.5 + 0.5 * sin(s.time * p.velocidade * 6.2832);
    return vec4(forja_light(s, mix(p.cor_a.rgb, p.cor_b.rgb, k), 0.3), 1.0);
}
