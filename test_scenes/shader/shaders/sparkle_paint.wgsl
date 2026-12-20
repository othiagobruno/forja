// Paint with sparkles: small flakes that light up as the camera and the sun move, under a varnish that reflects the surroundings. The
// flakes stay at their place in the world.
// @param color color = #8a1020 Color of the paint
// @param flakes color = #ffe0b0 Color of the sparkles
// @param size float = 0.02 0.002..0.2 Size of the sparkles, in meters
// @param amount float = 0.35 0..1 How many sparkles light up
// @param varnish float = 0.8 0..1 How much the varnish shines

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let n = normalize(s.normal);
    let h = normalize(s.sun_dir + s.view);
    var c = forja_light(s, p.color.rgb, 0.5);
    // Flakes: each cell of a grid has one, turned to its own side, and it lights up when it sends the sun to the camera. Where a cell
    // is smaller than a pixel they would only flicker.
    let cell = floor(s.position / max(p.size, 0.001));
    let k = forja_hash(cell.xy + cell.z * 7.13);
    let turn = vec3(k, forja_hash(cell.zx + 3.7), forja_hash(cell.yz)) - 0.5;
    let lit = pow(max(dot(normalize(n + turn * 0.6), h), 0.0), 80.0) * step(1.0 - p.amount, k);
    c += p.flakes.rgb * s.sun_color * s.shadow * lit * 0.05 * clamp(p.size * 600.0 / max(distance(s.camera, s.position), 0.01), 0.0, 1.0);
    // Varnish: the surroundings, more from the side, and the sun.
    let side = (0.04 + 0.96 * pow(1.0 - max(dot(n, s.view), 0.0), 5.0)) * p.varnish;
    c = mix(c, forja_reflect(s, reflect(-s.view, n), 0.95), side);
    return vec4(c + s.sun_color * s.shadow * pow(max(dot(n, h), 0.0), 300.0) * p.varnish * 0.15, 1.0);
}
