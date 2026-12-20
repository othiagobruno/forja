// Light shafts (light_shafts.rs): the light of the sun in the air, with the shade of what is in its way.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_pbr::render::mesh_view_types::Lights;

struct Shafts {
    world_from_clip: mat4x4<f32>,
    // xyz: where the camera is; w: how far the light of the air is counted, in meters
    eye: vec4<f32>,
    // xyz: where the camera looks; w: the exposure of the camera
    forward: vec4<f32>,
    // x: how much light each meter of air gives back; y: height where the air is full; z: 1 / how many meters above it the air
    // takes to get thin (0 = the same at every height); w: steps on the way
    air: vec4<f32>,
    // x: how much each meter of fog hides of what is behind; y: where the fog starts; zw: the size of the small picture
    fog: vec4<f32>,
}

@group(0) @binding(0) var<uniform> shafts: Shafts;
@group(0) @binding(1) var<uniform> lights: Lights;
// For `march`, what the sun sees.
@group(0) @binding(2) var shadows: texture_depth_2d_array;
@group(0) @binding(3) var shadow_sampler: sampler_comparison;
@if(MSAA) @group(0) @binding(4) var depth: texture_depth_multisampled_2d;
@if(!MSAA) @group(0) @binding(4) var depth: texture_depth_2d;
// For `soften` and `add`, the small picture. r: light of the air on the way to this pixel; g: how long the way is, in meters
@group(0) @binding(5) var small: texture_2d<f32>;

const SHADOWS_ENABLED: u32 = 1u;
const PI: f32 = 3.14159265;

// The sun with shadows: the first light that has them. -1 = none.
fn sun() -> i32 {
    for (var i = 0; i < i32(lights.n_directional_lights); i++) {
        if (lights.directional_lights[i].flags & SHADOWS_ENABLED) != 0u { return i; }
    }
    return -1;
}

// From a place of the picture (0 to 1) and its depth to the world.
fn world_at(uv: vec2<f32>, d: f32) -> vec3<f32> {
    let p = shafts.world_from_clip * vec4(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0);
    return p.xyz / p.w;
}

struct Way { start: vec3<f32>, dir: vec3<f32>, long: f32 }

// The way of the light to a pixel: from the lens to what is there, or to where the counting ends.
fn way(uv: vec2<f32>, d: f32) -> Way {
    let near = world_at(uv, 1.0);
    // A far point of the same line (the depth goes from 1, near, to 0, far away).
    let dir = normalize(world_at(uv, 0.001) - near);
    var long = shafts.eye.w;
    if d > 0.0 { long = min(distance(world_at(uv, d), near), long); }
    return Way(near, dir, long);
}

// Does the sun reach this point? Beyond what the shadow knows, yes.
fn lit(i: i32, p: vec3<f32>) -> f32 {
    let z = dot(p - shafts.eye.xyz, shafts.forward.xyz);
    let count = lights.directional_lights[i].num_cascades;
    for (var c = 0u; c < count; c++) {
        if z > lights.directional_lights[i].cascades[c].far_bound { continue; }
        let clip = lights.directional_lights[i].cascades[c].clip_from_world * vec4(p, 1.0);
        let at = clip.xyz / clip.w;
        if any(abs(at.xy) > vec2(1.0)) || at.z < 0.0 || at.z > 1.0 { return 1.0; }
        return textureSampleCompareLevel(shadows, shadow_sampler, at.xy * vec2(0.5, -0.5) + 0.5, lights.directional_lights[i].depth_texture_base_index + c, at.z);
    }
    return 1.0;
}

// How thick the air is at this height, from 0 to 1.
fn thickness(y: f32) -> f32 { return select(1.0, exp(-max(y - shafts.air.y, 0.0) * shafts.air.z), shafts.air.z > 0.0); }

