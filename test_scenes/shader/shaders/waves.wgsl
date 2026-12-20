// Waves: sea, lake or pool where the water really rises, with foam on the crests and the surroundings reflected.
// For a plane with `divisions` (64 or more: a wave needs some pieces to bend). Planes side by side join, because the
// waves follow the place in the world.
// @param deep color = #0a3350 Color of the water
// @param shallow color = #2b8a9c Color of the crests, where the light crosses the water
// @param foam color = #eef5f8 Color of the foam
// @param height float = 0.5 0..3 Height of the waves, in meters
// @param spacing float = 10 1..60 Distance between the big crests, in meters
// @param speed float = 1 0..4 Speed of the waves (1 = real water)
// @param direction float = 20 0..360 Where the waves go, in degrees
// @param sharp float = 0.7 0..1 Shape of the crests: 0 = round, 1 = sharp
// @param crest_foam float = 0.35 0..1 How much foam the crests have (0 = none)
// @param ripples float = 0.5 0..1 Small ripples between the waves
// @reach 4

// One wave: how far it takes the point, to the sides and up. The side never folds the surface over itself.
fn wave(at: vec2<f32>, t: f32, angle: f32, size: f32, height: f32, sharp: f32) -> vec3<f32> {
    let k = 6.2832 / size;
    let dir = vec2(cos(angle), sin(angle));
    let f = k * dot(dir, at) - sqrt(9.81 * k) * t;
    let side = min(height * sharp, 0.3 / k) * cos(f);
    return vec3(dir.x * side, height * sin(f), dir.y * side);
}
// Three waves of different sizes and directions, so the sea does not repeat.
fn sea(at: vec2<f32>, time: f32, p: Params) -> vec3<f32> {
    let t = time * p.speed;
    let a = radians(p.direction);
    let h = p.height * 0.6;
    return wave(at, t, a, p.spacing, h * 0.55, p.sharp) + wave(at, t, a + 0.5, p.spacing * 0.55, h * 0.3, p.sharp)
        + wave(at, t, a - 0.8, p.spacing * 0.3, h * 0.15, p.sharp);
}

fn displace(v: Point, p: Params) -> vec3<f32> { return sea(v.position.xz, v.time, p); }

fn surface(s: Surface, p: Params) -> vec4<f32> {
    // Ripples smaller than the pieces of the plane: only in the light, and only close to the camera.
    var w = s;
    let far = distance(s.camera, s.position);
    let q = s.position.xz * 2.5;
    let r = vec2(forja_noise(q + s.time * vec2(0.9, 0.5)), forja_noise(q.yx - s.time * vec2(0.6, 0.8))) - 0.5;
    w.normal = normalize(s.normal + vec3(r.x, 0.0, r.y) * p.ripples * 0.5 / (1.0 + far * 0.08));
    // 0 in the valleys, 1 on the highest crests.
    let up = sea(s.position.xz, s.time, p).y / max(p.height * 1.2, 0.001) + 0.5;
    let water = mix(p.deep.rgb, p.shallow.rgb, smoothstep(0.35, 1.0, up) * 0.7);
    var c = forja_lit(w, water, 0.0, 0.95);
    let glint = max(dot(reflect(-s.view, w.normal), s.sun_dir), 0.0);
    c += s.sun_color * s.shadow * pow(glint, 300.0) * 0.15;
    let broken = forja_noise(s.position.xz * 4.0 + s.time * 0.3) * 0.6 + forja_noise(s.position.xz * 11.0 - s.time * 0.5) * 0.4;
    let white = smoothstep(1.0 - p.crest_foam * 0.6, 1.05, up + broken * 0.35 - 0.1) * step(0.001, p.crest_foam);
    return vec4(mix(c, forja_light(s, p.foam.rgb, 0.0), white), 1.0);
}
