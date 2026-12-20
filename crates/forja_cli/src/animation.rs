//! `animation` tool (MCP and CLI): creates animations for anything. A model with bones or pieces gets a .glb in
//! animations/ (forja_import::animate); an object without a model gets a `timeline` on it and on its children.
use crate::api::{self, Res, writing};
use forja_core::{GameObject, RunPlan, files, glb, live, ops, timeline};
use forja_import::animate::{self, Animation, Field, Rig, Track, Unit};
use serde::Deserialize;
use serde_json::json;
use std::path::Path;

#[derive(Deserialize, schemars::JsonSchema, Default)]
#[serde(deny_unknown_fields, default)]
pub struct AnimationCall {
    /// inspect (parts a model or object has, with positions and the direction each one points: call it first),
    /// library (ready-made animations), create (writes the animation; the same name replaces it), get (the tracks of an
    /// animation, to change it), preview (pictures of a model playing it)
    pub action: String,
    /// Model file, like models/hero.glb. Or use scene and object
    pub model: Option<String>,
    /// Scene of the object
    pub scene: Option<String>,
    /// Object id. With a model, create also adds the animation to it; without one, the movement goes in its timeline
    pub object: Option<String>,
    /// Animation name, also the file name: animations/<name>.glb. Letters, digits, _ and -
    pub name: String,
    /// create: starts from a library animation (walk, run, idle, jump, wave) or one already in the project. Your tracks
    /// replace the ones with the same part and field; a track with "keys": [] only removes
    pub from: Option<String>,
    /// Length. With from, the whole animation gets faster or slower (your own tracks use the new times)
    pub seconds: Option<f32>,
    /// true = the end joins the start (walk, idle). Default false, or the one in from
    #[serde(rename = "loop")]
    pub looped: Option<bool>,
    /// What 1 means in move and reach: meters (default) or leg (the leg of this model). The default is the one in from
    pub unit: Option<Unit>,
    pub tracks: Vec<Track>,
    /// create with scene and object: the object starts the scene playing it
    pub play: bool,
    /// create on a model: also returns the preview pictures (takes a few seconds)
    pub preview: bool,
}

/// What the call points to: the model file and, when it came from a scene, the object.
struct Target { model: Option<String>, object: Option<(String, GameObject, Vec<GameObject>)> }

fn target(root: &Path, a: &AnimationCall) -> Result<Target, String> {
    match (&a.model, &a.scene, &a.object) {
        (Some(m), None, None) => Ok(Target { model: Some(m.clone()), object: None }),
        (None, Some(s), Some(id)) => {
            let scene = ops::load_scene(root, s)?;
            let o = scene.objects.iter().find(|o| &o.id == id).cloned().ok_or_else(|| format!("object '{id}' does not exist in scene '{s}'"))?;
            // The object and everything inside it.
            let mut inside = vec![o.id.clone()];
            loop {
                let more: Vec<String> = scene.objects.iter().filter(|x| !inside.contains(&x.id) && x.parent.as_ref().is_some_and(|p| inside.contains(p))).map(|x| x.id.clone()).collect();
                if more.is_empty() { break; }
                inside.extend(more);
            }
            let kids = scene.objects.into_iter().filter(|x| x.id != *id && inside.contains(&x.id)).collect();
            Ok(Target { model: o.components.model.as_ref().map(|m| m.path.clone()), object: Some((s.clone(), o, kids)) })
        }
        _ => Err("say what to animate: \"model\": \"models/hero.glb\", or \"scene\" and \"object\" together".into()),
    }
}
fn index(root: &Path, file: &str) -> Res {
    let p = ops::inside(root, file)?;
    if !p.is_file() { return Err(format!("{file} does not exist; project_info lists the files")); }
    forja_import::glb_index(&p).ok_or_else(|| format!("{file} is not a .glb or .gltf model; bring it in with the import tool"))
}
fn rig(root: &Path, file: &str) -> Result<Rig, String> { Rig::new(&index(root, file)?).map_err(|e| format!("{file}: {e}")) }
fn file_of(name: &str) -> Result<String, String> {
    let ok = !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'));
    if ok { Ok(format!("animations/{name}.glb")) } else { Err(format!("invalid name '{name}': use letters, digits, _ or -, like \"walk\"")) }
}
/// Written by this tool: the tracks come back from the file itself.
fn written(root: &Path, name: &str) -> Result<Option<Animation>, String> {
    let file = file_of(name)?;
    if !ops::inside(root, &file)?.is_file() { return Ok(None); }
    animate::source(&index(root, &file)?).map(|s| Some(s.1)).ok_or_else(|| format!("{file} was made in a 3D program, so it has no tracks to read or change; use another name"))
}

