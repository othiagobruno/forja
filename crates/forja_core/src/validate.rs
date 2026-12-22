//! Verifica uma cena e explica cada problema com o conserto, para a IA corrigir sozinha.
use crate::*;
use std::{collections::{HashMap, HashSet}, path::Path, sync::{Arc, Mutex}};

#[derive(Serialize, Clone, Debug)]
pub struct Issue {
    pub level: &'static str,
    pub code: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub object: String,
    pub message: String,
    pub fix: String,
}

pub fn validate(root: &Path, scene: &Scene) -> Vec<Issue> {
    let mut out = vec![];
    let mut add = |level, code, object: &str, message: String, fix: &str| out.push(Issue { level, code, object: object.into(), message, fix: fix.into() });
    let mut known_materials: Option<Vec<crate::material_lib::Entry>> = None;
    let parents: HashMap<&str, Option<&str>> = scene.objects.iter().map(|o| (o.id.as_str(), o.parent.as_deref())).collect();
    let by_id: HashMap<&str, &GameObject> = scene.objects.iter().rev().map(|o| (o.id.as_str(), o)).collect();
    // Muitos objetos dividem os mesmos arquivos: cada um e conferido uma vez so.
    let (mut exists, mut scripts): (HashMap<&String, bool>, HashMap<&String, Arc<ScriptInfo>>) = Default::default();
    // Files each model needs next to it and that are missing (read once per model).
    let mut model_missing: HashMap<&String, Vec<String>> = HashMap::new();
    // Something that stands still and can hold what is on it.
    let still = |o: &GameObject| o.active && (o.components.tilemap.is_some() || o.components.terrain.is_some() || o.components.collider.as_ref().is_some_and(|k| !k.sensor) && o.components.script.is_none() && o.components.rigidbody.as_ref().is_none_or(|b| b.kind == BodyKind::Static));
    let mut ground = None;
    let mut seen = HashSet::new();
    // Shaders do projeto: cada arquivo e compilado uma vez so.
    let mut shaders: HashMap<String, Result<crate::shader::Header, String>> = HashMap::new();
    // (objeto, chave, onde): `@chave` na cena e `t("chave")` nos scripts.
    let mut keys: Vec<(String, String, String)> = crate::lang::scene_keys(scene).into_iter().map(|(id, k)| (id, k, String::new())).collect();
    for c in [&scene.settings.sky_color, &scene.settings.ambient_color] {
        if parse_color(c).is_none() { add("error", "bad_color", "", format!("invalid color '{c}' in settings"), "use #rrggbb"); }
    }
    let shafts = scene.settings.light_shafts;
    if !(0.0..=1.0).contains(&shafts) {
        add("warning", "light_shafts_value", "", format!("settings.light_shafts {shafts} is outside 0 to 1"), "use 0 to 1: 0 = off, 0.3 = a light haze, 1 = a place full of dust");
    } else if shafts > 0.0 && !scene.objects.iter().any(|o| o.active && o.components.light.as_ref().is_some_and(|l| l.kind == LightKind::Directional && l.shadows)) {
        add("warning", "light_shafts_no_sun", "", "settings.light_shafts does nothing: the scene has no directional light with shadows".into(), "set \"shadows\": true on the directional light");
    }
    for o in &scene.objects {
        let id = o.id.as_str();
        let c = &o.components;
        if !seen.insert(id) { add("error", "duplicate_id", id, "this id is used twice".into(), "use a unique id"); }
        if let Some(p) = &o.parent && !parents.contains_key(p.as_str()) {
            add("error", "missing_parent", id, format!("the parent '{p}' does not exist"), "create the parent or remove parent");
        }
        let (mut cur, mut steps) = (o.parent.as_deref(), 0);
        while let Some(p) = cur {
            steps += 1;
            if p == id || steps > scene.objects.len() { add("error", "parent_cycle", id, "the object is its own parent".into(), "fix parent"); break; }
            cur = parents.get(p).copied().flatten();
        }
        if let Some(name) = c.mesh.as_ref().and_then(|m| m.material.as_deref()) && !known_materials.get_or_insert_with(|| crate::material_lib::list(root)).iter()
            .any(|e| e.name == name) {
            let hint = crate::material_lib::closest(root, name).map(|n| format!("; did you mean '{n}'?")).unwrap_or_default();
            add("warning", "unknown_material", id, format!("material '{name}' does not exist{hint}"), "use a name from material_list (the name alone does not change the mesh values)");
        }
        let files = [c.model.as_ref().map(|m| &m.path), c.sprite.as_ref().map(|m| &m.image), c.tilemap.as_ref().map(|m| &m.image), c.mesh.as_ref().and_then(|m| m.texture.as_ref()),
            c.script.as_ref().map(|m| &m.path), c.audio.as_ref().map(|m| &m.path)];
        let from = c.model.iter().flat_map(|m| m.animation_files());
        for f in files.into_iter().flatten().chain(from).chain(crate::terrain::files(c)).chain(crate::scatter::files(c))
            .chain(c.reflection_probe.iter().flat_map(|p| p.faces.iter())) {
            match ops::inside(root, f) {
                Err(e) => add("error", "bad_path", id, e, "use a path relative to the project"),
                Ok(p) if !*exists.entry(f).or_insert_with(|| p.is_file()) => add("error", "missing_file", id, format!("file '{f}' does not exist"), "create the file or fix the path"),
                Ok(p) if f.ends_with(".glb") || f.ends_with(".gltf") => {
                    let dir = f.rsplit_once('/').map_or("", |(d, _)| d);
                    for m in model_missing.entry(f).or_insert_with(|| crate::glb::missing_files(&p).unwrap_or_default()).iter() {
                        let need = if dir.is_empty() { m.clone() } else { format!("{dir}/{m}") };
                        add("warning", "model_file_missing", id, format!("the model '{f}' needs '{need}', which does not exist (the game opens the model without it)"), "copy that file next to the model, or import the model again so its textures go inside the .glb");
                    }
                }
                Ok(p) if f.ends_with(".rhai") => {
                    let s = scripts.entry(f).or_insert_with(|| script_info(&p));
                    if let Some(e) = &s.error { add("error", "script_syntax", id, format!("{f}: {e}"), "fix the line shown"); continue; }
                    let modules = if s.src.contains("::") { crate::rhai_lex::check_modules(&s.src, &|i| module_source(root, &p, i)) } else { vec![] };
                    for (code, line, col, m) in s.checks.iter().chain(&modules) {
                        let (level, fix) = if *code == "wrong_arity" { ("error", "fix the number of parameters") } else { ("warning", "fix the function name") };
                        add(level, code, id, format!("{f}:{line}:{col}: {m}"), fix);
                    }
                    keys.extend(s.keys.iter().map(|(k, line)| (id.to_string(), k.clone(), format!("{f}:{line}: "))));
                }
                _ => {}
            }
        }
        let colors = [c.mesh.as_ref().map(|m| &m.color), c.sprite.as_ref().map(|m| &m.color), c.light.as_ref().map(|m| &m.color), c.particles.as_ref().map(|m| &m.color), c.particles.as_ref().and_then(|m| m.color_end.as_ref()), c.trail.as_ref().map(|m| &m.color),
            c.text.as_ref().map(|m| &m.color), c.button.as_ref().map(|m| &m.color), c.bar.as_ref().map(|m| &m.color),
            c.text.as_ref().and_then(|m| m.shadow.as_ref()).map(|m| &m.color), c.text.as_ref().and_then(|m| m.outline.as_ref()).map(|m| &m.color)];
        for x in colors.into_iter().flatten().chain(c.materials.iter().flat_map(|m| m.colors())) {
            if parse_color(x).is_none() { add("error", "bad_color", id, format!("invalid color '{x}'"), "use #rrggbb or #rrggbbaa"); }
        }
        // Um emissor nao passa de 2 mil vivas: o celular para em 4 mil na cena toda.
        if let Some(p) = &c.particles && (p.rate * p.lifetime).max(p.burst as f32).min(p.max_particles as f32) > 2000.0 {
            add("warning", "particles_heavy", id, format!("particles: up to {} alive at once, too heavy for phones", p.max_particles.min((p.rate * p.lifetime).max(p.burst as f32) as u32)), "lower rate, lifetime or max_particles");
        }
        if o.scale.iter().any(|v| *v <= 0.0) { add("error", "bad_scale", id, "scale must be greater than 0".into(), "use positive values"); }
        let sizes = [c.mesh.as_ref().map(|m| m.size), c.collider.as_ref().and_then(|m| m.size)];
        if sizes.into_iter().flatten().flatten().any(|v| v <= 0.0) { add("error", "bad_size", id, "size must be greater than 0".into(), "use positive values"); }
        if let Some(col) = &c.collider {
            if col.shape.is_none() && c.mesh.is_none() && c.model.is_none() && c.model_part.is_none() { add("error", "collider_without_shape", id, "collider has no shape, mesh or model".into(), "set collider.shape and collider.size"); }
            if col.fit.is_some() && c.model.is_none() { add("warning", "fit_without_model", id, "collider.fit only works with model".into(), "remove fit"); }
            if col.fit == Some(Fit::Exact) && c.rigidbody.as_ref().is_some_and(|b| b.kind == BodyKind::Dynamic) {
                add("error", "exact_dynamic", id, "an exact collider does not work on a dynamic body".into(), "use \"fit\": \"hull\" or a simple shape");
            }
        }
        if let Some(b) = &c.rigidbody {
            if b.mass <= 0.0 { add("error", "bad_mass", id, "mass must be greater than 0".into(), "use a positive value"); }
            if c.collider.is_none() { add("warning", "body_without_collider", id, "a rigidbody without a collider passes through everything".into(), "add \"collider\": {}"); }
            if o.parent.is_some() && b.kind == BodyKind::Dynamic { add("warning", "nested_body", id, "dynamic body inside another object".into(), "keep the dynamic body at the scene root"); }
        }
        if let Some(m) = &c.model && let Some(a) = &m.animation && let Some(all) = model_animations(root, m)
            && !all.contains(a) && a.parse().is_ok_and(|n: usize| n < all.len()).then_some(()).is_none() {
            add("error", "unknown_animation", id, format!("the animation '{a}' does not exist in {}", m.path), &if all.is_empty() { "the model has no animations; remove animation".into() } else { format!("use: {}", all.join(", ")) });
        }
        if let Some(m) = &c.model && let Some(set) = &m.animation_set && !m.animation_sets.contains_key(set) {
            add("error", "unknown_animation_set", id, format!("the animation set '{set}' does not exist"), &if m.animation_sets.is_empty() { "add the file to animation_sets or remove animation_set".into() } else { format!("use: {}", m.animation_sets.keys().cloned().collect::<Vec<_>>().join(", ")) });
        }
        if let Some(ik) = &c.ik {
            if c.model.is_none() { add("error", "ik_without_model", id, "ik moves the bones of a model, and this object has none".into(), "put ik on the character object"); }
            let bones = c.model.as_ref().and_then(|m| crate::glb::nodes(&ops::inside(root, &m.path).ok()?)).map(|n| n.iter().map(|b| crate::glb::bone_key(b)).collect::<Vec<_>>());
            for k in &ik.chains {
                if let Some(t) = &k.target && (t == id || !parents.contains_key(t.as_str())) { add("error", "missing_target", id, format!("ik.target '{t}' cannot be a target"), "use the id of another object in the scene"); }
                if let Some(b) = &bones && !b.contains(&crate::glb::bone_key(&k.bone)) { add("error", "unknown_bone", id, format!("ik: the bone '{}' does not exist in the model", k.bone), "use the name of the hand or foot bone in the .glb"); }
                if !(0.0..=1.0).contains(&k.weight) { add("error", "ik_weight", id, format!("ik.weight {} is outside 0 to 1", k.weight), "use a value from 0 to 1"); }
            }
        }
        if let Some(k) = &c.spring_bones {
            if c.model.is_none() { add("error", "spring_without_model", id, "spring_bones moves the bones of a model, and this object has none".into(), "put spring_bones on the object that has the model"); }
            let bones = c.model.as_ref().and_then(|m| crate::glb::nodes(&ops::inside(root, &m.path).ok()?)).map(|n| n.iter().map(|b| crate::glb::bone_key(b)).collect::<Vec<_>>());
            let wanted = k.chains.iter().map(|c| &c.bone).chain(k.colliders.iter().flat_map(|c| std::iter::once(&c.bone).chain(&c.to_bone)));
            for b in wanted.filter(|b| bones.as_ref().is_some_and(|all| !all.contains(&crate::glb::bone_key(b)))) { add("error", "unknown_bone", id, format!("spring_bones: the bone '{b}' does not exist in the model"), "use the name of a bone in the .glb"); }
            for c in &k.chains {
                if [c.stiffness, c.damping].iter().any(|v| !(0.0..=1.0).contains(v)) { add("error", "spring_value", id, format!("spring_bones: the stiffness and the damping of '{}' go from 0 to 1", c.bone), "use values from 0 to 1"); }
                if !(0.0..=180.0).contains(&c.max_angle) { add("error", "spring_value", id, format!("spring_bones: the max_angle of '{}' goes from 0 to 180", c.bone), "use 70, or 180 for a chain that turns freely"); }
                if c.radius < 0.0 || c.wind < 0.0 { add("error", "spring_value", id, format!("spring_bones: the radius and the wind of '{}' cannot be below 0", c.bone), "use 0 or more"); }
            }
            if k.colliders.iter().any(|c| c.radius <= 0.0) { add("error", "spring_value", id, "spring_bones: a collider needs a radius greater than 0".into(), "use the size of that part of the body, like 0.1"); }
        }
        if let Some(b) = &c.bone_attachment {
            match o.parent.as_deref().and_then(|p| by_id.get(p)).and_then(|p| Some((p, p.components.model.as_ref()?))) {
                None => add("error", "bone_attachment_without_model", id, "bone_attachment follows a bone of the model of the parent object, and there is none".into(), "put this object inside the object that has the model"),
                Some((p, m)) => if let Some(all) = ops::inside(root, &m.path).ok().and_then(|f| crate::glb::nodes(&f)) && !all.iter().any(|n| crate::glb::bone_key(n) == crate::glb::bone_key(&b.bone)) {
                    add("error", "unknown_bone", id, format!("bone_attachment: the bone '{}' does not exist in the model of '{}'", b.bone, p.id), "use the name of a bone in the .glb, like RightHand or Head");
                },
            }
        }
        // Arquivo de animator do projeto: le, confere o formato e segue com o que ele traz.
        let resolved = c.animator.as_ref().map(|a| a.resolve(|p| std::fs::read_to_string(ops::inside(root, p).ok()?).ok()));
        if let Some(Err(e)) = &resolved { add("error", "animator_controller", id, format!("animator: {e}"), "fix the controller file or the path"); }
        if let Some(Ok(an)) = &resolved {
            if c.model.as_ref().is_some_and(|m| m.animation.is_some()) { add("warning", "animation_with_animator", id, "model.animation does not play: the animator chooses the animation".into(), "remove model.animation; the start state is the first one of the first layer (or start)"); }
            if c.model.is_none() { add("error", "animator_without_model", id, "the animator plays the animations of a model, and this object has none".into(), "put the animator on the character object, next to model"); }
            for m in an.problems() { add("error", "animator_value", id, format!("animator: {m}"), "fix the part shown"); }
            if let Some(m) = &c.model && let Some(all) = model_animations(root, m) {
                for n in an.clip_names().into_iter().filter(|n| !all.iter().any(|a| a == n)) {
                    add("error", "unknown_animation", id, format!("animator: the animation '{n}' does not exist in {}", m.path), &if all.is_empty() { "the model has no animations; add files in animations_from".into() } else { format!("use: {}", all.join(", ")) });
                }
            }
            let bones = c.model.as_ref().and_then(|m| crate::glb::nodes(&ops::inside(root, &m.path).ok()?)).map(|n| n.iter().map(|b| crate::glb::bone_key(b)).collect::<Vec<_>>());
            for l in &an.layers {
                for b in l.mask.iter().filter(|b| bones.as_ref().is_some_and(|all| !all.contains(&crate::glb::bone_key(b)))) {
                    add("error", "unknown_bone", id, format!("animator: layer '{}' masks the bone '{b}', which does not exist in the model", l.name), "use a bone name from the .glb, like Spine or LeftArm");
                }
            }
        }
        // Blend shapes do modelo e da linha do tempo: o nome tem de existir numa malha do arquivo.
        let shapes = c.model.iter().flat_map(|m| m.blend_shapes.keys()).chain(c.timeline.iter().flat_map(|t| t.shapes.iter().map(|s| &s.name)));
        let shapes: Vec<&String> = shapes.collect();
        if !shapes.is_empty() {
            match &c.model {
                None => add("error", "blend_shape_without_model", id, "timeline.shapes moves the blend shapes of a model, and this object has none".into(), "put the shapes on the object with the model"),
                Some(m) => if let Some(all) = ops::inside(root, &m.path).ok().and_then(|p| crate::glb::blend_shapes(&p)) {
                    for n in shapes.into_iter().filter(|n| !all.contains(n)) {
                        add("error", "unknown_blend_shape", id, format!("the blend shape '{n}' does not exist in {}", m.path), &if all.is_empty() { "the model has no blend shapes (morph targets)".into() } else { format!("use: {}", all.join(", ")) });
                    }
                },
            }
            for (n, w) in c.model.iter().flat_map(|m| &m.blend_shapes) { if !(0.0..=1.0).contains(w) { add("error", "blend_shape_weight", id, format!("blend shape '{n}': {w} is outside 0 to 1"), "use a value from 0 to 1"); } }
        }
        if let Some(s) = &c.sprite {
            if s.columns == 0 || s.rows == 0 || s.fps < 0.0 || s.width <= 0.0 || s.height <= 0.0 { add("error", "sprite_value", id, "invalid value in sprite".into(), "columns, rows, width and height greater than 0; fps cannot be negative"); }
            for f in &s.animations { if f.from > f.to || f.to >= s.frames() { add("error", "sprite_frames", id, format!("the animation '{}' goes from frame {} to {}, but the image has frames 0 to {}", f.name, f.from, f.to, s.frames() - 1), "fix from and to"); } }
            if let Some(a) = &s.animation && s.animation(a).is_none() {
                add("error", "unknown_animation", id, format!("the animation '{a}' does not exist in this sprite"), &format!("use: {}", s.animations.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(", ")));
            }
        }
        if let Some(t) = &c.timeline && !t.clips.is_empty() {
            // Nomes que o objeto tem: os do modelo (se der para ler o arquivo) ou os do sprite.
            let names: Option<Vec<String>> = match (&c.model, &c.sprite) {
                (Some(m), _) => model_animations(root, m),
                (None, Some(s)) => Some(s.animations.iter().map(|f| f.name.clone()).collect()),
                _ => None,
            };
            if c.model.is_none() && c.sprite.is_none() { add("error", "unknown_animation", id, "timeline.clips plays animations, but the object has no model or sprite".into(), "put the clips on the character object or remove clips"); }
            for k in &t.clips {
                let old_walk = c.model.is_none() && k.animation == crate::OLD_WALK && names.as_ref().is_some_and(|all| all.iter().any(|n| n == "walk"));
                if let Some(all) = &names && !all.contains(&k.animation) && !old_walk && (c.sprite.is_none() || !all.is_empty()) {
                    add("error", "unknown_animation", id, format!("timeline.clips at {} second(s): the animation '{}' does not exist", k.time, k.animation), &format!("use: {}", all.join(", ")));
                }
            }
        }
        if let Some(t) = &c.terrain {
            if t.heightmap.trim().is_empty() { add("error", "heightmap_missing", id, "the terrain has no height image".into(), "choose a grayscale image in heightmap"); }
            if t.size[0] <= 0.0 || t.size[2] <= 0.0 || t.size[1] < 0.0 { add("error", "terrain_value", id, "invalid size in terrain".into(), "width and depth greater than 0; height 0 or more"); }
            if t.layers.len() > crate::terrain::MAX_LAYERS { add("error", "terrain_layers", id, format!("the terrain has {} textures", t.layers.len()), "use 1 to 4 textures in layers"); }
            if c.mesh.is_some() || c.model.is_some() || c.tilemap.is_some() { add("error", "terrain_alone", id, "terrain cannot share the object with mesh, model or tilemap".into(), "move the other one to a separate object"); }
        }
        if c.lod.is_some() && c.model.is_none() { add("warning", "lod_without_model", id, "lod without a model on the object".into(), "add a model or remove lod"); }
        if let Some(s) = &c.scatter {
            for (field, why) in s.problems() { add("error", "scatter_value", id, format!("scatter.{field}: {why}"), "fix the value shown"); }
            if c.mesh.is_none() && c.model.is_none() { add("error", "scatter_source", id, "scatter has nothing to copy".into(), "add a mesh or a model to the same object"); }
            if c.lod.is_some() { add("warning", "scatter_lod", id, "the copies of scatter do not change with lod".into(), "remove lod; scatter.distance says where the copies end"); }
            if c.collider.is_some() { add("warning", "scatter_collider", id, "the copies of scatter have no collision: only an empty place in the center of the area would block".into(), "remove collider, or put what blocks in an object of its own"); }
            if s.on_ground {
                match &s.ground_tag {
                    Some(t) if !scene.objects.iter().any(|o| still(o) && o.tags.contains(t)) => add("warning", "scatter_no_ground", id, format!("scatter: no fixed object with a collider has the tag '{t}', so no copy shows"), "put the tag on the ground, or remove ground_tag"),
                    None if !*ground.get_or_insert_with(|| scene.objects.iter().any(still)) => add("warning", "scatter_no_ground", id, "scatter: there is no terrain or fixed collider for the copies to come down on, so no copy shows".into(), "add \"collider\": {} to the ground, or use on_ground: false"),
                    _ => {}
                }
            }
        }
        if let Some(m) = &c.tilemap {
            if m.columns == 0 || m.rows == 0 || m.tile_size <= 0.0 { add("error", "tilemap_value", id, "invalid value in tilemap".into(), "columns, rows and tile_size greater than 0"); }
            let odd: std::collections::BTreeSet<char> = m.map.iter().flat_map(|r| r.chars()).chain(m.solid_tiles.iter().flat_map(|s| s.chars())).filter(|c| !matches!(crate::tiles::tile(*c), Ok(t) if t.is_none_or(|t| t < m.tiles()))).collect();
            if !odd.is_empty() {
                add("error", "tilemap_letter", id, format!("the map uses tiles the image does not have: {}", odd.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", ")),
                    &format!("the image has {} tiles: use . for empty and '0' to '{}', or fix columns and rows", m.tiles(), crate::tiles::letter(m.tiles() - 1)));
            }
            let (w, h) = (m.map.iter().map(|r| r.chars().count()).max().unwrap_or(0), m.map.len());
            if w * h > crate::tiles::MAX { add("error", "tilemap_size", id, format!("a map of {w} x {h} tiles is too big"), "split it into more than one object with tilemap"); }
            if c.mesh.is_some() || c.sprite.is_some() || c.model.is_some() { add("error", "tilemap_alone", id, "tilemap cannot share the object with mesh, sprite or model".into(), "move the other one to a separate object"); }
            if c.collider.is_some() { add("warning", "tilemap_collider", id, "the tilemap already has its own collision".into(), "remove collider; solid_tiles says what blocks"); }
        }
        if let Some(n) = &c.nav_obstacle {
            if c.collider.is_none() { add("error", "obstacle_collider", id, "nav_obstacle needs a collider: it is the shape agents go around".into(), "add \"collider\": {}"); }
            if n.still_time < 0.0 { add("error", "obstacle_value", id, "nav_obstacle.still_time cannot be negative".into(), "use 0 or more seconds"); }
        }
        if let Some(n) = &c.nav_agent && !(0.0..=100.0).contains(&n.priority) { add("error", "nav_value", id, "nav_agent.priority goes from 0 to 100".into(), "50 is the default; bigger keeps its way"); }
        if let Some(n) = &c.net_sync {
            if !(1.0..=60.0).contains(&n.rate) || !(0.0..=1.0).contains(&n.delay) { add("error", "net_value", id, "invalid value in net_sync".into(), "rate from 1 to 60 updates per second; delay from 0 to 1 second"); }
            if n.fields.len() > 16 || n.fields.iter().any(|f| f.is_empty() || !f.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) {
                add("error", "net_value", id, "net_sync.fields: up to 16 names of script fields".into(), "letters, digits and _, like \"hp\" for this.hp");
            }
            if o.parent.is_some() { add("error", "net_child", id, "net_sync inside another object is not shared".into(), "put net_sync on the object at the scene root; its children go with it"); }
        }
        if let Some(n) = &c.nav_agent {
            if [n.speed, n.agent_radius, n.agent_height].iter().any(|v| *v <= 0.0) || n.stop_distance < 0.0 || n.max_climb < 0.0 || !(0.0..90.0).contains(&n.max_slope) {
                add("error", "nav_value", id, "invalid value in nav_agent".into(), "speed, agent_radius and agent_height greater than 0; max_slope from 0 to 89 degrees; the others cannot be negative");
            }
            if let Some(t) = &n.follow && (t == id || !parents.contains_key(t.as_str())) { add("error", "missing_target", id, format!("nav_agent.follow: '{t}' cannot be a target"), "use the id of another object in the scene"); }
            if o.parent.is_some() { add("error", "nav_child", id, "a nav_agent inside another object does not move".into(), "keep the object at the scene root"); }
            if c.rigidbody.as_ref().is_some_and(|b| b.kind == BodyKind::Static) { add("error", "nav_static", id, "a nav_agent with a static body does not move".into(), "use kinematic or dynamic"); }
            let flat = c.rigidbody.as_ref().is_some_and(|b| b.lock_2d);
            if !flat && !*ground.get_or_insert_with(|| scene.objects.iter().any(still)) { add("error", "nav_no_ground", id, "there is no still ground with a collider to walk on".into(), "add \"collider\": {} to the ground, with no rigidbody or with kind static, or use a terrain"); }
        }
        if let Some(t) = &c.trail && (t.lifetime <= 0.0 || t.width <= 0.0 || t.width_end < 0.0) {
            add("error", "trail_value", id, "invalid value in trail".into(), "lifetime and width greater than 0; width_end cannot be negative");
        }
        if let Some(t) = &c.timeline {
            for m in t.problems() { add("error", "timeline_value", id, format!("timeline: {m}"), "fix the key shown"); }
        }
        if let Some(j) = &c.joint {
            let moves = |o: &GameObject| o.components.rigidbody.as_ref().is_some_and(|b| b.kind == BodyKind::Dynamic);
            if c.rigidbody.is_none() { add("error", "joint_body", id, "joint needs a body".into(), "add \"rigidbody\": {\"kind\": \"dynamic\"}"); }
            let other = j.to.as_ref().map(|t| (t, by_id.get(t.as_str()).copied()));
            match other {
                Some((t, _)) if t == id => add("error", "joint_self", id, "the joint is attached to itself".into(), "choose another object in to"),
                Some((t, None)) => add("error", "missing_joint_target", id, format!("joint.to: '{t}' does not exist"), "fix to, or remove it to attach to the world"),
                Some((t, Some(x))) if x.components.rigidbody.is_none() => add("error", "joint_target_body", id, format!("joint.to: '{t}' has no body"), "add rigidbody to the other object; static if it does not move"),
                _ => {}
            }
            if c.rigidbody.is_some() && !moves(o) && !other.and_then(|(_, x)| x).is_some_and(moves) { add("warning", "joint_static", id, "neither side of the joint moves".into(), "use a dynamic rigidbody on at least one"); }
            if j.axis == [0.0; 3] { add("error", "joint_axis", id, "joint.axis cannot be zero".into(), "use [0,1,0], [1,0,0] or [0,0,1]"); }
            if j.min.zip(j.max).is_some_and(|(a, b)| a > b) { add("error", "joint_limits", id, "joint.min is greater than joint.max".into(), "swap the two values"); }
            if j.length.is_some_and(|l| l < 0.0) || j.spring_hz <= 0.0 || j.spring_damping < 0.0 || [j.break_force, j.motor_force].into_iter().flatten().any(|f| f <= 0.0) {
                add("error", "joint_value", id, "invalid value in joint".into(), "spring_hz, break_force and motor_force greater than 0; length and spring_damping cannot be negative");
            }
        }
        if let Some(a) = &c.audio {
            if a.volume < 0.0 || a.pitch <= 0.0 || a.near < 0.0 || a.far < 0.0 || a.falloff <= 0.0 || a.fade_in < 0.0 || !(0.0..=1.0).contains(&a.far_muffle) || a.bpm.is_some_and(|b| b <= 0.0) {
                add("error", "audio_value", id, "invalid value in audio".into(), "pitch, falloff and bpm greater than 0; far_muffle from 0 to 1; the others cannot be negative");
            }
            if a.far > 0.0 && a.near >= a.far { add("error", "audio_distance", id, "audio.near must be less than audio.far".into(), "near = where it still plays at full volume; far = where it fades out"); }
            if !(0.0..=5.0).contains(&a.doppler) || a.reverb.is_some_and(|r| !(0.0..=1.0).contains(&r)) {
                add("error", "audio_value", id, "invalid value in audio".into(), "doppler from 0 to 5 (1 = as in real life); reverb from 0 to 1");
            }
            if a.doppler > 0.0 && a.far <= 0.0 { add("warning", "doppler_without_far", id, "audio.doppler changes the pitch by how the sound moves around the camera, and this sound has no place (far = 0)".into(), "give it a far, like 40"); }
            if !a.path.is_empty() && !["ogg", "oga", "wav"].contains(&a.path.rsplit('.').next().unwrap_or("").to_lowercase().as_str()) { add("error", "audio_format", id, format!("'{}' is not .ogg or .wav", a.path), "convert the sound to .ogg (music) or .wav"); }
        }
        if let Some(z) = &c.reverb_zone {
            let sized = z.area.map_or(z.radius > 0.0, |a| a.iter().all(|v| *v > 0.0));
            if !sized || z.fade < 0.0 || [z.room, z.damping, z.level].iter().any(|v| !(0.0..=1.0).contains(v)) {
                add("error", "reverb_value", id, "invalid value in reverb_zone".into(), "radius and the sides of area greater than 0; fade 0 or more; room, damping and level from 0 to 1");
            }
        }
        if let Some(p) = &c.model_part {
            match by_id.get(p.of.as_str()) {
                None => add("error", "missing_target", id, format!("model_part.of points to '{}', which does not exist", p.of), "use the id of the object that has the model"),
                Some(o) if o.components.model.is_none() => add("error", "part_no_model", id, format!("'{}' has no model", p.of), "use the id of the object that has the model"),
                _ => {}
            }
            if c.model.is_some() || c.mesh.is_some() { add("warning", "part_and_model", id, "model_part already brings the shape: model and mesh draw on top of it".into(), "remove the model or the mesh"); }
        }
        if let Some(v) = &c.vehicle {
            if v.wheels.iter().any(|w| w.radius.is_some_and(|r| r <= 0.0) || w.width <= 0.0 || w.grip < 0.0 || w.suspension_hz.is_some_and(|h| h <= 0.0) || [w.suspension_damping, w.suspension_travel].into_iter().flatten().any(|x| x < 0.0)) {
                add("error", "wheel_value", id, "invalid value in a wheel".into(), "radius, width and suspension_hz greater than 0; grip, suspension_damping and suspension_travel cannot be negative");
            }
            if c.collider.is_none() || c.rigidbody.as_ref().is_none_or(|b| b.kind != BodyKind::Dynamic) {
                add("error", "vehicle_body", id, "vehicle needs a dynamic body and a collider".into(), "add \"rigidbody\": {\"kind\": \"dynamic\", \"mass\": 1000} and \"collider\": {}");
            }
            if v.wheels.len() < 2 { add("error", "vehicle_wheels", id, "vehicle needs at least 2 wheels".into(), "list the wheels in vehicle.wheels"); }
            // Reboque: anda puxado por uma junta.
            if c.joint.is_none() && !v.wheels.iter().any(|w| w.drive) { add("warning", "vehicle_no_drive", id, "no wheel gets engine power".into(), "use \"drive\": true on the driven wheels"); }
            if [v.wheel_radius, v.max_speed, v.suspension_hz].iter().any(|x| *x <= 0.0) || [v.engine_force, v.brake_force, v.grip, v.suspension_travel, v.suspension_damping, v.slide_grip, v.stability, v.balance].iter().any(|x| *x < 0.0) || v.rpm[0] <= 0.0 || v.rpm[1] <= v.rpm[0] || v.gears.iter().any(|g| *g <= 0.0) || v.gears.windows(2).any(|g| g[1] <= g[0]) || v.engine_curve.windows(2).any(|p| p[1][0] <= p[0][0]) || v.wheels.iter().any(|w| w.radius.is_some_and(|r| r <= 0.0)) {
                add("error", "vehicle_value", id, "invalid value in vehicle".into(), "wheel_radius, max_speed and suspension_hz greater than 0; the others cannot be negative; gears and engine_curve in increasing order; rpm = [idle, limit]");
            }
            for w in &v.wheels {
                match by_id.get(w.object.as_str()).copied() {
                    None => add("error", "missing_wheel", id, format!("the wheel '{}' does not exist", w.object), "create the wheel object with the car as parent"),
                    Some(x) if x.parent.as_deref() != Some(id) => add("error", "wheel_parent", id, format!("the wheel '{}' is not a child of the car", w.object), "set parent to the car id"),
                    Some(x) if x.components.collider.is_some() => add("warning", "wheel_collider", &x.id, "a wheel with a collider breaks the suspension".into(), "remove the collider from the wheel"),
                    _ => {}
                }
            }
        }
        if let Some(t) = c.camera.as_ref().and_then(|m| m.follow.as_ref()) && !parents.contains_key(t.as_str()) {
            add("error", "missing_target", id, format!("camera.follow points to '{t}', which does not exist"), "fix the id");
        }
        if let Some(sd) = &c.shader {
            let got = shaders.entry(sd.path.clone()).or_insert_with(|| {
                let p = ops::inside(root, &sd.path)?;
                let src = std::fs::read_to_string(&p).map_err(|_| format!("file '{}' does not exist", sd.path))?;
                crate::shader::check(&src).map_err(|e| e.show(&sd.path))
            });
            match got {
                Err(e) => add("error", "shader_error", id, format!("shader {e}"), "fix the line shown in the .wgsl (or the path)"),
                Ok(h) => match crate::shader::values(h, &sd.params).and_then(|_| crate::shader::textures(h, &sd.params)) {
                    Err(e) => add("error", "shader_param", id, format!("{}: {e}", sd.path), "use the names and types from the // @param lines in the file"),
                    Ok(imgs) => for (f, p) in imgs.iter().zip(h.textures()) {
                        let Some(f) = f else { continue };
                        if !ops::inside(root, f).is_ok_and(|x| x.is_file()) { add("warning", "shader_texture", id, format!("{}: parameter '{}': image '{f}' does not exist", sd.path, p.name), "fix the image path (textures/file.png) or use white"); }
                    },
                },
            }
            if let Ok(h) = got && !h.colors && c.scatter.as_ref().is_some_and(|s| s.vary_color.is_some()) {
                add("warning", "scatter_color", id, format!("scatter.vary_color does nothing: {} does not read the color of each copy", sd.path), "multiply the color by s.color.rgb in surface");
            }
            if c.model.is_none() && c.mesh.is_none() { add("warning", "shader_no_mesh", id, "shader only draws on an object with mesh or model".into(), "put the shader on the mesh object"); }
        }
        if c.mesh.is_none() && let Some((part, _)) = c.materials.iter().flat_map(|m| &m.0).find(|(_, m)| m.texture_tile.is_some_and(|t| t > 0.0)) {
            add("warning", "material_tile_model", id, format!("materials.{part}.texture_tile does nothing on a model: the image goes where the model's file puts it"), "take texture_tile out; to repeat the image, change the UVs in the model's file");
        }
        if c.materials.is_some() && c.model.is_none() && c.mesh.is_none() { add("warning", "materials_no_model", id, "materials only works on an object with model or mesh".into(), "put materials on the model object"); }
        if c.visual.is_some() && c.camera.is_none() { add("warning", "visual_no_camera", id, "visual only works on the same object as the camera".into(), "move visual to the camera object"); }
        if let Some((m, n)) = c.mesh.as_ref().and_then(|m| Some((m, m.divisions?))) {
            if m.shape != Shape::Plane { add("warning", "mesh_divisions", id, "mesh.divisions only works on a plane".into(), "use shape plane, or a model with more points"); }
            else if !(1..=MAX_DIVISIONS).contains(&n) { add("warning", "mesh_divisions", id, format!("mesh.divisions {n} is outside 1 to {MAX_DIVISIONS}"), "use 1 to 256: 64 is enough for most waves"); }
        }
        if let Some(r) = c.visual.as_ref().and_then(|v| v.render_scale) && !(0.25..=1.0).contains(&r) { add("warning", "visual_value", id, format!("visual.render_scale {r} is outside 0.25 to 1"), "use 0.25 to 1: 0.75 draws the 3D at 75% of the screen's resolution"); }
        if let Some((v, r)) = c.visual.as_ref().and_then(|v| Some((v, v.render_scale_min?))) {
            if !(0.25..=1.0).contains(&r) { add("warning", "visual_value", id, format!("visual.render_scale_min {r} is outside 0.25 to 1"), "use 0.25 to 1: 0.6 lets the 3D go down to 60% of the screen's resolution on a slow graphics card"); }
            else if r >= v.render_scale.unwrap_or(1.0) { add("warning", "visual_value", id, format!("visual.render_scale_min {r} does nothing: the render scale is already {}", v.render_scale.unwrap_or(1.0)), "use less than render_scale (1 when it is empty): 0.6 works for most games"); }
        }
        if let Some(a) = c.visual.as_ref().and_then(|v| v.ambient_occlusion) && !(0.0..=1.0).contains(&a) { add("warning", "visual_value", id, format!("visual.ambient_occlusion {a} is outside 0 to 1"), "use 0 to 1: 0 = off, 1 = the darkest corners"); }
        if let Some(r) = c.visual.as_ref().and_then(|v| v.ambient_occlusion_radius) && !(r > 0.0 && r <= 50.0) { add("warning", "visual_value", id, format!("visual.ambient_occlusion_radius {r} is outside 0 to 50 meters"), "use the distance in meters that the shade reaches: 0.5 works for most scenes"); }
        if let Some(m) = c.visual.as_ref().and_then(|v| v.contact_shadows) && !(0.0..=10.0).contains(&m) { add("warning", "visual_value", id, format!("visual.contact_shadows {m} is outside 0 to 10 meters"), "use the distance in meters that the thin shadows reach: 0.3 works for most scenes, 0 = off"); }
        if let Some(b) = c.visual.as_ref().and_then(|v| v.motion_blur) && !(0.0..=1.0).contains(&b) { add("warning", "visual_value", id, format!("visual.motion_blur {b} is outside 0 to 1"), "use 0 to 1: 0 = off, 0.5 = like a film"); }
        if let Some(v) = &c.visual {
            for (name, value, most, how) in [("auto_exposure", v.auto_exposure, 1.0, "use 0 to 1: 0 = off, 0.5 = natural, 1 = every place looks equally bright"),
                ("auto_exposure_limit", v.auto_exposure_limit, 8.0, "use stops, 0 to 8: 3 (the usual) = up to 8 times brighter or darker"),
                ("auto_exposure_seconds", v.auto_exposure_seconds, 60.0, "use seconds, 0 to 60: 1 works for most games, 0 = at once")] {
                if let Some(n) = value && !(0.0..=most).contains(&n) { add("warning", "visual_value", id, format!("visual.{name} {n} is outside 0 to {most}"), how); }
            }
        }
        if let Some(l) = &c.light && l.kind != LightKind::Directional && (l.time_of_day.is_some() || l.target.is_some()) {
            add("warning", "light_sun_only", id, "time_of_day and target only work on a directional light".into(), "use kind directional or remove these fields");
        }
        if let Some(r) = &c.camera_rig {
            if c.camera.is_none() { add("error", "rig_without_camera", id, "camera_rig needs a camera on the same object".into(), "add \"camera\": {}"); }
            for (k, t) in [("follow", &r.follow), ("look_at", &r.look_at), ("focus", &r.focus)] {
                if let Some(t) = t && !parents.contains_key(t.as_str()) {
                    add("error", "missing_target", id, format!("camera_rig.{k} points to '{t}', which does not exist"), "fix the id");
                }
            }
            if let (Some(a), Some(b)) = (r.min, r.max) && (0..3).any(|i| a[i] > b[i]) {
                add("error", "rig_bounds", id, "camera_rig.min goes past camera_rig.max".into(), "swap the two corners");
            }
        }
        if let Some(r) = &c.camera_rail {
            if r.points.len() < 2 { add("error", "rail_points", id, "camera_rail has fewer than 2 points".into(), "add at least 2 points to points"); }
            if let Some(t) = &r.look_at && !parents.contains_key(t.as_str()) {
                add("error", "missing_target", id, format!("camera_rail.look_at points to '{t}', which does not exist"), "fix the id");
            }
            if r.duration <= 0.0 { add("error", "rail_duration", id, "camera_rail.duration must be greater than zero".into(), "use the length of the ride in seconds, like 6"); }
        }
        if let Some(v) = &c.virtual_camera {
            for (k, t) in [("target", &v.target), ("zone", &v.zone)] {
                if let Some(t) = t && !parents.contains_key(t.as_str()) { add("error", "missing_target", id, format!("virtual_camera.{k} points to '{t}', which does not exist"), "fix the id"); }
            }
            if let Some(k) = &v.kind && !SHOT_KINDS.contains(&k.as_str()) { add("error", "virtual_camera_kind", id, format!("virtual_camera.kind '{k}' does not exist"), &format!("use: {}", SHOT_KINDS.join(", "))); }
            if v.kind.is_some() && v.target.is_none() { add("error", "virtual_camera_kind", id, "virtual_camera.kind needs a target".into(), "put the id of the object to watch in target"); }
        }
        // Lens shift beyond 2 screen units puts the subject off screen; NaN breaks the projection.
        for (k, ls) in [("camera", c.camera.as_ref().and_then(|x| x.lens_shift)), ("virtual_camera", c.virtual_camera.as_ref().and_then(|x| x.lens_shift))] {
            if let Some(v) = ls && v.iter().any(|x| !x.is_finite() || x.abs() > 2.0) {
                add("error", "lens_shift", id, format!("{k}.lens_shift {v:?} is outside -2 to 2"), "use screen units: 0.3 moves the picture up 15% of the screen");
            }
        }
        for m in c.timeline.iter().flat_map(|t| &t.cameras).filter(|m| !m.camera.is_empty()) {
            if !scene.objects.iter().any(|o| o.id == m.camera && o.components.virtual_camera.is_some()) {
                add("error", "missing_target", id, format!("timeline.cameras at {} second(s): '{}' is not an object with virtual_camera", m.time, m.camera), "use the id of a virtual camera, or \"\" to go back to the priorities");
            }
        }
        if let Some(g) = &c.path_graph {
            if g.points.len() < 2 || g.links.is_empty() { add("error", "path_graph_empty", id, "path_graph needs at least 2 points and 1 link".into(), "fill in points and links: {\"points\": [[0,0,0],[0,0,-20]], \"links\": [{\"a\": 0, \"b\": 1}]}"); }
            if let Some(l) = g.links.iter().find(|l| l.a == l.b || l.a.max(l.b) as usize >= g.points.len()) {
                add("error", "path_graph_link", id, format!("the link from {} to {} is not valid: the graph has points 0 to {}", l.a, l.b, g.points.len().saturating_sub(1)), "use two different points from the points list");
            }
            if g.corner < 0.0 || g.room < 0.0 || g.links.iter().any(|l| l.speed.is_some_and(|v| v <= 0.0)) { add("error", "path_graph_value", id, "invalid value in path_graph".into(), "corner and room cannot be negative; speed greater than 0"); }
            let tied: std::collections::HashSet<u32> = g.links.iter().flat_map(|l| [l.a, l.b]).collect();
            if let Some(i) = (0..g.points.len() as u32).find(|i| !tied.contains(i)) && !g.links.is_empty() { add("warning", "path_graph_loose", id, format!("point {i} of the path_graph is not linked to any other"), "link the point in links or remove it from the list"); }
        }
        if let Some(w) = &c.crowd {
            if !scene.objects.iter().any(|o| o.id == w.graph && o.components.path_graph.is_some()) { add("error", "missing_target", id, format!("crowd.graph '{}' is not an object with path_graph", w.graph), "use the id of the path graph object"); }
            if w.templates.is_empty() { add("error", "crowd_templates", id, "crowd has no templates".into(), "list in templates the ids of the objects to copy (with active false)"); }
            for t in w.templates.iter().chain(&w.around) { if !parents.contains_key(t.as_str()) { add("error", "missing_target", id, format!("crowd points to '{t}', which does not exist"), "fix the id"); } }
            if w.near < 0.0 || w.far <= w.near || w.speed[0] <= 0.0 || w.speed[1] < w.speed[0] || w.count > 2000 { add("error", "crowd_value", id, "invalid value in crowd".into(), "far greater than near, speed [min, max] above 0 and count up to 2000"); }
        }
        if let Some(v) = &c.camera_view {
            if let Some(t) = &v.follow && !parents.contains_key(t.as_str()) { add("error", "missing_target", id, format!("camera_view.follow points to '{t}', which does not exist"), "fix the id"); }
            if !v.border_color.is_empty() && parse_color(&v.border_color).is_none() { add("error", "bad_color", id, format!("invalid color '{}'", v.border_color), "use #rrggbb or #rrggbbaa"); }
            if v.size.iter().any(|x| *x <= 0.0) || v.fps < 0.0 || !(16..=2048).contains(&v.resolution) || v.orthographic.is_some_and(|h| h <= 0.0) {
                add("error", "camera_view_value", id, "invalid value in camera_view".into(), "size and orthographic greater than 0, fps not negative and resolution from 16 to 2048");
            }
        }
    }
    match scene.objects.iter().filter(|o| o.active && o.components.camera.is_some()).count() {
        0 => add("error", "no_camera", "", "the scene has no active camera".into(), "create an object with \"camera\": {}"),
        1 => {}
        // Com camera_rig, as outras cameras sao pontos de vista para camera_to.
        _ if scene.objects.iter().any(|o| o.active && o.components.camera_rig.is_some()) => {}
        _ => add("warning", "many_cameras", "", "more than one active camera; only the first one shows".into(), "keep one active"),
    }
    if !scene.objects.iter().any(|o| o.active && o.components.light.is_some()) && scene.objects.iter().any(|o| o.components.mesh.is_some()) {
        add("warning", "no_light", "", "the scene has no light".into(), "create a directional light");
    }
    let shadows = scene.objects.iter().filter(|o| o.active && o.components.light.as_ref().is_some_and(|l| l.shadows)).count();
    if shadows > 1 { add("warning", "mobile_shadows", "", format!("{shadows} lights with shadows are heavy on phones"), "keep shadows only on the main light"); }
    let langs = crate::lang::Langs::load(root, &ops::load_project(root).map(|p| p.main_language).unwrap_or_else(|_| "pt".into()));
    let dir = crate::lang::dir(root);
    // As the language file writes it: a key with a line break keeps the problem on one line.
    let in_file = |k: &str| { let s = serde_json::Value::from(k).to_string(); s[1..s.len() - 1].to_string() };
    for (id, key, at) in keys.into_iter().filter(|(_, k, _)| !langs.has(k)) {
        let key = in_file(&key);
        let fix = if langs.tables.is_empty() { format!("create {dir}/pt.json with \"{key}\": \"text\"") } else { format!("add \"{key}\" to {dir}/{}.json", langs.main) };
        add("warning", "translation_unknown_key", &id, format!("{at}the key '{key}' does not exist in any language; the screen shows [{key}]"), &fix);
    }
    for (code, miss) in langs.missing() {
        let miss: Vec<String> = miss.iter().map(|k| in_file(k)).collect();
        let list = if miss.len() > 8 { format!("{} and {} more", miss[..8].join(", "), miss.len() - 8) } else { miss.join(", ") };
        add("warning", "translation_missing", "", format!("{} keys are missing in {dir}/{code}.json: {list}; the {} text shows instead", miss.len(), langs.main), &format!("translate the keys in {dir}/{code}.json"));
    }
    out.extend(styles(root, scene));
    out.extend(lightmap_issues(root, scene));
    for (id, e) in crate::prefab::problems(root, scene) {
        out.push(Issue { level: "error", code: "prefab_broken", object: id, message: e, fix: "fix or restore the prefab file in prefabs/, or remove the instance".into() });
    }
    out
}

