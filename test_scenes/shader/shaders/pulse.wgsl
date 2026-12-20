// Pulse: a color that beats, the shortest example. It goes back and forth between two colors over time, with the sun's light.
// @param color_a color = #ff3366 First color
// @param color_b color = #3366ff Second color
// @param speed float = 1 0..10 Pulses per second

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let k = 0.5 + 0.5 * sin(s.time * p.speed * 6.2832);
    return vec4(forja_light(s, mix(p.color_a.rgb, p.color_b.rgb, k), 0.3), 1.0);
}
