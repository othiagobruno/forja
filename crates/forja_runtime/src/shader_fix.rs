//! Small changes to Bevy's own shaders. When the file loads, its text gets the change, so every material that uses it
//! follows (plain, terrain, project shader). If a new Bevy changes the file and the text no longer matches, nothing
//! breaks: only that change is left out, whole, and the log says what is lost.
use bevy::{prelude::*, shader::{Shader, Source}};

/// `parts`: what leaves and what comes in, at each place of the file. `@@` in what comes in = what was there.
struct Fix { file: &'static str, parts: &'static [(&'static str, &'static str)], lost: &'static str }

const FIXES: [Fix; 7] = [
    // Bevy 0.20: in the depth only pass (DepthPrepass, high quality) the shader of a masked material does not mix the
    // light versions of a model (lod.rs). Both depths stay whole and the switch opens holes to the background. The mix
    // goes in, the same as in the pass with normals.
    Fix {
        file: "embedded://bevy_pbr/render/pbr_prepass.wesl",
        parts: &[(
            "fn fragment(in: prepass_io::VertexOutput) {\n    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);",
            "fn fragment(in: prepass_io::VertexOutput) {\n@if(!MESHLET_MESH_MATERIAL_PASS && VISIBILITY_RANGE_DITHER)\n    pbr_functions::visibility_range_dither(in.position, in.visibility_range_dither);\n    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);",
        )],
        lost: "switching between the light versions of a model may open holes on high quality",
    },
    // The sun's shadow ended in a hard line at the end of the last cascade, and the line walked with the camera. Now the
    // last stretch (the same 20% the cascades use to blend into each other) fades to no shadow.
    Fix {
        file: "embedded://bevy_pbr/render/shadows.wesl",
        parts: &[(
            "(-view_z - next_near_bound) / (this_far_bound - next_near_bound));\n        }\n    }\n    return shadow;",
            "(-view_z - next_near_bound) / (this_far_bound - next_near_bound));\n        }\n    } else {\n        let end = (*light).cascades[cascade_index].far_bound;\n        shadow = mix(shadow, 1.0, smoothstep((1.0 - (*light).cascades_overlap_proportion) * end, end, -view_z));\n    }\n    return shadow;",
        )],
        lost: "the sun's shadow ends in a hard line instead of fading out",
    },
    // MSAA smooths the edges of the mesh, and a cut by the image (leaf, fence: `blend: "cutout"`, MASK in a .glb) stayed in
    // steps. The pixel just outside the cut now keeps part of its 4 samples (other ones in each pixel, so two leaves do not
    // hide the same part). The inside stays whole: it is where the depth pass has the object. SIXTEEN_BYTE_ALIGNMENT is the
    // Web (WebGL2), where a shader cannot pick the samples.
    Fix {
        file: "embedded://bevy_pbr/render/pbr.wesl",
        parts: &[
            ("    forward_io::{VertexOutput, FragmentOutput},\n", "    forward_io::VertexOutput,\n"),
            (
                "@fragment\nfn fragment(\n",
                "@if(!PREPASS_PIPELINE)\nstruct FragmentOutput {\n    @location(0) color: vec4<f32>,\n    @if(MAY_DISCARD && MULTISAMPLED && !SIXTEEN_BYTE_ALIGNMENT)\n    @builtin(sample_mask) samples: u32,\n}\n\n@fragment\nfn fragment(\n",
            ),
            (
                "    // alpha discard\n",
                "@if(!PREPASS_PIPELINE && MAY_DISCARD && MULTISAMPLED && !SIXTEEN_BYTE_ALIGNMENT)\n    var samples = 15u;\n@if(!PREPASS_PIPELINE && MAY_DISCARD && MULTISAMPLED && !SIXTEEN_BYTE_ALIGNMENT) {\n    let alpha = pbr_input.material.base_color.a;\n    let cut = pbr_input.material.alpha_cutoff;\n    let part = u32(round(clamp((alpha - cut) / clamp(fwidth(alpha), 0.0001, 0.5) + 1.0, 0.0, 1.0) * 4.0));\n    if cut > 0.0 && part > 0u {\n        samples = ((((1u << part) - 1u) * 17u) >> ((u32(in.position.x) + 2u * u32(in.position.y)) & 3u)) & 15u;\n        pbr_input.material.base_color.a = max(alpha, cut);\n    }\n}\n    // alpha discard\n",
            ),
            ("        return out;\n}", "@if(!PREPASS_PIPELINE && MAY_DISCARD && MULTISAMPLED && !SIXTEEN_BYTE_ALIGNMENT)\n        out.samples = samples;\n        return out;\n}"),
        ],
        lost: "the edges of images cut out on high quality (leaf, fence) are in steps",
    },
    // Bevy 0.20: a graphics card without lists of textures (many phones) reads only the camera's sky, and there a yes or
    // no of objects with baked light was read as a number. The shader did not compile and the object disappeared.
    Fix {
        file: "embedded://bevy_pbr/light_probe/environment_map.wesl",
        parts: &[(
            "enable_diffuse = enable_diffuse &&\n        light_probes.view_environment_map_affects_lightmapped_mesh_diffuse;",
            "enable_diffuse = enable_diffuse &&\n        light_probes.view_environment_map_affects_lightmapped_mesh_diffuse != 0u;",
        )],
        lost: "objects with baked light disappear on phones whose graphics card has no lists of textures",
    },
    // The light grid of a baked scene (core/lightmap.rs, `Grid`; how it is read is in light_grid.wesl). What has no baked image gets
    // the light of its place instead of the sky's, and the baked sun and lamps only as far as they are seen from there. What has
    // one gets the shadow of what moves, and where the baked image is in the shade the shine of the light goes away too.
    Fix {
        file: "embedded://bevy_pbr/render/pbr_functions.wesl",
        parts: &[
            (
                "@if(IRRADIANCE_VOLUME) import package::light_probe::irradiance_volume;\n",
                "@if(IRRADIANCE_VOLUME) import forja_runtime::light_grid;\n",
            ),
            (
                "    // Point lights (direct)\n",
                r"    @if(IRRADIANCE_VOLUME && !LIGHTMAP)
    let forja = light_grid::place(in.world_position.xyz, in.N);
    @if(IRRADIANCE_VOLUME && !LIGHTMAP)
    let forja_open = 1.0 - forja.weight;
    @else
    let forja_open = 1.0;
    @if(IRRADIANCE_VOLUME && LIGHTMAP)
    var forja_held_sun = vec3<f32>(0.0);
    @if(IRRADIANCE_VOLUME && LIGHTMAP)
    var forja_held_lamps = vec3<f32>(0.0);
    // On a rough surface the shine of a light hardly shows: it does without this reading.
    @if(IRRADIANCE_VOLUME && LIGHTMAP)
    var forja = light_grid::nowhere();
    @if(IRRADIANCE_VOLUME && LIGHTMAP)
    if perceptual_roughness < 0.6 || metallic > 0.5 || in.material.clearcoat > 0.0 { forja = light_grid::place(in.world_position.xyz, in.world_normal); }

@@",
            ),
            (
                "        let light_contrib = lighting::point_light(light_id, &lighting_input, enable_diffuse, true);\n",
                r"        @if(IRRADIANCE_VOLUME)
        let forja_baked = (view_bindings::clustered_lights.data[light_id].flags & mesh_view_types::POINT_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT) == 0u;
        @if(IRRADIANCE_VOLUME && !LIGHTMAP)
        if forja_baked { shadow *= mix(1.0, forja.lamps, forja.weight); }
        @if(IRRADIANCE_VOLUME && LIGHTMAP)
        if forja_baked {
            let one = light_grid::lamp(light_id, false, in.world_position.xyz, in.world_normal);
            let has = light_grid::lit(in.lightmap_light, one);
            forja_held_lamps += one * (1.0 - shadow) * has;
            shadow *= has * mix(1.0, forja.lamps, forja.weight);
        }
@@",
            ),
            (
                "        let light_contrib = lighting::spot_light(light_id, &lighting_input, enable_diffuse);\n",
                r"        @if(IRRADIANCE_VOLUME)
        let forja_baked = (view_bindings::clustered_lights.data[light_id].flags & mesh_view_types::POINT_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT) == 0u;
        @if(IRRADIANCE_VOLUME && !LIGHTMAP)
        if forja_baked { shadow *= mix(1.0, forja.lamps, forja.weight); }
        @if(IRRADIANCE_VOLUME && LIGHTMAP)
        if forja_baked {
            let one = light_grid::lamp(light_id, true, in.world_position.xyz, in.world_normal);
            let has = light_grid::lit(in.lightmap_light, one);
            forja_held_lamps += one * (1.0 - shadow) * has;
            shadow *= has * mix(1.0, forja.lamps, forja.weight);
        }
@@",
            ),
            (
                "        var light_contrib = lighting::directional_light(i, &lighting_input, enable_diffuse);\n",
                r"        @if(IRRADIANCE_VOLUME)
        let forja_baked = ((*light).flags & mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_AFFECTS_LIGHTMAPPED_MESH_DIFFUSE_BIT) == 0u;
        @if(IRRADIANCE_VOLUME && !LIGHTMAP)
        if forja_baked { shadow *= mix(1.0, forja.sun, forja.weight); }
        @if(IRRADIANCE_VOLUME && LIGHTMAP)
        if forja_baked {
            let one = (*light).color.rgb * max(dot(in.world_normal, (*light).direction_to_light), 0.0) / 3.14159265;
            let has = light_grid::lit(in.lightmap_light, one);
            forja_held_sun += one * (1.0 - shadow) * has;
            shadow *= has * mix(1.0, forja.sun, forja.weight);
        }
@@",
            ),
            (
                "    indirect_light += in.lightmap_light * diffuse_color;\n",
                r"    @if(IRRADIANCE_VOLUME)
    indirect_light += light_grid::without(in.lightmap_light, forja_held_sun, forja_held_lamps, in.world_position.xyz, in.world_normal) * diffuse_color;
    @else
@@",
            ),
            (
                r"        let irradiance_volume_light = irradiance_volume::irradiance_volume_light(
            in.world_position.xyz,
            in.N,
            &clusterable_object_index_ranges,
        );
        indirect_light += irradiance_volume_light * diffuse_color * diffuse_occlusion;
        found_diffuse_indirect = true;
",
                r"        @if(!LIGHTMAP)
        indirect_light += forja.light * forja.weight * diffuse_color * diffuse_occlusion;
        @if(!LIGHTMAP)
        found_diffuse_indirect = forja.weight >= 1.0;
",
            ),
            (
                "    indirect_light += environment_light.diffuse * diffuse_occlusion;\n",
                "    indirect_light += environment_light.diffuse * diffuse_occlusion * forja_open;\n",
            ),
            (
                r"diffuse_color, F0, perceptual_roughness, diffuse_occlusion);
    }
",
                r"diffuse_color, F0, perceptual_roughness, diffuse_occlusion) * forja_open;
    }
    // Without a map to reflect (low quality), what shines shows the light of the place. The map of the sky does not have the ambient
    // light of the scene: that one keeps its shine as far as the sky is seen.
    @if(IRRADIANCE_VOLUME && !LIGHTMAP && !ENVIRONMENT_MAP)
    let forja_around = forja.light;
    @if(IRRADIANCE_VOLUME && !LIGHTMAP && ENVIRONMENT_MAP)
    let forja_around = view_bindings::lights.ambient_color.rgb * forja.sky;
    @if(IRRADIANCE_VOLUME && !LIGHTMAP)
    indirect_light += (F0 * F_ab.x + F_ab.y) * saturate(dot(F0, vec3(16.5))) * forja_around * forja.weight * diffuse_occlusion;
",
            ),
        ],
        lost: "what moves in a scene with baked light does not get the light and the shade of its place, nor throws a shadow there",
    },
    // What shines reflects the light of the place where the sky is not seen. The sky is the map of the camera, when it says that it
    // lights baked objects too: that never happens, and it tells the sky from the reflection of a place (probe.rs, `camera_fallback`).
    Fix {
        file: "embedded://bevy_pbr/light_probe/environment_map.wesl",
        parts: &[
            (
                "import bevy_render::maths::quat_rotate;\n",
                "@@@if(IRRADIANCE_VOLUME) import forja_runtime::light_grid;\n",
            ),
            (
                "    var total_weight = 0.0;\n",
                "@@    var forja_sky = false;\n",
            ),
            (
                "            query_result.weight = 1.0 - total_weight;\n",
                "@@            forja_sky = light_probes.view_environment_map_affects_lightmapped_mesh_diffuse != 0u;\n",
            ),
            (
                r"        radiances.radiance +=
            textureSampleLevel(
                bindings::specular_environment_maps[query_result.texture_index],
                bindings::environment_map_sampler,
                radiance_sample_dir,
                radiance_level).rgb * query_result.intensity * query_result.weight;
",
                r"        var forja_seen = textureSampleLevel(
            bindings::specular_environment_maps[query_result.texture_index],
            bindings::environment_map_sampler,
            radiance_sample_dir,
            radiance_level).rgb * query_result.intensity;
        @if(IRRADIANCE_VOLUME)
        if forja_sky { forja_seen = light_grid::reflection(forja_seen, world_position, N, radiance_sample_direction(N, R, roughness)); }
        radiances.radiance += forja_seen * query_result.weight;
",
            ),
            (
                r"        radiance_level).rgb * intensity;

",
                r"@@    @if(IRRADIANCE_VOLUME)
    if light_probes.view_environment_map_affects_lightmapped_mesh_diffuse != 0u {
        radiances.radiance = light_grid::reflection(radiances.radiance, world_position, N, radiance_sample_direction(N, R, roughness));
    }

",
            ),
        ],
        lost: "metal reflects the sky inside closed places with baked light",
    },
    // The walk of the contact shadows (contact_shadows.rs): ours takes the place of the one of Bevy, which stays in the
    // file without a use. `contact_slope` is taken outside of the loops over the lights, where a pixel can still be
    // compared with its neighbors.
    Fix {
        file: "embedded://bevy_pbr/render/pbr_functions.wesl",
        parts: &[
            (
                "@if(CONTACT_SHADOWS && DEPTH_PREPASS)\nfn calculate_contact_shadow(\n",
                concat!(include_str!("contact_shadows.wesl"), "\n@if(CONTACT_SHADOWS && DEPTH_PREPASS)\nfn contact_shadow_of_bevy(\n"),
            ),
            (
                "    let contact_shadow_enabled = contact_shadow_steps > 0u;\n",
                "    let contact_shadow_enabled = contact_shadow_steps > 0u;\n    // How much the depth of this triangle changes from one pixel to the next.\n    @if(CONTACT_SHADOWS && DEPTH_PREPASS)\n    contact_slope = vec2(dpdx(in.frag_coord.z), dpdy(in.frag_coord.z));\n",
            ),
        ],
        lost: "the contact shadows blink without `antialias: \"taa\"` and are wrong in an orthographic camera",
    },
];

