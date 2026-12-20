// A matte white surface: sun, shadow, ambient light and lamps.
fn surface(s: Surface, p: Params) -> vec4<f32> { return vec4(forja_light(s, vec3(0.9), 0.0), 1.0); }
