//! The images of the app that are not for 3D: screens, particles, sprites. `forja textures` compresses them too (textures.rs).
//! Every image that goes to the app counts, because a script can ask for one that no scene names.
//!
//! Some have to stay as they are, and scenes, data files and scripts say which:
//! - **Hard pixels, numbers and holes** (`AS_IT_IS`): pixel art, tiles, the relief of a terrain, a mask. A gray image stays too
//!   (`Pic::decode`), because a path can also come from a place that nobody can read here.
//! - **What leaves the game:** `share` and `save_image` hand the file to other programs, which open only a real picture. The path
//!   is followed back through the scripts, so a game that shares its own photos keeps nothing.
use forja_core::rhai_lex::{self, Kind};
use serde_json::Value;
use std::{collections::{BTreeSet, HashMap}, fs, path::Path};

/// Words around an image that has to stay as it is.
const AS_IT_IS: [&str; 7] = ["heightmap", "splatmap", "mask_image", "faces", "tilemap", "pixel_art", "cutout"];

/// Out of the files of the app, the images to compress for screens. `taken` = the ones that 3D uses, or that stay as they are.
pub fn images(root: &Path, all: &BTreeSet<String>, taken: impl Fn(&str) -> bool) -> Vec<String> {
    let read = |end: &'static str| all.iter().filter(move |f| f.ends_with(end)).filter_map(|f| fs::read_to_string(root.join(f)).ok());
    let mut kept = scripts(&read(".rhai").collect::<Vec<_>>());
    for v in read(".json").filter_map(|t| serde_json::from_str::<Value>(&t).ok()) { data(&v, &kept.names, &mut kept.paths); }
    all.iter().filter(|f| [".png", ".jpg", ".jpeg"].iter().any(|e| f.ends_with(e)) && !taken(f) && !kept.has(f)).cloned().collect()
}

/// What scripts and data files say about images that stay as they are.
#[derive(Default)]
struct Kept {
    /// The start of their paths, as it is written: a path is often made of pieces (`"images/cards/" + name`).
    paths: BTreeSet<String>,
    /// Names of the values that hold such a path. A data file can have them.
    names: BTreeSet<String>,
}
impl Kept {
    fn has(&self, file: &str) -> bool {
        self.paths.iter().any(|k| file.strip_prefix(k.as_str()).is_some_and(|rest| rest.is_empty() || k.contains('/') || rest.starts_with('/')))
    }
    fn text(&mut self, (kind, w): (Kind, &str)) { if kind == Kind::Str { self.paths.insert(plain(w).replace("\\\\", "/").replace('\\', "/")); } }
}
fn plain(s: &str) -> &str { s.trim_matches(['"', '\'', '`']) }

/// The images that a JSON file of the project wants as they are, and the ones in the values called `names`.
fn data(v: &Value, names: &BTreeSet<String>, out: &mut BTreeSet<String>) {
    fn texts(v: &Value, out: &mut BTreeSet<String>) {
        match v {
            Value::String(s) => { out.insert(s.replace('\\', "/")); }
            Value::Array(a) => a.iter().for_each(|x| texts(x, out)),
            Value::Object(m) => m.values().for_each(|x| texts(x, out)),
            _ => {}
        }
    }
    match v {
        Value::Object(m) => {
            let hard = m.get("pixel_art") == Some(&Value::Bool(true)) || m.get("blend").is_some_and(|b| b == "cutout");
            for (k, x) in m { if hard || AS_IT_IS.contains(&k.as_str()) || names.contains(k) { texts(x, out); } else { data(x, names, out); } }
        }
        Value::Array(a) => a.iter().for_each(|x| data(x, names, out)),
        _ => {}
    }
}