/// Luz assada (peca 30): objeto `static` que nao recebe luz e assado que ficou velho.
fn lightmap_issues(root: &Path, scene: &Scene) -> Vec<Issue> {
    let mut out = vec![];
    let fixed: Vec<&GameObject> = scene.objects.iter().filter(|o| o.active && o.fixed).collect();
    for o in &fixed {
        let c = &o.components;
        let why = match (&c.mesh, &c.model) {
            (Some(m), _) if !matches!(m.shape, Shape::Box | Shape::Plane | Shape::Sphere) => Some("the shape has no second UV".to_string()),
            (None, Some(m)) if crate::glb::has_uv1(&root.join(&m.path)) == Some(false) => Some(format!("the model {} has no second UV (TEXCOORD_1)", m.path)),
            (None, None) => Some("only a shape or a model can get baked light".to_string()),
            _ => None,
        };
        if let Some(why) = why { out.push(Issue { level: "warning", code: "lightmap_no_uv", object: o.id.clone(), message: format!("{why}: it keeps real-time light"), fix: "use a box, plane or sphere, or export the model with a second UV".into() }); }
    }
    if crate::lightmap::wanted(scene) {
        let s = ops::load_project(root).map(|p| p.lightmap).unwrap_or_default();
        let h = crate::lightmap::hash(scene, &s);
        // Pasta nova e, num projeto antigo, a velha (luz/<cena>/mapa.lightmap.json).
        let fresh = [(crate::lightmap::DIR, crate::lightmap::MAP), (crate::lightmap::OLD_DIR, crate::lightmap::OLD_MAP)].iter()
            .flat_map(|(dir, map)| std::fs::read_dir(root.join(dir)).into_iter().flatten().flatten().map(move |d| d.path().join(map)))
            .filter_map(|p| serde_json::from_slice::<crate::lightmap::Map>(&std::fs::read(p).ok()?).ok()).find(|m| m.hash == h);
        let mut warn = |code, message: &str, fix: &str| out.push(Issue { level: "warning", code, object: String::new(), message: message.into(), fix: fix.into() });
        match fresh {
            None => warn("lightmap_old", "the baked light is old or was never baked: static objects or baked lights changed, or the engine bakes better now", "bake again (editor: Light, Bake light)"),
            Some(m) if m.grid.is_none() && s.grid > 0.0 && scene.objects.iter().any(|o| o.active && !o.fixed && (o.components.mesh.is_some() || o.components.model.is_some())) => warn("lightmap_no_grid",
                "the baked light has no light grid: what moves stays fully lit in a baked shade and throws no shadow on static objects",
                "bake again (editor: Light, Bake light). If it stays, the scene is too big for the grid: raise lightmap.max_mb or lightmap.grid in forja.json (grid 0 = without it)"),
            _ => {}
        }
    }
    out
}

