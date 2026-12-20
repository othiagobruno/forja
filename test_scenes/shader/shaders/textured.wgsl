// Textured: an image that repeats over the object, tinted by a color, with the sun, its shadow and the ambient light.
// A starting point for a floor, wall or rock with an image of your own. With no image, only the color shows.
// @param image texture = white Image of the surface (textures/file.png); it repeats at the edges
// @param shine_map texture linear = white Data mask (gray, 0 to 1): where it is white the sun shines, black is dull
// @param color color = #ffffff Color that tints the image
// @param repeat vec2 = 4 4 How many times the image repeats in each direction
// @param shine float = 0.1 0..1 How much the sun shines on the surface

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let uv = s.uv * p.repeat;
    let c = tex_image(uv).rgb * p.color.rgb;
    return vec4(forja_light(s, c, p.shine * tex_shine_map(uv).r), 1.0);
}
