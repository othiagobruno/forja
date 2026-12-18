// Abre em volta de um ponto: a superficie fica transparente num raio em volta da linha entre a camera e o ponto
// "centro". O script manda o ponto a cada quadro: set_shader_param("parede", "centro", position("personagem")).
// Para folhagem ou parede entre a camera e o personagem.
// @param cor color = #6f8f5a Cor da superficie
// @param centro vec3 = 0 0 0 Ponto no mundo que fica a vista
// @param raio float = 1.5 0..10 Raio da abertura, em metros
// @param borda float = 0.5 0..3 Largura da borda macia, em metros
// @param resto float = 0.15 0..1 Quanto sobra da superficie no meio da abertura (0 = some)
// @blend

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let a = p.centro - s.camera;
    let b = s.position - s.camera;
    // Ponto da linha camera -> centro mais perto deste pedaco; so abre o que esta antes do centro.
    let t = clamp(dot(b, a) / max(dot(a, a), 0.0001), 0.0, 1.0);
    let d = length(b - a * t);
    let antes = step(dot(b, a), dot(a, a));
    let abre = (1.0 - smoothstep(max(p.raio - p.borda, 0.0), p.raio + 0.001, d)) * antes;
    return vec4(forja_light(s, p.cor.rgb, 0.2), mix(1.0, p.resto, abre));
}
