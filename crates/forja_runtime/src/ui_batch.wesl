// The shared sheet of the screens (ui_batch.rs): one image goes to its place, with its edge repeated once around it, so the filter
// at the edge finds the same colors as in the image alone.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var image: texture_2d<f32>;

@fragment
fn place(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(image));
    let at = vec2<i32>(floor(in.uv * (size + 2.0))) - 1;
    return textureLoad(image, clamp(at, vec2<i32>(0), vec2<i32>(size) - 1), 0);
}
