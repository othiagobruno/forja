// Ambient occlusion (ambient_occlusion.rs): the depth of the picture tells how closed each point is. `shade` and `soften`
// run at half the size; `darken` multiplies the picture.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Occlusion {
    view_from_clip: mat4x4<f32>,
    // x: strength; y: radius in meters; z: zoom of the camera; w: 1 = perspective, 0 = orthographic
    params: vec4<f32>,
    // x: readings around each point; y: how far apart two pixels of the same surface can be; z: start of the linear fog;
    // w: 1 / its length
    more: vec4<f32>,
}

@group(0) @binding(0) var<uniform> occlusion: Occlusion;
@if(MSAA) @group(0) @binding(1) var depth: texture_depth_multisampled_2d;
@if(!MSAA) @group(0) @binding(1) var depth: texture_depth_2d;
// r: how open the point is (1 = nothing around it); g: its depth, as `straight` gives it
@group(0) @binding(2) var half_size: texture_2d<f32>;

fn perspective() -> bool { return occlusion.params.w > 0.5; }

// The depth as a number that grows in a straight line over a flat surface, however slanted the surface is.
fn straight(d: f32) -> f32 { return select(1.0 - d, d, perspective()); }

// How far apart two of these numbers can be and still be the same surface.
fn apart(s: f32) -> f32 { return occlusion.more.y * select(1.0, s, perspective()) + 1e-7; }

// Where the pixel is, seen from the camera (meters).
fn place(p: vec2<i32>, size: vec2<f32>) -> vec3<f32> {
    let q = clamp(p, vec2(0), vec2<i32>(size) - 1);
    let d = max(textureLoad(depth, q, 0), 1e-7);
    let uv = (vec2<f32>(q) + 0.5) / size;
    let v = occlusion.view_from_clip * vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
    return v.xyz / v.w;
}

// The flatter side: the normal does not cross the edge of an object.
fn slope(before: vec3<f32>, here: vec3<f32>, after: vec3<f32>) -> vec3<f32> {
    let a = here - before;
    let b = after - here;
    return select(b, a, abs(a.z) < abs(b.z));
}

@fragment
fn shade(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(depth));
    let cell = vec2<i32>(in.position.xy);
    let p = cell * 2;
    let d = textureLoad(depth, min(p, vec2<i32>(size) - 1), 0);
    let open = vec4(1.0, straight(d), 0.0, 1.0);
    if d <= 0.0 { return open; }
    let here = place(p, size);
    // Pixels that 1 meter has here. Very close to the camera the radius stops growing, or the readings get far apart.
    let meter = occlusion.params.z * 0.5 * size.y / select(1.0, -here.z, perspective());
    let pixels = min(occlusion.params.y * meter, 0.15 * size.y);
    let reach = pixels / meter;
    // Nothing to see where the shade would have 2 pixels, or where the linear fog covers everything.
    let seen = saturate((pixels - 2.0) / 6.0) * (1.0 - saturate((length(here) - occlusion.more.z) * occlusion.more.w));
    if seen <= 0.0 { return open; }
    let across = slope(place(p - vec2(1, 0), size), here, place(p + vec2(1, 0), size));
    let down = slope(place(p - vec2(0, 1), size), here, place(p + vec2(0, 1), size));
    let normal = normalize(cross(down, across));
    // Each pixel of a 4 x 4 square starts at another angle and distance; `soften` joins the 16.
    let turn = f32((((cell.x + cell.y) & 3) << 2u) + (cell.x & 3)) / 16.0 * 6.2831853;
    let start = (f32((cell.y - cell.x) & 3) + 0.5) / 4.0;
    let count = occlusion.more.x;
    var closed = 0.0;
    for (var i = 0.0; i < count; i += 1.0) {
        let angle = i * 2.3999632 + turn;
        let far = (i + start) / count * pixels;
        let v = place(p + vec2<i32>(round(vec2(cos(angle), sin(angle)) * far)), size) - here;
        let away = dot(v, v);
        // What is above the surface and near closes it. The 0.1 forgives the steps of the depth on a slanted floor.
        closed += max(dot(v, normal) / sqrt(away + 1e-6) - 0.1, 0.0) * max(1.0 - away / (reach * reach), 0.0);
    }
    // A corner between a floor and a wall keeps 60% of its light; a narrow gap gets darker, never black.
    return vec4(1.0 - occlusion.params.x * seen * (1.0 - exp(-5.0 * closed / count)), open.g, 0.0, 1.0);
}

// The change of the depth to the side, by the flatter side.
fn flatter(before: f32, here: f32, after: f32) -> f32 {
    let a = here - before;
    let b = after - here;
    return select(b, a, abs(a) < abs(b));
}

@fragment
fn soften(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let last = vec2<i32>(textureDimensions(half_size)) - 1;
    var around: array<vec2<f32>, 16>;
    for (var i = 0; i < 16; i++) { around[i] = textureLoad(half_size, clamp(p + vec2((i & 3) - 2, (i >> 2u) - 2), vec2(0), last), 0).rg; }
    let here = around[10];
    let across = flatter(around[9].g, here.g, around[11].g);
    let down = flatter(around[6].g, here.g, around[14].g);
    let limit = apart(here.g);
    var sum = 0.0;
    var total = 0.0;
    for (var i = 0; i < 16; i++) {
        // Only what goes on in the same surface counts: not the object in front, nor what is behind.
        let same = here.g + across * f32((i & 3) - 2) + down * f32((i >> 2u) - 2);
        let w = saturate(2.0 - abs(around[i].g - same) / limit);
        sum += around[i].r * w;
        total += w;
    }
    return vec4(sum / max(total, 1e-4), here.g, 0.0, 1.0);
}

@fragment
fn darken(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let d = textureLoad(depth, p, 0);
    if d <= 0.0 { return vec4(1.0); }
    let here = straight(d);
    // The 4 half-size pixels around. `soften` joins two pixels before and one after, so its middle is half a pixel back.
    let last = vec2<i32>(textureDimensions(half_size)) - 1;
    let at = vec2<f32>(p) * 0.5 + 0.5;
    let base = vec2<i32>(floor(at));
    let f = at - floor(at);
    let a = textureLoad(half_size, min(base, last), 0).rg;
    let b = textureLoad(half_size, min(base + vec2(1, 0), last), 0).rg;
    let c = textureLoad(half_size, min(base + vec2(0, 1), last), 0).rg;
    let e = textureLoad(half_size, min(base + vec2(1, 1), last), 0).rg;
    let depths = vec4(a.g, b.g, c.g, e.g);
    var w = vec4((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);
    // On an edge, only the ones of this object count. A flat surface, however slanted, is not an edge.
    let limit = apart(here);
    let across = b.g - a.g;
    let down = c.g - a.g;
    let flat_here = a.g + across * (f.x - 0.5) + down * (f.y - 0.5);
    if abs(e.g - b.g - down) > limit || abs(here - flat_here) > limit {
        w = (w + 0.05) * (saturate(2.0 - abs(depths - here) / limit) + 1e-3);
    }
    let shade = dot(vec4(a.r, b.r, c.r, e.r), w) / dot(w, vec4(1.0));
    return vec4(vec3(shade), 1.0);
}
