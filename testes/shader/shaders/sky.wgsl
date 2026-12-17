// Ceu: degrade do horizonte ao alto, nuvens que andam e estrelas que piscam de noite. Use numa esfera grande em
// volta da camera; a esfera nao faz sombra e e vista por dentro. noite: 0 = dia, 1 = noite (o script muda com a hora).
// @param alto color = #3d7cc9 Cor do ceu no alto
// @param horizonte color = #b9d8f0 Cor do ceu no horizonte
// @param nuvem color = #ffffff Cor das nuvens
// @param nuvens float = 0.5 0..1 Quanto do ceu tem nuvem
// @param vento float = 0.02 0..0.2 Velocidade das nuvens
// @param noite float = 0 0..1 0 = dia, 1 = noite com estrelas
// @param brilho float = 1 0..20 Brilho do ceu (suba se a camera usar exposicao de dia claro)
// @double_sided
// @no_shadow

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let d = normalize(s.position - s.camera);
    let alto = max(d.y, 0.0);
    var cor = mix(p.horizonte.rgb, p.alto.rgb, sqrt(alto));
    cor = mix(cor, cor * vec3(0.02, 0.03, 0.08), p.noite);
    // Nuvens: ruido em camadas no plano do ceu.
    let uv = d.xz / max(d.y + 0.15, 0.05) * 0.8 + vec2(s.time * p.vento, 0.0);
    var n = forja_noise(uv) * 0.5 + forja_noise(uv * 2.0) * 0.25 + 0.0625;
    // Qualidade media e alta: mais uma camada de detalhe (s.quality: 0 baixa, 1 media, 2 alta).
    if s.quality > 0.5 { n += forja_noise(uv * 4.0) * 0.125 - 0.0625; }
    let c = smoothstep(1.0 - p.nuvens, 1.3 - p.nuvens, n / 0.875) * smoothstep(0.0, 0.15, d.y);
    cor = mix(cor, p.nuvem.rgb * mix(1.0, 0.08, p.noite), c * 0.9);
    // Estrelas: um ponto em poucas casas de uma grade, so de noite e onde nao tem nuvem.
    let g = d.xz / max(d.y + 0.3, 0.05) * 90.0;
    let h = forja_hash(floor(g));
    let pisca = 0.6 + 0.4 * sin(s.time * 3.0 + h * 50.0);
    let estrela = step(0.985, h) * (1.0 - smoothstep(0.05, 0.12, length(fract(g) - 0.5))) * pisca;
    cor += vec3(estrela * 3.0 * p.noite * (1.0 - c) * smoothstep(0.0, 0.2, d.y));
    return vec4(cor * p.brilho, 1.0);
}
