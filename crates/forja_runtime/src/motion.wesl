// The objects that moved since the last frame (motion.rs), drawn again only to tell how far each pixel of them went.

struct Point {
    @location(0) position: vec3<f32>,
    // From the object to the picture: now and on the last frame.
    @location(1) now_x: vec4<f32>,
    @location(2) now_y: vec4<f32>,
    @location(3) now_z: vec4<f32>,
    @location(4) now_w: vec4<f32>,
    @location(5) before_x: vec4<f32>,
    @location(6) before_y: vec4<f32>,
    @location(7) before_z: vec4<f32>,
    @location(8) before_w: vec4<f32>,
    // x: how far from the depth of the picture a point can be (a part of it; below zero, a number); yz: how far the lens was
    // moved aside in this frame (temporal.rs); w: first bone
    @location(9) more: vec4<f32>,
    // The box that the points of a character are counted from.
    @if(SKINNED) @location(10) box_middle: vec4<f32>,
    @if(SKINNED) @location(11) box_half: vec4<f32>,
    @if(SKINNED) @location(12) joints: vec4<u32>,
    @if(SKINNED) @location(13) weights: vec4<f32>,
}

struct Went {
    @builtin(position) position: vec4<f32>,
    // x, y and w of the point on the picture, now and before
    @location(0) now: vec3<f32>,
    @location(1) before: vec3<f32>,
    @location(2) @interpolate(flat) near_enough: f32,
}

@if(MSAA) @group(0) @binding(0) var depth: texture_depth_multisampled_2d;
@if(!MSAA) @group(0) @binding(0) var depth: texture_depth_2d;
// The bones of every character, in this frame and in the last one.
@if(SKINNED) @group(1) @binding(0) var<storage, read> bones: array<mat4x4<f32>>;
@if(SKINNED) @group(1) @binding(1) var<storage, read> bones_before: array<mat4x4<f32>>;

@vertex
fn place(p: Point) -> Went {
    var here = vec4(p.position, 1.0);
    var there = here;
@if(SKINNED) {
    let body = vec4(p.box_middle.xyz + p.box_half.xyz * p.position, 1.0);
    let b = u32(p.more.w) + p.joints;
    here = (p.weights.x * bones[b.x] + p.weights.y * bones[b.y] + p.weights.z * bones[b.z] + p.weights.w * bones[b.w]) * body;
    there = (p.weights.x * bones_before[b.x] + p.weights.y * bones_before[b.y] + p.weights.z * bones_before[b.z] + p.weights.w * bones_before[b.w]) * body;
}
    let now = mat4x4<f32>(p.now_x, p.now_y, p.now_z, p.now_w) * here;
    let before = mat4x4<f32>(p.before_x, p.before_y, p.before_z, p.before_w) * there;
    // Drawn where the picture has it; how far it went does not count that little step of the lens.
    return Went(vec4(now.xy + p.more.yz * now.w, now.zw), now.xyw, before.xyw, p.more.x);
}

@fragment
fn way(in: Went) -> @location(0) vec2<f32> {
    let z = in.position.z;
    let slope = fwidth(z);
    // Not what the picture shows here: behind something, in a hole, or a shader moved the points.
    let enough = select(-in.near_enough, in.near_enough * z, in.near_enough > 0.0);
    if abs(z - textureLoad(depth, vec2<i32>(in.position.xy), 0)) > enough + slope { discard; }
    let gone = in.now.xy / in.now.z - in.before.xy / max(in.before.z, 1e-4);
    return clamp(gone * vec2(0.5, -0.5), vec2(-4.0), vec2(4.0));
}
