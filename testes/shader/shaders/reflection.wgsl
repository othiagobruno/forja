// Superficie que reflete: poca ou chao molhado. A agua reflete o ceu (cores dadas) com ondinhas, mais forte quando
// vista de lado, e o chao seco fica em volta. tamanho 0,5 molha a malha inteira.
// @param chao color = #3a3631 Cor do chao seco
// @param ceu_alto color = #3d7cc9 Cor do ceu no alto, refletida
// @param ceu_horizonte color = #c9dff0 Cor do ceu no horizonte, refletida
// @param molhado float = 0.85 0..1 Quanto a agua reflete
// @param tamanho float = 0.35 0..0.5 Raio da poca (parte do tamanho da malha)
// @param ondinhas float = 0.3 0..1 Ondinhas na agua

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let seco = forja_light(s, p.chao.rgb, 0.1);
    let dist = length(s.uv - 0.5) + (forja_noise(s.uv * 8.0) - 0.5) * 0.08;
    let agua = 1.0 - smoothstep(max(p.tamanho - 0.04, 0.0), p.tamanho + 0.001, dist);
    let q = s.uv * 40.0;
    let o = vec3(forja_noise(q + s.time) - 0.5, 0.0, forja_noise(q.yx - s.time) - 0.5) * p.ondinhas * 0.3;
    let n = normalize(s.normal + o);
    let r = reflect(-s.view, n);
    let ceu = mix(p.ceu_horizonte.rgb, p.ceu_alto.rgb, sqrt(max(r.y, 0.0)));
    let fres = 0.04 + 0.96 * pow(1.0 - max(dot(n, s.view), 0.0), 5.0);
    let sol = s.sun_color * pow(max(dot(r, s.sun_dir), 0.0), 200.0) * 0.05;
    let molhado = mix(seco * 0.5, ceu * (s.ambient + s.sun_color / 3.14159) * 0.3 + sol, mix(0.35, 1.0, fres) * p.molhado);
    return vec4(mix(seco, molhado, agua), 1.0);
}