/// The animation asked for, and the tracks that came from `from` (the model may not have all their parts).
fn compose(root: &Path, a: &AnimationCall, rig: Option<&Rig>) -> Result<(Animation, Vec<bool>), String> {
    let mut base = match &a.from {
        None => Animation { seconds: a.seconds.ok_or("\"seconds\" is missing: the length of the animation")?, looped: a.looped.unwrap_or(false), unit: a.unit.unwrap_or_default(), tracks: vec![] },
        Some(n) => match written(root, n)? {
            Some(x) => x,
            None => animate::library(n).ok_or_else(|| format!("there is no animation '{n}' in the project or the library ({})", names()))?,
        },
    };
    if let Some(s) = a.seconds { if !(s > 0.0 && s.is_finite()) { return Err("seconds must be above 0".into()); } base.stretch(s); }
    if let Some(l) = a.looped { base.looped = l; }
    if let Some(u) = a.unit.filter(|u| *u != base.unit) {
        let leg = rig.and_then(|r| r.leg).ok_or("the model has no legs to measure, so the unit cannot change; leave \"unit\" out")?;
        base.scale_distances(if u == Unit::Meters { leg } else { 1.0 / leg });
        base.unit = u;
    }
    let same = |x: &str, y: &str| x == y || rig.is_some_and(|r| r.find(x).is_some() && r.find(x) == r.find(y));
    for t in &a.tracks {
        base.tracks.retain(|b| !(b.field == t.field && same(&b.part, &t.part)));
        // The other side of a mirrored track was written by hand: the mirror leaves.
        for b in &mut base.tracks {
            if b.field == t.field && b.mirror.is_some() && rig.is_some_and(|r| r.other(&b.part).is_some() && r.other(&b.part) == r.find(&t.part)) { b.mirror = None; }
        }
    }
    let mut lenient = vec![true; base.tracks.len()];
    for t in a.tracks.iter().filter(|t| a.from.is_none() || !t.keys.is_empty()) { base.tracks.push(t.clone()); lenient.push(false); }
    Ok((base, lenient))
}
fn names() -> String { animate::LIBRARY.iter().map(|l| l.0).collect::<Vec<_>>().join(", ") }

pub fn animation(root: &Path, by: &str, a: AnimationCall) -> Res {
    ops::load_project(root)?;
    match a.action.as_str() {
        "library" => Ok(json!({"animations": animate::LIBRARY.iter().map(|(n, _)| { let x = animate::library(n).unwrap(); json!({"name": n, "seconds": x.seconds, "loop": x.looped}) }).collect::<Vec<_>>(),
            "hint": "create with \"from\": \"walk\" puts one on your character (any model with two legs); get with \"name\": \"walk\" shows its tracks, a good example to write others"})),
        "inspect" => inspect(root, &a),
        "get" => {
            let x = match written(root, &a.name)? { Some(x) => x, None => animate::library(&a.name).ok_or_else(|| format!("there is no animation '{}' in the project or the library ({})", a.name, names()))? };
            let mut v = serde_json::to_value(x).map_err(|e| e.to_string())?;
            v["name"] = json!(a.name);
            Ok(v)
        }
        "create" => create(root, by, &a),
        "preview" => {
            let t = target(root, &a)?;
            let model = t.model.ok_or("preview is for models. For an object without one, use run with closeups of the object at some frames")?;
            let file = file_of(&a.name)?;
            if !ops::inside(root, &file)?.is_file() { return Err(format!("{file} does not exist; create it first")); }
            preview(root, &model, &file)
        }
        other => Err(format!("action '{other}' does not exist. Use inspect, library, create, get or preview")),
    }
}

