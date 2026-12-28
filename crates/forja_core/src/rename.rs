//! Troca o nome de um objeto sem quebrar quem o cita: campos da cena e textos dos scripts.
use crate::*;
use serde_json::Value;
use std::ops::Range;

/// Letras que quebrariam um script ou que o motor usa nas copias de moldes ("copia#2/roda").
pub fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() { return Err("The name cannot be empty.".into()); }
    match name.chars().find(|c| c.is_control() || "\"`\\/#$".contains(*c)) { Some(c) => Err(format!("The name cannot have the character {c:?}.")), None => Ok(()) }
}

/// Passa por todos os campos de um objeto que guardam o nome de outro objeto, menos o parent.
pub fn refs(o: &mut GameObject, f: &mut impl FnMut(&mut String)) {
    let c = &mut o.components;
    if let Some(t) = c.camera.as_mut().and_then(|c| c.follow.as_mut()) { f(t); }
    if let Some(r) = c.camera_rig.as_mut() { for t in r.follow.iter_mut().chain(r.look_at.iter_mut()).chain(r.focus.iter_mut()) { f(t); } }
    if let Some(t) = c.camera_rail.as_mut().and_then(|r| r.look_at.as_mut()) { f(t); }
    if let Some(t) = c.camera_view.as_mut().and_then(|v| v.follow.as_mut()) { f(t); }
    if let Some(v) = c.virtual_camera.as_mut() { for t in v.target.iter_mut().chain(v.zone.iter_mut()) { f(t); } }
    for m in c.timeline.iter_mut().flat_map(|t| &mut t.cameras).filter(|m| !m.camera.is_empty()) { f(&mut m.camera); }
    if let Some(w) = c.crowd.as_mut() { f(&mut w.graph); for t in w.templates.iter_mut().chain(w.around.iter_mut()) { f(t); } }
    if let Some(t) = c.joint.as_mut().and_then(|j| j.to.as_mut()) { f(t); }
    if let Some(p) = c.model_part.as_mut() { f(&mut p.of); }
    for w in c.vehicle.iter_mut().flat_map(|v| &mut v.wheels) { f(&mut w.object); }
    for t in c.ik.iter_mut().flat_map(|k| &mut k.chains).filter_map(|k| k.target.as_mut()) { f(t); }
}

/// Muda o nome e corrige parent, camera e rodas. Nao mexe em scripts nem nos parametros deles.
pub fn object(scene: &mut Scene, old: &str, new: &str) -> Result<(), String> {
    check_name(new)?;
    if !scene.objects.iter().any(|o| o.id == old) { return Err(format!("The object \"{old}\" does not exist.")); }
    // A part's name comes from its prefab file: renaming it here would drop the part and add a loose copy.
    if let Some((root, part)) = crate::prefab::instance_of(scene, old).filter(|(_, p)| !p.is_empty()) {
        return Err(format!("\"{old}\" is part \"{part}\" of the prefab instance \"{root}\": its name comes from the prefab. Rename it in the prefab file, or rename \"{root}\"."));
    }
    if scene.objects.iter().any(|o| o.id == new) { return Err(format!("There is already an object named \"{new}\". Choose another name.")); }
    // The parts of a prefab instance (and of create copies) are named "<root>/<part>": they follow the root.
    let deep = format!("{old}/");
    let to = |s: &str| if s == old { Some(new.to_string()) } else { s.strip_prefix(&deep).map(|r| format!("{new}/{r}")) };
    for o in &mut scene.objects {
        if let Some(n) = to(&o.id) { o.id = n; }
        if let Some(n) = o.parent.as_deref().and_then(to) { o.parent = Some(n); }
        refs(o, &mut |s| if let Some(n) = to(s) { *s = n; });
    }
    Ok(())
}

/// Parametros de script com exatamente este texto, em qualquer nivel. Com `new`, troca. Devolve quantos achou.
pub fn params(o: &mut GameObject, old: &str, new: Option<&str>) -> usize {
    fn walk(v: &mut Value, old: &str, new: Option<&str>) -> usize {
        match v {
            Value::String(s) if s == old => { if let Some(n) = new { *s = n.into(); } 1 }
            Value::Array(a) => a.iter_mut().map(|x| walk(x, old, new)).sum(),
            Value::Object(m) => m.values_mut().map(|x| walk(x, old, new)).sum(),
            _ => 0,
        }
    }
    let Some(s) = &mut o.components.script else { return 0 };
    let Ok(mut v) = serde_json::to_value(&s.params) else { return 0 };
    let n = walk(&mut v, old, new);
    if n > 0 && new.is_some() && let Ok(p) = serde_json::from_value(v) { s.params = p; }
    n
}

