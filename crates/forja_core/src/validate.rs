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
    let mut ground = None;
    let mut seen = HashSet::new();
    // Shaders do projeto: cada arquivo e compilado uma vez so.
    let mut shaders: HashMap<String, Result<crate::shader::Header, String>> = HashMap::new();
    // (objeto, chave, onde): `@chave` na cena e `t("chave")` nos scripts.
    let mut keys: Vec<(String, String, String)> = crate::lang::scene_keys(scene).into_iter().map(|(id, k)| (id, k, String::new())).collect();
    for c in [&scene.settings.sky_color, &scene.settings.ambient_color] {
        if parse_color(c).is_none() { add("error", "bad_color", "", format!("cor invalida '{c}' em settings"), "use #rrggbb"); }
    }
    for o in &scene.objects {
        let id = o.id.as_str();
        let c = &o.components;
        if !seen.insert(id) { add("error", "duplicate_id", id, "id repetido".into(), "use um id unico"); }
        if let Some(p) = &o.parent && !parents.contains_key(p.as_str()) {
            add("error", "missing_parent", id, format!("o pai '{p}' nao existe"), "crie o pai ou remova parent");
        }
        let (mut cur, mut steps) = (o.parent.as_deref(), 0);
        while let Some(p) = cur {
            steps += 1;
            if p == id || steps > scene.objects.len() { add("error", "parent_cycle", id, "o objeto e pai de si mesmo".into(), "corrija parent"); break; }
            cur = parents.get(p).copied().flatten();
        }
        if let Some(name) = c.mesh.as_ref().and_then(|m| m.material.as_deref()) && !known_materials.get_or_insert_with(|| crate::material_lib::list(root)).iter()
            .any(|e| e.name == name) {
            let hint = crate::material_lib::closest(root, name).map(|n| format!("; quis dizer '{n}'?")).unwrap_or_default();
            add("warning", "unknown_material", id, format!("material '{name}' nao existe{hint}"), "use um nome de material_list (a etiqueta nao muda os valores do mesh)");
        }
        let files = [c.model.as_ref().map(|m| &m.path), c.sprite.as_ref().map(|m| &m.image), c.tilemap.as_ref().map(|m| &m.image), c.mesh.as_ref().and_then(|m| m.texture.as_ref()),
            c.script.as_ref().map(|m| &m.path), c.audio.as_ref().map(|m| &m.path)];
        let from = c.model.iter().flat_map(|m| m.animation_files());
        for f in files.into_iter().flatten().chain(from).chain(crate::terrain::files(c)) {
            match ops::inside(root, f) {
                Err(e) => add("error", "bad_path", id, e, "use um caminho relativo ao projeto"),
                Ok(p) if !*exists.entry(f).or_insert_with(|| p.is_file()) => add("error", "missing_file", id, format!("arquivo '{f}' nao existe"), "crie o arquivo ou corrija o caminho"),
                Ok(p) if f.ends_with(".rhai") => {
                    let s = scripts.entry(f).or_insert_with(|| script_info(&p));
                    if let Some(e) = &s.error { add("error", "script_syntax", id, format!("{f}: {e}"), "corrija a linha indicada"); continue; }
                    for (code, line, col, m) in &s.checks {
                        let (level, fix) = if *code == "wrong_arity" { ("error", "corrija o numero de parametros") } else { ("warning", "corrija o nome da funcao") };
                        add(level, code, id, format!("{f}:{line}:{col}: {m}"), fix);
                    }
                    keys.extend(s.keys.iter().map(|(k, line)| (id.to_string(), k.clone(), format!("{f}:{line}: "))));
                }
                _ => {}
            }
        }
        let colors = [c.mesh.as_ref().map(|m| &m.color), c.sprite.as_ref().map(|m| &m.color), c.light.as_ref().map(|m| &m.color), c.particles.as_ref().map(|m| &m.color), c.particles.as_ref().and_then(|m| m.color_end.as_ref()), c.trail.as_ref().map(|m| &m.color),
            c.text.as_ref().map(|m| &m.color), c.button.as_ref().map(|m| &m.color), c.bar.as_ref().map(|m| &m.color)];
        for x in colors.into_iter().flatten().chain(c.materials.iter().flat_map(|m| m.colors())) {
            if parse_color(x).is_none() { add("error", "bad_color", id, format!("cor invalida '{x}'"), "use #rrggbb ou #rrggbbaa"); }
        }
        // Um emissor nao passa de 2 mil vivas: o celular para em 4 mil na cena toda.
        if let Some(p) = &c.particles && (p.rate * p.lifetime).max(p.burst as f32).min(p.max_particles as f32) > 2000.0 {
            add("warning", "particles_heavy", id, format!("particles: ate {} vivas ao mesmo tempo, pesado para o celular", p.max_particles.min((p.rate * p.lifetime).max(p.burst as f32) as u32)), "diminua rate, lifetime ou max_particles");
        }
        if o.scale.iter().any(|v| *v <= 0.0) { add("error", "bad_scale", id, "scale precisa ser maior que 0".into(), "use valores positivos"); }
        let sizes = [c.mesh.as_ref().map(|m| m.size), c.collider.as_ref().and_then(|m| m.size)];
        if sizes.into_iter().flatten().flatten().any(|v| v <= 0.0) { add("error", "bad_size", id, "size precisa ser maior que 0".into(), "use valores positivos"); }
        if let Some(col) = &c.collider {
            if col.shape.is_none() && c.mesh.is_none() && c.model.is_none() && c.model_part.is_none() { add("error", "collider_without_shape", id, "collider sem shape, mesh ou model".into(), "defina collider.shape e collider.size"); }
            if col.fit.is_some() && c.model.is_none() { add("warning", "fit_without_model", id, "collider.fit so vale com model".into(), "remova fit"); }
            if col.fit == Some(Fit::Exact) && c.rigidbody.as_ref().is_some_and(|b| b.kind == BodyKind::Dynamic) {
                add("error", "exact_dynamic", id, "collider exact nao funciona em corpo dynamic".into(), "use \"fit\": \"hull\" ou uma shape simples");
            }
        }
        if let Some(b) = &c.rigidbody {
            if b.mass <= 0.0 { add("error", "bad_mass", id, "mass precisa ser maior que 0".into(), "use um valor positivo"); }
            if c.collider.is_none() { add("warning", "body_without_collider", id, "rigidbody sem collider atravessa tudo".into(), "adicione \"collider\": {}"); }
            if o.parent.is_some() && b.kind == BodyKind::Dynamic { add("warning", "nested_body", id, "corpo dinamico dentro de outro objeto".into(), "deixe o corpo dinamico na raiz"); }
        }
        if let Some(m) = &c.model && let Some(a) = &m.animation && let Some(all) = model_animations(root, m)
            && !all.contains(a) && a.parse().is_ok_and(|n: usize| n < all.len()).then_some(()).is_none() {
            add("error", "unknown_animation", id, format!("a animacao '{a}' nao existe em {}", m.path), &if all.is_empty() { "o modelo nao tem animacoes; remova animation".into() } else { format!("use: {}", all.join(", ")) });
        }
        if let Some(m) = &c.model && let Some(set) = &m.animation_set && !m.animation_sets.contains_key(set) {
            add("error", "unknown_animation_set", id, format!("o conjunto de animacao '{set}' nao existe"), &if m.animation_sets.is_empty() { "ponha o arquivo em animation_sets ou tire animation_set".into() } else { format!("use: {}", m.animation_sets.keys().cloned().collect::<Vec<_>>().join(", ")) });
        }
        if let Some(ik) = &c.ik {
            if c.model.is_none() { add("error", "ik_without_model", id, "ik mexe nos ossos de um model, e o objeto nao tem".into(), "ponha o ik no objeto do personagem"); }
            let bones = c.model.as_ref().and_then(|m| crate::glb::nodes(&ops::inside(root, &m.path).ok()?)).map(|n| n.iter().map(|b| crate::glb::bone_key(b)).collect::<Vec<_>>());
            for k in &ik.chains {
                if let Some(t) = &k.target && (t == id || !parents.contains_key(t.as_str())) { add("error", "missing_target", id, format!("ik.target '{t}' nao serve como alvo"), "use o id de outro objeto da cena"); }
                if let Some(b) = &bones && !b.contains(&crate::glb::bone_key(&k.bone)) { add("error", "unknown_bone", id, format!("ik: o osso '{}' nao existe no modelo", k.bone), "use o nome do osso da mao ou do pe no .glb"); }
                if !(0.0..=1.0).contains(&k.weight) { add("error", "ik_weight", id, format!("ik.weight {} fora de 0 a 1", k.weight), "use um valor de 0 a 1"); }
            }
        }
        if let Some(s) = &c.sprite {
            if s.columns == 0 || s.rows == 0 || s.fps < 0.0 || s.width <= 0.0 || s.height <= 0.0 { add("error", "sprite_value", id, "valor invalido em sprite".into(), "columns, rows, width e height maiores que 0; fps nao pode ser negativo"); }
            for f in &s.animations { if f.from > f.to || f.to >= s.frames() { add("error", "sprite_frames", id, format!("a animacao '{}' vai do quadro {} ao {}, mas a imagem tem quadros de 0 a {}", f.name, f.from, f.to, s.frames() - 1), "corrija from e to"); } }
            if let Some(a) = &s.animation && !s.animations.iter().any(|f| &f.name == a) {
                add("error", "unknown_animation", id, format!("a animacao '{a}' nao existe neste sprite"), &format!("use: {}", s.animations.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(", ")));
            }
        }
        if let Some(t) = &c.timeline && !t.clips.is_empty() {
            // Nomes que o objeto tem: os do modelo (se der para ler o arquivo) ou os do sprite.
            let names: Option<Vec<String>> = match (&c.model, &c.sprite) {
                (Some(m), _) => model_animations(root, m),
                (None, Some(s)) => Some(s.animations.iter().map(|f| f.name.clone()).collect()),
                _ => None,
            };
            if c.model.is_none() && c.sprite.is_none() { add("error", "unknown_animation", id, "timeline.clips toca animacoes, mas o objeto nao tem model nem sprite".into(), "ponha os clips no objeto do personagem ou tire clips"); }
            for k in &t.clips {
                if let Some(all) = &names && !all.contains(&k.animation) && (c.sprite.is_none() || !all.is_empty()) {
                    add("error", "unknown_animation", id, format!("timeline.clips em {} s: a animacao '{}' nao existe", k.time, k.animation), &format!("use: {}", all.join(", ")));
                }
            }
        }
        if let Some(t) = &c.terrain {
            if t.heightmap.trim().is_empty() { add("error", "heightmap_missing", id, "terreno sem imagem de relevo".into(), "escolha uma imagem em tons de cinza em heightmap"); }
            if t.size[0] <= 0.0 || t.size[2] <= 0.0 || t.size[1] < 0.0 { add("error", "terrain_value", id, "tamanho invalido no terrain".into(), "largura e profundidade maiores que 0; altura 0 ou mais"); }
            if t.layers.len() > crate::terrain::MAX_LAYERS { add("error", "terrain_layers", id, format!("o terreno tem {} texturas", t.layers.len()), "use de 1 a 4 texturas em layers"); }
            if c.mesh.is_some() || c.model.is_some() || c.tilemap.is_some() { add("error", "terrain_alone", id, "terrain nao divide o objeto com mesh, model nem tilemap".into(), "ponha o outro em um objeto separado"); }
        }
        if c.lod.is_some() && c.model.is_none() { add("warning", "lod_without_model", id, "lod sem model no objeto".into(), "adicione um model ou remova lod"); }
        if let Some(m) = &c.tilemap {
            if m.columns == 0 || m.rows == 0 || m.tile_size <= 0.0 { add("error", "tilemap_value", id, "valor invalido em tilemap".into(), "columns, rows e tile_size maiores que 0"); }
            let odd: std::collections::BTreeSet<char> = m.map.iter().flat_map(|r| r.chars()).chain(m.solid_tiles.iter().flat_map(|s| s.chars())).filter(|c| !matches!(crate::tiles::tile(*c), Ok(t) if t.is_none_or(|t| t < m.tiles()))).collect();
            if !odd.is_empty() {
                add("error", "tilemap_letter", id, format!("o mapa usa blocos que a imagem nao tem: {}", odd.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(", ")),
                    &format!("a imagem tem {} blocos: use . para vazio e de '0' a '{}', ou corrija columns e rows", m.tiles(), crate::tiles::letter(m.tiles() - 1)));
            }
            let (w, h) = (m.map.iter().map(|r| r.chars().count()).max().unwrap_or(0), m.map.len());
            if w * h > crate::tiles::MAX { add("error", "tilemap_size", id, format!("mapa de {w} x {h} blocos e grande demais"), "divida em mais de um objeto com tilemap"); }
            if c.mesh.is_some() || c.sprite.is_some() || c.model.is_some() { add("error", "tilemap_alone", id, "tilemap nao divide o objeto com mesh, sprite nem model".into(), "ponha o outro em um objeto separado"); }
            if c.collider.is_some() { add("warning", "tilemap_collider", id, "o tilemap ja tem colisao propria".into(), "remova collider; solid_tiles diz o que bloqueia"); }
        }
        if let Some(n) = &c.nav_agent {
            if [n.speed, n.agent_radius, n.agent_height].iter().any(|v| *v <= 0.0) || n.stop_distance < 0.0 || n.max_climb < 0.0 || !(0.0..90.0).contains(&n.max_slope) {
                add("error", "nav_value", id, "valor invalido em nav_agent".into(), "speed, agent_radius e agent_height maiores que 0; max_slope de 0 a 89; os outros nao podem ser negativos");
            }
            if let Some(t) = &n.follow && (t == id || !parents.contains_key(t.as_str())) { add("error", "missing_target", id, format!("nav_agent.follow: '{t}' nao serve como alvo"), "use o id de outro objeto da cena"); }
            if o.parent.is_some() { add("error", "nav_child", id, "nav_agent dentro de outro objeto nao anda".into(), "deixe o objeto na raiz da cena"); }
            if c.rigidbody.as_ref().is_some_and(|b| b.kind == BodyKind::Static) { add("error", "nav_static", id, "nav_agent com corpo static nao anda".into(), "use kinematic ou dynamic"); }
            let flat = c.rigidbody.as_ref().is_some_and(|b| b.lock_2d);
            let still = |o: &GameObject| o.active && (o.components.tilemap.is_some() || o.components.terrain.is_some() || o.components.collider.as_ref().is_some_and(|k| !k.sensor) && o.components.script.is_none() && o.components.rigidbody.as_ref().is_none_or(|b| b.kind == BodyKind::Static));
            if !flat && !*ground.get_or_insert_with(|| scene.objects.iter().any(still)) { add("error", "nav_no_ground", id, "nao ha chao parado com collider para andar".into(), "ponha \"collider\": {} no chao, sem rigidbody ou com kind static, ou use um terrain"); }
        }
        if let Some(t) = &c.trail && (t.lifetime <= 0.0 || t.width <= 0.0 || t.width_end < 0.0) {
            add("error", "trail_value", id, "valor invalido em trail".into(), "lifetime e width maiores que 0; width_end nao pode ser negativo");
        }
        if let Some(t) = &c.timeline {
            for m in t.problems() { add("error", "timeline_value", id, format!("timeline: {m}"), "corrija a marca indicada"); }
        }
        if let Some(j) = &c.joint {
            let moves = |o: &GameObject| o.components.rigidbody.as_ref().is_some_and(|b| b.kind == BodyKind::Dynamic);
            if c.rigidbody.is_none() { add("error", "joint_body", id, "joint precisa de corpo".into(), "adicione \"rigidbody\": {\"kind\": \"dynamic\"}"); }
            let other = j.to.as_ref().map(|t| (t, by_id.get(t.as_str()).copied()));
            match other {
                Some((t, _)) if t == id => add("error", "joint_self", id, "joint preso em si mesmo".into(), "escolha outro objeto em to"),
                Some((t, None)) => add("error", "missing_joint_target", id, format!("joint.to: '{t}' nao existe"), "corrija to, ou remova para prender no mundo"),
                Some((t, Some(x))) if x.components.rigidbody.is_none() => add("error", "joint_target_body", id, format!("joint.to: '{t}' nao tem corpo"), "adicione rigidbody no outro objeto; static se ele nao se move"),
                _ => {}
            }
            if c.rigidbody.is_some() && !moves(o) && !other.and_then(|(_, x)| x).is_some_and(moves) { add("warning", "joint_static", id, "nenhum dos dois lados do joint se move".into(), "use rigidbody dynamic em pelo menos um"); }
            if j.axis == [0.0; 3] { add("error", "joint_axis", id, "joint.axis nao pode ser zero".into(), "use [0,1,0], [1,0,0] ou [0,0,1]"); }
            if j.min.zip(j.max).is_some_and(|(a, b)| a > b) { add("error", "joint_limits", id, "joint.min maior que joint.max".into(), "troque os dois valores"); }
            if j.length.is_some_and(|l| l < 0.0) || j.spring_hz <= 0.0 || j.spring_damping < 0.0 || [j.break_force, j.motor_force].into_iter().flatten().any(|f| f <= 0.0) {
                add("error", "joint_value", id, "valor invalido em joint".into(), "spring_hz, break_force e motor_force maiores que 0; length e spring_damping nao podem ser negativos");
            }
        }
        if let Some(a) = &c.audio {
            if a.volume < 0.0 || a.pitch <= 0.0 || a.near < 0.0 || a.far < 0.0 || a.falloff <= 0.0 || a.fade_in < 0.0 || !(0.0..=1.0).contains(&a.far_muffle) || a.bpm.is_some_and(|b| b <= 0.0) {
                add("error", "audio_value", id, "valor invalido em audio".into(), "pitch, falloff e bpm maiores que 0; far_muffle de 0 a 1; os outros nao podem ser negativos");
            }
            if a.far > 0.0 && a.near >= a.far { add("error", "audio_distance", id, "audio.near precisa ser menor que audio.far".into(), "near = ate onde toca cheio; far = onde some"); }
            if !a.path.is_empty() && !["ogg", "oga", "wav"].contains(&a.path.rsplit('.').next().unwrap_or("").to_lowercase().as_str()) { add("error", "audio_format", id, format!("'{}' nao e .ogg nem .wav", a.path), "converta o som para .ogg (musica) ou .wav"); }
        }
        if let Some(p) = &c.model_part {
            match by_id.get(p.of.as_str()) {
                None => add("error", "missing_target", id, format!("model_part.of aponta para '{}', que nao existe", p.of), "use o id do objeto que tem o model"),
                Some(o) if o.components.model.is_none() => add("error", "part_no_model", id, format!("'{}' nao tem model", p.of), "use o id do objeto que tem o model"),
                _ => {}
            }
            if c.model.is_some() || c.mesh.is_some() { add("warning", "part_and_model", id, "model_part ja traz a forma: model e mesh aparecem por cima".into(), "tire o model ou o mesh"); }
        }
        if let Some(v) = &c.vehicle {
            if v.wheels.iter().any(|w| w.radius.is_some_and(|r| r <= 0.0) || w.width <= 0.0 || w.grip < 0.0 || w.suspension_hz.is_some_and(|h| h <= 0.0) || [w.suspension_damping, w.suspension_travel].into_iter().flatten().any(|x| x < 0.0)) {
                add("error", "wheel_value", id, "valor invalido numa roda".into(), "radius, width e suspension_hz maiores que 0; grip, suspension_damping e suspension_travel nao podem ser negativos");
            }
            if c.collider.is_none() || c.rigidbody.as_ref().is_none_or(|b| b.kind != BodyKind::Dynamic) {
                add("error", "vehicle_body", id, "vehicle precisa de corpo dinamico e collider".into(), "adicione \"rigidbody\": {\"kind\": \"dynamic\", \"mass\": 1000} e \"collider\": {}");
            }
            if v.wheels.len() < 2 { add("error", "vehicle_wheels", id, "vehicle precisa de pelo menos 2 rodas".into(), "liste as rodas em vehicle.wheels"); }
            // Reboque: anda puxado por uma junta.
            if c.joint.is_none() && !v.wheels.iter().any(|w| w.drive) { add("warning", "vehicle_no_drive", id, "nenhuma roda recebe o motor".into(), "use \"drive\": true nas rodas de tracao"); }
            if [v.wheel_radius, v.max_speed, v.suspension_hz].iter().any(|x| *x <= 0.0) || [v.engine_force, v.brake_force, v.grip, v.suspension_travel, v.suspension_damping, v.slide_grip, v.stability, v.balance].iter().any(|x| *x < 0.0) || v.rpm[0] <= 0.0 || v.rpm[1] <= v.rpm[0] || v.gears.iter().any(|g| *g <= 0.0) || v.gears.windows(2).any(|g| g[1] <= g[0]) || v.engine_curve.windows(2).any(|p| p[1][0] <= p[0][0]) || v.wheels.iter().any(|w| w.radius.is_some_and(|r| r <= 0.0)) {
                add("error", "vehicle_value", id, "valor invalido em vehicle".into(), "wheel_radius, max_speed e suspension_hz maiores que 0; os outros nao podem ser negativos; gears e engine_curve em ordem crescente; rpm = [parado, limite]");
            }
            for w in &v.wheels {
                match by_id.get(w.object.as_str()).copied() {
                    None => add("error", "missing_wheel", id, format!("a roda '{}' nao existe", w.object), "crie o objeto da roda com parent no carro"),
                    Some(x) if x.parent.as_deref() != Some(id) => add("error", "wheel_parent", id, format!("a roda '{}' nao e filha do carro", w.object), "defina parent com o id do carro"),
                    Some(x) if x.components.collider.is_some() => add("warning", "wheel_collider", &x.id, "roda com collider atrapalha a suspensao".into(), "remova o collider da roda"),
                    _ => {}
                }
            }
        }
        if let Some(t) = c.camera.as_ref().and_then(|m| m.follow.as_ref()) && !parents.contains_key(t.as_str()) {
            add("error", "missing_target", id, format!("camera.follow aponta para '{t}', que nao existe"), "corrija o id");
        }
        if let Some(sd) = &c.shader {
            let got = shaders.entry(sd.path.clone()).or_insert_with(|| {
                let p = ops::inside(root, &sd.path)?;
                let src = std::fs::read_to_string(&p).map_err(|_| format!("arquivo '{}' nao existe", sd.path))?;
                crate::shader::check(&src).map_err(|e| e.show(&sd.path))
            });
            match got {
                Err(e) => add("error", "shader_error", id, format!("shader {e}"), "corrija a linha indicada no .wgsl (ou o caminho)"),
                Ok(h) => match crate::shader::values(h, &sd.params).and_then(|_| crate::shader::textures(h, &sd.params)) {
                    Err(e) => add("error", "shader_param", id, format!("{}: {e}", sd.path), "use os nomes e tipos das linhas // @param do arquivo"),
                    Ok(imgs) => for (f, p) in imgs.iter().zip(h.textures()) {
                        let Some(f) = f else { continue };
                        if !ops::inside(root, f).is_ok_and(|x| x.is_file()) { add("warning", "shader_texture", id, format!("{}: parametro '{}': imagem '{f}' nao existe", sd.path, p.name), "corrija o caminho da imagem (textures/arquivo.png) ou use white"); }
                    },
                },
            }
            if c.model.is_none() && c.mesh.is_none() { add("warning", "shader_no_mesh", id, "shader so desenha num objeto com mesh ou model".into(), "ponha o shader no objeto da malha"); }
        }
        if c.materials.is_some() && c.model.is_none() && c.mesh.is_none() { add("warning", "materials_no_model", id, "materials so vale num objeto com model ou mesh".into(), "ponha o materials no objeto do modelo"); }
        if c.visual.is_some() && c.camera.is_none() { add("warning", "visual_no_camera", id, "visual so vale no mesmo objeto da camera".into(), "mova o visual para o objeto da camera"); }
        if let Some(l) = &c.light && l.kind != LightKind::Directional && (l.time_of_day.is_some() || l.target.is_some()) {
            add("warning", "light_sun_only", id, "time_of_day e target so valem em light directional".into(), "use kind directional ou tire esses campos");
        }
        if let Some(r) = &c.camera_rig {
            if c.camera.is_none() { add("error", "rig_without_camera", id, "camera_rig precisa de camera no mesmo objeto".into(), "adicione \"camera\": {}"); }
            for (k, t) in [("follow", &r.follow), ("look_at", &r.look_at), ("focus", &r.focus)] {
                if let Some(t) = t && !parents.contains_key(t.as_str()) {
                    add("error", "missing_target", id, format!("camera_rig.{k} aponta para '{t}', que nao existe"), "corrija o id");
                }
            }
            if let (Some(a), Some(b)) = (r.min, r.max) && (0..3).any(|i| a[i] > b[i]) {
                add("error", "rig_bounds", id, "camera_rig.min passa de camera_rig.max".into(), "troque os dois cantos");
            }
        }
        if let Some(r) = &c.camera_rail {
            if r.points.len() < 2 { add("error", "rail_points", id, "camera_rail tem menos de 2 pontos".into(), "adicione pelo menos 2 pontos em points"); }
            if let Some(t) = &r.look_at && !parents.contains_key(t.as_str()) {
                add("error", "missing_target", id, format!("camera_rail.look_at aponta para '{t}', que nao existe"), "corrija o id");
            }
            if r.duration <= 0.0 { add("error", "rail_duration", id, "camera_rail.duration precisa ser maior que zero".into(), "use os segundos do passeio, como 6"); }
        }
        if let Some(g) = &c.path_graph {
            if g.points.len() < 2 || g.links.is_empty() { add("error", "path_graph_empty", id, "path_graph precisa de pelo menos 2 pontos e 1 ligacao".into(), "preencha points e links: {\"points\": [[0,0,0],[0,0,-20]], \"links\": [{\"a\": 0, \"b\": 1}]}"); }
            if let Some(l) = g.links.iter().find(|l| l.a == l.b || l.a.max(l.b) as usize >= g.points.len()) {
                add("error", "path_graph_link", id, format!("ligacao de {} para {} nao vale: a rede tem os pontos 0 a {}", l.a, l.b, g.points.len().saturating_sub(1)), "use dois pontos diferentes da lista points");
            }
            if g.corner < 0.0 || g.room < 0.0 || g.links.iter().any(|l| l.speed.is_some_and(|v| v <= 0.0)) { add("error", "path_graph_value", id, "valor invalido em path_graph".into(), "corner e room nao podem ser negativos; speed maior que 0"); }
            let tied: std::collections::HashSet<u32> = g.links.iter().flat_map(|l| [l.a, l.b]).collect();
            if let Some(i) = (0..g.points.len() as u32).find(|i| !tied.contains(i)) && !g.links.is_empty() { add("warning", "path_graph_loose", id, format!("o ponto {i} do path_graph nao liga com nenhum"), "ligue o ponto em links ou tire da lista"); }
        }
        if let Some(w) = &c.crowd {
            if !scene.objects.iter().any(|o| o.id == w.graph && o.components.path_graph.is_some()) { add("error", "missing_target", id, format!("crowd.graph '{}' nao e um objeto com path_graph", w.graph), "ponha o id do objeto da rede de caminhos"); }
            if w.templates.is_empty() { add("error", "crowd_templates", id, "crowd sem moldes".into(), "liste em templates os ids dos objetos a copiar (com active false)"); }
            for t in w.templates.iter().chain(&w.around) { if !parents.contains_key(t.as_str()) { add("error", "missing_target", id, format!("crowd aponta para '{t}', que nao existe"), "corrija o id"); } }
            if w.near < 0.0 || w.far <= w.near || w.speed[0] <= 0.0 || w.speed[1] < w.speed[0] || w.count > 2000 { add("error", "crowd_value", id, "valor invalido em crowd".into(), "far maior que near, speed [minima, maxima] acima de 0 e count ate 2000"); }
        }
        if let Some(v) = &c.camera_view {
            if let Some(t) = &v.follow && !parents.contains_key(t.as_str()) { add("error", "missing_target", id, format!("camera_view.follow aponta para '{t}', que nao existe"), "corrija o id"); }
            if !v.border_color.is_empty() && parse_color(&v.border_color).is_none() { add("error", "bad_color", id, format!("cor invalida '{}'", v.border_color), "use #rrggbb ou #rrggbbaa"); }
            if v.size.iter().any(|x| *x <= 0.0) || v.fps < 0.0 || !(16..=2048).contains(&v.resolution) || v.orthographic.is_some_and(|h| h <= 0.0) {
                add("error", "camera_view_value", id, "valor invalido em camera_view".into(), "size e orthographic maiores que 0, fps nao negativo e resolution de 16 a 2048");
            }
        }
    }
    match scene.objects.iter().filter(|o| o.active && o.components.camera.is_some()).count() {
        0 => add("error", "no_camera", "", "a cena nao tem camera ativa".into(), "crie um objeto com \"camera\": {}"),
        1 => {}
        // Com camera_rig, as outras cameras sao pontos de vista para camera_to.
        _ if scene.objects.iter().any(|o| o.active && o.components.camera_rig.is_some()) => {}
        _ => add("warning", "many_cameras", "", "mais de uma camera ativa; so a primeira aparece".into(), "deixe uma ativa"),
    }
    if !scene.objects.iter().any(|o| o.active && o.components.light.is_some()) && scene.objects.iter().any(|o| o.components.mesh.is_some()) {
        add("warning", "no_light", "", "a cena nao tem luz".into(), "crie uma light directional");
    }
    let shadows = scene.objects.iter().filter(|o| o.active && o.components.light.as_ref().is_some_and(|l| l.shadows)).count();
    if shadows > 1 { add("warning", "mobile_shadows", "", format!("{shadows} luzes com sombra pesam no celular"), "deixe sombra so na luz principal"); }
    let langs = crate::lang::Langs::load(root, &ops::load_project(root).map(|p| p.main_language).unwrap_or_else(|_| "pt".into()));
    for (id, key, at) in keys.into_iter().filter(|(_, k, _)| !langs.has(k)) {
        let fix = if langs.tables.is_empty() { format!("crie idiomas/pt.json com \"{key}\": \"texto\"") } else { format!("adicione \"{key}\" em idiomas/{}.json", langs.main) };
        add("warning", "translation_unknown_key", &id, format!("{at}a chave '{key}' nao existe em nenhum idioma; na tela aparece [{key}]"), &fix);
    }
    for (code, miss) in langs.missing() {
        let list = if miss.len() > 8 { format!("{} e mais {}", miss[..8].join(", "), miss.len() - 8) } else { miss.join(", ") };
        add("warning", "translation_missing", "", format!("faltam {} chaves em idiomas/{code}.json: {list}; aparece o texto em {}", miss.len(), langs.main), &format!("traduza as chaves em idiomas/{code}.json"));
    }
    out.extend(styles(root, scene));
    out.extend(lightmap_issues(root, scene));
    out
}

