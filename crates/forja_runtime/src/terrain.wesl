// Terreno da Forja: ate 4 texturas que se repetem, misturadas pela pintura (vermelho = 1a, verde = 2a, azul = 3a,
// preto = 4a). O resto (luz, sombra, neblina, troca suave de versao) e o do material comum da Bevy.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

struct Ground {
    tiles: vec2<f32>,
    count: f32,
    splat_px: f32,
    tint: array<vec4<f32>, 4>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ground: Ground;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var layer0: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var layers_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var layer1: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var layer2: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var layer3: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var splat: texture_2d<f32>;

// Repete com fract e as derivadas da conta sem corte: a emenda nao vira linha e a versao menor certa e escolhida.
fn layer(t: texture_2d<f32>, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    return textureSampleGrad(t, layers_sampler, fract(uv), dx, dy).rgb;
}

@fragment
fn fragment(vertex_output: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = vertex_output;
    let uv = in.uv * ground.tiles;
    // With a render scale (render_scale.rs) the image is enlarged later: the texture is read as in the full size.
    let keep = exp2(view.mip_bias);
    let dx = dpdx(uv) * keep;
    let dy = dpdy(uv) * keep;

@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);

    var pbr_input = pbr_input_from_standard_material(in, is_front);

    // A pintura nao repete: le meio pixel para dentro da beirada.
    let px = max(vec2(ground.splat_px), vec2<f32>(textureDimensions(splat)));
    let suv = clamp(in.uv, vec2(0.5) / px, vec2(1.0) - vec2(0.5) / px);
    let p = textureSampleLevel(splat, layers_sampler, suv, 0.0).rgb;
    var w = vec4(p, max(0.0, 1.0 - p.r - p.g - p.b));
    let n = u32(ground.count + 0.5);
    if n < 4u { w.w = 0.0; }
    if n < 3u { w.z = 0.0; }
    if n < 2u { w.y = 0.0; }
    let total = w.x + w.y + w.z + w.w;
    if total < 0.0001 { w = vec4(1.0, 0.0, 0.0, 0.0); } else { w = w / total; }

    var c = vec3(0.0);
    if w.x > 0.002 { c += w.x * layer(layer0, uv, dx, dy) * ground.tint[0].rgb; }
    if w.y > 0.002 { c += w.y * layer(layer1, uv, dx, dy) * ground.tint[1].rgb; }
    if w.z > 0.002 { c += w.z * layer(layer2, uv, dx, dy) * ground.tint[2].rgb; }
    if w.w > 0.002 { c += w.w * layer(layer3, uv, dx, dy) * ground.tint[3].rgb; }
    pbr_input.material.base_color = vec4(pbr_input.material.base_color.rgb * c, 1.0);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