/// Onde o script cita o objeto `name`. O mesmo texto usado como etiqueta, variavel, acao ou arquivo fica de fora.
pub fn uses(code: &str, name: &str) -> Vec<Range<usize>> {
    let mut s = Scan { b: code.as_bytes(), code, name, i: 0, calls: vec![], out: vec![] };
    if !name.is_empty() { s.run(false); }
    s.out
}
pub fn replace(code: &str, old: &str, new: &str) -> String {
    let mut t = code.to_string();
    for r in uses(code, old).into_iter().rev() { t.replace_range(r, new); }
    t
}

/// true quando o argumento `n` desta funcao nunca e o nome de um objeto.
fn other_meaning(f: &str, n: usize) -> bool {
    match f {
        "find_tag" | "play_sound" | "set_visual" | "set_quality" | "axis" | "pressed" | "just_pressed" | "load_scene" | "bot_axis" | "bot_press" | "log" | "print" | "debug"
        | "app_file_exists" | "read_app_file" | "delete_app_file" | "read_app_pref" | "parse_json" => true,
        "get_var" | "set_var" | "save" | "load" => n == 0,
        "has_tag" | "set_text" | "set_color" | "color_to" | "tween" | "emit" | "set_emitter" => n == 1,
        "light_flicker" => n == 3,
        "set_material" | "reset_material" | "set_shader_param" => n >= 1,
        _ => false,
    }
}

