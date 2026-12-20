// One color with the light of the scene: sun, sun shadow, lamps, ambient and the light of the sky.
// @param color color = #ffffff Color of the surface

fn surface(s: Surface, p: Params) -> vec4<f32> {
    return vec4(forja_light(s, p.color.rgb, 0.0), 1.0);
}
