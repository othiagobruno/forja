// ui_blend: "gamma" (ui_blend.rs): the finished image to gamma numbers before the interface, and back after it.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen: texture_2d<f32>;

fn encode(l: vec3<f32>) -> vec3<f32> {
    let c = max(l, vec3<f32>(0.0));
    return select(1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3<f32>(0.0031308));
}

fn decode(g: vec3<f32>) -> vec3<f32> {
    let c = max(g, vec3<f32>(0.0));
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

@fragment
fn to_gamma(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureLoad(screen, vec2<i32>(in.position.xy), 0);
    return vec4<f32>(encode(c.rgb), c.a);
}

@fragment
fn to_linear(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureLoad(screen, vec2<i32>(in.position.xy), 0);
    return vec4<f32>(decode(c.rgb), c.a);
}