fn inspect(root: &Path, a: &AnimationCall) -> Res {
    let t = target(root, a)?;
    if let Some(m) = &t.model {
        let mut v = rig(root, m)?.describe();
        v["model"] = json!(m);
        v["model_animations"] = json!(glb::animations(&ops::inside(root, m)?).unwrap_or_default());
        if let Some((_, o, _)) = &t.object { v["animations_from"] = json!(o.components.model.as_ref().map(|m| m.animations_from.clone())); }
        return Ok(v);
    }
    let (_, o, kids) = t.object.unwrap();
    let part = |x: &GameObject, name: &str| json!({"part": name, "position": x.position, "rotation": x.rotation, "scale": x.scale, "timeline": x.components.timeline.is_some()});
    Ok(json!({"skeleton": false, "parts": std::iter::once(part(&o, "")).chain(kids.iter().map(|k| part(k, &k.id))).collect::<Vec<_>>(),
        "hint": "the object has no model: \"\" is the object itself and the others are its children. Use turn, move and scale; the movement goes in their timelines"}))
}

fn create(root: &Path, by: &str, a: &AnimationCall) -> Res {
    let t = target(root, a)?;
    // A model moved as a whole (spinning coin, floating platform) needs no bones: the timeline of the object does it.
    let whole = a.from.is_none() && !a.tracks.is_empty() && a.tracks.iter().all(|t| t.part.is_empty());
    let Some(model) = t.model.filter(|_| !(whole && t.object.is_some())) else { return on_timeline(root, by, a, t.object.unwrap()) };
    if a.play && t.object.is_none() { return Err("play needs \"scene\" and \"object\" instead of \"model\"".into()); }
    let file = file_of(&a.name)?;
    let path = ops::inside(root, &file)?;
    if glb::animations(&ops::inside(root, &model)?).is_some_and(|n| n.contains(&a.name)) { return Err(format!("{model} already has its own animation '{}', and that one would play; use another name", a.name)); }
    written(root, &a.name)?;
    let rig = rig(root, &model)?;
    if a.tracks.iter().any(|t| t.part.is_empty()) { return Err("part \"\" is the whole object, not a part of the model: animate it in a separate call, with scene and object and only that part".into()); }
    let (anim, lenient) = compose(root, a, Some(&rig))?;
    let (bytes, rep) = animate::bake(&rig, &a.name, &anim, &|i| lenient.get(i).copied().unwrap_or(false))?;
    let mut out = serde_json::to_value(&rep).map_err(|e| e.to_string())?;
    {
        let _w = writing();
        if path.exists() { out["old_in_trash"] = json!(files::trash(root, &file)?); }
        if let Some(d) = path.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        std::fs::write(&path, &bytes).map_err(|e| format!("could not save {file}: {e}"))?;
        live::net::send(root, by, live::Change::Asset { path: file.clone() });
    }
    out["file"] = json!(file);
    out["bytes"] = json!(bytes.len());
    if rig.backwards() { out["facing"] = json!("the character looks to +Z, and forward is -Z: it would walk backwards. Turn the object 180 degrees or import the model again with turn_around true"); }
    if let Some((scene, o, _)) = &t.object {
        let m = o.components.model.as_ref().unwrap();
        let mut from = m.animations_from.clone();
        if !from.contains(&file) { from.push(file.clone()); }
        let mut patch = json!({"animations_from": from});
        if a.play { patch["animation"] = json!(a.name); }
        let upsert = json!({"id": o.id, "components": {"model": patch}});
        let e = api::scene_edit(root, by, api::SceneEdit { scene: scene.clone(), upsert: vec![upsert.as_object().unwrap().clone()], ..Default::default() })?;
        out["object"] = json!(o.id);
        if let Some(i) = e.get("issues") { out["issues"] = i.clone(); }
        out["hint"] = json!(format!("in a script: play_animation(\"{}\", \"{}\"), or play_once to play it once", o.id, a.name));
    } else {
        out["hint"] = json!(format!("add \"{file}\" to model.animations_from of each object that plays it; in a script: play_animation(id, \"{}\")", a.name));
    }
    if a.preview {
        match preview(root, &model, &file) { Ok(p) => out["screenshots"] = p["screenshots"].clone(), Err(e) => out["preview_error"] = json!(e) }
    }
    Ok(out)
}

