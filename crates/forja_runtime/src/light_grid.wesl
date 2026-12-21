// The light grid of a baked scene (core/lightmap.rs, `Grid`). It goes to the card as Bevy's light volume, and is read here: the 6
// sides of each point one above the other, as the square root of the part of the brightest one, and how much is seen from there
// of the baked sun, of the sky and of the baked lamps. Bevy's shaders call these functions (shader_fix.rs).
import bevy_pbr::render::mesh_view_bindings::{
    irradiance_volumes, irradiance_volume, irradiance_volume_sampler, light_probes, clustered_lights,
};
import bevy_pbr::render::mesh_view_types::POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE;
import bevy_pbr::render::pbr_lighting::getDistanceAttenuation;

/// What gets to a place. Off the grid `weight` is 0 and everything is seen.
struct Place { light: vec3<f32>, weight: f32, sun: f32, sky: f32, lamps: f32 }
fn nowhere() -> Place { return Place(vec3(0.0), 0.0, 1.0, 1.0, 1.0); }

/// The light that a white surface facing `normal` gives back here, and what is seen.
fn place(position: vec3<f32>, normal: vec3<f32>) -> Place { return toward(position, normal, normal); }

/// The light that comes to a surface here from the side that `side` faces, and what is seen. The surface faces `normal`.
fn toward(position: vec3<f32>, normal: vec3<f32>, side: vec3<f32>) -> Place {
    let volume = &light_probes.irradiance_volumes[0];
    @if(MULTIPLE_LIGHT_PROBES_IN_ARRAY)
    let image = irradiance_volumes[(*volume).cubemap_index];
    @else
    let image = irradiance_volume;
    let size = vec3<f32>(textureDimensions(image));
    let points = size / vec3(1.0, 6.0, 1.0);
    let at = (vec4(position, 1.0) * (*volume).light_from_world_transposed + 0.5) * points;
    // It ends little by little, in the last two points.
    let edge = min(at, points - at);
    let weight = saturate(min(edge.x, min(edge.y, edge.z)) * 0.5);
    if weight <= 0.0 { return nowhere(); }
    // Half a point away from the surface, so that what is behind it counts little: a wall halfway between two points shows none
    // of the points inside it. Half a point from the ends, not to read the side next to it.
    let c = clamp(at + normal * 0.5, vec3(0.5), points - 0.5);
    let y = ((vec3(0.0, 2.0, 4.0) + select(vec3(0.0), vec3(1.0), side < vec3(0.0))) * points.y + c.y) / size.y;
    let sun = textureSampleLevel(image, irradiance_volume_sampler, vec3(c.x / size.x, y.x, c.z / size.z), 0.0);
    let sky = textureSampleLevel(image, irradiance_volume_sampler, vec3(c.x / size.x, y.y, c.z / size.z), 0.0);
    let lamps = textureSampleLevel(image, irradiance_volume_sampler, vec3(c.x / size.x, y.z, c.z / size.z), 0.0);
    let part = side * side;
    let light = sun.rgb * sun.rgb * part.x + sky.rgb * sky.rgb * part.y + lamps.rgb * lamps.rgb * part.z;
    return Place(light * (*volume).intensity, weight, sun.a, sky.a, lamps.a);
}

/// What a mirror shows: the open sky, or the light of the place where the sky is not seen. The place is off the surface along its
/// `normal`, not along the mirror: a mirror that looks along a ceiling does not see what is inside it.
fn reflection(open: vec3<f32>, position: vec3<f32>, normal: vec3<f32>, direction: vec3<f32>) -> vec3<f32> {
    let here = toward(position, normal, normalize(direction));
    return mix(open, mix(here.light, open, here.sky), here.weight);
}

/// The light that a lamp gives to a white surface here, when nothing is in front of it (Bevy's point_light and spot_light).
fn lamp(id: u32, spot: bool, position: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    let light = &clustered_lights.data[id];
    let way = (*light).position_radius.xyz - position;
    let to = normalize(way);
    var k = getDistanceAttenuation(dot(way, way), (*light).color_inverse_square_range.w) * max(dot(normal, to), 0.0) / 3.14159265;
    if spot {
        var aim = vec3((*light).light_custom_data.x, 0.0, (*light).light_custom_data.y);
        aim.y = sqrt(max(0.0, 1.0 - aim.x * aim.x - aim.z * aim.z));
        if ((*light).flags & POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE) != 0u { aim.y = -aim.y; }
        let cone = saturate(dot(-aim, to) * (*light).light_custom_data.z + (*light).light_custom_data.w);
        k *= cone * cone;
    }
    return (*light).color_inverse_square_range.rgb * k;
}

/// How much of one light there can be in the baked image here: in its baked shade, its shine goes away too, and what moves holds
/// none of it. The light around is also in the image, so less than 2/7 of this one is all shade: whoever is there leaves no mark on
/// the floor, even where the grid, coarser than the image, sees a part of the light.
fn lit(image: vec3<f32>, one: vec3<f32>) -> f32 {
    return saturate(1.4 * (max(image.r, max(image.g, image.b)) + 0.001) / (max(one.r, max(one.g, one.b)) + 0.001) - 0.4);
}

/// The baked image without the light of the sun and of the lamps that something moving holds: only the part that is seen from here,
/// so nobody throws the shadow of a sun that does not get in. Never darker than the place without any direct light: at the edge of a
/// baked shadow the image only has a part of it.
fn without(image: vec3<f32>, sun: vec3<f32>, lamps: vec3<f32>, position: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    if all(sun + lamps <= vec3(0.0)) { return image; }
    let here = place(position, normal);
    let held = sun * mix(1.0, here.sun, here.weight) + lamps * mix(1.0, here.lamps, here.weight);
    return max(image - held, min(image, here.light));
}
