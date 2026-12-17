// Particulas da Forja: um quadrado virado para a camera por instancia, sem malha.
// Instancia (48 bytes): a = centro e tamanho, color = cor linear (ja com brilho), b = eixo de alongar e giro.
import bevy_render::view::View;

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var image_sampler: sampler;

struct Instance {
    @location(0) a: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) b: vec4<f32>,
    @builtin(vertex_index) index: u32,
};

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vertex(v: Instance) -> Out {
    var corners = array<vec2<f32>, 6>(
        vec2(-0.5, -0.5), vec2(0.5, -0.5), vec2(0.5, 0.5),
        vec2(-0.5, -0.5), vec2(0.5, 0.5), vec2(-0.5, 0.5)
    );
    let c = corners[v.index];
    let center = v.a.xyz;
    let size = v.a.w;
    let axis = v.b.xyz;
    var world = center;
    let eye = normalize(view.world_position - center);
    let along = cross(axis, eye);
    if (dot(along, along) > 1e-10) {
        // Alongada: comprimento no sentido do movimento, largura de frente para a camera.
        let side = normalize(along);
        world = center + axis * c.y + side * (size * c.x);
    } else {
        let right = view.world_from_view[0].xyz;
        let up = view.world_from_view[1].xyz;
        let cs = cos(v.b.w);
        let sn = sin(v.b.w);
        let r = vec2(c.x * cs - c.y * sn, c.x * sn + c.y * cs) * size;
        world = center + right * r.x + up * r.y;
    }
    var o: Out;
    o.clip = view.clip_from_world * vec4(world, 1.0);
    o.color = v.color;
    o.uv = vec2(c.x + 0.5, 0.5 - c.y);
    return o;
}

@fragment
fn fragment(i: Out) -> @location(0) vec4<f32> {
    return i.color * textureSample(image, image_sampler, i.uv);
}

// Khronos PBR Neutral, o mesmo tom da camera do jogo, para telas sem HDR.
fn neutral(c: vec3<f32>) -> vec3<f32> {
    let start = 0.76;
    let x = min(c.r, min(c.g, c.b));
    let offset = select(0.04, x - 6.25 * x * x, x < 0.08);
    var col = c - offset;
    let peak = max(col.r, max(col.g, col.b));
    if (peak < start) { return col; }
    let d = 1.0 - start;
    let np = 1.0 - d * d / (peak + d - start);
    col = col * (np / peak);
    let g = 1.0 - 1.0 / (0.15 * (peak - np) + 1.0);
    return mix(col, vec3(np), g);
}

@fragment
fn fragment_tonemap(i: Out) -> @location(0) vec4<f32> {
    let c = i.color * textureSample(image, image_sampler, i.uv);
    return vec4(neutral(c.rgb), c.a);
}
