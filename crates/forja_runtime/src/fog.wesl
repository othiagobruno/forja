// Physical fog (fog.rs): density per meter, start and height, over the finished image (before tonemapping).
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct HeightFog {
    world_from_clip: mat4x4<f32>,
    camera: vec4<f32>,
    color: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    params: vec4<f32>,
}

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@if(MSAA) @group(0) @binding(2) var depth: texture_depth_multisampled_2d;
@if(!MSAA) @group(0) @binding(2) var depth: texture_depth_2d;
@group(0) @binding(3) var<uniform> fog: HeightFog;

fn world_at(ndc: vec2<f32>, d: f32) -> vec3<f32> {
    let p = fog.world_from_clip * vec4<f32>(ndc, d, 1.0);
    return p.xyz / p.w;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureSample(screen, screen_sampler, in.uv);
    let d = textureLoad(depth, vec2<i32>(in.position.xy), 0);
    let ndc = vec2<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);
    let cam = fog.camera.xyz;
    // Reverse Z: 1 is the near plane, 0 is infinitely far (sky).
    let near = world_at(ndc, 1.0);
    let dir = normalize(near - cam);
    var dist = fog.camera.w;
    if d > 0.0 { dist = min(length(world_at(ndc, d) - cam), fog.camera.w); }
    let density = fog.params.x;
    let k = fog.params.z;
    let t0 = min(fog.params.w, dist);
    let len = dist - t0;
    if len <= 0.0 { return c; }
    // Optical depth from the start to the pixel: density * exp(-k (y - h)), integrated along the ray.
    var tau = density * len;
    if k > 0.0 {
        let y0 = cam.y + dir.y * t0 - fog.params.y;
        let base = density * exp(clamp(-k * y0, -80.0, 0.0));
        let a = k * dir.y * len;
        tau = base * len;
        if abs(a) > 1e-4 { tau = base * (1.0 - exp(clamp(-a, -80.0, 80.0))) / (k * dir.y); }
    }
    let amount = (1.0 - exp(-max(tau, 0.0))) * fog.color.a;
    let glow = fog.sun_color.rgb * pow(max(dot(dir, fog.sun_dir.xyz), 0.0), fog.sun_dir.w);
    return vec4<f32>(mix(c.rgb, fog.color.rgb + glow, amount), c.a);
}
