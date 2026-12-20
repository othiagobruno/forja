// Motion blur (motion_blur.rs): the picture as a camera sees it while its shutter is open. `cells` and `longest` find the fastest
// thing of each square of the picture, `around` looks at the squares next to it, and `smear` makes the readings of each pixel.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Blur {
    // From a pixel and its depth to its place on the last picture, for what did not move in the world (motion.rs).
    before_from_now: mat4x4<f32>,
    // xy: size of the picture, in pixels; zw: 1 / size
    size: vec4<f32>,
    // x: from the way of one frame to the length of the blur; y: longest blur, in pixels; z: side of a square, in pixels (4 cells);
    // w: readings per pixel
    params: vec4<f32>,
    // xy: what `straight` multiplies and adds; zw: from which difference one thing is in front of another (a part of it, a number)
    line: vec4<f32>,
    // x: changes on every frame, for the grain
    more: vec4<f32>,
}

@group(0) @binding(0) var<uniform> blur: Blur;
@if(MSAA) @group(0) @binding(1) var depth: texture_depth_multisampled_2d;
@if(!MSAA) @group(0) @binding(1) var depth: texture_depth_2d;
// How far the objects went (motion.wesl). Over 8 = no object here: the pixel follows the camera.
@group(0) @binding(2) var objects: texture_2d<f32>;
// What the pass before made. xy: the longest blur of the square, in pixels; z: the shortest one.
@group(0) @binding(3) var squares: texture_2d<f32>;
@group(0) @binding(4) var picture: texture_2d<f32>;
@group(0) @binding(5) var mixer: sampler;

// The blur of a pixel, in pixels: its way while the shutter is open.
fn way(p: vec2<i32>, d: f32) -> vec2<f32> {
    let object = textureLoad(objects, min(p, vec2<i32>(textureDimensions(objects)) - 1), 0).rg;
    let now = (vec2<f32>(p) + 0.5) * blur.size.zw * vec2(2.0, -2.0) + vec2(-1.0, 1.0);
    let before = blur.before_from_now * vec4(now, d, 1.0);
    let camera = (now - before.xy / max(before.w, 1e-4)) * vec2(0.5, -0.5);
    let w = select(camera, object, object.x < 8.0) * blur.size.xy * blur.params.x;
    return w * min(1.0, blur.params.y / max(length(w), 1e-4));
}

// The fastest of each cell, a small square of 1/4 of the side. In one step from pixels to squares, a few points of a tiny image
// would make all the readings, far from each other: the video card would do almost nothing at the same time, and take 20 times
// longer.
@fragment
fn cells(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let side = i32(blur.params.z) / 4;
    let first = vec2<i32>(in.position.xy) * side;
    let last = vec2<i32>(blur.size.xy) - 1;
    var most = vec3(0.0);
    var least = 1e9;
    // Half of the columns on each line, taking turns: a thin thing does not go between two readings.
    for (var y = 0; y < side; y += 2) {
        for (var x = (y >> 1u) & 1; x < side; x += 2) {
            let p = min(first + vec2(x, y), last);
            let w = way(p, textureLoad(depth, p, 0));
            let l = dot(w, w);
            if l > most.z { most = vec3(w, l); }
            least = min(least, l);
        }
    }
    return vec4(most.xy, sqrt(least), 0.0);
}

// The fastest of the 16 cells of each square.
@fragment
fn longest(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let first = vec2<i32>(in.position.xy) * 4;
    let last = vec2<i32>(textureDimensions(squares)) - 1;
    var most = vec3(0.0);
    var least = 1e9;
    for (var i = 0; i < 16; i++) {
        let cell = textureLoad(squares, min(first + vec2(i & 3, i >> 2u), last), 0).xyz;
        let l = dot(cell.xy, cell.xy);
        if l > most.z { most = vec3(cell.xy, l); }
        least = min(least, cell.z);
    }
    return vec4(most.xy, least, 0.0);
}

@fragment
fn around(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let here = vec2<i32>(in.position.xy);
    let last = vec2<i32>(textureDimensions(squares)) - 1;
    var most = vec3(0.0);
    var near: array<vec3<f32>, 9>;
    for (var i = 0; i < 9; i++) {
        near[i] = textureLoad(squares, clamp(here + vec2(i % 3 - 1, i / 3 - 1), vec2(0), last), 0).xyz;
        let l = dot(near[i].xy, near[i].xy);
        if l > most.z { most = vec3(near[i].xy, l); }
    }
    // The shortest one that goes to the same side: what goes the other way counts as still.
    let side = most.xy / max(sqrt(most.z), 1e-4);
    var least = 1e9;
    for (var i = 0; i < 9; i++) { least = min(least, min(near[i].z, dot(near[i].xy, side))); }
    return vec4(most.xy, max(least, 0.0), 0.0);
}