/// Estilos de tela (styles/): arquivo que nao le, estilo que falta, cor que o tema nao tem, imagem ou fonte que
/// nao existe. Cada estilo e conferido uma vez so.
fn styles(root: &Path, scene: &Scene) -> Vec<Issue> {
    let used = crate::style::scene_styles(scene);
    let mut out = vec![];
    let mut add = |level, code, object: &str, message: String, fix: &str| out.push(Issue { level, code, object: object.into(), message, fix: fix.into() });
    if used.is_empty() { return out; }
    let (book, bad) = crate::style::Book::load(root);
    for e in bad { add("error", "style_file", "", e, "fix the file in styles/ (format in docs/SCREEN_KIT.md)"); }
    let mut seen = HashSet::new();
    for (id, comp, name) in &used {
        let Some((key, s)) = book.find(name) else {
            let hint = book.closest(name).map(|n| format!("; did you mean '{n}'?")).unwrap_or_default();
            add("error", "unknown_style", id, format!("{comp}.style: the style '{name}' does not exist in styles/ or in the library{hint}"), "use a name from styles/ or from the library (style_list)");
            continue;
        };
        if !seen.insert(key.to_string()) { continue; }
        for m in book.check(key) { add("error", "style_color", id, m, "add the color to the theme or fix the name"); }
        for f in s.files() {
            if root.join(f).is_file() || crate::style::library_image(f).is_some() { continue; }
            add("error", "missing_file", id, format!("style '{key}': file '{f}' does not exist"), "add the file to the project or fix the path in the style");
        }
    }
    out
}

