/// Forja: the shadow of a thing that is too thin, or too close, for the light's shadow picture. It walks `length` meters from
/// the point to the light, over the depth of the picture, and looks for something in the way.
/// - What counts is above the plane of the point's own triangle (`contact_slope`), so a surface never shades itself.
/// - Only the front of things is in the picture, and each one counts as `thickness` deep: the shade fades there, and at the end of the
///   way. The depth is straight into the surface (`contact_inside`), or the side of a thin thing, seen at a low angle, gave stripes.
@if(CONTACT_SHADOWS && DEPTH_PREPASS)
var<private> contact_slope: vec2<f32>;

/// How deep a point of the way is in what the picture shows at `at`, where the depth is `seen`: x = along the look, y = straight into
/// the surface, in meters. Below 0 = not behind it. `over` = how far in front of the point the middle of that pixel is.
@if(CONTACT_SHADOWS && DEPTH_PREPASS)
fn contact_inside(at: vec2<f32>, middle: vec2<f32>, ndc: vec3<f32>, seen: f32, over: f32) -> vec2<f32> {
    let here = vec2<i32>(at);
    let last = vec2<i32>(textureDimensions(view_bindings::depth_prepass_texture)) - 1;
    let left = seen - textureLoad(view_bindings::depth_prepass_texture, max(here - vec2(1, 0), vec2(0)), 0);
    let right = textureLoad(view_bindings::depth_prepass_texture, min(here + vec2(1, 0), last), 0) - seen;
    let above = seen - textureLoad(view_bindings::depth_prepass_texture, max(here - vec2(0, 1), vec2(0)), 0);
    let below = textureLoad(view_bindings::depth_prepass_texture, min(here + vec2(0, 1), last), 0) - seen;
    // How its depth changes from one pixel to the next: the neighbor that changes less is the same surface.
    let slope = vec2(select(right, left, abs(left) < abs(right)), select(below, above, abs(above) < abs(below)));
    // At the place of the point, and not in the middle of the pixel.
    let front = ndc.z + over + dot(slope - contact_slope, at - floor(at) - middle);
    let along = view_transformations::depth_ndc_to_view_z(front) - view_transformations::depth_ndc_to_view_z(ndc.z);
    // The plane of the surface, with the camera at 0 and the point 1 m away.
    let clip = view_bindings::view.clip_from_view;
    let flat = clip[3][3] == 1.0;
    let lens = vec2(clip[0][0], clip[1][1]);
    let turn = slope / select(front, abs(clip[2][2]), flat) * vec2(0.5, -0.5) * view_bindings::view.viewport.zw * lens;
    let ahead = select(1.0 - dot(turn, ndc.xy / lens), 1.0, flat);
    return vec2(along, along / length(vec3(turn, ahead)));
}

@if(CONTACT_SHADOWS && DEPTH_PREPASS)
fn calculate_contact_shadow(
    world_position: vec3<f32>,
    frag_coord: vec2<f32>,
    light_dir: vec3<f32>,
    contact_shadow_steps: u32,
) -> f32 {
    let port = view_bindings::view.viewport;
    let start = view_bindings::view.clip_from_world * vec4(world_position, 1.0);
    var way = view_bindings::view.clip_from_world * vec4(light_dir * view_bindings::contact_shadows_settings.length, 0.0);
    // Never past the camera.
    way *= min(1.0, 0.5 * start.w / max(-way.w, 0.0001));
    let end = start + way;
    let own = start.z / start.w;
    // Less than a pixel long: there is nothing to see.
    let pixels = length((end.xy / end.w - start.xy / start.w) * 0.5 * port.zw);
    if pixels < 1.0 {
        return 1.0;
    }
    let steps = min(contact_shadow_steps, u32(pixels) + 2u);
    // The grain moves (an odd number of steps) only when the camera smooths over time, or it would blink.
    let grain = utils::interleaved_gradient_noise(frag_coord, select(0u, view_bindings::globals.frame_count, (contact_shadow_steps & 1u) == 1u));
    // Where the card measures the depth of a pixel: the first of its 4 places, or the middle.
    @if(MULTISAMPLED)
    let middle = vec2(0.375, 0.125);
    @else
    let middle = vec2(0.5);
    // In front of the plane is more than 0.1 mm for each meter to the camera. An orthographic picture has the same depth in each
    // meter: there it is a twentieth of a pixel.
    let clip = view_bindings::view.clip_from_view;
    let flat = select(0.0, 0.1 / (clip[1][1] * port.w) * abs(clip[2][2]), clip[3][3] == 1.0);
    var shade = 0.0;
    for (var i = 0u; i < steps; i += 1u) {
        let t = (f32(i) + grain) / f32(steps);
        let point = start + way * t;
        let ndc = point.xyz / point.w;
        let at = port.xy + (ndc.xy * vec2(0.5, -0.5) + 0.5) * port.zw;
        if any(at < port.xy) || any(at >= port.xy + port.zw) {
            break;
        }
        let seen = textureLoad(view_bindings::depth_prepass_texture, vec2<i32>(at), 0);
        // Both compared with the plane of this triangle there: how far in front of it they are.
        let thing = seen - own - dot(contact_slope, floor(at) + middle - frag_coord);
        let ray = ndc.z - own - dot(contact_slope, at - frag_coord);
        let over = thing - max(ray, 0.0);
        // And more than the card rounds a depth, which the slope repeats in each pixel of the way.
        let off = abs(at - frag_coord);
        if over <= select(0.0001 * ndc.z, flat, flat > 0.0) + 0.00000012 * own * (off.x + off.y) {
            continue;
        }
        let deep = view_transformations::depth_ndc_to_view_z(ndc.z + over) - view_transformations::depth_ndc_to_view_z(ndc.z);
        var part = deep / view_bindings::contact_shadows_settings.thickness;
        if part > 0.5 {
            let inside = contact_inside(at, middle, ndc, seen, over);
            if inside.x <= 0.0 {
                continue;
            }
            part = max(inside.y / view_bindings::contact_shadows_settings.thickness, inside.x / view_bindings::contact_shadows_settings.length);
        }
        let solid = 1.0 - smoothstep(0.5, 1.0, part);
        shade = max(shade, solid * (1.0 - smoothstep(0.7, 1.0, t)));
        if shade > 0.99 {
            break;
        }
    }
    return 1.0 - shade * smoothstep(1.0, 3.0, pixels);
}
