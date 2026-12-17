// Particulas da Forja: um quadrado virado para a camera por instancia, sem malha.
// Instancia (64 bytes): a = centro e tamanho; color = cor linear (ja com brilho); b = eixo de alongar e giro;
// c = altura do chao, -, desenho pronto (-1 = imagem propria), luz falsa (0 ou 1).
import bevy_render::view::View;

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var image_sampler: sampler;

struct Instance {
    @location(0) a: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) b: vec4<f32>,
    @location(3) c: vec4<f32>,
    @builtin(vertex_index) index: u32,
};

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
    // altura no mundo, chao, largura da borda macia, luz falsa (0 = sem; 1 embaixo a 2 em cima)
    @location(2) soft: vec4<f32>,
};

// Desenhos prontos: 3 colunas e 2 linhas na mesma imagem.
const COLS: f32 = 3.0;
const ROWS: f32 = 2.0;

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
    var light = c.y;
    let eye = normalize(view.world_position - center);
    let along = cross(axis, eye);
    if (dot(along, along) > 1e-10) {
        // Alongada: comprimento no sentido do movimento (mais o tamanho), largura de frente para a camera.
        let side = normalize(along);
        let len = length(axis) + size;
        world = center + normalize(axis) * (len * c.y) + side * (size * c.x);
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
    var uv = vec2(c.x + 0.5, 0.5 - c.y);
    let tile = v.c.z;
    if (tile >= 0.0) {
        let col = tile - COLS * floor(tile / COLS);
        let row = floor(tile / COLS);
        // Meio texel para dentro: o vizinho nao vaza na borda.
        uv = (vec2(col, row) + clamp(uv, vec2(0.004), vec2(0.996))) / vec2(COLS, ROWS);
    }
    o.uv = uv;
    o.soft = vec4(world.y, v.c.x, max(size * 0.5, 0.02), v.c.w * (light + 1.5));
    return o;
}

fn shaded(i: Out) -> vec4<f32> {
    var c = i.color * textureSample(image, image_sampler, i.uv);
    // Borda macia onde encosta no chao, em vez de um corte reto.
    c.a = c.a * clamp((i.soft.x - i.soft.y) / i.soft.z, 0.0, 1.0);
    // Luz falsa da fumaca: mais clara em cima, mais escura embaixo.
    if (i.soft.w > 0.5) { c = vec4(c.rgb * mix(0.62, 1.12, clamp(i.soft.w - 1.0, 0.0, 1.0)), c.a); }
    return c;
}

@fragment
fn fragment(i: Out) -> @location(0) vec4<f32> {
    return shaded(i);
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
    let c = shaded(i);
    return vec4(neutral(c.rgb), c.a);
}