// The order of the 16 starts inside a square of 4 x 4 pixels: `soften` puts them together again.
fn start_of(p: vec2<u32>) -> f32 {
    let x = p.x & 3u;
    let y = p.y & 3u;
    let q = x ^ y;
    return (f32(((q & 1u) << 3u) | ((y & 1u) << 2u) | (q & 2u) | ((y & 2u) >> 1u)) + 0.5) / 16.0;
}

@fragment
fn march(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = vec2<i32>(in.uv * vec2<f32>(textureDimensions(depth)));
    let w = way(in.uv, textureLoad(depth, at, 0));
    let i = sun();
    if i < 0 { return vec4(0.0, w.long, 0.0, 1.0); }
    // Short steps near the camera, where the edges of the shade are bigger on the picture.
    let steps = shafts.air.w;
    let first = start_of(vec2<u32>(in.position.xy));
    var light = 0.0;
    var before = 0.0;
    var hidden = 0.0;
    for (var k = 0.0; k < steps; k += 1.0) {
        let end = (k + 1.0) / steps;
        let until = w.long * end * (0.4 + 0.6 * end);
        let part = until - before;
        let t = before + part * first;
        let p = w.start + w.dir * t;
        let air = thickness(p.y) * part;
        // What is behind more fog gives less light.
        let fog = shafts.fog.x * air * step(shafts.fog.y, t);
        light += lit(i, p) * air * exp(-hidden - fog * 0.5);
        hidden += fog;
        before = until;
    }
    return vec4(light, w.long, 0.0, 1.0);
}

// How much a pixel of the small picture that is `far` away tells about one that is `here` away: they have to be the same thing.
fn same(here: f32, far: f32) -> f32 { return max(1.0 - abs(here - far) / (0.1 * here + 0.2), 0.0); }

// The 16 starts of each square, together. The window is 4 pixels wide with this pixel in the middle: the ones at its two ends
// count half, and each start still counts the same.
@fragment
fn soften(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = vec2<i32>(in.position.xy);
    let last = vec2<i32>(shafts.fog.zw) - 1;
    let here = textureLoad(small, at, 0);
    var sum = 0.0;
    var all = 0.0;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            let s = textureLoad(small, clamp(at + vec2(x, y), vec2(0), last), 0);
            let weight = same(here.g, s.g) * select(1.0, 0.5, abs(x) == 2) * select(1.0, 0.5, abs(y) == 2);
            sum += s.r * weight;
            all += weight;
        }
    }
    return vec4(select(here.r, sum / all, all > 0.0), here.g, 0.0, 1.0);
}

// Brings the small picture over the big one: each pixel takes the light of the neighbors that are as far as it is.
@fragment
fn add(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let i = sun();
    if i < 0 { return vec4(0.0); }
    let w = way(in.uv, textureLoad(depth, vec2<i32>(in.position.xy), 0));
    let place = in.uv * shafts.fog.zw - 0.5;
    let corner = floor(place);
    let mixed = place - corner;
    let last = vec2<i32>(shafts.fog.zw) - 1;
    var sum = 0.0;
    var all = 0.0;
    for (var k = 0; k < 4; k++) {
        let side = vec2<f32>(f32(k & 1), f32(k >> 1u));
        let s = textureLoad(small, clamp(vec2<i32>(corner + side), vec2(0), last), 0);
        let part = mix(1.0 - mixed, mixed, side);
        // A little of everyone: a thin thing that no neighbor knows still gets light.
        let weight = part.x * part.y * (same(w.long, s.g) + 0.001);
        sum += s.r * weight;
        all += weight;
    }
    // The air sends most of the light forward: the shafts are stronger towards the sun.
    let toward = dot(w.dir, lights.directional_lights[i].direction_to_light);
    let g = 0.55;
    let phase = (1.0 - g * g) / (4.0 * PI * pow(max(1.0 + g * g - 2.0 * g * toward, 1e-4), 1.5));
    let light = lights.directional_lights[i].color.rgb * shafts.forward.w * shafts.air.x * phase * sum / all;
    return vec4(light, 0.0);
}
