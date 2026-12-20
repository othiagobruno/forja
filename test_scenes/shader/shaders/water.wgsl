// Water: a lake, a pool or a river on a flat plane. Small waves that run, the surroundings reflected, the glint of the sun and foam
// on the shore, which is the edge of the plane. For a sea that really rises, use waves.
// @param deep color = #0b3a5c Color of the water far from the shore
// @param shallow color = #2f8fa8 Color of the water near the shore and on the waves
// @param foam color = #f2f7fa Color of the foam
// @param shore float = 0.06 0..0.3 Width of the foam (part of the size of the water)
// @param ripples float = 6 0..30 How many waves fit in the water
// @param height float = 0.5 0..1 How much the waves bend the light
// @param speed float = 0.6 0..4 Speed of the waves
// @param shine float = 0.8 0..1 Glint of the sun on the water

fn rise(uv: vec2<f32>, t: f32, p: Params) -> f32 {
    let a = sin(uv.x * p.ripples * 6.2832 + t * 2.0);
    let b = sin((uv.x * 0.6 + uv.y) * p.ripples * 4.0 - t * 1.7);
    let n = forja_noise(uv * p.ripples * 2.0 + vec2(t * 0.3, 0.0));
    return (a + b) * 0.25 + n * 0.5;
}

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let t = s.time * p.speed;
    let e = 0.002;
    let up = rise(s.uv, t, p);
    let slope = vec2(up - rise(s.uv + vec2(e, 0.0), t, p), up - rise(s.uv + vec2(0.0, e), t, p));
    // The waves of the light go on top of the mesh, and end far away, where they would only shimmer.
    var w = s;
    w.normal = normalize(s.normal + vec3(slope.x, 0.0, slope.y) * p.height * 12.0 / (1.0 + distance(s.camera, s.position) * 0.04));
    let edge = min(min(s.uv.x, 1.0 - s.uv.x), min(s.uv.y, 1.0 - s.uv.y));
    let near = 1.0 - smoothstep(0.0, p.shore * 3.0 + 0.001, edge);
    let water = mix(p.deep.rgb, p.shallow.rgb, clamp(near * 0.8 + up * 0.15, 0.0, 1.0));
    // Foam: on the shore, broken by the noise. It is matte, and the water is a mirror.
    let broken = forja_noise(s.uv * 60.0 + vec2(s.time * 0.4, 0.0));
    let white = 1.0 - smoothstep(p.shore * 0.3, max(p.shore, 0.001), edge + broken * p.shore * 0.5);
    let c = forja_lit(w, mix(water, p.foam.rgb, white), 0.0, 0.95 * (1.0 - white));
    let glint = pow(max(dot(reflect(-s.view, w.normal), s.sun_dir), 0.0), 300.0);
    return vec4(c + s.sun_color * s.shadow * glint * p.shine * 0.2 * (1.0 - white), 1.0);
}
