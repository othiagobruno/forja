// Temporal smoothing (temporal.rs). `gather` mixes the picture of this frame, which can be smaller than the screen, with what
// the last frames left, at the full size. `finish` brings the result to the screen, a little sharper.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
@if(TO_GAMMA) import bevy_render::color_operations::linear_to_srgb;

struct Frame {
    // From a place of the picture and its depth to the place on the last picture, for what did not move (motion.rs).
    before_from_now: mat4x4<f32>,
    // xy: size of the picture of this frame, in pixels; zw: 1 / size
    small: vec4<f32>,
    // The same for the screen.
    full: vec4<f32>,
    // xy: from the middle of a pixel to the place it was drawn at, in pixels of the picture; z: 1 = there is a last frame;
    // w: another number in each frame, for the grain
    shake: vec4<f32>,
    // x: how much sharper the finished picture gets; y: how much color each pixel already has (1 = as much as a pixel of the
    // full size gives it)
    more: vec4<f32>,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@if(!FINISH) @group(0) @binding(1) var picture: texture_2d<f32>;
@if(!FINISH) @group(0) @binding(2) var depth: texture_depth_2d;
// How far the objects went (motion.wesl). Over 8 = no object here: the pixel follows the camera.
@if(!FINISH) @group(0) @binding(3) var objects: texture_2d<f32>;
// What the last frames left: the square root of the light, and in the alpha how many frames in a row agreed with it (0 to 3).
@if(!FINISH) @group(0) @binding(4) var history: texture_2d<f32>;
@if(!FINISH) @group(0) @binding(5) var mixer: sampler;

@if(FINISH) @group(0) @binding(1) var result: texture_2d<f32>;

// Brightness and two color differences: colors next to each other fill a thin box this way, and what does not belong to the
// place is found sooner.
fn apart(c: vec3<f32>) -> vec3<f32> { return vec3(dot(c, vec3(0.25, 0.5, 0.25)), c.r - c.b, c.g - 0.5 * (c.r + c.b)); }
fn together(c: vec3<f32>) -> vec3<f32> {
    let purple = c.x - 0.5 * c.z;
    return vec3(purple + 0.5 * c.y, c.x + 0.5 * c.z, purple - 0.5 * c.y);
}

// How much of a new frame is mixed in: where the past is read right in the middle of its pixels, and where it is read between
// them and loses sharpness each time (then fewer frames are kept).
const STILL: f32 = 0.06;
const MOVING: f32 = 0.5;

// From -0.5 to 0.5, another number for each pixel and each frame, with no pattern that the eye finds.
fn grain(p: vec2<f32>, turn: f32) -> f32 { return fract(52.9829189 * fract(dot(p + turn, vec2(0.06711056, 0.00583715)))) - 0.5; }

// The last picture between its pixels, as sharp as it was: 16 pixels in 5 reads (Catmull-Rom without the corners).
@if(!FINISH)
fn last_picture(at: vec2<f32>) -> vec4<f32> {
    let p = at * frame.full.xy;
    let c = floor(p - 0.5) + 0.5;
    let f = p - c;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w12 = w1 + w2;
    let a = (c - 1.0) * frame.full.zw;
    let b = (c + w2 / w12) * frame.full.zw;
    let d = (c + 2.0) * frame.full.zw;
    let middle = textureSampleLevel(history, mixer, b, 0.0);
    let sum = middle.rgb * w12.x * w12.y
        + textureSampleLevel(history, mixer, vec2(b.x, a.y), 0.0).rgb * w12.x * w0.y + textureSampleLevel(history, mixer, vec2(a.x, b.y), 0.0).rgb * w0.x * w12.y
        + textureSampleLevel(history, mixer, vec2(d.x, b.y), 0.0).rgb * w3.x * w12.y + textureSampleLevel(history, mixer, vec2(b.x, d.y), 0.0).rgb * w12.x * w3.y;
    let all = w12.x * w12.y + w12.x * w0.y + w0.x * w12.y + w3.x * w12.y + w12.x * w3.y;
    return vec4(saturate(sum / all), middle.a);
}

// The color, or the closest one to it on the way to `middle` that is between `low` and `high`.
fn bring(c: vec3<f32>, middle: vec3<f32>, low: vec3<f32>, high: vec3<f32>) -> vec3<f32> {
    let way = c - middle;
    let room = select(middle - low, high - middle, way > vec3(0.0)) + 0.002;
    let over = abs(way) / room;
    return middle + way / max(1.0, max(over.x, max(over.y, over.z)));
}

// Is there a line here that is thinner than a pixel of the picture? `past` is its brightness; what is two pixels away, on both
// sides, differs from it in the same way, and the new picture only shows that (`now`).
@if(!FINISH)
fn thin_line(at: vec2<f32>, past: f32, now: f32) -> bool {
    let far = frame.full.zw * 2.0;
    let side = vec4(bright(at - vec2(far.x, 0.0)), bright(at + vec2(far.x, 0.0)), bright(at - vec2(0.0, far.y)), bright(at + vec2(0.0, far.y)));
    let over = vec4(past) - side;
    let x = select(0.0, min(abs(over.x), abs(over.y)), over.x * over.y > 0.0);
    let y = select(0.0, min(abs(over.z), abs(over.w)), over.z * over.w > 0.0);
    let sides = select(side.zw, side.xy, x > y);
    return max(x, y) > 0.03 && abs(now - (sides.x + sides.y) * 0.5) < max(x, y) * 0.8;
}
@if(!FINISH)
fn bright(at: vec2<f32>) -> f32 { return dot(textureSampleLevel(history, mixer, at, 0.0).rgb, vec3(0.25, 0.5, 0.25)); }

@if(!FINISH)
@fragment
fn gather(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let here = in.position.xy * frame.full.zw;
    let place = here * frame.small.xy;
    let last = vec2<i32>(frame.small.xy) - 1;
    // The pixel of the picture that was drawn closest to this place, and how far from it, in pixels of the screen.
    let base = floor(place - frame.shake.xy);
    let times = frame.full.xy * frame.small.zw;
    let off = (base + 0.5 + frame.shake.xy - place) * times;
    let p = vec2<i32>(base);

    // What is in front decides the movement: the edge of a thing goes with it, and not with what is behind.
    var front = p;
    var near = -1.0;
    for (var k = 0; k < 9; k++) {
        let q = clamp(p + vec2(k % 3, k / 3) - 1, vec2(0), last);
        let d = textureLoad(depth, q, 0);
        if d > near { near = d; front = q; }
    }
    let object = textureLoad(objects, min(front, vec2<i32>(textureDimensions(objects)) - 1), 0).rg;
    let now = here * vec2(2.0, -2.0) + vec2(-1.0, 1.0);
    let sky_before = frame.before_from_now * vec4(now, 0.0, 1.0);
    let before = sky_before + frame.before_from_now[2] * near;
    let camera = (now - before.xy / max(before.w, 1e-4)) * vec2(0.5, -0.5);
    let was = here - select(camera, object, object.x < 8.0);
    let known = frame.shake.z > 0.0 && all(was > vec2(0.0)) && all(was < vec2(1.0));

    // The colors around. Each counts by how much of it is inside this pixel: over the frames, the mix is the same as many samples
    // in the area of the pixel. `wide` is a smooth mix of all of them, for a pixel without a past.
    var sum = vec3(0.0);
    var weights = 0.0;
    var wide = vec4(0.0);
    var mean = vec3(0.0);
    var low = vec3(9.0);
    var high = vec3(-9.0);
    for (var k = 0; k < 9; k++) {
        let step = vec2(k % 3, k / 3) - 1;
        let c = apart(sqrt(saturate(textureLoad(picture, clamp(p + step, vec2(0), last), 0).rgb)));
        let d = off + vec2<f32>(step) * times;
        let inside = saturate(1.5 - 2.0 * abs(d));
        let w = inside.x * inside.y;
        sum += c * w;
        weights += w;
        wide += vec4(c, 1.0) * exp(dot(d * d, -2.29 / (times * times)));
        mean += c / 9.0;
        low = min(low, c);
        high = max(high, c);
    }
    let smooth_color = wide.rgb / wide.w;
    if !known { return vec4(saturate(together(smooth_color)), 0.0); }
    let new_color = select(smooth_color, sum / weights, weights > 1e-3);
    weights = min(weights, 1.0);

    // What the past says has to be possible here now: something else passed in front, or the light changed. It is brought to the
    // closest color that the pixels around have.
    let past = last_picture(was);
    let kept = apart(past.rgb);
    let seen = round(past.a * 3.0);
    var old_color = bring(kept, mean, low, high);
    var agreed = 0.0;
    if abs(old_color.x - kept.x) < 0.02 + 0.1 * kept.x { agreed = min(seen + 1.0, 3.0); }
    else if seen > 0.5 {
        // Not so for a line that this frame missed, and that the frames before knew. Only while the camera stays in its place (what
        // is ten times farther than the closest thing it can see moves less than a pixel): otherwise the line can be gone.
        let close = sky_before + frame.before_from_now[2] * 0.1;
        let moved = (sky_before.xy / sky_before.w - close.xy / close.w) * 0.5 * frame.full.xy;
        if dot(moved, moved) < 1.0 && thin_line(was, kept.x, smooth_color.x) {
            old_color = kept;
            agreed = seen - step(0.0, grain(in.position.xy, frame.shake.w + 31.0));
        }
    }
    // What moves by itself gets no such trust, here or where it was.
    if object.x < 8.0 { agreed = 0.0; }

    let between = fract(was * frame.full.xy - 0.5);
    let lost = between * (1.0 - between) * 4.0;
    let rate = mix(STILL, MOVING, max(lost.x, lost.y)) * times.x * times.y;
    // The first frames of a picture count the same, and so do the first ones of what just appeared: it is clean sooner.
    let part = max(max(min(rate, 0.6) * weights, weights / (weights + frame.more.y)), select(0.0, weights / (seen + 2.0), seen < 2.5));
    // Light is added, as in a lens: half of white and half of black is half of the light.
    let old_light = saturate(together(old_color));
    let new_light = saturate(together(new_color));
    // With a little grain, a change that is smaller than one step of the numbers still gets there.
    return vec4(sqrt(mix(old_light * old_light, new_light * new_light, part)) + grain(in.position.xy, frame.shake.w) / 1023.0, agreed / 3.0);
}

@if(FINISH)
@fragment
fn finish(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy);
    let last = vec2<i32>(textureDimensions(result)) - 1;
    let c = textureLoad(result, p, 0).rgb;
    let a = textureLoad(result, vec2(p.x, max(p.y - 1, 0)), 0).rgb;
    let b = textureLoad(result, vec2(p.x, min(p.y + 1, last.y)), 0).rgb;
    let d = textureLoad(result, vec2(max(p.x - 1, 0), p.y), 0).rgb;
    let e = textureLoad(result, vec2(min(p.x + 1, last.x), p.y), 0).rgb;
    // Away from the colors around it, but never past the darkest and the brightest of them: no halo.
    let sharp = clamp(c + (c - (a + b + d + e) * 0.25) * frame.more.x, min(c, min(min(a, b), min(d, e))), max(c, max(max(a, b), max(d, e))));
    // Half a step of grain: a sky that goes slowly from one color to another has no bands.
    let light = pow(max(sharp + grain(in.position.xy, 0.0) / 255.0, vec3(0.0)), vec3(2.0));
    @if(TO_GAMMA) return vec4(linear_to_srgb(min(light, vec3(1.0))), 1.0);
    @else return vec4(light, 1.0);
}
