//! Small changes to Bevy's own shaders. When the file loads, its text gets the change, so every material that uses it
//! follows (plain, terrain, project shader). If a new Bevy changes the file and the text no longer matches, nothing
//! breaks: only that change is left out, whole, and the log says what is lost.
use bevy::{prelude::*, shader::{Shader, Source}};

/// `parts`: what leaves and what comes in, at each place of the file.
struct Fix { file: &'static str, parts: &'static [(&'static str, &'static str)], lost: &'static str }

const FIXES: [Fix; 4] = [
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
];

pub fn plugin(app: &mut App) { app.add_systems(Update, apply); }

fn apply(mut done: Local<[bool; FIXES.len()]>, server: Res<AssetServer>, mut shaders: ResMut<Assets<Shader>>) {
    for (f, done) in FIXES.iter().zip(done.iter_mut()).filter(|(_, d)| !**d) {
        let Some(h) = server.get_handle::<Shader>(f.file) else { *done = true; continue };
        if !shaders.contains(&h) { continue; }
        *done = true;
        let Some(text) = shaders.get(&h).and_then(|s| if let Source::Wesl(t) = &s.source { Some(t.to_string()) } else { None }) else { continue };
        let Some(new) = f.on(&text) else { warn!("{} changed in this Bevy: {}", f.file, f.lost); continue };
        if let Some(mut s) = shaders.get_mut(&h) { s.source = Source::Wesl(new.into()); }
    }
}
impl Fix {
    /// The text with the change, or None when one of the places is not there (or the change is already in).
    fn on(&self, text: &str) -> Option<String> {
        if self.done(text) { return None; }
        self.parts.iter().try_fold(text.to_string(), |t, (old, new)| (t.matches(old).count() == 1).then(|| t.replace(old, new)))
    }
    fn done(&self, text: &str) -> bool { self.parts.iter().all(|(_, new)| text.contains(new)) }
}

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
            let file = |side: fn(&(&'static str, &'static str)) -> &'static str| format!("before\n{}\nafter", f.parts.iter().map(side).collect::<Vec<_>>().join("\nbetween\n"));
            let new = f.on(&file(|p| p.0)).unwrap();
            assert_eq!(new, file(|p| p.1));
            assert!(f.on(&new).is_none() && f.on("another file").is_none(), "{}", f.file);
            // One place is gone: the whole change stays out.
            assert!(f.on(&file(|p| p.0).replacen(f.parts.last().unwrap().0, "", 1)).is_none(), "{}", f.file);
        }
    }
}
