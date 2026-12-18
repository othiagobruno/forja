//! Prefabs (U1): a reusable object with its children in `prefabs/<name>.prefab.json`, placed in any scene.
//!
//! - File: `{"objects": [...]}`, the same list as a scene. `objects[0]` is the root (no parent); the others descend from it.
//! - In the scene file, an instance is only its root: `prefab` names the file, the root's fields are its changes
//!   (JSON Merge Patch over the prefab root), and `overrides` holds the changes of the other parts by part id
//!   (null = part removed).
//! - In memory (after `ops::load_scene`), the instance is expanded: every part is a normal object with id
//!   `<instance id>/<part id>`, like the copies of `create`. Saving keeps only what differs from the prefab.
//! - A prefab can hold instances of other prefabs (nested): their parts are `<instance>/<inner>/<part>`.
//! - A scene without prefabs costs nothing more to read or save.
use crate::{GameObject, Scene, data, ops::{self, Res, merge}, rename};
use serde_json::{Map, Value, json};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, rc::Rc};

pub const DIR: &str = "prefabs";
pub const EXT: &str = ".prefab.json";

/// Root fields that place the instance in the scene: never applied to the prefab with "apply all", never reverted.
const PLACEMENT: [&str; 5] = ["id", "parent", "position", "rotation", "scale"];

/// `prefabs/<name>.prefab.json`. Objects[0] is the root.
#[derive(serde::Serialize, serde::Deserialize, schemars::JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Prefab {
    pub objects: Vec<GameObject>,
}

pub fn path(root: &Path, name: &str) -> Res<PathBuf> {
    if !data::name_ok(name) { return Err(format!("invalid prefab name '{name}': use letters, digits, _ and -")); }
    Ok(root.join(DIR).join(format!("{name}{EXT}")))
}

/// Names of the project's prefabs, sorted.
pub fn list(root: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(root.join(DIR)).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(EXT).map(String::from)).collect();
    v.sort();
    v
}

type Reader<'a> = Box<dyn FnMut(&str) -> Res<Value> + 'a>;

/// Reads and expands each prefab file once. Ids inside are the prefab's own ("gun", "wheel_fl/rim").
pub struct Prefabs<'a> {
    read: Reader<'a>,
    cache: HashMap<String, Rc<Vec<GameObject>>>,
    stack: Vec<String>,
}

impl Prefabs<'static> {
    /// Reads from `prefabs/` in the project folder.
    pub fn new(root: &Path) -> Self {
        let root = root.to_path_buf();
        Self::from_fn(move |name| {
            let p = path(&root, name)?;
            let s = std::fs::read_to_string(&p).map_err(|_| format!("prefab '{name}' not found ({DIR}/{name}{EXT})"))?;
            serde_json::from_str(&s).map_err(|e| format!("{DIR}/{name}{EXT}: {e}"))
        })
    }
}

