// Sky: a gradient from the horizon to the top, clouds that move and stars that blink at night. Use it on a large sphere
// around the camera: it casts no shadow and is seen from the inside. night: 0 = day, 1 = night (a script changes it with the hour).
// @param top color = #3d7cc9 Color of the sky at the top
// @param horizon color = #b9d8f0 Color of the sky at the horizon
// @param cloud color = #ffffff Color of the clouds
// @param clouds float = 0.5 0..1 How much of the sky has clouds
// @param speed float = 0.02 0..0.2 Speed of the clouds
// @param night float = 0 0..1 0 = day, 1 = night with stars
// @param brightness float = 1 0..20 Brightness of the sky (raise it if the camera uses a bright day exposure)
// @double_sided
// @no_shadow

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let d = normalize(s.position - s.camera);
    let up = max(d.y, 0.0);
    var sky = mix(p.horizon.rgb, p.top.rgb, sqrt(up));
    sky = mix(sky, sky * vec3(0.02, 0.03, 0.08), p.night);
    // Clouds: layers of noise on the plane of the sky.
    let uv = d.xz / max(d.y + 0.15, 0.05) * 0.8 + vec2(s.time * p.speed, 0.0);
    var n = forja_noise(uv) * 0.5 + forja_noise(uv * 2.0) * 0.25 + 0.0625;
    // Medium and high quality: one more layer of detail (s.quality: 0 low, 1 medium, 2 high).
    if s.quality > 0.5 { n += forja_noise(uv * 4.0) * 0.125 - 0.0625; }
    let c = smoothstep(1.0 - p.clouds, 1.3 - p.clouds, n / 0.875) * smoothstep(0.0, 0.15, d.y);
    sky = mix(sky, p.cloud.rgb * mix(1.0, 0.08, p.night), c * 0.9);
    // Stars: a dot in a few cells of a grid, only at night and where there is no cloud.
    let g = d.xz / max(d.y + 0.3, 0.05) * 90.0;
    let h = forja_hash(floor(g));
    let blink = 0.6 + 0.4 * sin(s.time * 3.0 + h * 50.0);
    let star = step(0.985, h) * (1.0 - smoothstep(0.05, 0.12, length(fract(g) - 0.5))) * blink;
    sky += vec3(star * 3.0 * p.night * (1.0 - c) * smoothstep(0.0, 0.2, d.y));
    return vec4(sky * p.brightness, 1.0);
}
