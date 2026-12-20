// Ambient occlusion (ambient_occlusion.rs): the depth of the picture tells how closed each point is. `distances` makes a
// half-size copy of the depth, in meters; `shade` and `soften` work at that size; `darken` multiplies the picture.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Occlusion {
    // xy: where the top left corner of the picture is, 1 meter in front of the camera; zw: size of the picture there
    lens: vec4<f32>,
    // x: strength; y: radius in meters; z: zoom of the camera; w: 1 = perspective, 0 = orthographic
    params: vec4<f32>,
    // x: readings around each point; y: how far apart two pixels of the same surface can be; z: start of the linear fog;
    // w: 1 / its length
    more: vec4<f32>,
    // xy: what `straight` multiplies and adds
    line: vec4<f32>,
}

@group(0) @binding(0) var<uniform> occlusion: Occlusion;
@if(MSAA) @group(0) @binding(1) var depth: texture_depth_multisampled_2d;
@if(!MSAA) @group(0) @binding(1) var depth: texture_depth_2d;
// For `shade`, the distance in meters. For `soften` and `darken`, r: how open the point is (1 = nothing around it);
// g: its depth, as `straight` gives it.
@group(0) @binding(2) var half_size: texture_2d<f32>;
@group(0) @binding(3) var nearest: sampler;

// The distance of what has nothing in front of the camera, in meters.
const SKY: f32 = 60000.0;

fn perspective() -> bool { return occlusion.params.w > 0.5; }

// The depth as a number that grows in a straight line over a flat surface, however slanted the surface is: 1 / distance in
// perspective, the distance in an orthographic picture.
fn straight(d: f32) -> f32 { return d * occlusion.line.x + occlusion.line.y; }

// How far apart two of these numbers can be and still be the same surface. The images keep 11 bits of them.
fn apart(s: f32) -> f32 { return select(max(occlusion.more.y, 0.002 * s), occlusion.more.y * s, perspective()) + 1e-7; }

@fragment
fn distances(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let d = textureLoad(depth, min(vec2<i32>(in.position.xy) * 2, vec2<i32>(textureDimensions(depth)) - 1), 0);
    if d <= 0.0 { return vec4(SKY); }
    let s = straight(d);
    return vec4(min(select(s, 1.0 / s, perspective()), SKY));
}

// Where something is, seen from the camera (meters): `way` is its place on the picture 1 meter away.
fn place(way: vec2<f32>, dist: f32) -> vec3<f32> { return vec3(way * select(1.0, dist, perspective()), -dist); }

// The flatter side: the normal does not cross the edge of an object.
fn slope(before: vec3<f32>, here: vec3<f32>, after: vec3<f32>) -> vec3<f32> {
    let a = here - before;
    let b = after - here;
    return select(b, a, abs(a.z) < abs(b.z));
}