impl<'a> Prefabs<'a> {
    /// `read` gives the file content of a prefab by name (the runtime reads it from its assets).
    pub fn from_fn(read: impl FnMut(&str) -> Res<Value> + 'a) -> Self { Self { read: Box::new(read), cache: HashMap::new(), stack: vec![] } }

    /// The prefab's objects, expanded, with the prefab's own ids. [0] is the root.
    pub fn get(&mut self, name: &str) -> Res<Rc<Vec<GameObject>>> {
        if let Some(p) = self.cache.get(name) { return Ok(p.clone()); }
        if self.stack.iter().any(|n| n == name) { return Err(format!("prefab '{name}' contains itself ({} > {name})", self.stack.join(" > "))); }
        let file = (self.read)(name)?;
        let objs = file.get("objects").and_then(Value::as_array).cloned().ok_or_else(|| format!("prefab '{name}': the \"objects\" list is missing"))?;
        self.stack.push(name.into());
        let out = expand_objects(&objs, self);
        self.stack.pop();
        let out = out.map_err(|e| format!("prefab '{name}': {e}"))?;
        shape(&out).map_err(|e| format!("prefab '{name}': {e}"))?;
        let out = Rc::new(out);
        self.cache.insert(name.into(), out.clone());
        Ok(out)
    }
}

/// Prefab names a scene or prefab file (as JSON) uses directly, for whoever must read the files first (the phone).
pub fn names(file: &Value) -> Vec<String> {
    let mut v: Vec<String> = file.get("objects").and_then(Value::as_array).into_iter().flatten()
        .filter_map(|o| o.get("prefab")?.as_str()).filter(|n| data::name_ok(n)).map(String::from).collect();
    v.sort();
    v.dedup();
    v
}

/// One root first, every other object inside it, unique ids.
fn shape(objs: &[GameObject]) -> Res<()> {
    let Some(root) = objs.first() else { return Err("it has no objects".into()) };
    if root.parent.is_some() { return Err(format!("the first object ('{}') is the root and cannot have a parent", root.id)); }
    let mut seen = HashSet::new();
    for o in objs {
        if !seen.insert(o.id.as_str()) { return Err(format!("two objects are named '{}'", o.id)); }
    }
    for o in &objs[1..] {
        match &o.parent {
            None => return Err(format!("'{}' has no parent: everything in a prefab is inside the root '{}'", o.id, root.id)),
            Some(p) if !seen.contains(p.as_str()) => return Err(format!("'{}' is inside '{p}', which is not in the prefab", o.id)),
            _ => {}
        }
    }
    Ok(())
}

/// Scene id of a prefab part in the instance `inst`.
fn scene_id(inst: &str, root_local: &str, local: &str) -> String { if local == root_local { inst.into() } else { format!("{inst}/{local}") } }

/// The prefab parts as they sit in the instance `inst`: ids, parents and references renamed, nothing changed.
/// The runtime uses it for create and take.
pub fn place(name: &str, inst: &str, parts: &[GameObject]) -> Vec<GameObject> {
    let r = parts[0].id.as_str();
    let map: HashMap<&str, String> = parts.iter().map(|o| (o.id.as_str(), scene_id(inst, r, &o.id))).collect();
    parts.iter().enumerate().map(|(i, p)| {
        let mut o = p.clone();
        o.id = map[p.id.as_str()].clone();
        o.parent = o.parent.as_deref().map(|x| map.get(x).cloned().unwrap_or_else(|| x.into()));
        rename::refs(&mut o, &mut |s| if let Some(n) = map.get(s.as_str()) { *s = n.clone(); });
        if i == 0 { o.prefab = Some(name.into()); }
        o
    }).collect()
}

/// The parts of `parts` that `removed` takes away, with everything inside them.
fn removed_set(parts: &[GameObject], removed: &HashSet<&str>) -> HashSet<String> {
    let mut gone: HashSet<String> = HashSet::new();
    for o in parts {
        if removed.contains(o.id.as_str()) || o.parent.as_ref().is_some_and(|p| gone.contains(p)) { gone.insert(o.id.clone()); }
    }
    gone
}

/// Expands one instance root from its file form. Any problem (missing prefab, bad change) comes back as Err.
fn expand_instance(v: &Value, name: &str, p: &mut Prefabs) -> Res<Vec<GameObject>> {
    let parts = p.get(name)?;
    let inst = v.get("id").and_then(Value::as_str).unwrap_or_default();
    let mut root_patch = v.clone();
    let over = root_patch.as_object_mut().and_then(|m| m.shift_remove("overrides")).unwrap_or(Value::Null);
    let over = over.as_object().cloned().unwrap_or_default();
    let r = parts[0].id.clone();
    let removed: HashSet<&str> = over.iter().filter(|(_, x)| x.is_null()).map(|(k, _)| k.as_str()).collect();
    let gone = removed_set(&parts, &removed);
    let placed = place(name, inst, &parts);
    let mut out = vec![];
    for (part, o) in parts.iter().zip(placed) {
        if gone.contains(&part.id) { continue; }
        let mut val = serde_json::to_value(&o).unwrap();
        if part.id == r { merge(&mut val, &root_patch); } else if let Some(x) = over.get(&part.id) { merge(&mut val, x); }
        let mut o: GameObject = serde_json::from_value(val).map_err(|e| format!("part '{}' of prefab '{name}': {e}", part.id))?;
        if part.id == r { o.id = inst.into(); o.prefab = Some(name.into()); }
        out.push(o);
    }
    Ok(out)
}

/// File form to memory form. An instance that cannot be expanded stays as it is written (validate says why).
pub fn expand_objects(objs: &[Value], p: &mut Prefabs) -> Res<Vec<GameObject>> {
    let mut out = Vec::with_capacity(objs.len());
    for (i, v) in objs.iter().enumerate() {
        let id = v.get("id").and_then(Value::as_str).unwrap_or_default();
        let plain = || serde_json::from_value::<GameObject>(v.clone()).map_err(|e| format!("object {i} ('{id}'): {e}"));
        match v.get("prefab").and_then(Value::as_str) {
            Some(name) => match expand_instance(v, name, p) { Ok(mut x) => out.append(&mut x), Err(e) if e.contains(" contains itself ") => return Err(e), Err(_) => out.push(plain()?) },
            None => out.push(plain()?),
        }
    }
    Ok(out)
}

/// Smallest JSON Merge Patch that turns `a` into `b`. None = equal.
pub fn diff(a: &Value, b: &Value) -> Option<Value> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut m = Map::new();
            for k in x.keys() { if !y.contains_key(k) { m.insert(k.clone(), Value::Null); } }
            for (k, v) in y {
                match x.get(k) { Some(o) => { if let Some(d) = diff(o, v) { m.insert(k.clone(), d); } } None => { m.insert(k.clone(), v.clone()); } }
            }
            (!m.is_empty()).then_some(Value::Object(m))
        }
        _ => (a != b).then(|| b.clone()),
    }
}

/// Ids of every part of every instance (not the roots), so they are saved through their instance.
fn claimed(objs: &[GameObject], p: &mut Prefabs) -> HashSet<String> {
    let mut out = HashSet::new();
    for o in objs.iter().filter(|o| o.overrides.is_empty()) {
        let Some(name) = &o.prefab else { continue };
        let Ok(parts) = p.get(name) else { continue };
        out.extend(place(name, &o.id, &parts).into_iter().skip(1).map(|x| x.id));
    }
    out
}

/// Root and overrides of one expanded instance, in file form.
fn collapse_instance(o: &GameObject, name: &str, by_id: &HashMap<&str, &GameObject>, p: &mut Prefabs) -> Res<Value> {
    let parts = p.get(name)?;
    let base = place(name, &o.id, &parts);
    let mut root = Map::new();
    root.insert("id".into(), json!(o.id));
    root.insert("prefab".into(), json!(name));
    if let Some(Value::Object(d)) = diff(&serde_json::to_value(&base[0]).unwrap(), &serde_json::to_value(o).unwrap()) {
        for (k, v) in d { if k != "id" && k != "prefab" { root.insert(k, v); } }
    }
    let mut over = Map::new();
    for (part, b) in parts.iter().zip(&base).skip(1) {
        match by_id.get(b.id.as_str()) {
            Some(x) => { if let Some(d) = diff(&serde_json::to_value(b).unwrap(), &serde_json::to_value(x).unwrap()) { over.insert(part.id.clone(), d); } }
            // Only the top part removed is written; what was inside it goes with it.
            None => if b.parent.as_deref().is_some_and(|pa| by_id.contains_key(pa)) { over.insert(part.id.clone(), Value::Null); },
        }
    }
    if !over.is_empty() { root.insert("overrides".into(), Value::Object(over)); }
    Ok(Value::Object(root))
}

