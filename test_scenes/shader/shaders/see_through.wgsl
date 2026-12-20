// See through: the surface opens around a point, in a radius around the line between the camera and "center".
// A script sends the point on every frame: set_shader_param("wall", "center", position("player")).
// For leaves or a wall between the camera and the character.
// @param color color = #6f8f5a Color of the surface
// @param center vec3 = 0 0 0 Point in the world that stays in view
// @param radius float = 1.5 0..10 Radius of the opening, in meters
// @param edge float = 0.5 0..3 Width of the soft edge, in meters
// @param keep float = 0.15 0..1 How much of the surface stays in the middle of the opening (0 = none)
// @blend

fn surface(s: Surface, p: Params) -> vec4<f32> {
    let a = p.center - s.camera;
    let b = s.position - s.camera;
    // Point of the line camera -> center closest to this piece; it only opens what is in front of the center.
    let t = clamp(dot(b, a) / max(dot(a, a), 0.0001), 0.0, 1.0);
    let d = length(b - a * t);
    let in_front = step(dot(b, a), dot(a, a));
    let open = (1.0 - smoothstep(max(p.radius - p.edge, 0.0), p.radius + 0.001, d)) * in_front;
    return vec4(forja_light(s, p.color.rgb, 0.2), mix(1.0, p.keep, open));
}