type Words<'a> = Vec<(Kind, &'a str)>;
/// A script without spaces and comments. A text with values inside (`` `images/${name}.png` ``) becomes its pieces and the
/// words of the values.
fn words<'a>(src: &'a str, out: &mut Words<'a>) {
    for t in rhai_lex::tokens(src) {
        let mut w = &src[t.range];
        if matches!(t.kind, Kind::Space | Kind::Comment) { continue; }
        while t.kind == Kind::Str && w.starts_with(['`', '}']) && let Some((text, value)) = w.split_once("${") && let Some(end) = value.find('}') {
            out.push((Kind::Str, text.trim_start_matches('}')));
            words(&value[..end], out);
            w = &value[end..];
        }
        out.push((t.kind, w.trim_start_matches(if t.kind == Kind::Str { '}' } else { '\0' })));
    }
}
fn depth((kind, w): (Kind, &str)) -> i32 { match w { "(" | "[" | "{" if kind != Kind::Str => 1, ")" | "]" | "}" if kind != Kind::Str => -1, _ => 0 } }
/// The first word from here that is outside every bracket opened since then and where `stop` says so, or the bracket that closes
/// what is around it.
fn end(t: &Words, from: usize, stop: impl Fn(&str) -> bool) -> usize {
    let mut open = 0;
    (from..t.len()).find(|i| { if open == 0 && t[*i].0 != Kind::Str && stop(t[*i].1) { return true; } open += depth(t[*i]); open < 0 }).unwrap_or(t.len())
}
/// The bracket that closes the one at `from`.
fn close(t: &Words, from: usize) -> usize { end(t, from + 1, |_| false) }
fn at<'a>(t: &Words<'a>, i: usize) -> &'a str { t.get(i).map_or("", |w| w.1) }