/// Memory form to file form.
pub fn collapse_objects(objs: &[GameObject], p: &mut Prefabs) -> Res<Vec<Value>> {
    let parts = claimed(objs, p);
    let by_id: HashMap<&str, &GameObject> = objs.iter().map(|o| (o.id.as_str(), o)).collect();
    let mut out = Vec::with_capacity(objs.len());
    for o in objs {
        if parts.contains(&o.id) { continue; }
        match &o.prefab {
            // Expansion failed when it was read (or the prefab is gone): written back exactly as it was.
            Some(name) if o.overrides.is_empty() && p.get(name).is_ok() => out.push(collapse_instance(o, name, &by_id, p)?),
            _ => out.push(serde_json::to_value(o).unwrap()),
        }
    }
    Ok(out)
}

/// Scene file content to memory.
pub fn expand(mut file: Value, p: &mut Prefabs) -> Res<Scene> {
    let objs = file.as_object_mut().and_then(|m| m.shift_remove("objects")).unwrap_or(Value::Null);
    let objs = match objs { Value::Array(a) => a, Value::Null => vec![], _ => return Err("\"objects\" must be a list".into()) };
    let mut s: Scene = serde_json::from_value(file).map_err(|e| e.to_string())?;
    s.objects = expand_objects(&objs, p)?;
    Ok(s)
}

/// Memory to scene file content.
pub fn collapse(s: &Scene, p: &mut Prefabs) -> Res<Value> {
    let mut v = serde_json::to_value(s).unwrap();
    v["objects"] = Value::Array(collapse_objects(&s.objects, p)?);
    Ok(v)
}

/// The instance an object belongs to: (root id, part id). Part "" = the root itself. No file is read.
pub fn instance_of<'s>(scene: &'s Scene, id: &'s str) -> Option<(&'s str, &'s str)> {
    let root = id.split('/').next()?;
    let o = scene.objects.iter().find(|o| o.id == root)?;
    o.prefab.as_ref()?;
    Some((root, id.strip_prefix(root).map(|x| x.trim_start_matches('/')).unwrap_or_default()))
}

fn find<'s>(scene: &'s Scene, id: &str) -> Res<&'s GameObject> { scene.objects.iter().find(|o| o.id == id).ok_or_else(|| format!("object '{id}' does not exist")) }

/// Instance root, prefab name and the parts placed with this instance's ids.
fn base_of(scene: &Scene, id: &str, p: &mut Prefabs) -> Res<(String, String, Vec<GameObject>)> {
    let (r, _) = instance_of(scene, id).ok_or_else(|| format!("'{id}' is not part of a prefab instance"))?;
    base_at(scene, r, p)
}
/// Same, for the instance whose root is `r` (an inner one too).
fn base_at(scene: &Scene, r: &str, p: &mut Prefabs) -> Res<(String, String, Vec<GameObject>)> {
    let name = find(scene, r)?.prefab.clone().ok_or_else(|| format!("'{r}' is not a prefab instance"))?;
    let parts = p.get(&name)?;
    Ok((r.into(), name.clone(), place(&name, r, &parts)))
}

/// What the prefab says for this object, with this scene's ids. On the root, id, parent, position, rotation and scale
/// come from the instance, so they never show as changes.
pub fn source(scene: &Scene, id: &str, p: &mut Prefabs) -> Res<GameObject> {
    let (r, _, base) = base_of(scene, id, p)?;
    let mut b = base.into_iter().find(|o| o.id == id).ok_or_else(|| format!("'{id}' was added to the instance; it is not in the prefab"))?;
    if id == r { let o = find(scene, id)?; (b.parent, b.position, b.rotation, b.scale) = (o.parent.clone(), o.position, o.rotation, o.scale); }
    Ok(b)
}

/// Fields of this object that differ from the prefab, as JSON pointers ("/components/rigidbody/mass"). A component
/// added or removed as a whole is one entry ("/components/audio").
pub fn overrides(scene: &Scene, id: &str, p: &mut Prefabs) -> Res<Vec<String>> {
    fn walk(d: &Value, base: Option<&Value>, at: String, out: &mut Vec<String>) {
        match (d, base) {
            (Value::Object(m), Some(Value::Object(b))) => for (k, x) in m { walk(x, b.get(k), format!("{at}/{}", k.replace('~', "~0").replace('/', "~1")), out) },
            _ => out.push(at),
        }
    }
    let b = serde_json::to_value(source(scene, id, p)?).unwrap();
    let mut out = vec![];
    if let Some(d) = diff(&b, &serde_json::to_value(find(scene, id)?).unwrap()) { walk(&d, Some(&b), String::new(), &mut out); }
    Ok(out)
}