// The depth as a number that grows towards the camera and means the same everywhere: 1 / distance in perspective, minus the
// distance on an orthographic picture.
fn straight(d: f32) -> f32 { return d * blur.line.x + blur.line.y; }

// Does a blur of this length reach this far? It goes half to each side. What stands still reaches only its own pixel.
fn reach(trail: f32, far: f32) -> f32 { return saturate(trail * 0.5 - far + 1.0); }

@fragment
fn smear(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let here = textureLoad(picture, p, 0);
    // Each pixel starts its readings at another place: grain instead of copies of the same edge.
    let grain = fract(52.9829189 * fract(dot(in.position.xy + blur.more.x, vec2(0.06711056, 0.00583715))));
    // And looks at a square a little to the side, so the edges of the squares do not show.
    let off = vec2(grain, fract(grain * 13.0)) * 0.5 - 0.25;
    let square = textureLoad(squares, clamp(vec2<i32>(floor(in.position.xy / blur.params.z + off)), vec2(0), vec2<i32>(textureDimensions(squares)) - 1), 0);
    let fastest = length(square.xy);
    if fastest < 1.0 { return here; }
    let d = textureLoad(depth, p, 0);
    let mine = way(p, d);
    let count = clamp(ceil(fastest * 0.7), 3.0, blur.params.w);
    // Everything around goes the same way (the camera turned): a plain average of the way.
    if square.z > 0.75 * fastest {
        var sum = vec3(0.0);
        for (var i = 0.0; i < count; i += 1.0) { sum += textureSampleLevel(picture, mixer, (in.position.xy + mine * ((i + grain) / count - 0.5)) * blur.size.zw, 0.0).rgb; }
        return vec4(sum / count, here.a);
    }
    let last = vec2<i32>(blur.size.xy) - 1;
    let z = straight(d);
    let speed = length(mine);
    // This pixel goes with the fastest thing around: one set of readings does it. Else the readings are shared: half for the
    // blur of the pixel itself, half for what passes in front of it.
    let alike = distance(mine, square.xy) < 0.3 * fastest;
    let moves = speed >= 1.0;
    let own = select(select(0.0, ceil(count * 0.5), moves), count, alike);
    let others = select(select(count, ceil(count * 0.5), moves), 0.0, alike);
    var color = here.rgb;
    if own > 0.0 {
        var sum = vec3(0.0);
        var total = 0.0;
        for (var i = 0.0; i < own; i += 1.0) {
            let t = (i + grain) / own - 0.5;
            let q = clamp(vec2<i32>(floor(in.position.xy + mine * t)), vec2(0), last);
            let dq = textureLoad(depth, q, 0);
            let s = straight(dq);
            let soft = max(blur.line.z * max(s, z), blur.line.w);
            // What is behind shows where this thing was not all the time; what is in front covers it, if it goes as far.
            let behind = saturate(1.0 + (z - s) / soft);
            var w = behind;
            if alike { w = max(w, saturate(1.0 + (s - z) / soft) * reach(abs(dot(way(q, dq), mine)) / speed, distance(vec2<f32>(q), vec2<f32>(p)))); }
            sum += textureLoad(picture, q, 0).rgb * w;
            total += w;
        }
        color = (sum + here.rgb * (own - total)) / own;
    }
    if others > 0.0 {
        let side = square.xy / fastest;
        var sum = vec3(0.0);
        var total = 0.0;
        for (var i = 0.0; i < others; i += 1.0) {
            let t = (i + grain) / others - 0.5;
            let q = clamp(vec2<i32>(floor(in.position.xy + square.xy * t)), vec2(0), last);
            let dq = textureLoad(depth, q, 0);
            let s = straight(dq);
            let soft = max(blur.line.z * max(s, z), blur.line.w);
            let w = saturate(1.0 + (s - z) / soft) * reach(abs(dot(way(q, dq), side)), distance(vec2<f32>(q), vec2<f32>(p)));
            sum += textureLoad(picture, q, 0).rgb * w;
            total += w;
        }
        color = mix(color, sum / max(total, 1e-4), total / others);
    }
    return vec4(color, here.a);
}
