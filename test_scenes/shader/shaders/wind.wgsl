// Wind: plants, vines, signs and cloth sway with the scene's wind, held at one height. The far end moves the most.
// Each object sways at its own moment, and the gust crosses the scene.
// For leaves and grass, the object's "blend": "cutout" makes the clear parts of the image holes, in the shadow too.
// @param image texture = white Image of the surface (textures/file.png)
// @param color color = #7ba05b Color that tints the image
// @param sway float = 0.3 0..1 How far the far end goes in a 10 m/s wind, in meters
// @param size float = 2 0.1..20 Distance from where it is held to the far end, in meters
// @param held float = 0 -20..20 Height where it is held, in meters above the object's place (a plant: 0, its base)
// @param flutter float = 0.02 0..0.3 Quick shake of the surface, in meters
// @param speed float = 1 0..4 Speed of the sway
// @param breeze float = 3 0..20 Wind it always feels, in m/s, added to the scene's wind
// @param shine float = 0.1 0..1 How much the sun shines on the surface
// @param through float = 0 0..1 How much of the sun's light passes to the other side, as in leaves and cloth
// @param dark_base float = 0 0..1 How dark the bottom of the image gets, as plants do near the ground
// @double_sided
// @reach 3

fn displace(v: Point, p: Params) -> vec3<f32> {
    let wind = v.wind.xz + vec2(p.breeze, 0.0);
    let speed = length(wind);
    let dir = wind / max(speed, 0.001);
    let force = min(speed / 10.0, 2.0);
    // 0 where it is held, 1 at the far end.
    let up = v.position.y - v.origin.y - p.held;
    let size = max(p.size, 0.1);
    let h = min(abs(up) / size, 1.0);
    let t = v.time * p.speed * 1.7 - dot(v.origin.xz, dir) * 0.5;
    let gust = 0.55 + 0.3 * sin(t) + 0.15 * sin(t * 2.7 + 1.3);
    let bend = min(p.sway * force * gust * h * h, size);
    // The far end also comes closer, so the plant bends without growing.
    let closer = -sign(up) * bend * bend / (2.0 * size);
    let shake = p.flutter * force * h * sin(v.time * p.speed * 8.0 + dot(v.position, vec3(5.3, 3.1, 4.7)));
    return vec3(dir.x * bend, closer, dir.y * bend) + v.normal * shake;
}

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let c = tex_image(s.uv) * p.color;
    let low = clamp(s.uv.y, 0.0, 1.0);
    let color = c.rgb * s.color.rgb * (1.0 - p.dark_base * low * low);
    let behind = max(-dot(s.normal, s.sun_dir), 0.0) * p.through * s.shadow / 3.14159;
    return vec4(forja_light(s, color, p.shine) + color * s.sun_color * behind, c.a);
}