pub fn plugin(app: &mut App) { app.add_systems(Update, apply); }

fn apply(mut done: Local<[bool; FIXES.len()]>, server: Res<AssetServer>, mut shaders: ResMut<Assets<Shader>>) {
    for (f, done) in FIXES.iter().zip(done.iter_mut()).filter(|(_, d)| !**d) {
        let Some(h) = server.get_handle::<Shader>(f.file) else { *done = true; continue };
        if !shaders.contains(&h) { continue; }
        *done = true;
        let Some(text) = shaders.get(&h).and_then(|s| if let Source::Wesl(t) = &s.source { Some(t.to_string()) } else { None }) else { continue };
        let Some(new) = f.on(&text) else { warn!("{} changed in this Bevy: {}", f.file, f.lost); continue };
        if let Some(mut s) = shaders.get_mut(&h) {
            // The change may read another file: Bevy finds out which ones a shader reads when it is made.
            let fresh = Shader::from_wesl(new, s.path.clone());
            (s.source, s.imports) = (fresh.source, fresh.imports);
        }
    }
}
impl Fix {
    /// The text with the change, or None when one of the places is not there (or the change is already in).
    fn on(&self, text: &str) -> Option<String> {
        if self.done(text) { return None; }
        self.parts.iter().try_fold(text.to_string(), |t, part| (t.matches(part.0).count() == 1).then(|| t.replace(part.0, &whole(part))))
    }
    fn done(&self, text: &str) -> bool { self.parts.iter().all(|part| text.contains(&whole(part))) }
}

