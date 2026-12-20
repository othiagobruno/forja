// Toon: light in flat steps like a cartoon, with a hard highlight and a light edge around the object.
// @param image texture = white Image of the surface (textures/file.png)
// @param color color = #ffffff Color that tints the image
// @param shade color = #6f76a6 Tint of the dark side, over the lit color (white = no dark side)
// @param steps float = 2 1..5 How many steps the light has, from dark to lit (1 = only lit or dark)
// @param soft float = 0.05 0.001..0.5 Softness of the line between two steps
// @param highlight float = 0.25 0..1 Size of the highlight (0 = none)
// @param rim float = 0.3 0..1 Width of the light edge around the object (0 = none)
// @param rim_color color = #ffffff Color of the light edge

// 0 to 1 cut in flat steps, with a short soft line between them.
fn flat_steps(x: f32, steps: f32, soft: f32) -> f32 {
    let n = max(round(steps), 1.0);
    let y = clamp(x, 0.0, 1.0) * n;
    return (floor(y) + smoothstep(0.5 - soft, 0.5 + soft, fract(y))) / n;
}

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let n = normalize(s.normal);
    let base = tex_image(s.uv).rgb * p.color.rgb * s.color.rgb;
    let sun = s.sun_color / 3.14159;
    let lit = flat_steps(max(dot(n, s.sun_dir), 0.0) * s.shadow, p.steps, p.soft);
    // The dark side is the lit color with a tint, as in a drawing: it does not go black when the ambient light is weak.
    let light = (s.ambient + sun) * mix(p.shade.rgb, vec3(1.0), lit);
    var c = base * light + forja_lamps(s, base, vec3(0.0), 0.0);
    // The highlight has a hard edge: all or nothing.
    let h = max(dot(n, normalize(s.sun_dir + s.view)), 0.0);
    let spot = smoothstep(-p.soft * 0.1, p.soft * 0.1, h - (1.0 - p.highlight * p.highlight * 0.3)) * step(0.001, p.highlight);
    c += sun * spot * lit * 0.6;
    // The light edge: where the surface turns away from the camera, stronger on the lit side.
    let edge = 1.0 - max(dot(n, s.view), 0.0);
    let rim = smoothstep(-p.soft, p.soft, edge - (1.0 - p.rim * 0.6)) * step(0.001, p.rim);
    c += p.rim_color.rgb * rim * light * 0.5;
    return vec4(c, 1.0);
}