/// Instances this object is inside, outermost first: (instance root id, prefab name). Nested prefabs give more than one;
/// "apply" goes to the first, `apply_in` to any of them.
pub fn chain(scene: &Scene, id: &str) -> Vec<(String, String)> {
    let by_id: HashMap<&str, &GameObject> = scene.objects.iter().map(|o| (o.id.as_str(), o)).collect();
    let mut out = vec![];
    for i in id.match_indices('/').map(|(i, _)| i).chain([id.len()]) {
        if let Some(n) = by_id.get(&id[..i]).and_then(|o| o.prefab.as_ref()) { out.push((id[..i].to_string(), n.clone())); }
    }
    out
}

/// Where a prefab is used: ("scenes/main", copies) and ("prefabs/other", copies), nested copies included.
pub fn uses(root: &Path, name: &str) -> Vec<(String, usize)> {
    let count = |objs: &[GameObject]| objs.iter().filter(|o| o.prefab.as_deref() == Some(name)).count();
    let mut out: Vec<(String, usize)> = ops::list_scenes(root).into_iter()
        .filter_map(|s| ops::load_scene(root, &s).ok().map(|x| (format!("scenes/{s}"), count(&x.objects)))).collect();
    let mut p = Prefabs::new(root);
    for other in list(root).into_iter().filter(|o| o != name) {
        if let Ok(objs) = p.get(&other) { out.push((format!("{DIR}/{other}"), count(&objs))); }
    }
    out.retain(|(_, n)| *n > 0);
    out
}

/// Sets (Some) or removes (None) the value at a JSON pointer, creating the objects on the way.
fn set_at(v: &mut Value, ptr: &str, x: Option<Value>) -> Res<()> {
    let keys: Vec<String> = ptr.split('/').skip(1).map(|k| k.replace("~1", "/").replace("~0", "~")).collect();
    let Some((last, path)) = keys.split_last() else { return Err(format!("invalid field path '{ptr}': use a JSON pointer like /components/mesh/color")) };
    let mut cur = v;
    for k in path {
        if !cur.is_object() { *cur = json!({}); }
        let m = cur.as_object_mut().unwrap();
        if !m.contains_key(k) && x.is_none() { return Ok(()); }
        cur = m.entry(k.clone()).or_insert(json!({}));
    }
    if !cur.is_object() { *cur = json!({}); }
    let m = cur.as_object_mut().unwrap();
    match x { Some(x) => { m.insert(last.clone(), x); } None => { m.shift_remove(last); } }
    Ok(())
}

fn replace(scene: &mut Scene, o: GameObject) { if let Some(x) = scene.objects.iter_mut().find(|x| x.id == o.id) { *x = o; } }

/// Takes the prefab value back: one field (JSON pointer) or, with None, everything (and puts back removed parts).
/// The root keeps its place (parent, position, rotation, scale).
pub fn revert(root: &Path, scene: &mut Scene, id: &str, field: Option<&str>) -> Res<()> {
    let p = &mut Prefabs::new(root);
    let src = source(scene, id, p)?;
    let Some(field) = field else {
        replace(scene, src);
        let (r, _, base) = base_of(scene, id, p)?;
        if id == r {
            // Parts removed in this instance come back, after the last object of the instance.
            let have: HashSet<String> = scene.objects.iter().map(|o| o.id.clone()).collect();
            let at = scene.objects.iter().rposition(|o| o.id == r || o.id.starts_with(&format!("{r}/"))).map_or(scene.objects.len(), |i| i + 1);
            let back: Vec<GameObject> = base.into_iter().skip(1).filter(|o| !have.contains(&o.id)).collect();
            scene.objects.splice(at..at, back);
        }
        return Ok(());
    };
    let x = ptr_get(&serde_json::to_value(&src).unwrap(), field);
    let mut v = serde_json::to_value(find(scene, id)?).unwrap();
    set_at(&mut v, field, x)?;
    replace(scene, serde_json::from_value(v).map_err(|e| format!("'{id}': {e}"))?);
    Ok(())
}

fn ptr_get(v: &Value, ptr: &str) -> Option<Value> { v.pointer(ptr).cloned() }

/// The object with the prefab's own ids (inverse of place).
fn to_local(o: &GameObject, base: &[GameObject], parts: &[GameObject]) -> GameObject {
    let map: HashMap<&str, &str> = base.iter().zip(parts).map(|(b, p)| (b.id.as_str(), p.id.as_str())).collect();
    let mut x = o.clone();
    if let Some(l) = map.get(x.id.as_str()) { x.id = (*l).into(); }
    x.parent = x.parent.as_deref().and_then(|pa| map.get(pa).map(|l| l.to_string()));
    rename::refs(&mut x, &mut |s| if let Some(l) = map.get(s.as_str()) { *s = (*l).into(); });
    x
}

/// Puts this object's changes into the prefab file: one field (JSON pointer) or, with None, all of them (on the root,
/// all changes of the instance, removed parts included; the root's place stays in the scene). Changes go to the outermost
/// prefab. The other instances in this scene get them right away; other scenes get them when they are read.
/// Returns the files written.
pub fn apply(root: &Path, scene: &mut Scene, id: &str, field: Option<&str>) -> Res<Vec<PathBuf>> {
    let (r, _) = instance_of(scene, id).ok_or_else(|| format!("'{id}' is not part of a prefab instance"))?;
    let r = r.to_string();
    apply_at(root, scene, &r, id, field)
}

/// Like apply, into one of the prefabs of `chain` (an inner prefab, for nested ones).
pub fn apply_in(root: &Path, scene: &mut Scene, id: &str, field: Option<&str>, prefab: &str) -> Res<Vec<PathBuf>> {
    let (r, _) = chain(scene, id).into_iter().find(|(_, n)| n == prefab).ok_or_else(|| format!("'{id}' is not inside an instance of prefab '{prefab}'"))?;
    apply_at(root, scene, &r, id, field)
}

