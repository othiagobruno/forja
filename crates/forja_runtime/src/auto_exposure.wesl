// Auto exposure (auto_exposure.rs): measures the light of the picture, finds how bright it is and takes the exposure a little
// closer to it. One group of 128 threads does it all: they count the squares together, and one of them does the rest. (One
// point of an image that reads the 1,296 squares one after the other takes 10 times longer.)
struct Eyes {
    // x: how much of the difference is taken back, from 0 to 1; y: the most that it changes, in stops; z: the light that stays
    // as it is, as log2; w: the exposure that the camera asks for
    aim: vec4<f32>,
    // x: how much w changed since the last frame; y, z: part of the way that is still left after this frame, when the place got
    // brighter and when it got darker; w: 1 = there is a last frame
    way: vec4<f32>,
    // The part of the picture that this camera draws. xy: its corner; zw: its size, where 1 is the whole picture
    part: vec4<f32>,
}

@group(0) @binding(0) var<uniform> eyes: Eyes;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var mixer: sampler;
// The exposure: of the last frame when it starts, of this one when it ends.
@group(0) @binding(3) var<storage, read_write> exposure: f32;

const SQUARES = vec2<u32>(48, 27);
// The darkest and the brightest light that count, as log2.
const DARKEST: f32 = -10.0;
const BRIGHTEST: f32 = 6.0;

// How much of the picture there is of each light, in steps of a quarter of a stop, and of all of them. A square in the middle of
// the picture counts 256.
var<workgroup> steps: array<atomic<u32>, 65>;
var<workgroup> all: atomic<u32>;

fn luma(at: vec2<f32>) -> f32 { return dot(textureSampleLevel(picture, mixer, eyes.part.xy + at * eyes.part.zw, 0.0).rgb, vec3(0.2126, 0.7152, 0.0722)); }

// How bright a square is, as log2: 16 places in it, four at a time.
fn light(square: vec2<u32>) -> f32 {
    let side = 1.0 / vec2<f32>(SQUARES);
    var sum = 0.0;
    for (var y = 0; y < 4; y++) {
        let at = (vec2<f32>(square) + (vec2(0.0, f32(y)) + 0.5) * 0.25) * side;
        let right = vec2(side.x * 0.25, 0.0);
        let four = vec4(luma(at), luma(at + right), luma(at + right * 2.0), luma(at + right * 3.0));
        sum += dot(clamp(log2(max(four, vec4(1e-4))), vec4(DARKEST), vec4(BRIGHTEST)), vec4(1.0));
    }
    return sum / 16.0;
}

@compute @workgroup_size(128)
fn adapt(@builtin(local_invocation_index) me: u32) {
    // The counts start at 0 here, not by the driver (`zero_initialize_workgroup_memory`): Vulkan without that extension gets a
    // loop from naga that MoltenVK, under the Android emulator on a Mac, cannot turn into Metal, and the game closes as it opens.
    if me < 65u { atomicStore(&steps[me], 0u); }
    if me == 0u { atomicStore(&all, 0u); }
    workgroupBarrier();
    for (var i = me; i < SQUARES.x * SQUARES.y; i += 128u) {
        let square = vec2(i % SQUARES.x, i / SQUARES.x);
        // What is in the middle counts more, as in a camera.
        let d = (vec2<f32>(square) + 0.5) / vec2<f32>(SQUARES) - 0.5;
        let weight = u32(mix(256.0, 77.0, saturate(dot(d, d) * 4.0)));
        // A square counts for the two steps that its light is between, so that nothing jumps when it goes from one to the other.
        let at = saturate((light(square) - DARKEST) / (BRIGHTEST - DARKEST)) * 63.0;
        let next = u32(f32(weight) * fract(at));
        atomicAdd(&steps[u32(at)], weight - next);
        atomicAdd(&steps[u32(at) + 1u], next);
        atomicAdd(&all, weight);
    }
    workgroupBarrier();
    if me != 0u { return; }
    // Without the darkest 40% and the brightest 5%: a black sky and a lamp do not decide for the rest.
    let count = f32(atomicLoad(&all));
    var skip = count * 0.4;
    var left = count * 0.55;
    var sum = 0.0;
    for (var i = 0u; i < 64u; i++) {
        let here = f32(atomicLoad(&steps[i]));
        let dark = min(here, skip);
        skip -= dark;
        let taken = min(here - dark, left);
        left -= taken;
        sum += taken * f32(i);
    }
    let seen = DARKEST + sum / (count * 0.55) / 63.0 * (BRIGHTEST - DARKEST);
    let goal = eyes.aim.w + clamp((eyes.aim.z - seen) * eyes.aim.x, -eyes.aim.y, eyes.aim.y);
    // A change that the camera asked for is there at once; the light of the place, little by little.
    let before = clamp(exposure, -32.0, 32.0) + eyes.way.x;
    exposure = select(goal, goal + (before - goal) * select(eyes.way.z, eyes.way.y, goal < before), eyes.way.w > 0.5);
}