struct Call { name: String, arg: usize }
struct Scan<'a> { b: &'a [u8], code: &'a str, name: &'a str, i: usize, calls: Vec<Call>, out: Vec<Range<usize>> }
impl Scan<'_> {
    fn at(&self, i: usize) -> u8 { self.b.get(i).copied().unwrap_or(0) }
    /// Ultimo caractere antes de `i` que nao e espaco.
    fn before(&self, i: usize) -> usize { let mut i = i; while i > 0 && self.at(i - 1).is_ascii_whitespace() { i -= 1; } i }
    fn after(&self, i: usize) -> u8 { let mut i = i; while self.at(i).is_ascii_whitespace() { i += 1; } self.at(i) }
    /// Le codigo. Com `inner`, para na chave que fecha um ${...}.
    fn run(&mut self, inner: bool) {
        let floor = self.calls.len();
        while self.i < self.b.len() {
            let (c, i) = (self.at(self.i), self.i);
            match c {
                b'/' if self.at(i + 1) == b'/' => while self.i < self.b.len() && self.at(self.i) != b'\n' { self.i += 1; },
                b'/' if self.at(i + 1) == b'*' => self.comment(),
                b'"' | b'`' => self.text(c),
                b'\'' => { self.i += 1; while self.i < self.b.len() && self.at(self.i) != b'\'' { self.i += if self.at(self.i) == b'\\' { 2 } else { 1 }; } self.i += 1; }
                b'(' | b'[' | b'{' => {
                    let end = self.before(i);
                    let mut a = end;
                    while a > 0 && (self.at(a - 1).is_ascii_alphanumeric() || self.at(a - 1) == b'_') { a -= 1; }
                    let name = if c == b'(' { self.code[a..end].to_string() } else { String::new() };
                    // Em x.has_tag("a"), x e o primeiro argumento.
                    let dot = self.before(a);
                    self.calls.push(Call { arg: usize::from(c == b'(' && dot > 0 && self.at(dot - 1) == b'.'), name });
                    self.i += 1;
                }
                b')' | b']' | b'}' => {
                    self.i += 1;
                    if self.calls.len() > floor { self.calls.pop(); } else if inner && c == b'}' { return; }
                }
                b',' => { if let Some(c) = self.calls.last_mut() { c.arg += 1; } self.i += 1; }
                _ => self.i += 1,
            }
        }
    }
    fn comment(&mut self) {
        let mut deep = 0;
        while self.i < self.b.len() {
            match (self.at(self.i), self.at(self.i + 1)) { (b'/', b'*') => { deep += 1; self.i += 2; } (b'*', b'/') => { deep -= 1; self.i += 2; if deep == 0 { return; } } _ => self.i += 1 }
        }
    }
    fn text(&mut self, quote: u8) {
        let skip = self.calls.last().is_some_and(|c| other_meaning(&c.name, c.arg));
        let b = self.before(self.i);
        // Colado em outro texto com +, a ponta nao e um nome inteiro: "moeda" + n.
        let mut open = b > 0 && self.at(b - 1) == b'+';
        self.i += 1;
        let mut from = self.i;
        while self.i < self.b.len() {
            let c = self.at(self.i);
            if c == quote {
                let to = self.i;
                self.i += 1;
                let right = self.after(self.i) == b'+';
                if !skip { self.piece(from..to, open, right); }
                return;
            }
            if c == b'\\' && quote == b'"' { self.i += 2; continue; }
            if c == b'$' && quote == b'`' && self.at(self.i + 1) == b'{' {
                if !skip { self.piece(from..self.i, open, true); }
                self.i += 2;
                self.run(true);
                open = true;
                from = self.i;
                continue;
            }
            self.i += 1;
        }
    }
    /// Compara cada parte de "copia/roda". Uma ponta aberta nao conta, porque o resto vem de fora.
    fn piece(&mut self, r: Range<usize>, left: bool, right: bool) {
        let parts: Vec<&str> = self.code[r.clone()].split('/').collect();
        let (mut at, last) = (r.start, parts.len() - 1);
        for (n, p) in parts.into_iter().enumerate() {
            if p == self.name && !(n == 0 && left) && !(n == last && right) { self.out.push(at..at + p.len()); }
            at += p.len() + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn same_word_with_another_meaning_stays() {
        let code = r#"fn f(other) {
    // "coin" no comentario /* nao conta */
    if has_tag(other, "coin") || other.has_tag("coin") { create("coin", 0, 1, 2); play_sound("sounds/coin.wav"); }
    for c in find_tag("coin") { if c == "coin" { destroy(c); } }
    set_text("coin", "coin"); set_var("coin", get_var("coin") + 1); axis("coin");
}"#;
        assert_eq!(replace(code, "coin", "moeda"), r#"fn f(other) {
    // "coin" no comentario /* nao conta */
    if has_tag(other, "coin") || other.has_tag("coin") { create("moeda", 0, 1, 2); play_sound("sounds/coin.wav"); }
    for c in find_tag("coin") { if c == "moeda" { destroy(c); } }
    set_text("moeda", "coin"); set_var("coin", get_var("coin") + 1); axis("coin");
}"#);
    }
    #[test]
    fn names_inside_copies_and_joined_text() {
        for (a, b) in [
            (r#"set_color(this.id + "/wheel", "wheel")"#, r#"set_color(this.id + "/roda", "wheel")"#),
            ("exists(`${this.id}/wheel`)", "exists(`${this.id}/roda`)"),
            ("exists(`${find(\"wheel\")}wheel`)", "exists(`${find(\"roda\")}wheel`)"),
            (r#"exists("wheel" + n)"#, r#"exists("wheel" + n)"#),
            (r#"destroy("big wheel"); destroy("wheel")"#, r#"destroy("big wheel"); destroy("roda")"#),
            (r#"log("a \" b"); destroy("wheel")"#, r#"log("a \" b"); destroy("roda")"#),
            (r#"emit("wheel", "wheel"); set_emitter("wheel", "wheel")"#, r#"emit("roda", "wheel"); set_emitter("roda", "wheel")"#),
            (r#"tween("wheel", "wheel", 1.0, 0.5); color_to("wheel", "wheel", 1.0)"#, r#"tween("roda", "wheel", 1.0, 0.5); color_to("roda", "wheel", 1.0)"#),
            (r#"set_visual("wheel"); light_flicker("wheel", 1.0, 2.0, "wheel")"#, r#"set_visual("wheel"); light_flicker("roda", 1.0, 2.0, "wheel")"#),
            (r#"/* a /* b */ "wheel" */ let x = ["wheel", '"', "wheel"];"#, r#"/* a /* b */ "wheel" */ let x = ["roda", '"', "roda"];"#),
        ] { assert_eq!(replace(a, "wheel", "roda"), b); }
    }
    #[test]
    fn broken_code_does_not_crash() {
        for c in ["\"", "`${", "/*", "'", ")", "}", "f(\"a", "\"\\", "ação(\"a\")", "`${\"a\"", ""] { uses(c, "a"); }
        assert_eq!(uses("ação(\"a\")", "a").len(), 1);
    }
    #[test]
    fn scene_references_follow() {
        let mut s = Scene { settings: Default::default(), objects: vec![] };
        ops::upsert(&mut s, &[json!({"id":"car","components":{"vehicle":{"wheels":[{"object":"w"}]}}}), json!({"id":"w","parent":"car"}),
            json!({"id":"cam","components":{"camera":{"follow":"car"},"script":{"path":"scripts/a.rhai","params":{"who":"car","list":["car",1]}}}})]).unwrap();
        object(&mut s, "w", "roda").unwrap();
        object(&mut s, "car", "carro").unwrap();
        assert_eq!(s.objects[0].components.vehicle.as_ref().unwrap().wheels[0].object, "roda");
        assert_eq!(s.objects[1].parent.as_deref(), Some("carro"));
        assert_eq!(s.objects[2].components.camera.as_ref().unwrap().follow.as_deref(), Some("carro"));
        assert_eq!(params(&mut s.objects[2], "car", None), 2);
        assert_eq!(params(&mut s.objects[2], "car", Some("carro")), 2);
        assert_eq!(params(&mut s.objects[2], "car", None), 0);
        assert!(object(&mut s, "carro", "cam").is_err() && object(&mut s, "carro", "").is_err() && object(&mut s, "carro", "a/b").is_err());
    }
}
