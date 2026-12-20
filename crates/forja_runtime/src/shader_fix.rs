//! Small changes to Bevy's own shaders. When the file loads, its text gets the change, so every material that uses it
//! follows (plain, terrain, project shader). If a new Bevy changes the file and the text no longer matches, nothing
//! breaks: only that change is left out, and the log says what is lost.
use bevy::{prelude::*, shader::{Shader, Source}};

struct Fix { file: &'static str, old: &'static str, new: &'static str, lost: &'static str }

const FIXES: [Fix; 2] = [
    // Bevy 0.20: in the depth only pass (DepthPrepass, high quality) the shader of a masked material does not mix the
    // light versions of a model (lod.rs). Both depths stay whole and the switch opens holes to the background. The mix
    // goes in, the same as in the pass with normals.
    Fix {
        file: "embedded://bevy_pbr/render/pbr_prepass.wesl",
        old: "fn fragment(in: prepass_io::VertexOutput) {\n    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);",
        new: "fn fragment(in: prepass_io::VertexOutput) {\n@if(!MESHLET_MESH_MATERIAL_PASS && VISIBILITY_RANGE_DITHER)\n    pbr_functions::visibility_range_dither(in.position, in.visibility_range_dither);\n    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);",
        lost: "switching between the light versions of a model may open holes on high quality",
    },
    // The sun's shadow ended in a hard line at the end of the last cascade, and the line walked with the camera. Now the
    // last stretch (the same 20% the cascades use to blend into each other) fades to no shadow.
    Fix {
        file: "embedded://bevy_pbr/render/shadows.wesl",
        old: "(-view_z - next_near_bound) / (this_far_bound - next_near_bound));\n        }\n    }\n    return shadow;",
        new: "(-view_z - next_near_bound) / (this_far_bound - next_near_bound));\n        }\n    } else {\n        let end = (*light).cascades[cascade_index].far_bound;\n        shadow = mix(shadow, 1.0, smoothstep((1.0 - (*light).cascades_overlap_proportion) * end, end, -view_z));\n    }\n    return shadow;",
        lost: "the sun's shadow ends in a hard line instead of fading out",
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
    /// The text with the change, or None when the place is not there (or the change is already in).
    fn on(&self, text: &str) -> Option<String> { (text.matches(self.old).count() == 1).then(|| text.replace(self.old, self.new)) }
}

/// Files whose change is not in place, for the test that runs with the real files of the Bevy in use.
pub fn missing(world: &World) -> Vec<&'static str> {
    let (server, shaders) = (world.resource::<AssetServer>(), world.resource::<Assets<Shader>>());
    let text = |f: &Fix| server.get_handle::<Shader>(f.file).and_then(|h| match &shaders.get(&h)?.source { Source::Wesl(t) => Some(t.to_string()), _ => None });
    FIXES.iter().filter(|f| !text(f).is_some_and(|t| t.contains(f.new))).map(|f| f.file).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_change_goes_in_once() {
        for f in &FIXES {
            let text = format!("before\n{}\nafter", f.old);
            let new = f.on(&text).unwrap();
            assert_eq!(new, format!("before\n{}\nafter", f.new));
            assert!(f.on(&new).is_none() && f.on("another file").is_none(), "{}", f.file);
        }
    }
}