/// O que a checagem de um script encontrou.
struct ScriptInfo { src: String, error: Option<String>, checks: Vec<(&'static str, usize, usize, String)>, keys: Vec<(String, usize)> }
/// Confere um script, ou devolve a resposta guardada se o texto e o mesmo: compilar e a parte cara, e o editor
/// e a IA conferem o projeto a cada mudanca.
fn script_info(p: &Path) -> Arc<ScriptInfo> {
    static KNOWN: Mutex<Option<HashMap<std::path::PathBuf, Arc<ScriptInfo>>>> = Mutex::new(None);
    let src = match std::fs::read_to_string(p) { Ok(s) => s, Err(e) => return Arc::new(ScriptInfo { src: String::new(), error: Some(e.to_string()), checks: vec![], keys: vec![] }) };
    let known = || KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = known().get_or_insert_default().get(p).filter(|i| i.src == src) { return i.clone(); }
    let error = syntax_error(&src);
    let (checks, keys) = if error.is_some() { (vec![], vec![]) } else { (crate::rhai_lex::check(&src), crate::lang::script_keys(&src)) };
    let i = Arc::new(ScriptInfo { src, error, checks, keys });
    known().get_or_insert_default().insert(p.into(), i.clone());
    i
}

/// Where the game looks for the module of `import "<import>" as m;` in the script `script` (project paths, in order):
/// from the project folder, then next to the script; `.rhai` is added when the path has no extension. The runtime's
/// module resolver and validate use this same list.
pub fn module_paths(script: &str, import: &str) -> Vec<String> {
    let file = import.trim_start_matches("./");
    let file = if Path::new(file).extension().is_some() { file.to_string() } else { format!("{file}.rhai") };
    let mut out = vec![file.clone()];
    if let Some((dir, _)) = script.rsplit_once('/') && !file.starts_with(&format!("{dir}/")) { out.push(format!("{dir}/{file}")); }
    out
}
/// Text of the module a script imports (`import "scripts/audio" as audio;`), found as the game finds it
/// ([`module_paths`]). None = not found or outside the project.
pub fn module_source(root: &Path, script: &Path, import: &str) -> Option<String> {
    let rel = script.strip_prefix(root).ok()?.to_string_lossy().replace('\\', "/");
    module_paths(&rel, import).into_iter().find_map(|f| std::fs::read_to_string(ops::inside(root, &f).ok()?).ok())
}

/// Erro de sintaxe de um script, com linha e coluna.
pub fn script_error(path: &Path) -> Option<String> {
    let src = match std::fs::read_to_string(path) { Ok(s) => s, Err(e) => return Some(e.to_string()) };
    syntax_error(&src)
}
/// Memory limits of the scripts: a text, a list or a call that grows without an end is an error, and does not hang the device.
/// The game and the check of the syntax use the same ones. A list and a map count everything inside of them, and a table of a
/// large game (`data/`) has 300,000 items: they fit whole. [`TOO_LARGE`] says these numbers.
pub fn limit(e: &mut rhai::Engine) {
    e.set_max_string_size(65_536);
    e.set_max_array_size(1_000_000);
    e.set_max_map_size(1_000_000);
    // All the texts inside of a list or of a map
    e.set_max_texts_size(4_000_000);
    e.set_max_call_levels(64);
    e.set_max_expr_depths(64, 32);
}

/// What a script reads when something goes over [`limit`], by the words of third_party/rhai (src/eval/data_check.rs).
pub const TOO_LARGE: [(&str, &str); 4] = [
    ("Length of string", "a text is too long (the most is 65,536 letters; one with an accent counts as 2). Check the loop that adds to it, or split it into a list of texts"),
    ("Size of array/BLOB", "a list is too long (the most is 1,000,000 items, with the ones of the lists inside it). Check the loop that adds to it, or split it"),
    ("Size of object map", "a map is too big (the most is 1,000,000 fields, with the ones of the maps inside it). Check the loop that adds to it, or split it"),
    ("Length of all strings inside", "a list or a map has too much text inside (the most is 4,000,000 letters; one with an accent counts as 2). Check the loop that adds to it, or split it"),
];

pub fn syntax_error(src: &str) -> Option<String> {
    let mut e = rhai::Engine::new();
    limit(&mut e);
    e.compile(src).err().map(|e| parse_error(&e))
}

/// Rhai compile error in plain English, with "(line N, position M)".
pub fn parse_error(e: &rhai::ParseError) -> String {
    let pos = if e.1.is_none() { String::new() } else { format!(" ({})", e.1) };
    format!("{}{pos}", pt(&e.0))
}

/// Script runtime error in plain English, with the position no formato que o editor le
/// ("(line N, position M)"). Tira os tipos internos do Rhai da mensagem.
pub fn runtime_error(e: &rhai::EvalAltResult) -> String {
    use rhai::EvalAltResult as E;
    let pos = e.position();
    let at = if pos.is_none() { String::new() } else { format!(" ({pos})") };
    let m = match e {
        E::ErrorInFunctionCall(f, _, inner, _) if !f.starts_with("on_") => return format!("inside {f}(): {}", runtime_error(inner)),
        E::ErrorInFunctionCall(_, _, inner, _) => return runtime_error(inner),
        E::ErrorFunctionNotFound(sig, _) => {
            // sig vem como "nome (tipo, tipo | tipo, ...)"
            let name = sig.split([' ', '(']).next().unwrap_or(sig);
            let args = sig.split_once('(').map(|(_, a)| a.trim_end_matches(')')).filter(|a| !a.trim().is_empty()).map_or(0, |a| a.split(',').count());
            let same: Vec<String> = crate::script_api::FUNCS.iter().filter(|f| f.name == name).map(|f| f.signature()).collect();
            if !same.is_empty() { format!("{name} does not take {args} value(s) of this type. Use {}", same.join(" or ")) }
            else if let Some(n) = crate::rhai_lex::near(name) { format!("the function {name} does not exist. Did you mean {n}?") }
            else { format!("the function {name} does not exist (not in the script, not in the Forja API)") }
        }
        E::ErrorVariableNotFound(v, _) => format!("the variable '{v}' does not exist here. Create it with let {v} = ... or keep it in this.{v} to use it in another function"),
        E::ErrorPropertyNotFound(p, _) => format!("the field '{p}' does not exist"),
        E::ErrorUnboundThis(_) => "this does not exist here. To use this inside another function of the script, call it with this in front: this.my_function()".into(),
        E::ErrorMismatchDataType(want, got, _) => format!("expected {}, got {}", tipo(want), tipo(got)),
        E::ErrorArithmetic(m, _) if m.contains("zero") => "division by zero".into(),
        E::ErrorArrayBounds(n, i, _) => format!("the list has {n} item(s) and index {i} is out of range"),
        E::ErrorIndexNotFound(i, _) => format!("the key {i} does not exist"),
        E::ErrorTooManyOperations(_) => "the script took too long in this frame (endless loop?) and was stopped".into(),
        E::ErrorStackOverflow(_) => "a function called itself too many times and was stopped".into(),
        E::ErrorDataTooLarge(what, _) => TOO_LARGE.iter().find(|(word, _)| word == what).map_or_else(|| format!("{what} too big"), |(_, says)| says.to_string()),
        E::ErrorAssignmentToConstant(c, _) => format!("the constant {c} cannot be changed"),
        E::ErrorRuntime(v, _) => format!("error: {v}"),
        E::ErrorParsing(p, _) => pt(p),
        other => { let s = other.to_string(); return s; }
    };
    format!("{m}{at}")
}

/// Nome de tipo do Rhai em palavras simples.
fn tipo(t: &str) -> &str {
    match t.rsplit("::").next().unwrap_or(t) {
        "f32" | "f64" | "float" => "decimal number",
        "i64" | "i32" | "int" => "whole number",
        "ImmutableString" | "String" | "&str" | "string" => "text",
        "bool" => "true/false",
        "()" => "nothing",
        "Array" | "array" => "list",
        "Map" | "map" => "map",
        _ => t,
    }
}

/// Rhai syntax error in plain English. The position continua "(line N, position M)", que o editor e
/// a IA leem; o que nao tiver traducao sai como o Rhai escreveu.
fn pt(e: &rhai::ParseErrorType) -> String {
    use rhai::{LexError as L, ParseErrorType as P};
    let quoted = |d: &str| d.split('\'').nth(1).unwrap_or("").to_string();
    match e {
        P::UnexpectedEOF => "The script ends too early: a '}', ')' or ']' is not closed".into(),
        P::BadInput(L::UnexpectedInput(s)) => format!("'{s}' was not expected here"),
        P::BadInput(L::UnterminatedString) => "Text without closing quotes: close it with \" on the same line".into(),
        P::BadInput(L::MalformedNumber(s)) => format!("Invalid number: '{s}'"),
        P::BadInput(L::MalformedIdentifier(s)) => format!("Invalid name: '{s}'. Use letters, numbers and _"),
        P::BadInput(L::MalformedEscapeSequence(s)) => format!("Invalid \\ sequence: '{s}'"),
        P::BadInput(L::ImproperSymbol(s, d)) if d.is_empty() => format!("Invalid symbol: '{s}'"),
        P::UnknownOperator(s) => format!("Unknown operator: '{s}'"),
        P::MissingToken(t, d) => {
            let n = quoted(d);
            let place = [
                ("separate the arguments", format!("between the values passed to {n}(…)")),
                ("close the arguments list", format!("to close the call to {n}(…)")),
                ("start arguments list", "to open the function call".into()),
                ("separate the parameters", format!("between the parameters of {n}")),
                ("close the parameters list", format!("to close the parameters of {n}")),
                ("terminate this statement", "at the end of this statement".into()),
                ("start a statement block", "to open the block".into()),
                ("terminate this block", "to close the block".into()),
                ("items of this array", "between the list items".into()),
                ("end this array", "to close the list".into()),
                ("items of this object map", "between the map fields".into()),
                ("end this object map", "to close the map".into()),
                ("matching (", "to close the '('".into()),
                ("matching [", "to close the '['".into()),
            ].into_iter().find(|(k, _)| d.contains(k)).map(|(_, v)| v);
            match place { Some(o) => format!("Missing '{t}' {o}"), None => format!("Missing '{t}' {d}") }
        }
        P::MissingSymbol(s) if s.is_empty() => "A symbol is missing here".into(),
        P::ExprExpected(s) => format!("An expression ({s}) is missing here"),
        P::VariableExpected => "The variable name is missing".into(),
        P::PropertyExpected => "The field name is missing after the '.'".into(),
        P::Reserved(s) => format!("Reserved word in the language: '{s}'. Choose another name"),
        P::ForbiddenVariable(s) => format!("This name cannot be used for a variable: '{s}'"),
        P::DuplicatedVariable(s) => format!("Repeated variable: '{s}'"),
        P::DuplicatedProperty(s) => format!("Repeated field in the map: '{s}'"),
        P::FnDuplicatedDefinition(s, n) => format!("The function {s} with {n} parameter(s) already exists in this script"),
        P::FnMissingName => "The function name is missing after 'fn'".into(),
        P::FnMissingParams(s) => format!("The parameter parentheses of {s} are missing: fn {s}() {{ … }}"),
        P::FnDuplicatedParam(s, a) => format!("Parameter '{a}' is repeated in {s}"),
        P::FnMissingBody(s) => format!("The {{ … }} block of the function {s} is missing"),
        P::WrongFnDefinition => "'fn' functions go outside other functions and blocks".into(),
        P::AssignmentToConstant(s) => format!("The constant {s} cannot be changed"),
        P::AssignmentToInvalidLHS(_) => "A value cannot be stored here: the left side of '=' must be a variable or a field".into(),
        P::LoopBreak => "'break' only works inside a loop".into(),
        P::ExprTooDeep => "Expression too complex: split it into smaller parts".into(),
        P::MismatchedType(r, a) => format!("Expected {r}, got {a}"),
        other => other.to_string(),
    }
}

/// Animacoes que o modelo toca: as do arquivo, as de animations_from e as dos conjuntos. None = algum arquivo ilegivel.
fn model_animations(root: &std::path::Path, m: &crate::Model) -> Option<Vec<String>> {
    let mut all = vec![];
    for f in std::iter::once(&m.path).chain(m.animation_files()) {
        for n in crate::glb::animations(&ops::inside(root, f).ok()?)? { if !all.contains(&n) { all.push(n); } }
    }
    Some(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn translations_show_up_as_problems() {
        let root = std::env::temp_dir().join(format!("forja-val-lang-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        std::fs::write(root.join("scripts/a.rhai"), "fn on_start() {\n  log(t(\"fase.n\", #{n: 1}));\n  log(t(\"sumiu\"));\n  log(t(\"two\\nlines\"));\n  log(t(\"gone\\nkey\"));\n}\n").unwrap();
        crate::lang::set(&root, "pt", json!({"fase.n": "Fase {n}", "titulo": "Título", "two\nlines": "Duas\nlinhas"}).as_object().unwrap()).unwrap();
        crate::lang::set(&root, "en", json!({"fase.n": "Level {n}", "two\nlines": "Two\nlines"}).as_object().unwrap()).unwrap();
        let s: Scene = serde_json::from_value(json!({"objects": [{"id": "cam", "components": {"camera": {}}},
            {"id": "hud", "components": {"text": {"text": "@nada"}, "script": {"path": "scripts/a.rhai"}}}]})).unwrap();
        let v = validate(&root, &s);
        let codes: Vec<_> = v.iter().filter(|i| i.code.starts_with("translation")).map(|i| (i.code, i.object.as_str(), i.message.as_str())).collect();
        assert!(codes.iter().any(|(c, o, m)| *c == "translation_unknown_key" && *o == "hud" && m.contains("'nada'")), "{codes:?}");
        assert!(codes.iter().any(|(c, _, m)| *c == "translation_unknown_key" && m.starts_with("scripts/a.rhai:3: ") && m.contains("'sumiu'")), "{codes:?}");
        assert!(codes.iter().any(|(c, _, m)| *c == "translation_missing" && m.contains("en.json: titulo")), "{codes:?}");
        // A key with a line break is found, and when it is missing the problem stays on one line, ready for the file.
        assert!(codes.iter().any(|(c, _, m)| *c == "translation_unknown_key" && m.starts_with("scripts/a.rhai:5: ") && m.contains(r"'gone\nkey'")), "{codes:?}");
        assert!(v.iter().any(|i| i.fix.contains(r#"add "gone\nkey" to "#)), "{v:?}");
        assert_eq!(codes.len(), 4, "{codes:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// `materials.*.texture_tile` repeats the image of a shape. On a model it does nothing, and nobody would know why.
    #[test]
    fn repeats_in_the_materials_are_for_shapes() {
        let object = |id: &str, more: serde_json::Value| { let mut c = json!({"materials": {"*": {"roughness": 0.5}, "hood": {"texture_tile": 2}}}); for (k, v) in more.as_object().unwrap() { c[k] = v.clone(); } json!({"id": id, "components": c}) };
        let s: Scene = serde_json::from_value(json!({"objects": [object("shape", json!({"mesh": {"shape": "box"}})), object("model", json!({"model": {"path": "models/a.glb"}})),
            object("stretched", json!({"model": {"path": "models/a.glb"}, "materials": {"*": {"texture_tile": 0}}}))]})).unwrap();
        let found: Vec<_> = validate(std::path::Path::new("/nowhere"), &s).into_iter().filter(|i| i.code == "material_tile_model").map(|i| (i.object, i.message)).collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].0 == "model" && found[0].1.starts_with("materials.hood.texture_tile"), "{found:?}");
    }

    #[test]
    fn imported_module_functions_are_found_in_the_module() {
        let root = std::env::temp_dir().join(format!("forja-val-module-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("scripts")).unwrap();
        // A module named like the game's car sound, with start (close to the Forja function `state`).
        std::fs::write(root.join("scripts/car_sound.rhai"), "fn start(id) { log(id); }\nfn stop(id) { }\n").unwrap();
        std::fs::write(root.join("scripts/helpers.rhai"), "fn twice(x) { x * 2 }\n").unwrap();
        std::fs::write(root.join("scripts/car.rhai"), "import \"scripts/car_sound\" as car_sound;\nimport \"helpers\" as h;\n\
            fn on_start() {\n  car_sound::start(this.id);\n  car_sound::stpo(this.id);\n  log(h::twice(2));\n}\n").unwrap();
        let s: Scene = serde_json::from_value(json!({"objects": [{"id": "car", "components": {"script": {"path": "scripts/car.rhai"}}}]})).unwrap();
        let v: Vec<_> = validate(&root, &s).into_iter().filter(|i| i.code == "unknown_function" || i.code == "wrong_arity").collect();
        let _ = std::fs::remove_dir_all(&root);
        // start exists in the module (no "did you mean state?"); the typo is found in the module; helpers is next to the script.
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(v[0].message.starts_with("scripts/car.rhai:5:") && v[0].message.contains("did you mean car_sound::stop?"), "{v:?}");
    }

    #[test]
    fn lens_shift_stays_on_screen() {
        let s: Scene = serde_json::from_value(json!({"objects": [{"id": "cam", "components": {"camera": {"lens_shift": [0, 0.3]}}},
            {"id": "vc", "components": {"virtual_camera": {"lens_shift": [3, 0]}}}]})).unwrap();
        let v = validate(std::path::Path::new("/nonexistent"), &s);
        let bad: Vec<_> = v.iter().filter(|i| i.code == "lens_shift").map(|i| i.object.as_str()).collect();
        assert_eq!(bad, ["vc"], "{v:?}");
    }

    #[test]
    fn runtime_errors_are_plain() {
        let mut e = rhai::Engine::new();
        e.register_fn("set_position", |_: &str, _: f32, _: f32, _: f32| ());
        let run = |src: &str| runtime_error(&e.run(src).unwrap_err());
        let m = run("set_postion(\"a\", 1.0, 2.0, 3.0);");
        assert_eq!(m, "the function set_postion does not exist. Did you mean set_position? (line 1, position 1)");
        assert!(run("set_position(\"a\", 1.0);").starts_with("set_position does not take 2 value(s) of this type. Use set_position(id, x, y, z)"), "{}", run("set_position(\"a\", 1.0);"));
        assert!(run("fn f() { vidas + 1 } f();").starts_with("inside f(): the variable 'vidas' does not exist"), "{}", run("fn f() { vidas + 1 } f();"));
        assert!(run("let a = [1]; a[3]").starts_with("the list has 1 item(s)"));
    }
    /// What a script can hold: the largest that fits, one more, and the sentence, which says the limit and what to do.
    #[test]
    fn script_sizes_and_what_they_say() {
        let mut e = rhai::Engine::new();
        limit(&mut e);
        let tests = [
            ("let s = \"\"; s.pad(65536, \"x\");", "s += \"x\";", "a text", " 65,536 letters"),
            ("let a = []; a.pad(1000000, 1);", "a.push(1);", "a list", " 1,000,000 items"),
            ("let m = #{}; for i in 0..1000 { m[\"k\" + i] = i; } let a = []; a.pad(1000, m);", "a.push(#{x: 1});", "a map", " 1,000,000 fields"),
            ("let s = \"\"; s.pad(40000, \"x\"); let a = []; a.pad(100, s);", "a.push(\"x\");", "a list or a map", " 4,000,000 letters"),
        ];
        for ((fits, more, what, most), (_, says)) in tests.into_iter().zip(TOO_LARGE) {
            assert_eq!(e.run(fits).map_err(|x| runtime_error(&x)), Ok(()), "{fits}");
            let said = runtime_error(&e.run(&format!("{fits} {more}")).unwrap_err());
            assert!(said.starts_with(says) && says.starts_with(what) && says.contains(most) && said[says.len()..].starts_with(" (line 1, position"), "{more} {said}");
        }
    }
    #[test]
    fn syntax_errors_are_plain() {
        let e = syntax_error("fn on_start() {\n    set_var(\"vidas\" 3);\n}").unwrap();
        assert!(e.starts_with("Missing ',' between the values passed to set_var(…)"), "{e}");
        assert!(e.ends_with("(line 2, position 21)"), "{e}");
        assert!(syntax_error("fn on_start() {").unwrap().contains("Missing '}' to close the block"));
        assert!(syntax_error("let x = \"oi;").unwrap().contains("quotes"));
    }
    #[test]
    fn timeline_clips_need_a_known_animation() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[
            json!({"id": "heroi", "components": {"sprite": {"image": "h.png", "columns": 4, "animations": [{"name": "andar", "from": 0, "to": 1}, {"name": "pular", "from": 2, "to": 3}]},
                "timeline": {"clips": [{"time": 0, "animation": "andar"}, {"time": 1.2, "animation": "voar", "once": true}]}}}),
            json!({"id": "vazio", "components": {"timeline": {"clips": [{"time": 0, "animation": "andar"}]}}}),
        ]).unwrap();
        let v: Vec<_> = validate(Path::new("/"), &s).into_iter().filter(|i| i.code == "unknown_animation").collect();
        assert!(v.iter().any(|i| i.object == "heroi" && i.message.contains("'voar'") && i.fix == "use: andar, pular"), "{v:?}");
        assert!(!v.iter().any(|i| i.object == "heroi" && i.message.contains("'andar'")), "{v:?}");
        assert!(v.iter().any(|i| i.object == "vazio" && i.message.contains("or sprite")), "{v:?}");
    }
    #[test]
    fn unnamed_sprite_animation_is_walk_and_old_name_still_plays() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id": "heroi", "components": {"sprite": {"image": "h.png", "columns": 4, "animation": "andar", "animations": [{"from": 0, "to": 3}]},
            "timeline": {"clips": [{"time": 0, "animation": "andar"}, {"time": 1, "animation": "walk"}]}}})]).unwrap();
        let sp = s.objects[0].components.sprite.as_ref().unwrap();
        assert_eq!(sp.animations[0].name, "walk", "no name = walk");
        assert_eq!(sp.animation("andar").map(|f| f.to), Some(3), "old projects ask for andar and get the same frames");
        assert!(sp.animation("run").is_none());
        let v: Vec<_> = validate(Path::new("/"), &s).into_iter().filter(|i| i.code == "unknown_animation").collect();
        assert!(v.is_empty(), "{v:?}");
    }
    #[test]
    fn timeline_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id": "voo", "components": {"timeline": {"tracks": [{"field": "position", "keys": [{"time": 0, "value": "#fff"}]}]}}})]).unwrap();
        let v = validate(Path::new("/"), &s);
        assert!(v.iter().any(|i| i.code == "timeline_value" && i.object == "voo" && i.message.contains("use [x, y, z]")), "{v:?}");
    }
    #[test]
    fn model_collider_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id":"a","components":{"collider":{"fit":"hull"},"trail":{"width":0,"color":"azul"}}}), json!({"id":"b","components":{"model":{"path":"m.glb"},"collider":{"fit":"exact"},"rigidbody":{"kind":"dynamic"}}})]).unwrap();
        let found: Vec<_> = validate(Path::new("/"), &s).into_iter().map(|i| (i.code, i.object)).collect();
        for (c, o) in [("collider_without_shape", "a"), ("fit_without_model", "a"), ("trail_value", "a"), ("bad_color", "a"), ("exact_dynamic", "b")] { assert!(found.contains(&(c, o.into())), "{c}: {found:?}"); }
        assert!(!found.contains(&("collider_without_shape", "b".into())));
    }
    #[test]
    fn joint_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        let j = |id: &str, v: serde_json::Value| json!({"id": id, "components": {"rigidbody": {"kind": "static"}, "joint": v}});
        ops::upsert(&mut s, &[json!({"id":"cam","components":{"camera":{}}}), json!({"id":"a","components":{"joint":{"kind":"rope"}}}),
            j("b", json!({"kind":"hinge","to":"b","axis":[0,0,0],"min":3,"max":1})), j("c", json!({"kind":"spring","to":"nada","spring_hz":0})), j("d", json!({"kind":"fixed","to":"cam"}))]).unwrap();
        let codes: Vec<_> = validate(Path::new("/"), &s).into_iter().map(|i| i.code).collect();
        for c in ["joint_body", "joint_self", "joint_axis", "joint_limits", "missing_joint_target", "joint_value", "joint_target_body", "joint_static"] { assert!(codes.contains(&c), "{c}: {codes:?}"); }
    }
    #[test]
    fn vehicle_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id":"cam","components":{"camera":{}}}), json!({"id":"solta"}),
            json!({"id":"carro","components":{"vehicle":{"wheels":[{"object":"solta"},{"object":"nada"}],"max_speed":0}}})]).unwrap();
        let codes: Vec<_> = validate(Path::new("/"), &s).into_iter().map(|i| i.code).collect();
        for c in ["vehicle_body", "vehicle_no_drive", "vehicle_value", "wheel_parent", "missing_wheel"] { assert!(codes.contains(&c), "{c}: {codes:?}"); }
    }
    #[test]
    fn light_and_visual_problems_are_explained() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id":"cam","components":{"camera":{},"visual":{"preset":"noite"}}}), json!({"id":"solto","components":{"visual":{}}}),
            json!({"id":"tocha","components":{"light":{"kind":"point","intensity":1000,"time_of_day":12}}}),
            json!({"id":"leve","components":{"camera":{},"visual":{"render_scale":0.75}}}), json!({"id":"erro","components":{"camera":{},"visual":{"render_scale":75}}}),
            json!({"id":"sozinho","components":{"camera":{},"visual":{"render_scale_min":0.6}}}), json!({"id":"baixo","components":{"camera":{},"visual":{"render_scale_min":0.1}}}),
            json!({"id":"parado","components":{"camera":{},"visual":{"render_scale":0.7,"render_scale_min":0.7}}}),
            json!({"id":"cantos","components":{"camera":{},"visual":{"ambient_occlusion":0.6,"ambient_occlusion_radius":1.5}}}),
            json!({"id":"forte","components":{"camera":{},"visual":{"ambient_occlusion":6}}}), json!({"id":"alcance","components":{"camera":{},"visual":{"ambient_occlusion_radius":0}}}),
            json!({"id":"trail","components":{"camera":{},"visual":{"motion_blur":0.5}}}), json!({"id":"too_long","components":{"camera":{},"visual":{"motion_blur":50}}}),
            json!({"id":"touch","components":{"camera":{},"visual":{"contact_shadows":0.3}}}), json!({"id":"no_touch","components":{"camera":{},"visual":{"contact_shadows":-1}}}),
            json!({"id":"eyes","components":{"camera":{},"visual":{"auto_exposure":0.5,"auto_exposure_limit":2,"auto_exposure_seconds":0}}}),
            json!({"id":"blind","components":{"camera":{},"visual":{"auto_exposure":2,"auto_exposure_limit":-1,"auto_exposure_seconds":100}}})]).unwrap();
        let issues = validate(Path::new("/"), &s);
        let of = |c: &str| issues.iter().filter(|i| i.code == c).map(|i| i.object.as_str()).collect::<Vec<_>>();
        assert_eq!(of("visual_no_camera"), ["solto"]);
        assert_eq!(of("visual_value"), ["erro", "baixo", "parado", "forte", "alcance", "too_long", "no_touch", "blind", "blind", "blind"]);
        assert_eq!(of("light_sun_only"), ["tocha"]);
    }
    #[test]
    fn light_shafts_need_a_sun_with_shadows() {
        for (amount, shadows, code) in [(0.0, false, None), (0.5, true, None), (0.5, false, Some("light_shafts_no_sun")), (3.0, true, Some("light_shafts_value")), (-1.0, true, Some("light_shafts_value"))] {
            let mut s = Scene { settings: SceneSettings { light_shafts: amount, ..Default::default() }, objects: vec![] };
            ops::upsert(&mut s, &[json!({"id": "cam", "components": {"camera": {}}}), json!({"id": "sun", "components": {"light": {"kind": "directional", "intensity": 10000, "shadows": shadows}}})]).unwrap();
            let found = validate(Path::new("/"), &s).into_iter().map(|i| i.code).find(|c| c.starts_with("light_shafts"));
            assert_eq!(found, code, "{amount} {shadows}");
        }
    }
    #[test]
    fn divisions_only_on_a_plane_and_up_to_the_limit() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        let o = |id: &str, shape: &str, n: u32| json!({"id": id, "components": {"mesh": {"shape": shape, "divisions": n}}});
        ops::upsert(&mut s, &[o("waves", "plane", 64), o("most", "plane", 256), o("none", "plane", 0), o("many", "plane", 257), o("box", "box", 8)]).unwrap();
        let issues = validate(Path::new("/"), &s);
        assert_eq!(issues.iter().filter(|i| i.code == "mesh_divisions").map(|i| i.object.as_str()).collect::<Vec<_>>(), ["none", "many", "box"]);
    }
    /// `scatter` says what keeps the copies from showing.
    #[test]
    fn copies_need_a_source_and_a_ground() {
        let codes = |objects: &[serde_json::Value]| {
            let mut s = Scene { settings: Default::default(), objects: vec![] };
            ops::upsert(&mut s, objects).unwrap();
            let mut v: Vec<_> = validate(Path::new("/"), &s).iter().filter(|i| i.code.starts_with("scatter")).map(|i| i.code).collect();
            v.sort();
            v
        };
        let grass = |scatter: serde_json::Value| json!({"id": "grass", "components": {"mesh": {"shape": "box"}, "scatter": scatter}});
        let floor = json!({"id": "floor", "tags": ["lawn"], "components": {"mesh": {"shape": "box"}, "collider": {}}});
        let none: [&str; 0] = [];
        assert_eq!(codes(&[grass(json!({})), floor.clone()]), none);
        assert_eq!(codes(&[grass(json!({}))]), ["scatter_no_ground"]);
        assert_eq!(codes(&[grass(json!({"on_ground": false}))]), none);
        assert_eq!(codes(&[grass(json!({"ground_tag": "lawn"})), floor.clone()]), none);
        assert_eq!(codes(&[grass(json!({"ground_tag": "road"})), floor.clone()]), ["scatter_no_ground"]);
        assert_eq!(codes(&[grass(json!({"count": 300000, "reach": 0})), floor.clone()]), ["scatter_value", "scatter_value"]);
        assert_eq!(codes(&[json!({"id": "grass", "components": {"scatter": {}}}), floor.clone()]), ["scatter_source"]);
        let mut solid = grass(json!({}));
        solid["components"]["collider"] = json!({});
        solid["components"]["lod"] = json!({"levels": []});
        assert_eq!(codes(&[solid, floor]), ["scatter_collider", "scatter_lod"]);
    }
    /// A project shader that does not read the color of the points would draw all the copies alike.
    #[test]
    fn a_color_for_each_copy_needs_a_shader_that_reads_it() {
        let root = std::env::temp_dir().join(format!("forja-vary-color-{}", std::process::id()));
        for (file, color) in [("own", "p.color.rgb"), ("each", "p.color.rgb * s.color.rgb")] {
            ops::write(&root.join(format!("shaders/{file}.wgsl")), &format!("// @param color color = #ffffff\nfn surface(s: Surface, p: Params) -> vec4<f32> {{ return vec4({color}, 1.0); }}\n")).unwrap();
        }
        let warned = |file: &str, scatter: serde_json::Value| {
            let mut s = Scene { settings: Default::default(), objects: vec![] };
            ops::upsert(&mut s, &[json!({"id": "grass", "components": {"mesh": {"shape": "box"}, "shader": {"path": format!("shaders/{file}.wgsl")}, "scatter": scatter}})]).unwrap();
            validate(&root, &s).iter().any(|i| i.code == "scatter_color")
        };
        assert!(warned("own", json!({"on_ground": false, "vary_color": "#808080"})));
        assert!(!warned("each", json!({"on_ground": false, "vary_color": "#808080"})) && !warned("own", json!({"on_ground": false})));
        let _ = std::fs::remove_dir_all(&root);
    }
    #[test]
    fn probe_faces_must_exist() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id":"cubo","components":{"reflection_probe":{"faces":["images/a.png","images/b.png","images/c.png","images/d.png","images/e.png","images/f.png"]}}})]).unwrap();
        let issues = validate(Path::new("/nonexistent-forja"), &s);
        assert_eq!(issues.iter().filter(|i| i.code == "missing_file" && i.object == "cubo").count(), 6, "{issues:?}");
    }
}
