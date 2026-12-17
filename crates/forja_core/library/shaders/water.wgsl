// Agua: ondas que andam com o tempo, cor funda e rasa, reflexo do ceu, brilho do sol e espuma na margem.
// Para lago, piscina ou mar num plano. A margem e a borda da malha (perto do comeco ou do fim do uv).
// @param fundo color = #0b3a5c Cor da agua funda, vista de cima
// @param raso color = #2f8fa8 Cor da agua rasa, vista de lado
// @param ceu color = #9ccbe8 Cor do ceu que a agua reflete
// @param espuma color = #f2f7fa Cor da espuma
// @param margem float = 0.06 0..0.3 Largura da espuma na borda (parte do tamanho da agua)
// @param ondas float = 6 0..30 Quantas ondas cabem na agua
// @param velocidade float = 0.6 0..4 Velocidade das ondas
// @param brilho float = 0.8 0..1 Brilho do sol na agua

fn altura(uv: vec2<f32>, t: f32, p: Params) -> f32 {
    let a = sin(uv.x * p.ondas * 6.2832 + t * p.velocidade * 2.0);
    let b = sin((uv.x * 0.6 + uv.y) * p.ondas * 4.0 - t * p.velocidade * 1.7);
    let n = forja_noise(uv * p.ondas * 2.0 + vec2(t * p.velocidade * 0.3, 0.0));
    return (a + b) * 0.25 + n * 0.5;
}

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let e = 0.002;
    let h0 = altura(s.uv, s.time, p);
    let hx = altura(s.uv + vec2(e, 0.0), s.time, p);
    let hy = altura(s.uv + vec2(0.0, e), s.time, p);
    // Normal das ondas por cima da normal da malha (plano deitado).
    let n = normalize(s.normal + vec3(h0 - hx, 0.0, h0 - hy) * 6.0);
    let fres = pow(1.0 - max(dot(n, s.view), 0.0), 4.0);
    var cor = mix(p.fundo.rgb, p.raso.rgb, clamp(fres * 0.6 + h0 * 0.15, 0.0, 1.0));
    cor = mix(cor, p.ceu.rgb, fres * 0.7);
    var luz = cor * (s.ambient + s.sun_color * max(dot(n, s.sun_dir), 0.0) / 3.14159);
    let r = reflect(-s.sun_dir, n);
    luz += s.sun_color * pow(max(dot(r, s.view), 0.0), 120.0) * p.brilho * 0.2;
    // Espuma: perto da borda da malha, quebrada pelo ruido.
    let borda = min(min(s.uv.x, 1.0 - s.uv.x), min(s.uv.y, 1.0 - s.uv.y));
    let quebra = forja_noise(s.uv * 60.0 + vec2(s.time * 0.4, 0.0));
    let f = 1.0 - smoothstep(p.margem * 0.3, max(p.margem, 0.001), borda + quebra * p.margem * 0.5);
    let espuma = p.espuma.rgb * (s.ambient + s.sun_color / 3.14159);
    return vec4(mix(luz, espuma, f), 1.0);
}