fn apply_at(root: &Path, scene: &mut Scene, r: &str, id: &str, field: Option<&str>) -> Res<Vec<PathBuf>> {
    let mut old = Prefabs::new(root);
    let (r, name, base) = base_at(scene, r, &mut old)?;
    let parts = old.get(&name)?;
    let mut local: Vec<GameObject> = (*parts).clone();
    let by_id: HashMap<&str, &GameObject> = scene.objects.iter().map(|o| (o.id.as_str(), o)).collect();
    let one = |i: usize, local: &mut Vec<GameObject>, field: Option<&str>| -> Res<()> {
        let Some(o) = by_id.get(base[i].id.as_str()) else { return Ok(()) };
        let mine = serde_json::to_value(to_local(o, &base, &parts)).unwrap();
        let mut v = serde_json::to_value(&local[i]).unwrap();
        match field {
            Some(f) => set_at(&mut v, f, ptr_get(&mine, f))?,
            None => if let Some(Value::Object(mut d)) = diff(&v, &mine) {
                if i == 0 { for k in PLACEMENT { d.shift_remove(k); } }
                d.shift_remove("prefab");
                merge(&mut v, &Value::Object(d));
            },
        }
        local[i] = serde_json::from_value(v).map_err(|e| format!("'{}': {e}", base[i].id))?;
        Ok(())
    };
    let i = base.iter().position(|b| b.id == id).ok_or_else(|| format!("'{id}' was added to the instance; it is not in the prefab"))?;
    one(i, &mut local, field)?;
    if id == r && field.is_none() {
        for j in 1..base.len() { one(j, &mut local, None)?; }
        // Parts removed in the instance leave the prefab too.
        let gone: HashSet<&str> = base.iter().zip(parts.iter()).filter(|(b, _)| !by_id.contains_key(b.id.as_str())).map(|(_, p)| p.id.as_str()).collect();
        local.retain(|o| !gone.contains(o.id.as_str()));
    }
    local[0].prefab = parts[0].prefab.clone();
    let file = write(root, &name, &local, &mut old)?;
    refresh(scene, &mut old, &mut Prefabs::new(root))?;
    Ok(vec![file])
}

/// Writes a prefab from its expanded objects (ids of the prefab), keeping inner prefabs as instances.
fn write(root: &Path, name: &str, objs: &[GameObject], p: &mut Prefabs) -> Res<PathBuf> {
    shape(objs)?;
    let file = path(root, name)?;
    let before = std::fs::read_to_string(&file).ok();
    let text = serde_json::to_string_pretty(&json!({"objects": collapse_objects(objs, p)?})).unwrap() + "\n";
    ops::write(&file, &text)?;
    // A prefab cannot hold itself, even through another one.
    if let Err(e) = Prefabs::new(root).get(name) {
        match before { Some(b) => ops::write(&file, &b)?, None => { let _ = std::fs::remove_file(&file); } }
        return Err(e);
    }
    Ok(file)
}

/// After a prefab file changed: the instances in this memory scene take the new file and keep their changes.
/// `old` must still hold the files as they were before.
pub fn refresh(scene: &mut Scene, old: &mut Prefabs, new: &mut Prefabs) -> Res<()> {
    let v = collapse_objects(&scene.objects, old)?;
    scene.objects = expand_objects(&v, new)?;
    Ok(())
}

/// The prefab as a scene to edit, with inner prefabs expanded. Save with `save`.
pub fn open(root: &Path, name: &str) -> Res<Scene> {
    let objs = Prefabs::new(root).get(name)?;
    Ok(Scene { settings: Default::default(), objects: (*objs).clone() })
}

/// Writes an edited prefab (objects as `open` gave them) and updates the scenes open in memory that use it.
pub fn save(root: &Path, name: &str, objects: &[GameObject], scenes: &mut [&mut Scene]) -> Res<PathBuf> {
    let mut old = Prefabs::new(root);
    for s in scenes.iter() { for o in &s.objects { if let Some(n) = &o.prefab { let _ = old.get(n); } } }
    let file = write(root, name, objects, &mut old)?;
    let mut new = Prefabs::new(root);
    for s in scenes.iter_mut() { refresh(s, &mut old, &mut new)?; }
    Ok(file)
}