/// Object without a model: the tracks become the timelines of the object and its children.
fn on_timeline(root: &Path, by: &str, a: &AnimationCall, (scene, o, kids): (String, GameObject, Vec<GameObject>)) -> Res {
    if a.preview { return Err("preview is for models. For this object, use run with closeups of it at some frames".into()); }
    if a.from.is_some() { return Err("from is for models with bones or pieces; write the tracks of this object (see inspect)".into()); }
    if a.unit == Some(Unit::Leg) { return Err("unit leg is for models with legs; use meters".into()); }
    let (anim, _) = compose(root, a, None)?;
    let bad = anim.problems();
    if !bad.is_empty() { return Err(bad.join("; ")); }
    let mut by_part: Vec<(&GameObject, Vec<timeline::TimelineTrack>)> = vec![];
    for t in &anim.tracks {
        let x = std::iter::once(&o).chain(&kids).find(|x| x.id == t.part || (t.part.is_empty() && x.id == o.id))
            .ok_or_else(|| format!("'{}' is not inside '{}'. Use \"\" for the object itself{}", t.part, o.id, kids.iter().map(|k| format!(", {}", k.id)).collect::<String>()))?;
        if t.mirror.is_some() { return Err("mirror is for models; write the track of the other side too".into()); }
        let (field, rest, times) = match t.field {
            Field::Turn => (timeline::Field::Rotation, x.rotation, false), Field::Move => (timeline::Field::Position, x.position, false), Field::Scale => (timeline::Field::Scale, x.scale, true),
            _ => return Err(format!("'{}': point and reach are for models with bones; use turn or move", t.part)),
        };
        let keys = anim.closed(t).into_iter().map(|k| { let v = k.value.v(); timeline::Keyframe { time: k.time, value: timeline::KeyValue::Vector(std::array::from_fn(|i| if times { rest[i] * v[i] } else { rest[i] + v[i] })), curve: k.curve.unwrap_or_default() } }).collect();
        let at = by_part.iter().position(|p| p.0.id == x.id).unwrap_or_else(|| { by_part.push((x, vec![])); by_part.len() - 1 });
        if by_part[at].1.iter().any(|t| t.field == field) { return Err(format!("'{}' has the same field twice; keep one track", x.id)); }
        by_part[at].1.push(timeline::TimelineTrack { field, keys });
    }
    let ids: Vec<String> = by_part.iter().map(|p| p.0.id.clone()).collect();
    let replaced: Vec<&String> = by_part.iter().filter(|p| p.0.components.timeline.is_some()).map(|p| &p.0.id).collect();
    let upsert = by_part.iter().map(|(x, tracks)| json!({"id": x.id, "components": {"timeline": {"autoplay": a.play, "looped": anim.looped, "tracks": tracks}}}).as_object().unwrap().clone()).collect();
    let e = api::scene_edit(root, by, api::SceneEdit { scene, upsert, ..Default::default() })?;
    let mut out = json!({"seconds": anim.seconds, "timelines": ids, "plays_on_its_own": a.play,
        "hint": format!("in a script: {}", ids.iter().map(|i| format!("play_timeline(\"{i}\")")).collect::<Vec<_>>().join("; "))});
    if !replaced.is_empty() { out["replaced"] = json!(replaced); }
    if let Some(i) = e.get("issues") { out["issues"] = i.clone(); }
    if let Some(h) = e.get("history") { out["history"] = h.clone(); }
    Ok(out)
}