/// Luz assada (peca 30): objeto `static` que nao recebe luz e assado que ficou velho.
fn lightmap_issues(root: &Path, scene: &Scene) -> Vec<Issue> {
    let mut out = vec![];
    let fixed: Vec<&GameObject> = scene.objects.iter().filter(|o| o.active && o.fixed).collect();
    for o in &fixed {
        let c = &o.components;
        let why = match (&c.mesh, &c.model) {
            (Some(m), _) if !matches!(m.shape, Shape::Box | Shape::Plane | Shape::Sphere) => Some("a forma nao tem segundo UV".to_string()),
            (None, Some(m)) if crate::glb::has_uv1(&root.join(&m.path)) == Some(false) => Some(format!("o modelo {} nao tem segundo UV (TEXCOORD_1)", m.path)),
            (None, None) => Some("so forma ou modelo recebem luz assada".to_string()),
            _ => None,
        };
        if let Some(why) = why { out.push(Issue { level: "warning", code: "lightmap_no_uv", object: o.id.clone(), message: format!("{why}: fica com luz em tempo real"), fix: "use caixa, plano ou esfera, ou exporte o modelo com o segundo UV".into() }); }
    }
    if crate::lightmap::wanted(scene) {
        let s = ops::load_project(root).map(|p| p.lightmap).unwrap_or_default();
        let h = crate::lightmap::hash(scene, &s);
        let fresh = std::fs::read_dir(root.join(crate::lightmap::DIR)).into_iter().flatten().flatten()
            .any(|d| std::fs::read(d.path().join("mapa.lightmap.json")).ok().and_then(|b| serde_json::from_slice::<crate::lightmap::Map>(&b).ok()).is_some_and(|m| m.hash == h));
        if !fresh { out.push(Issue { level: "warning", code: "lightmap_old", object: String::new(), message: "a luz assada esta velha ou nao foi assada: objetos static ou luzes baked mudaram".into(), fix: "asse de novo (editor: Luz, Assar luz)".into() }); }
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
    for e in bad { add("error", "style_file", "", e, "corrija o arquivo em styles/ (formato em docs/KIT_TELAS.md)"); }
    let mut seen = HashSet::new();
    for (id, comp, name) in &used {
        let Some((key, s)) = book.find(name) else {
            let hint = book.closest(name).map(|n| format!("; quis dizer '{n}'?")).unwrap_or_default();
            add("error", "unknown_style", id, format!("{comp}.style: o estilo '{name}' nao existe em styles/ nem na biblioteca{hint}"), "use um nome de styles/ ou da biblioteca (style_list)");
            continue;
        };
        if !seen.insert(key.to_string()) { continue; }
        for m in book.check(key) { add("error", "style_color", id, m, "adicione a cor no tema ou corrija o nome"); }
        for f in s.files() {
            if root.join(f).is_file() || crate::style::library_image(f).is_some() { continue; }
            add("error", "missing_file", id, format!("estilo '{key}': arquivo '{f}' nao existe"), "ponha o arquivo no projeto ou corrija o caminho no estilo");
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

/// Erro de sintaxe de um script, com linha e coluna.
pub fn script_error(path: &Path) -> Option<String> {
    let src = match std::fs::read_to_string(path) { Ok(s) => s, Err(e) => return Some(e.to_string()) };
    syntax_error(&src)
}
/// Limites de memoria dos scripts: um texto, lista ou recursao sem fim vira erro em vez de travar o
/// aparelho. O motor e a checagem de sintaxe usam os mesmos.
pub fn limit(e: &mut rhai::Engine) {
    e.set_max_string_size(65_536);
    e.set_max_array_size(10_000);
    e.set_max_map_size(10_000);
    e.set_max_call_levels(64);
    e.set_max_expr_depths(64, 32);
}

pub fn syntax_error(src: &str) -> Option<String> {
    let mut e = rhai::Engine::new();
    limit(&mut e);
    e.compile(src).err().map(|e| parse_error(&e))
}

/// Erro de compilacao do Rhai em portugues, com "(line N, position M)".
pub fn parse_error(e: &rhai::ParseError) -> String {
    let pos = if e.1.is_none() { String::new() } else { format!(" ({})", e.1) };
    format!("{}{pos}", pt(&e.0))
}

/// Erro de execucao de um script em portugues, com a posicao no formato que o editor le
/// ("(line N, position M)"). Tira os tipos internos do Rhai da mensagem.
pub fn runtime_error(e: &rhai::EvalAltResult) -> String {
    use rhai::EvalAltResult as E;
    let pos = e.position();
    let at = if pos.is_none() { String::new() } else { format!(" ({pos})") };
    let m = match e {
        E::ErrorInFunctionCall(f, _, inner, _) if !f.starts_with("on_") => return format!("dentro de {f}(): {}", runtime_error(inner)),
        E::ErrorInFunctionCall(_, _, inner, _) => return runtime_error(inner),
        E::ErrorFunctionNotFound(sig, _) => {
            // sig vem como "nome (tipo, tipo | tipo, ...)"
            let name = sig.split([' ', '(']).next().unwrap_or(sig);
            let args = sig.split_once('(').map(|(_, a)| a.trim_end_matches(')')).filter(|a| !a.trim().is_empty()).map_or(0, |a| a.split(',').count());
            let same: Vec<String> = crate::script_api::FUNCS.iter().filter(|f| f.name == name).map(|f| f.signature()).collect();
            if !same.is_empty() { format!("{name} não recebe {args} valor(es) desse tipo. Use {}", same.join(" ou ")) }
            else if let Some(n) = crate::rhai_lex::near(name) { format!("a função {name} não existe. Quis dizer {n}?") }
            else { format!("a função {name} não existe (nem no script, nem na API da Forja)") }
        }
        E::ErrorVariableNotFound(v, _) => format!("a variável '{v}' não existe aqui. Crie com let {v} = ... ou guarde em this.{v} para usar em outra função"),
        E::ErrorPropertyNotFound(p, _) => format!("o campo '{p}' não existe"),
        E::ErrorUnboundThis(_) => "this não existe aqui. Para usar this dentro de outra função do script, chame com this na frente: this.minha_funcao()".into(),
        E::ErrorMismatchDataType(want, got, _) => format!("esperava {}, veio {}", tipo(want), tipo(got)),
        E::ErrorArithmetic(m, _) if m.contains("zero") => "divisão por zero".into(),
        E::ErrorArrayBounds(n, i, _) => format!("a lista tem {n} item(ns) e o índice {i} está fora"),
        E::ErrorIndexNotFound(i, _) => format!("a chave {i} não existe"),
        E::ErrorTooManyOperations(_) => "o script demorou demais neste quadro (loop sem fim?) e foi parado".into(),
        E::ErrorStackOverflow(_) => "uma função chamou a si mesma vezes demais e foi parada".into(),
        E::ErrorDataTooLarge(what, _) => format!("{what} grande demais"),
        E::ErrorAssignmentToConstant(c, _) => format!("não dá para mudar a constante {c}"),
        E::ErrorRuntime(v, _) => format!("erro: {v}"),
        E::ErrorParsing(p, _) => pt(p),
        other => { let s = other.to_string(); return s; }
    };
    format!("{m}{at}")
}

/// Nome de tipo do Rhai em palavras simples.
fn tipo(t: &str) -> &str {
    match t.rsplit("::").next().unwrap_or(t) {
        "f32" | "f64" | "float" => "número com vírgula",
        "i64" | "i32" | "int" => "número inteiro",
        "ImmutableString" | "String" | "&str" | "string" => "texto",
        "bool" => "verdadeiro/falso",
        "()" => "nada",
        "Array" | "array" => "lista",
        "Map" | "map" => "mapa",
        _ => t,
    }
}

/// Erro de sintaxe do Rhai em portugues. A posicao continua "(line N, position M)", que o editor e
/// a IA leem; o que nao tiver traducao sai como o Rhai escreveu.
fn pt(e: &rhai::ParseErrorType) -> String {
    use rhai::{LexError as L, ParseErrorType as P};
    let quoted = |d: &str| d.split('\'').nth(1).unwrap_or("").to_string();
    match e {
        P::UnexpectedEOF => "O script termina no meio: falta fechar algum '}', ')' ou ']'".into(),
        P::BadInput(L::UnexpectedInput(s)) => format!("'{s}' não era esperado aqui"),
        P::BadInput(L::UnterminatedString) => "Texto sem aspas de fechamento: feche com \" na mesma linha".into(),
        P::BadInput(L::MalformedNumber(s)) => format!("Número inválido: '{s}'"),
        P::BadInput(L::MalformedIdentifier(s)) => format!("Nome inválido: '{s}'. Use letras, números e _"),
        P::BadInput(L::MalformedEscapeSequence(s)) => format!("Sequência com \\ inválida: '{s}'"),
        P::BadInput(L::ImproperSymbol(s, d)) if d.is_empty() => format!("Símbolo inválido: '{s}'"),
        P::UnknownOperator(s) => format!("Operador desconhecido: '{s}'"),
        P::MissingToken(t, d) => {
            let n = quoted(d);
            let onde = [
                ("separate the arguments", format!("entre os valores passados para {n}(…)")),
                ("close the arguments list", format!("para fechar a chamada de {n}(…)")),
                ("start arguments list", "para abrir a chamada da função".into()),
                ("separate the parameters", format!("entre os parâmetros de {n}")),
                ("close the parameters list", format!("para fechar os parâmetros de {n}")),
                ("terminate this statement", "no fim desta instrução".into()),
                ("start a statement block", "para abrir o bloco".into()),
                ("terminate this block", "para fechar o bloco".into()),
                ("items of this array", "entre os itens da lista".into()),
                ("end this array", "para fechar a lista".into()),
                ("items of this object map", "entre os campos do mapa".into()),
                ("end this object map", "para fechar o mapa".into()),
                ("matching (", "para fechar o '('".into()),
                ("matching [", "para fechar o '['".into()),
            ].into_iter().find(|(k, _)| d.contains(k)).map(|(_, v)| v);
            match onde { Some(o) => format!("Falta '{t}' {o}"), None => format!("Falta '{t}' {d}") }
        }
        P::MissingSymbol(s) if s.is_empty() => "Falta um símbolo aqui".into(),
        P::ExprExpected(s) => format!("Falta uma expressão ({s}) aqui"),
        P::VariableExpected => "Falta o nome da variável".into(),
        P::PropertyExpected => "Falta o nome do campo depois do '.'".into(),
        P::Reserved(s) => format!("Palavra reservada da linguagem: '{s}'. Escolha outro nome"),
        P::ForbiddenVariable(s) => format!("Este nome não pode ser usado em variável: '{s}'"),
        P::DuplicatedVariable(s) => format!("Variável repetida: '{s}'"),
        P::DuplicatedProperty(s) => format!("Campo repetido no mapa: '{s}'"),
        P::FnDuplicatedDefinition(s, n) => format!("A função {s} com {n} parâmetro(s) já existe neste script"),
        P::FnMissingName => "Falta o nome da função depois de 'fn'".into(),
        P::FnMissingParams(s) => format!("Faltam os parênteses dos parâmetros de {s}: fn {s}() {{ … }}"),
        P::FnDuplicatedParam(s, a) => format!("Parâmetro '{a}' repetido em {s}"),
        P::FnMissingBody(s) => format!("Falta o bloco {{ … }} da função {s}"),
        P::WrongFnDefinition => "Funções 'fn' ficam fora de outras funções e blocos".into(),
        P::AssignmentToConstant(s) => format!("Não dá para mudar a constante {s}"),
        P::AssignmentToInvalidLHS(_) => "Não dá para guardar um valor aqui: o lado esquerdo do '=' precisa ser uma variável ou campo".into(),
        P::LoopBreak => "'break' só funciona dentro de um loop".into(),
        P::ExprTooDeep => "Expressão complicada demais: quebre em partes menores".into(),
        P::MismatchedType(r, a) => format!("Esperava {r}, veio {a}"),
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
        std::fs::write(root.join("scripts/a.rhai"), "fn on_start() {\n  log(t(\"fase.n\", #{n: 1}));\n  log(t(\"sumiu\"));\n}\n").unwrap();
        crate::lang::set(&root, "pt", json!({"fase.n": "Fase {n}", "titulo": "Título"}).as_object().unwrap()).unwrap();
        crate::lang::set(&root, "en", json!({"fase.n": "Level {n}"}).as_object().unwrap()).unwrap();
        let s: Scene = serde_json::from_value(json!({"objects": [{"id": "cam", "components": {"camera": {}}},
            {"id": "hud", "components": {"text": {"text": "@nada"}, "script": {"path": "scripts/a.rhai"}}}]})).unwrap();
        let v = validate(&root, &s);
        let codes: Vec<_> = v.iter().filter(|i| i.code.starts_with("translation")).map(|i| (i.code, i.object.as_str(), i.message.as_str())).collect();
        assert!(codes.iter().any(|(c, o, m)| *c == "translation_unknown_key" && *o == "hud" && m.contains("'nada'")), "{codes:?}");
        assert!(codes.iter().any(|(c, _, m)| *c == "translation_unknown_key" && m.starts_with("scripts/a.rhai:3: ") && m.contains("'sumiu'")), "{codes:?}");
        assert!(codes.iter().any(|(c, _, m)| *c == "translation_missing" && m.contains("en.json: titulo")), "{codes:?}");
        assert_eq!(codes.len(), 3, "{codes:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn runtime_errors_in_portuguese() {
        let mut e = rhai::Engine::new();
        e.register_fn("set_position", |_: &str, _: f32, _: f32, _: f32| ());
        let run = |src: &str| runtime_error(&e.run(src).unwrap_err());
        let m = run("set_postion(\"a\", 1.0, 2.0, 3.0);");
        assert_eq!(m, "a função set_postion não existe. Quis dizer set_position? (line 1, position 1)");
        assert!(run("set_position(\"a\", 1.0);").starts_with("set_position não recebe 2 valor(es) desse tipo. Use set_position(id, x, y, z)"), "{}", run("set_position(\"a\", 1.0);"));
        assert!(run("fn f() { vidas + 1 } f();").starts_with("dentro de f(): a variável 'vidas' não existe"), "{}", run("fn f() { vidas + 1 } f();"));
        assert!(run("let a = [1]; a[3]").starts_with("a lista tem 1 item(ns)"));
    }
    #[test]
    fn syntax_errors_in_portuguese() {
        let e = syntax_error("fn on_start() {\n    set_var(\"vidas\" 3);\n}").unwrap();
        assert!(e.starts_with("Falta ',' entre os valores passados para set_var(…)"), "{e}");
        assert!(e.ends_with("(line 2, position 21)"), "{e}");
        assert!(syntax_error("fn on_start() {").unwrap().contains("Falta '}' para fechar o bloco"));
        assert!(syntax_error("let x = \"oi;").unwrap().contains("aspas"));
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
        assert!(v.iter().any(|i| i.object == "vazio" && i.message.contains("nem sprite")), "{v:?}");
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
            json!({"id":"tocha","components":{"light":{"kind":"point","intensity":1000,"time_of_day":12}}})]).unwrap();
        let issues = validate(Path::new("/"), &s);
        let of = |c: &str| issues.iter().filter(|i| i.code == c).map(|i| i.object.as_str()).collect::<Vec<_>>();
        assert_eq!(of("visual_no_camera"), ["solto"]);
        assert_eq!(of("light_sun_only"), ["tocha"]);
    }
}
