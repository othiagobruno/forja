// Pintura com brilho em pontinhos: cor com luz do sol, verniz por cima e flocos que acendem conforme o angulo
// da camera e do sol. Os flocos ficam presos ao lugar no mundo.
// @param cor color = #8a1020 Cor da tinta
// @param flocos color = #ffe0b0 Cor dos pontinhos
// @param tamanho float = 0.02 0.002..0.2 Tamanho dos pontinhos, em metros
// @param quantidade float = 0.35 0..1 Quantos pontinhos acendem
// @param verniz float = 0.8 0..1 Brilho do verniz

fn surface(s: Surface, p: Params) -> vec4<f32> {
    var cor = forja_light(s, p.cor.rgb, 0.5);
    // Verniz: reflexo branco do sol e um pouco do ceu na borda.
    let h = normalize(s.sun_dir + s.view);
    cor += s.sun_color * pow(max(dot(s.normal, h), 0.0), 300.0) * p.verniz * 0.15;
    cor += s.ambient * pow(1.0 - max(dot(s.normal, s.view), 0.0), 5.0) * p.verniz;
    // Flocos: cada casa da grade tem um floco virado para um lado; acende quando reflete o sol na camera.
    let c = floor(s.position / max(p.tamanho, 0.001));
    let k = forja_hash(c.xy + c.z * 7.13);
    let m = forja_hash(c.zx + 3.7) - 0.5;
    let fl = normalize(s.normal + vec3(k - 0.5, m, forja_hash(c.yz) - 0.5) * 0.6);
    let acende = pow(max(dot(fl, h), 0.0), 80.0) * step(1.0 - p.quantidade, k);
    cor += p.flocos.rgb * s.sun_color * acende * 0.05;
    return vec4(cor, 1.0);
}