/// Turns an object and everything inside it into `prefabs/<name>.prefab.json`; the object becomes an instance.
/// Its children are renamed `<id>/<child>`. Returns the file written.
pub fn create(root: &Path, scene: &mut Scene, id: &str, name: &str) -> Res<PathBuf> {
    let file = path(root, name)?;
    if file.exists() { return Err(format!("prefab '{name}' already exists: choose another name, or use apply to change it")); }
    let at = scene.objects.iter().position(|o| o.id == id).ok_or_else(|| format!("object '{id}' does not exist"))?;
    if let Some((r, part)) = instance_of(scene, id) && !part.is_empty() { return Err(format!("'{id}' is a part of the instance '{r}': make the prefab from '{r}'")); }
    let mut family = vec![id.to_string()];
    let mut i = 0;
    while i < family.len() {
        let pa = family[i].clone();
        family.extend(scene.objects.iter().filter(|o| o.parent.as_deref() == Some(pa.as_str())).map(|o| o.id.clone()));
        i += 1;
    }
    let set: HashSet<&str> = family.iter().map(String::as_str).collect();
    let mut local: Vec<GameObject> = scene.objects.iter().filter(|o| set.contains(o.id.as_str())).cloned().collect();
    let ri = local.iter().position(|o| o.id == id).unwrap();
    let mut r = local.remove(ri);
    let (parent, position) = (r.parent.take(), r.position);
    r.position = [0.0; 3];
    local.insert(0, r);
    let mut p = Prefabs::new(root);
    let file = write(root, name, &local, &mut p)?;
    let parts = Prefabs::new(root).get(name)?;
    let mut placed = place(name, id, &parts);
    (placed[0].parent, placed[0].position) = (parent, position);
    // Whoever pointed at a child now points at its new id.
    let map: HashMap<String, String> = family.iter().filter(|f| f.as_str() != id).map(|f| (f.clone(), format!("{id}/{f}"))).collect();
    let mut rest: Vec<GameObject> = scene.objects.drain(..).filter(|o| !set.contains(o.id.as_str())).collect();
    for o in &mut rest {
        if let Some(pa) = o.parent.as_mut() && let Some(n) = map.get(pa.as_str()) { *pa = n.clone(); }
        rename::refs(o, &mut |s| if let Some(n) = map.get(s.as_str()) { *s = n.clone(); });
    }
    let at = at.min(rest.len());
    rest.splice(at..at, placed);
    scene.objects = rest;
    Ok(file)
}

/// Places a new instance of a prefab in the scene. Returns the ids created (root first).
pub fn instantiate(root: &Path, scene: &mut Scene, name: &str, id: &str, position: crate::V3, parent: Option<&str>) -> Res<Vec<String>> {
    rename::check_name(id)?;
    if scene.objects.iter().any(|o| o.id == id) { return Err(format!("there is already an object named '{id}'")); }
    if let Some(pa) = parent && !scene.objects.iter().any(|o| o.id == pa) { return Err(format!("object '{pa}' does not exist")); }
    let parts = Prefabs::new(root).get(name)?;
    let mut placed = place(name, id, &parts);
    (placed[0].parent, placed[0].position) = (parent.map(String::from), position);
    let ids = placed.iter().map(|o| o.id.clone()).collect();
    scene.objects.append(&mut placed);
    Ok(ids)
}

/// Objects just created with a "prefab" field and nothing else (scene_edit): expanded like a file instance.
/// Returns the ids of the parts added.
pub fn settle(root: &Path, scene: &mut Scene, created: &[String]) -> Res<Vec<String>> {
    let mut p = Prefabs::new(root);
    let mut added = vec![];
    for id in created {
        let Some(i) = scene.objects.iter().position(|o| &o.id == id && o.prefab.is_some()) else { continue };
        let o = &scene.objects[i];
        if scene.objects.iter().any(|x| x.id.starts_with(&format!("{id}/"))) { continue; }
        let name = o.prefab.clone().unwrap();
        let mut v = serde_json::to_value(o).unwrap();
        if v["components"].as_object().is_some_and(Map::is_empty) { v.as_object_mut().unwrap().shift_remove("components"); }
        let x = expand_instance(&v, &name, &mut p)?;
        added.extend(x.iter().skip(1).map(|o| o.id.clone()));
        scene.objects.splice(i..=i, x);
    }
    Ok(added)
}