@fragment
fn shade(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let dist = textureLoad(half_size, p, 0).r;
    let open = vec4(1.0, select(dist, 1.0 / dist, perspective()), 0.0, 1.0);
    if dist >= SKY { return open; }
    let size = vec2<f32>(textureDimensions(depth));
    let last = vec2<i32>(textureDimensions(half_size)) - 1;
    let pixel = 2.0 / size * occlusion.lens.zw;
    let way = occlusion.lens.xy + (vec2<f32>(p) + 0.25) * pixel;
    let here = place(way, dist);
    // Half-size pixels that 1 meter has here. Very close to the camera the radius stops growing, or the readings get far apart.
    let meter = occlusion.params.z * 0.25 * size.y / select(1.0, dist, perspective());
    let pixels = min(occlusion.params.y * meter, 0.075 * size.y);
    let reach = pixels / meter;
    // Nothing to see where the shade would have 2 pixels, or where the linear fog covers everything.
    let seen = saturate((pixels - 1.0) / 3.0) * (1.0 - saturate((length(here) - occlusion.more.z) * occlusion.more.w));
    if seen <= 0.0 { return open; }
    var sides: array<vec3<f32>, 4>;
    for (var i = 0; i < 4; i++) {
        // On the edge of the picture there is nothing on one side: as far as the sky, so `slope` takes the other one.
        let q = p + select(vec2(0, i * 2 - 5), vec2(i * 2 - 1, 0), i < 2);
        let there = textureLoad(half_size, clamp(q, vec2(0), last), 0).r;
        sides[i] = place(way + vec2<f32>(q - p) * pixel, select(SKY, there, all(q >= vec2(0)) && all(q <= last)));
    }
    let normal = normalize(cross(slope(sides[2], here, sides[3]), slope(sides[0], here, sides[1])));
    // Each pixel of a 4 x 4 square starts at another angle and dist; `soften` joins the 16.
    let turn = f32((((p.x + p.y) & 3) << 2u) + (p.x & 3)) / 16.0 * 6.2831853;
    let start = (f32((p.y - p.x) & 3) + 0.5) / 4.0;
    let count = occlusion.more.x;
    var side = vec2(cos(turn), sin(turn));
    var closed = 0.0;
    for (var i = 0.0; i < count; i += 1.0) {
        let q = clamp(p + vec2<i32>(round(side * ((i + start) / count * pixels))), vec2(0), last);
        let v = place(way + vec2<f32>(q - p) * pixel, textureLoad(half_size, q, 0).r) - here;
        let away = dot(v, v);
        // What is above the surface and near closes it. The 0.1 forgives the steps of the depth on a slanted floor.
        closed += max(dot(v, normal) * inverseSqrt(away + 1e-6) - 0.1, 0.0) * max(1.0 - away / (reach * reach), 0.0);
        // The next reading: 137.5 degrees further.
        side = vec2(side.x * -0.7373688 - side.y * 0.6754903, side.x * 0.6754903 + side.y * -0.7373688);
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
    let one = 1.0 / vec2<f32>(textureDimensions(half_size));
    let corner = floor(in.position.xy) * one;
    // The 4 x 4 pixels around, 4 at a time: two before this one and one after, in x and in y.
    var opens: array<vec4<f32>, 4>;
    var depths: array<vec4<f32>, 4>;
    for (var i = 0; i < 4; i++) {
        let at = corner + vec2(f32(i & 1) * 2.0 - 1.0, f32(i >> 1u) * 2.0 - 1.0) * one;
        opens[i] = textureGather(0, half_size, nearest, at);
        depths[i] = textureGather(1, half_size, nearest, at);
    }
    // In each group: x is the one below left, y below right, z above right, w above left.
    let here = depths[3].w;
    let across = flatter(depths[2].z, here, depths[3].z);
    let down = flatter(depths[1].x, here, depths[3].x);
    let limit = apart(here);
    var sum = 0.0;
    var total = 0.0;
    for (var i = 0; i < 4; i++) {
        // Only what goes on in the same surface counts: not the object in front, nor what is behind.
        let x = vec4(0.0, 1.0, 1.0, 0.0) + f32(i & 1) * 2.0 - 2.0;
        let y = vec4(1.0, 1.0, 0.0, 0.0) + f32(i >> 1u) * 2.0 - 2.0;
        let w = saturate(2.0 - abs(depths[i] - (here + across * x + down * y)) / limit);
        sum += dot(opens[i], w);
        total += dot(w, vec4(1.0));
    }
    return vec4(sum / max(total, 1e-4), here, 0.0, 1.0);
}

@fragment
fn darken(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let d = textureLoad(depth, p, 0);
    if d <= 0.0 { return vec4(1.0); }
    let here = straight(d);
    // The 4 half-size pixels around. `soften` joins two pixels before and one after, so its middle is half a pixel back.
    let at = vec2<f32>(p) * 0.5 + 0.5;
    let base = floor(at);
    let f = at - base;
    let corner = (base + 1.0) / vec2<f32>(textureDimensions(half_size));
    // x: above left, y: above right, z: below left, w: below right
    let opens = textureGather(0, half_size, nearest, corner).wzxy;
    let depths = textureGather(1, half_size, nearest, corner).wzxy;
    var w = vec4((1.0 - f.x) * (1.0 - f.y), f.x * (1.0 - f.y), (1.0 - f.x) * f.y, f.x * f.y);
    // On an edge, only the ones of this object count. A flat surface, however slanted, is not an edge.
    let limit = apart(here);
    let across = depths.y - depths.x;
    let down = depths.z - depths.x;
    let flat_here = depths.x + across * (f.x - 0.5) + down * (f.y - 0.5);
    if abs(depths.w - depths.y - down) > limit || abs(here - flat_here) > limit {
        w = (w + 0.05) * (saturate(2.0 - abs(depths - here) / limit) + 1e-3);
    }
    return vec4(vec3(dot(opens, w) / dot(w, vec4(1.0))), 1.0);
}