/// What the scripts of a game say.
fn scripts(all: &[String]) -> Kept {
    let all: Vec<Words> = all.iter().map(|s| { let mut w = vec![]; words(s, &mut w); w }).collect();
    let mut places: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
    for (n, t) in all.iter().enumerate() { for (i, w) in t.iter().enumerate() { places.entry(w.1).or_default().push((n, i)); } }
    let find = |w: &str| places.get(w).into_iter().flatten().copied();
    let mut kept = Kept::default();
    for t in all.iter().filter(|t| t.iter().any(|w| AS_IT_IS.contains(&plain(w.1)))) { t.iter().for_each(|w| kept.text(*w)); }

    // Pieces of script that a shared path comes from: which script, the first word and the last one. First, what is handed over;
    // `share(text)` has no file.
    let calls = |f: &str| find(f).filter(|(n, i)| at(&all[*n], i + 1) == "(" && (*i == 0 || at(&all[*n], i - 1) != "fn")).map(|(n, i)| (n, i + 2, close(&all[n], i + 1))).collect::<Vec<_>>();
    let mut todo = calls("save_image");
    todo.extend(calls("share").into_iter().map(|(n, from, to)| (n, end(&all[n], from, |w| w == ",").min(to), to)));
    let mut seen = BTreeSet::new();
    while let Some((n, from, to)) = todo.pop() {
        let mut next = from;
        while next < to {
            let (t, i) = (&all[n], next);
            next += 1;
            // A new photo of the game is a file of its own: its name says nothing about the images of the project.
            if t[i].1 == "screenshot" && at(t, i + 1) == "(" { next = close(t, i + 1); continue; }
            kept.text(t[i]);
            if !matches!(t[i].0, Kind::Ident | Kind::Func) { continue; }
            // A variable is of its own script. A function, and a value of an object, can come from any other.
            let (w, value, call) = (t[i].1, i > 0 && at(t, i - 1).ends_with('.'), at(t, i + 1) == "(");
            if value && !call { kept.names.insert(w.into()); }
            for (m, j) in find(w).filter(|(m, _)| value || call || *m == n) {
                if !seen.insert((m, j)) { continue; }
                let t = &all[m];
                match (at(t, j + 1), at(t, j + 2)) {
                    // A function that gives the path back.
                    _ if j > 0 && at(t, j - 1) == "fn" => { let body = close(t, j + 1) + 1; todo.push((m, body, close(t, body))); }
                    // What goes into it.
                    ("=" | "+=" | ":", _) => todo.push((m, j + 2, end(t, j + 2, |w| w == ";" || w == ","))),
                    ("in", _) => todo.push((m, j + 2, end(t, j + 2, |w| w == "{"))),
                    ("[", _) if at(t, close(t, j + 1) + 1) == "=" => { let from = close(t, j + 1) + 2; todo.push((m, from, end(t, from, |w| w == ";"))); }
                    (".", "push" | "insert") => todo.push((m, j + 3, close(t, j + 3))),
                    // A function receives it: whoever calls the function says which image.
                    _ => if let Some(f) = (0..j).rev().find(|f| at(t, *f) == "fn") && close(t, f + 2) > j { todo.extend(calls(at(t, f + 1))); },
                }
            }
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(all: &[&str]) -> Kept { scripts(&all.iter().map(|s| s.to_string()).collect::<Vec<_>>()) }

    /// The path of a shared image is found through variables, pieces of text, functions and other scripts.
    #[test]
    fn a_shared_image_is_followed_to_where_its_path_is_written() {
        let has = |all: &[&str]| kept(all).has("images/cards/a.png");
        for one in [r#"share("look", "images/cards/a.png");"#, r#"save_image("images/cards/" + name);"#, "save_image(`images/cards/${name}.png`);", r#"save_image("images\\cards\\a.png");"#,
            r#"let f = "images/cards/a.png"; share("look", f);"#, r#"let d = "images/cards"; share("look", `${d}/a.png`);"#, r#"let l = []; l.push("images/cards/a.png"); save_image(l[0]);"#,
            r#"let m = #{}; m["a"] = "images/cards/a.png"; save_image(m.a);"#, r#"for f in ["images/cards/a.png"] { save_image(f); }"#, r#"let f = if x { "images/cards/a.png" } else { "" }; share("", f);"#,
            r#"fn card(n) { let d = "images/cards/"; d + n } save_image(card("a.png"));"#, r#"fn give(text, f) { share(text, f); } give("look", "images/cards/a.png");"#,
            r#"fn open(f) { this.file = f; } fn on_tap() { share("", this.file); } open("images/cards/a.png");"#] { assert!(has(&[one]), "{one}"); }
        assert!(has(&[r#"share("", cards::file(1));"#, r#"fn file(n) { `images/cards/${n}.png` }"#]), "a function of another script");
        assert!(has(&[r#"save_image(global.card);"#, r#"global.card = "images/cards/a.png";"#]), "a value that another script set");
        for one in [r#"ui_set("a", "image", "images/cards/a.png"); share("images/cards/a.png");"#, r#"let f = "images/cards/a.png"; save_image(this.photo); this.photo = screenshot("shot");"#,
            r#"this.item = "images/cards/a.png"; let f = screenshot("shot_" + this.item); save_image(f);"#,
            r#"// save_image("images/cards/a.png")"#, r#"let a = "image"; share("", a + "s.png");"#] { assert!(!has(&[one]), "{one}"); }
        assert!(!has(&[r#"share("", f);"#, r#"let f = "images/cards/a.png";"#]), "a variable of another script is another one");
    }

    /// Out of a whole project: scenes, data files and scripts say what stays, and 3D has its own.
    #[test]
    fn what_stays_as_it_is() {
        let d = std::env::temp_dir().join(format!("forja-screens-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let files = [
            ("scenes/a.scene.json", r#"{"objects": [{"sprite": {"image": "images/hero.png", "pixel_art": true}}, {"tilemap": {"image": "images/tiles.png"}}, {"sprite": {"image": "images/bird.png"}},
                {"terrain": {"heightmap": "images/hills.png"}}, {"vars": {"prize": "images/prize.png", "other": "images/button.png"}}]}"#),
            ("data/shop.json", r#"[{"image": "images/hat.png", "card": "images/card.png"}, {"leaf": {"texture": "images/leaf.png", "blend": "cutout"}}]"#),
            ("scripts/shop.rhai", r#"let shop = read_json("data/shop.json"); fn on_share(i) { share("look", shop[i].card); save_image(this.prize); }"#),
            ("scripts/map.rhai", r#"spawn(#{components: #{terrain: #{heightmap: "images/far/" + n}}});"#),
        ];
        let mut all: BTreeSet<String> = ["hero", "tiles", "bird", "hills", "prize", "button", "hat", "card", "leaf", "far/a", "wall"].iter().map(|n| format!("images/{n}.png")).chain(["images/photo.jpg".into(), "models/a.glb".into(), "images/OLD.PNG".into()]).collect();
        for (f, text) in files {
            fs::create_dir_all(d.join(f).parent().unwrap()).unwrap();
            fs::write(d.join(f), text).unwrap();
            all.insert(f.into());
        }
        assert_eq!(images(&d, &all, |f| f == "images/wall.png"), ["images/bird.png", "images/button.png", "images/hat.png", "images/photo.jpg"]);
        let _ = fs::remove_dir_all(&d);
    }
}
