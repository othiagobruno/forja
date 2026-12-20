// The last pass of a camera with a render scale (render_scale.rs): the small finished image on the real screen. Flat areas
// cost 3 reads; where there is an edge, 12 more are mixed along it and not across it, so the steps of the small image
// turn into a clean line.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
@if(TO_GAMMA) import bevy_render::color_operations::linear_to_srgb;

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var smooth_sampler: sampler;

// Colors are mixed as the eye sees them (square root of the light), otherwise thin dark lines get thinner.
fn pixel(p: vec2<i32>, last: vec2<i32>) -> vec3<f32> {
    return sqrt(clamp(textureLoad(screen, clamp(p, vec2(0), last), 0).rgb, vec3(0.0), vec3(1.0)));
}

fn bright(c: vec3<f32>) -> f32 { return dot(c, vec3(0.25, 0.5, 0.25)); }

fn contrast(v: vec4<f32>) -> f32 {
    let c = sqrt(max(v, vec4(0.0)));
    return max(max(c.x, c.y), max(c.z, c.w)) - min(min(c.x, c.y), min(c.z, c.w));
}

// How much a pixel at this distance (squared) counts: 1 in the middle, 0 a little after one pixel, slightly negative up to
// two (keeps the image sharp) and nothing after that.
fn weight(d: vec4<f32>) -> vec4<f32> {
    let q = max(1.0 - 0.25 * d, vec4(0.0));
    return (1.0 - 0.7 * d) * q * q * q * q;
}

// Distance (squared) of 4 pixels, shorter along the edge.
fn span(x: vec4<f32>, y: vec4<f32>, across: vec2<f32>, reach: f32) -> vec4<f32> {
    let a = (y * across.x - x * across.y) * reach;
    let c = x * across.x + y * across.y;
    return a * a + c * c;
}

fn finish(c: vec3<f32>) -> vec4<f32> {
    @if(TO_GAMMA) return vec4(linear_to_srgb(clamp(c, vec3(0.0), vec3(1.0))), 1.0);
    @else return vec4(c, 1.0);
}

@fragment
fn enlarge(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let pixels = textureDimensions(screen);
    let size = vec2<f32>(pixels);
    let place = in.uv * size - 0.5;
    let base = floor(place);

    // The 4 pixels around are almost the same color: the plain mix of the graphics card is enough.
    let corner = (base + 1.0) / size;
    if (max(contrast(textureGather(1, screen, smooth_sampler, corner)), contrast(textureGather(0, screen, smooth_sampler, corner))) < 0.02) {
        return finish(textureSampleLevel(screen, smooth_sampler, in.uv, 0.0).rgb);
    }

    //       a b
    //     c 0 1 d
    //     e 2 3 g
    //       h i
    let last = vec2<i32>(pixels) - 1;
    let f = place - base;
    let b = vec2<i32>(base);
    let c0 = pixel(b, last);
    let c1 = pixel(b + vec2(1, 0), last);
    let c2 = pixel(b + vec2(0, 1), last);
    let c3 = pixel(b + vec2(1, 1), last);
    let ca = pixel(b + vec2(0, -1), last);
    let cb = pixel(b + vec2(1, -1), last);
    let cc = pixel(b + vec2(-1, 0), last);
    let cd = pixel(b + vec2(2, 0), last);
    let ce = pixel(b + vec2(-1, 1), last);
    let cg = pixel(b + vec2(2, 1), last);
    let ch = pixel(b + vec2(0, 2), last);
    let ci = pixel(b + vec2(1, 2), last);

    // Which way the edge runs: the change of brightness at the 4 pixels around, each by its share.
    let share = vec4((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);
    let l = vec4(bright(c0), bright(c1), bright(c2), bright(c3));
    let gx = vec4(l.y - bright(cc), bright(cd) - l.x, l.w - bright(ce), bright(cg) - l.z);
    let gy = vec4(l.z - bright(ca), l.w - bright(cb), bright(ch) - l.x, bright(ci) - l.y);
    let xx = dot(share, gx * gx);
    let yy = dot(share, gy * gy);
    let turn = vec2(xx - yy, 2.0 * dot(share, gx * gy));
    let strength = length(turn);
    // 1 = one clean edge; 0 = a corner, a dot or noise, mixed the same to every side.
    let edge = strength / (xx + yy + 1e-5);
    let half_turn = vec2(strength + turn.x, turn.y);
    let across = select(vec2(0.0, 1.0), normalize(half_turn), dot(half_turn, half_turn) > 1e-10);
    let reach = 1.0 - 0.75 * edge;

    let w1 = weight(span(vec4(0.0, 1.0, 0.0, 1.0) - f.x, vec4(0.0, 0.0, 1.0, 1.0) - f.y, across, reach));
    let w2 = weight(span(vec4(0.0, 1.0, -1.0, 2.0) - f.x, vec4(-1.0, -1.0, 0.0, 0.0) - f.y, across, reach));
    let w3 = weight(span(vec4(-1.0, 2.0, 0.0, 1.0) - f.x, vec4(1.0, 1.0, 2.0, 2.0) - f.y, across, reach));
    let sum = c0 * w1.x + c1 * w1.y + c2 * w1.z + c3 * w1.w
        + ca * w2.x + cb * w2.y + cc * w2.z + cd * w2.w
        + ce * w3.x + cg * w3.y + ch * w3.z + ci * w3.w;

    // Never darker or brighter than the 4 pixels around: no halo next to an edge.
    let c = clamp(sum / dot(w1 + w2 + w3, vec4(1.0)), min(min(c0, c1), min(c2, c3)), max(max(c0, c1), max(c2, c3)));
    return finish(c * c);
}