/// Eight moments of the animation in one picture: each one from the side and from the front. Runs in a project of its own,
/// so nothing of the game (scripts, light, other objects) gets in the way.
fn preview(root: &Path, model: &str, file: &str) -> Res {
    const SHOTS: u32 = 8;
    let rig = rig(root, model)?;
    let j = index(root, file)?;
    let clip = j["animations"][0]["name"].as_str().ok_or_else(|| format!("{file} has no animation"))?.to_string();
    let secs = j["animations"][0]["samplers"].as_array().into_iter().flatten().filter_map(|s| j["accessors"][s["input"].as_u64()? as usize]["max"][0].as_f64()).fold(0.05, f64::max);
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let tmp = std::env::temp_dir().join(format!("forja-animation-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let _clean = Clean(tmp.clone());
    ops::create_project(&tmp, "Preview", "com.forja.preview")?;
    let copy = |rel: &str| -> Result<(), String> {
        let to = tmp.join(rel);
        std::fs::create_dir_all(to.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::copy(ops::inside(root, rel)?, to).map(|_| ()).map_err(|e| format!("{rel}: {e}"))
    };
    copy(model)?;
    copy(file)?;
    // A .gltf keeps its data and images in files beside it.
    let m = index(root, model)?;
    for u in ["buffers", "images"].iter().flat_map(|k| m[*k].as_array().into_iter().flatten()).filter_map(|x| x["uri"].as_str()).filter(|u| !u.starts_with("data:")) {
        copy(&model.rsplit_once('/').map_or(u.to_string(), |d| format!("{}/{u}", d.0)))?;
    }
    let size: [f32; 3] = std::array::from_fn(|i| rig.high[i] - rig.low[i]);
    let big = (size[0].hypot(size[2])).max(size[1]).max(0.01);
    let (mid, gap) = (rig.low[1] + size[1] / 2.0, big * 0.6);
    // Lids, doors and drawers leave the model: more room around it.
    let far = if rig.skinned() { 4.2 } else { 6.0 };
    let object = |id: &str, x: f32, turn: f32| json!({"id": id, "position": [x, 0, 0], "rotation": [0, turn, 0], "components": {"model": {"path": model, "animation": clip, "animations_from": [file]}}});
    let scene = json!({"settings": {}, "objects": [
        object("side", -gap, -90.0), object("front", gap, -145.0),
        {"id": "floor", "position": [0, rig.low[1] - big * 0.01, 0], "components": {"mesh": {"shape": "box", "color": "#8a8f98"}}, "scale": [big * 6.0, big * 0.02, big * 3.0]},
        {"id": "sun", "position": [big, big * 3.0, big * 2.0], "components": {"light": {"kind": "directional", "intensity": 9000}}},
        {"id": "camera", "position": [0, mid + big * 0.06 * far, big * far], "rotation": [-3.4, 0, 0], "components": {"camera": {"fov": 24}}}]});
    let s = ops::parse_scene(&tmp, &scene.to_string())?;
    ops::save_scene(&tmp, "animation_preview", &s)?;
    let cycle = (secs * 60.0).max(1.0);
    let start = (60.0 / cycle).ceil() * cycle;
    let shots: Vec<u32> = (0..SHOTS).map(|i| (start + cycle * i as f64 / SHOTS as f64).round() as u32 + 1).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    let plan = RunPlan { scene: Some("animation_preview".into()), frames: shots[shots.len() - 1] + 1, screenshots: shots, screen: [480, 320], ..Default::default() };
    let rep = api::run(&tmp, plan)?;
    let pictures: Vec<image::RgbImage> = rep["screenshots"].as_array().into_iter().flatten().filter_map(|p| image::open(p.as_str()?).ok()).map(|i| i.to_rgb8()).collect();
    if pictures.is_empty() { return Err(format!("the preview took no picture: {}", if rep["issues"].is_null() { &rep["errors"] } else { &rep["issues"] })); }
    let (w, h) = pictures[0].dimensions();
    let columns = 4.min(pictures.len() as u32);
    let mut sheet = image::RgbImage::new(w * columns, h * (pictures.len() as u32).div_ceil(columns));
    for (i, p) in pictures.iter().enumerate() { image::imageops::replace(&mut sheet, p, (i as u32 % columns * w) as i64, (i as u32 / columns * h) as i64); }
    let out = root.canonicalize().map_err(|e| e.to_string())?.join(".forja/animations");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let png = out.join(format!("{clip}.png"));
    sheet.save_with_format(&png, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(json!({"file": file, "animation": clip, "seconds": (secs * 100.0).round() / 100.0, "screenshots": [png], "errors": rep["errors"],
        "hint": "read from left to right, top to bottom: the whole animation, each moment from the side and from the front"}))
}
/// Deletes the folder when it goes away, also on an error.
struct Clean(std::path::PathBuf);
impl Drop for Clean { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
