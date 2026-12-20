// Puddle or wet floor: the water reflects the surroundings, with ripples, more when it is seen from the side. Around it the floor is
// dry. A size of 0.5 wets the whole mesh.
// @param ground color = #3a3631 Color of the dry floor
// @param wet float = 0.85 0..1 How wet it is
// @param size float = 0.35 0..0.5 Radius of the puddle (part of the size of the mesh)
// @param mirror float = 0.25 0..1 How much it reflects when seen from above (0.04 = real water)
// @param ripples float = 0.3 0..1 Ripples on the water

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let far = length(s.uv - 0.5) + (forja_noise(s.uv * 8.0) - 0.5) * 0.08;
    let water = (1.0 - smoothstep(max(p.size - 0.04, 0.0), p.size + 0.001, far)) * p.wet;
    let q = s.uv * 40.0;
    var w = s;
    w.normal = normalize(s.normal + vec3(forja_noise(q + s.time) - 0.5, 0.0, forja_noise(q.yx - s.time) - 0.5) * p.ripples * 0.3 * water);
    // Wet ground is darker.
    let floor_light = forja_light(w, p.ground.rgb * mix(1.0, 0.45, water), 0.1);
    if water <= 0.0 { return vec4(floor_light, 1.0); }
    let seen = mix(p.mirror, 1.0, pow(1.0 - max(dot(w.normal, s.view), 0.0), 5.0)) * water;
    let way = reflect(-s.view, w.normal);
    let around = forja_reflect(w, way, 0.97) + s.sun_color * s.shadow * pow(max(dot(way, s.sun_dir), 0.0), 300.0) * 0.3;
    return vec4(mix(floor_light, around, seen), 1.0);
}