/// What comes in at a place, with what was there.
fn whole((old, new): &(&str, &str)) -> String { new.replace("@@", old) }

/// Files whose change is not in place, for the test that runs with the real files of the Bevy in use.
pub fn missing(world: &World) -> Vec<&'static str> {
    let (server, shaders) = (world.resource::<AssetServer>(), world.resource::<Assets<Shader>>());
    let text = |f: &Fix| server.get_handle::<Shader>(f.file).and_then(|h| match &shaders.get(&h)?.source { Source::Wesl(t) => Some(t.to_string()), _ => None });
    FIXES.iter().filter(|f| !text(f).is_some_and(|t| f.done(&t))).map(|f| f.file).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_change_goes_in_once() {
        for f in &FIXES {
            let file = |side: fn(&(&'static str, &'static str)) -> String| format!("before\n{}\nafter", f.parts.iter().map(side).collect::<Vec<_>>().join("\nbetween\n"));
            let old = file(|p| p.0.into());
            let new = f.on(&old).unwrap();
            assert_eq!(new, file(whole));
            assert!(f.on(&new).is_none() && f.on("another file").is_none(), "{}", f.file);
            // One place is gone: the whole change stays out.
            assert!(f.on(&old.replacen(f.parts.last().unwrap().0, "", 1)).is_none(), "{}", f.file);
        }
    }
}
