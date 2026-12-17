// Particulas da Forja: um quadrado virado para a camera por instancia, sem malha.
// Instancia (64 bytes): a = centro e tamanho; color = cor linear (ja com brilho); b = eixo de alongar e giro;
// c = altura do chao, proximo quadro + mistura (parte inteira = quadro, fracao = quanto dele), desenho pronto
// (-1 = imagem propria), luz falsa (0 ou 1; mais 4 = deitada no chao).
import bevy_render::view::View;

@group(0) @binding(0) var<uniform> view: View;
// Profundidade da cena (so com DepthPrepass na camera, qualidade alta): some macio em qualquer objeto.
@if(MULTISAMPLED && DEPTH_PREPASS)
@group(0) @binding(20) var depth_prepass_texture: texture_depth_multisampled_2d;
@if(!MULTISAMPLED && DEPTH_PREPASS)
@group(0) @binding(20) var depth_prepass_texture: texture_depth_2d;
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
    // altura no mundo, chao, largura da borda macia (negativa = deitada no chao), luz falsa (0 = sem; 1 embaixo a 2 em cima)
    @location(2) soft: vec4<f32>,
    // uv do proximo quadro e quanto dele misturar
    @location(3) next: vec3<f32>,
};

// Desenhos prontos: 8 colunas e 4 linhas na mesma imagem.
const COLS: f32 = 8.0;
const ROWS: f32 = 4.0;

// Posicao de um quadro do desenho pronto; meio texel para dentro, para o vizinho nao vazar na borda.
fn cell(tile: f32, uv: vec2<f32>) -> vec2<f32> {
    let row = floor(tile / COLS);
    return (vec2(tile - COLS * row, row) + clamp(uv, vec2(0.004), vec2(0.996))) / vec2(COLS, ROWS);
}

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
    let flat = v.c.w > 3.5;
    let shade = select(v.c.w, v.c.w - 4.0, flat);
    if (flat) {
        // Deitada no chao (anel de magia): gira no proprio plano.
        let cs = cos(v.b.w);
        let sn = sin(v.b.w);
        let r = vec2(c.x * cs - c.y * sn, c.x * sn + c.y * cs) * size;
        world = center + vec3(r.x, 0.0, r.y);
    } else if (dot(along, along) > 1e-10) {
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
    let base = vec2(c.x + 0.5, 0.5 - c.y);
    o.uv = base;
    o.next = vec3(base, 0.0);
    if (v.c.z >= 0.0) {
        o.uv = cell(v.c.z, base);
        let n = floor(v.c.y);
        o.next = vec3(cell(n, base), v.c.y - n);
    }
    o.soft = vec4(select(world.y, v.c.x + 100.0, flat), v.c.x, select(1.0, -1.0, flat) * max(size * 0.5, 0.02), shade * (light + 1.5));
    return o;
}

// z no espaco da camera de uma profundidade da tela (serve para perspectiva e ortografica).
fn view_z(depth: f32) -> f32 {
    let v = view.view_from_clip * vec4(0.0, 0.0, depth, 1.0);
    return v.z / v.w;
}

fn shaded(i: Out) -> vec4<f32> {
    // Animado: mistura o quadro atual com o proximo, sem salto.
    let t = mix(textureSample(image, image_sampler, i.uv), textureSample(image, image_sampler, i.next.xy), i.next.z);
    var c = i.color * t;
    // Borda macia onde encosta no chao, em vez de um corte reto.
    let w = abs(i.soft.z);
    c.a = c.a * clamp((i.soft.x - i.soft.y) / w, 0.0, 1.0);
    // Com a profundidade da cena: macia tambem em parede, veiculo e predio. A deitada no chao fica de fora.
    @if(DEPTH_PREPASS) {
        if (i.soft.z > 0.0) {
            // Amostra 0 com MSAA, nivel 0 sem: o mesmo numero nos dois casos.
            let d = textureLoad(depth_prepass_texture, vec2<i32>(i.clip.xy), 0);
            // Espaco da camera olha para -z: na frente da parede, a particula tem z maior.
            c.a = c.a * clamp((view_z(i.clip.z) - view_z(d)) / w, 0.0, 1.0);
        }
    }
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
