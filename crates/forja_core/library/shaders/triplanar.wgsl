// Triplanar: an image laid on the object from its three sides, by the place in the world. It never stretches and needs no UV.
// For what stays still: rocks, cliffs, walls of any size, models without a map. Objects side by side join. The top can have
// another image (snow, moss, grass).
// @param image texture = white Image of the sides, that repeats without a seam (textures/file.png)
// @param color color = #ffffff Color that tints the image of the sides
// @param top texture = white Image of the top (textures/file.png)
// @param top_color color = #ffffff Color that tints the image of the top
// @param top_amount float = 0 0..1 How much of the top gets the second image (0 = none, 0.5 = what faces up)
// @param tile float = 2 0.1..50 Size of one repetition of the image, in meters
// @param blend float = 4 1..16 Line between the sides: 1 = wide and soft, 16 = thin
// @param shine float = 0.1 0..1 How much the surface shines

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let n = normalize(s.normal);
    let at = s.position / max(p.tile, 0.01);
    var side = pow(abs(n), vec3(p.blend));
    side /= side.x + side.y + side.z;
    // The image stands up on the walls: its bottom is at the bottom.
    var c = tex_image(vec2(at.z, -at.y)).rgb * side.x + tex_image(at.xz).rgb * side.y + tex_image(vec2(at.x, -at.y)).rgb * side.z;
    c *= p.color.rgb;
    let up = smoothstep(1.0 - p.top_amount, 1.15 - p.top_amount, n.y) * step(0.001, p.top_amount);
    c = mix(c, tex_top(at.xz).rgb * p.top_color.rgb, up);
    return vec4(forja_lit(s, c * s.color.rgb, 0.0, p.shine), 1.0);
}