/// Instances of a scene (as read) that could not be expanded, with the reason. Changes for parts the prefab no
/// longer has are ignored when read and dropped on the next save.
pub fn problems(root: &Path, scene: &Scene) -> Vec<(String, String)> {
    let mut p = Prefabs::new(root);
    let mut out = vec![];
    for o in &scene.objects {
        let Some(name) = &o.prefab else { continue };
        if !o.overrides.is_empty() || p.get(name).is_err() {
            let v = serde_json::to_value(o).unwrap();
            if let Err(e) = expand_instance(&v, name, &mut p) { out.push((o.id.clone(), e)); }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct Tmp(PathBuf);
    impl Tmp { fn path(&self) -> &Path { &self.0 } }
    impl Drop for Tmp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    fn project() -> Tmp {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let d = Tmp(std::env::temp_dir().join(format!("forja-prefab-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))));
        std::fs::create_dir_all(d.path().join(DIR)).unwrap();
        std::fs::write(d.path().join("prefabs/enemy.prefab.json"), json!({"objects": [
            {"id": "enemy", "components": {"mesh": {"shape": "capsule", "color": "#ff0000"}, "rigidbody": {"kind": "dynamic", "mass": 2.0}}},
            {"id": "gun", "parent": "enemy", "position": [0.5, 1, 0], "components": {"mesh": {"shape": "box"}}},
            {"id": "muzzle", "parent": "gun", "position": [0, 0, -1]},
        ]}).to_string()).unwrap();
        d
    }
    fn scene(root: &Path, objs: Value) -> Scene { ops::parse_scene(root, &json!({"objects": objs}).to_string()).unwrap() }
    fn ids(s: &Scene) -> Vec<&str> { s.objects.iter().map(|o| o.id.as_str()).collect() }

    #[test]
    fn instance_expands_and_saves_only_its_changes() {
        let d = project();
        let r = d.path();
        let s = scene(r, json!([{"id": "e1", "prefab": "enemy", "position": [3, 0, 0]}, {"id": "floor"}]));
        assert_eq!(ids(&s), ["e1", "e1/gun", "e1/muzzle", "floor"]);
        assert_eq!(s.objects[1].parent.as_deref(), Some("e1"));
        assert_eq!(s.objects[2].parent.as_deref(), Some("e1/gun"), "ids stay flat, parents keep the tree");
        assert_eq!(s.objects[0].position, [3.0, 0.0, 0.0]);
        assert!(s.objects[0].components.rigidbody.is_some());
        // Nothing changed: the file keeps only the root and its place.
        let v: Value = serde_json::from_str(&ops::scene_text(r, &s).unwrap()).unwrap();
        assert_eq!(v["objects"], json!([{"id": "e1", "prefab": "enemy", "position": [3.0, 0.0, 0.0]}, {"id": "floor", "components": {}}]));
        assert_eq!(ops::parse_scene(r, &ops::scene_text(r, &s).unwrap()).unwrap(), s);
    }

    #[test]
    fn changes_and_removed_parts_survive_a_prefab_change() {
        let d = project();
        let r = d.path();
        let mut s = scene(r, json!([{"id": "e1", "prefab": "enemy"}]));
        s.objects[0].components.mesh.as_mut().unwrap().color = "#00ff00".into();
        s.objects[1].position = [9.0, 9.0, 9.0];
        ops::remove(&mut s, &["e1/muzzle".into()]).unwrap();
        let text = ops::scene_text(r, &s).unwrap();
        let v: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(v["objects"][0]["components"], json!({"mesh": {"color": "#00ff00"}}));
        assert_eq!(v["objects"][0]["overrides"], json!({"gun": {"position": [9.0, 9.0, 9.0]}, "muzzle": null}));
        assert_eq!(overrides(&s, "e1", &mut Prefabs::new(r)).unwrap(), ["/components/mesh/color"]);
        // The prefab changes mass and adds a part: the instance gets both and keeps its own changes.
        let mut pf = open(r, "enemy").unwrap();
        pf.objects[0].components.rigidbody.as_mut().unwrap().mass = 5.0;
        pf.objects.push(serde_json::from_value(json!({"id": "hat", "parent": "enemy"})).unwrap());
        save(r, "enemy", &pf.objects, &mut [&mut s]).unwrap();
        assert_eq!(ids(&s), ["e1", "e1/gun", "e1/hat"]);
        assert_eq!(s.objects[0].components.rigidbody.as_ref().unwrap().mass, 5.0);
        assert_eq!(s.objects[0].components.mesh.as_ref().unwrap().color, "#00ff00");
        assert_eq!(s.objects[1].position, [9.0, 9.0, 9.0]);
        assert_eq!(ops::parse_scene(r, &text).unwrap().objects.len(), 3, "the file on disk takes the new prefab too");
    }

    #[test]
    fn apply_and_revert() {
        let d = project();
        let r = d.path();
        let mut s = scene(r, json!([{"id": "e1", "prefab": "enemy", "position": [1, 0, 0]}, {"id": "e2", "prefab": "enemy"}]));
        s.objects[1].position = [7.0, 0.0, 0.0];
        s.objects[0].components.rigidbody.as_mut().unwrap().mass = 3.0;
        apply(r, &mut s, "e1/gun", Some("/position")).unwrap();
        assert_eq!(s.objects.iter().find(|o| o.id == "e2/gun").unwrap().position, [7.0, 0.0, 0.0], "the other instance gets it");
        assert_eq!(overrides(&s, "e1/gun", &mut Prefabs::new(r)).unwrap(), Vec::<String>::new());
        revert(r, &mut s, "e1", Some("/components/rigidbody/mass")).unwrap();
        assert_eq!(s.objects[0].components.rigidbody.as_ref().unwrap().mass, 2.0);
        assert_eq!(s.objects[0].position, [1.0, 0.0, 0.0]);
        // Apply all from the root: its place stays out of the prefab.
        s.objects[0].components.mesh.as_mut().unwrap().color = "#0000ff".into();
        ops::remove(&mut s, &["e1/muzzle".into()]).unwrap();
        apply(r, &mut s, "e1", None).unwrap();
        let pf = open(r, "enemy").unwrap();
        assert_eq!(pf.objects[0].position, [0.0; 3]);
        assert_eq!(pf.objects[0].components.mesh.as_ref().unwrap().color, "#0000ff");
        assert_eq!(ids(&pf), ["enemy", "gun"]);
        assert!(!ids(&s).contains(&"e2/muzzle"), "e2 lost the part removed from the prefab");
        // Revert all puts removed parts back.
        ops::remove(&mut s, &["e2/gun".into()]).unwrap();
        revert(r, &mut s, "e2", None).unwrap();
        assert!(ids(&s).contains(&"e2/gun"));
    }

    #[test]
    fn create_nested_and_instantiate() {
        let d = project();
        let r = d.path();
        let mut s = scene(r, json!([
            {"id": "tank", "position": [5, 0, 0], "components": {"mesh": {"shape": "box"}}},
            {"id": "driver", "parent": "tank", "prefab": "enemy"},
            {"id": "hinge", "components": {"joint": {"kind": "fixed", "to": "driver"}}},
        ]));
        let f = create(r, &mut s, "tank", "tank").unwrap();
        assert!(f.ends_with("prefabs/tank.prefab.json"));
        assert_eq!(ids(&s), ["tank", "tank/driver", "tank/driver/gun", "tank/driver/muzzle", "hinge"]);
        assert_eq!(s.objects[0].position, [5.0, 0.0, 0.0]);
        assert_eq!(s.objects[4].components.joint.as_ref().unwrap().to.as_deref(), Some("tank/driver"));
        // The file keeps the inner prefab as an instance.
        let file: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        assert_eq!(file["objects"][1], json!({"id": "driver", "prefab": "enemy", "parent": "tank"}));
        assert!(create(r, &mut s, "tank/driver", "x").is_err());
        assert_eq!(instance_of(&s, "tank/driver/gun"), Some(("tank", "driver/gun")));
        // A change deep inside a nested part is saved and read back.
        s.objects[2].scale = [2.0; 3];
        let back = ops::parse_scene(r, &ops::scene_text(r, &s).unwrap()).unwrap();
        assert_eq!(back, s);
        // Renaming the root takes its parts and whoever points at them along.
        rename::object(&mut s, "tank", "tank9").unwrap();
        assert_eq!(ids(&s)[..4], ["tank9", "tank9/driver", "tank9/driver/gun", "tank9/driver/muzzle"]);
        assert_eq!(s.objects[4].components.joint.as_ref().unwrap().to.as_deref(), Some("tank9/driver"));
        // A part keeps the name its prefab gives it.
        assert!(rename::object(&mut s, "tank9/driver/gun", "gun2").unwrap_err().contains("part \"driver/gun\""));
        assert!(rename::object(&mut s, "tank9/driver", "d").is_err());
        rename::object(&mut s, "tank9", "tank").unwrap();
        let made = instantiate(r, &mut s, "tank", "tank2", [0.0, 0.0, 9.0], None).unwrap();
        assert_eq!(made, ["tank2", "tank2/driver", "tank2/driver/gun", "tank2/driver/muzzle"]);
        // Inner prefab: the change can go to the tank or to the enemy inside it.
        assert_eq!(chain(&s, "tank/driver/gun"), [("tank".to_string(), "tank".to_string()), ("tank/driver".to_string(), "enemy".to_string())]);
        apply_in(r, &mut s, "tank/driver/gun", Some("/scale"), "enemy").unwrap();
        assert_eq!(open(r, "enemy").unwrap().objects[1].scale, [2.0; 3]);
        assert_eq!(uses(r, "enemy"), [("prefabs/tank".to_string(), 1)]);
        // A whole component added is one change.
        s.objects[2].components.trail = Some(Default::default());
        assert_eq!(overrides(&s, "tank/driver/gun", &mut Prefabs::new(r)).unwrap(), ["/components/trail"]);
        // A prefab cannot hold itself.
        let mut t = open(r, "enemy").unwrap();
        t.objects.push(serde_json::from_value(json!({"id": "loop", "parent": "enemy", "prefab": "tank"})).unwrap());
        assert!(save(r, "enemy", &t.objects, &mut []).unwrap_err().contains("contains itself"));
        assert_eq!(open(r, "enemy").unwrap().objects.len(), 3, "the file stayed as it was");
    }

    #[test]
    fn missing_prefab_keeps_the_instance_as_written() {
        let d = project();
        let r = d.path();
        let text = json!({"objects": [{"id": "x", "prefab": "gone", "position": [1, 2, 3], "overrides": {"a": {"position": [1, 1, 1]}}}]}).to_string();
        let s = ops::parse_scene(r, &text).unwrap();
        assert_eq!(ids(&s), ["x"]);
        assert_eq!(problems(r, &s).len(), 1);
        let back: Value = serde_json::from_str(&ops::scene_text(r, &s).unwrap()).unwrap();
        assert_eq!(back["objects"][0]["overrides"], json!({"a": {"position": [1, 1, 1]}}));
    }

    #[test]
    fn settle_expands_an_instance_made_by_scene_edit() {
        let d = project();
        let r = d.path();
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        let (made, _) = ops::upsert(&mut s, &[json!({"id": "e9", "prefab": "enemy", "position": [0, 0, 4]})]).unwrap();
        assert_eq!(settle(r, &mut s, &made).unwrap(), ["e9/gun", "e9/muzzle"]);
        assert_eq!(ids(&s), ["e9", "e9/gun", "e9/muzzle"]);
        assert!(s.objects[0].components.mesh.is_some());
    }
}
#[cfg(test)]
mod leve {
    #[test]
    #[ignore]
    fn numbers() {
        use std::time::Instant;
        eprintln!("size_of GameObject = {}", std::mem::size_of::<crate::GameObject>());
        let objs: Vec<_> = (0..5000).map(|i| serde_json::json!({"id": format!("o{i}"), "position": [i, 0, 1], "components": {"mesh": {"shape": "box"}, "collider": {}}})).collect();
        let text = serde_json::json!({"objects": objs}).to_string();
        let root = std::env::temp_dir();
        let (mut best, mut best3) = ((f64::MAX, f64::MAX, f64::MAX), f64::MAX);
        for _ in 0..15 {
            let t = Instant::now(); let a: crate::Scene = serde_json::from_str(&text).unwrap(); let plain = t.elapsed().as_secs_f64();
            let t = Instant::now(); let b = crate::ops::parse_scene(&root, &text).unwrap(); let new = t.elapsed().as_secs_f64();
            let t = Instant::now(); let _ = serde_json::to_string_pretty(&a).unwrap(); let save0 = t.elapsed().as_secs_f64();
            let t = Instant::now(); let _ = crate::ops::scene_text(&root, &b).unwrap(); let save = t.elapsed().as_secs_f64();
            assert_eq!(a, b);
            best = (best.0.min(plain), best.1.min(new), best.2.min(save));
            best3 = best3.min(save0);
        }
        eprintln!("5000 objects: read before {:.2} ms, now {:.2} ms; save before {:.2} ms, now {:.2} ms", best.0 * 1e3, best.1 * 1e3, best3 * 1e3, best.2 * 1e3);
    }
}
