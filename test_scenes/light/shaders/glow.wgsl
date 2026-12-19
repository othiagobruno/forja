// Soft round glow that adds light to what is behind it (additive): halo, lamp glare, neon spill.
// @param color color = #3cc8ff Glow color
// @param strength float = 0.9 0..2 How much light it adds
// @additive
fn surface(s: Surface, p: Params) -> vec4<f32> {
    let d = length(s.uv - vec2(0.5)) * 2.0;
    let a = clamp(1.0 - d, 0.0, 1.0);
    return vec4(p.color.rgb, a * a * p.strength);
}
