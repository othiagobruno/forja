//! `read_app_pref`: the small values that an older version of the app (another engine) left in the phone's own store of
//! preferences, under the same store id. Read from the files that the system keeps for the app, once, on the first call.
//! - Android: `/data/data/<package>/shared_prefs/*.xml` (SharedPreferences).
//! - iPhone: `Library/Preferences/*.plist` of the app (NSUserDefaults), binary or text.
//! - Computer, editor and `forja run`: `.forja/app_prefs/` of the project, with a copy of one of those files, or a `.json` map.
//!
//! Nothing is written: the store stays as the old app left it.
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Debug, PartialEq)]
pub enum Pref { Int(i64), Float(f64), Bool(bool), Text(String) }
type Prefs = BTreeMap<String, Pref>;

/// Largest file that is read.
const MAX: u64 = 32 * 1_048_576;

/// Every preference of the app, and what could not be read. When two files have the same name, the one of the game wins:
/// first the file of the old engine's preferences, then the one with the app's id, then the others in order.
pub fn read(dir: &Path) -> (Prefs, Vec<String>) {
    let (mut all, mut bad) = (Prefs::new(), vec![]);
    let mut files: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|f| f.path())
        .filter(|f| f.is_file() && matches!(ending(f).as_str(), "xml" | "plist" | "json")).collect();
    let app = app_id(dir);
    files.sort_by_cached_key(|f| {
        let name = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        (!name.ends_with(ENCODED), !app.as_ref().is_some_and(|a| name.starts_with(a.as_str())), name)
    });
    for f in files {
        let name = f.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let one = match std::fs::metadata(&f).map(|m| m.len()) {
            Ok(n) if n > MAX => Err(format!("it has {} MB; the limit is 32 MB", n / 1_048_576)),
            _ => std::fs::read(&f).map_err(|e| e.to_string()).and_then(|b| parse(&name, &b)),
        };
        match one {
            Ok(one) => for (k, v) in one { all.entry(k).or_insert(v); },
            Err(e) => bad.push(format!("read_app_pref: the preferences file '{name}' could not be read: {e}")),
        }
    }
    (all, bad)
}

fn ending(f: &Path) -> String { f.extension().unwrap_or_default().to_string_lossy().to_lowercase() }

/// Android: the folder above is the package. iPhone: the app's own description, next to the program.
fn app_id(dir: &Path) -> Option<String> {
    if cfg!(target_os = "ios") {
        let info = std::fs::read(std::env::current_exe().ok()?.with_file_name("Info.plist")).ok()?;
        return match plist(&info).ok()?.remove("CFBundleIdentifier")? { Pref::Text(t) => Some(t), _ => None };
    }
    Some(dir.parent()?.file_name()?.to_string_lossy().into_owned())
}

/// End of the name of the Android files whose names and texts are written like in a link (`%7B` for `{`): the engine that makes
/// them passes each one through `android.net.Uri.encode`, which also writes a real `+` as `%2B`.
const ENCODED: &str = ".playerprefs";

fn parse(name: &str, b: &[u8]) -> Result<Prefs, String> {
    if name.ends_with(".json") {
        let v: BTreeMap<String, serde_json::Value> = serde_json::from_slice(b).map_err(|e| e.to_string())?;
        return Ok(v.into_iter().filter_map(|(k, v)| Some((k, match v {
            serde_json::Value::Bool(b) => Pref::Bool(b),
            serde_json::Value::String(t) => Pref::Text(t),
            serde_json::Value::Number(n) => n.as_i64().map(Pref::Int).or_else(|| n.as_f64().map(Pref::Float))?,
            _ => return None,
        }))).collect());
    }
    if name.ends_with(".plist") { return plist(b); }
    let all = android(std::str::from_utf8(b).map_err(|_| "it is not text")?)?;
    if !name.trim_end_matches(".xml").ends_with(ENCODED) { return Ok(all); }
    Ok(all.into_iter().map(|(k, v)| (decode(&k), match v { Pref::Text(t) => Pref::Text(decode(&t)), v => v })).collect())
}

/// `%7B` becomes `{`. What is not a pair of digits, or would not be text, stays as it is.
fn decode(t: &str) -> String {
    let (b, mut out, mut i) = (t.as_bytes(), Vec::with_capacity(t.len()), 0);
    while i < b.len() {
        let two = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten().filter(|h| h.iter().all(u8::is_ascii_hexdigit));
        match two.and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()) {
            Some(c) => { out.push(c); i += 3; }
            None => { out.push(b[i]); i += 1; }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| t.to_string())
}

/// One mark of the text: `<name rest>`, and what comes after it until the next one.
struct Mark<'a> { name: &'a str, rest: &'a str, after: &'a str }
fn marks(t: &str) -> impl Iterator<Item = Mark<'_>> {
    t.split('<').skip(1).filter_map(|p| {
        let (m, after) = p.split_once('>')?;
        let m = m.trim_end_matches('/');
        let (name, rest) = m.split_once(char::is_whitespace).unwrap_or((m, ""));
        Some(Mark { name, rest, after })
    })
}
fn plain(t: &str) -> String {
    let (mut out, mut left) = (String::with_capacity(t.len()), t);
    while let Some(i) = left.find('&') {
        out.push_str(&left[..i]);
        left = &left[i..];
        let c = left.find(';').and_then(|e| Some((match &left[1..e] {
            "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'',
            n => char::from_u32(match n.strip_prefix("#x") { Some(h) => u32::from_str_radix(h, 16).ok()?, None => n.strip_prefix('#')?.parse().ok()? })?,
        }, e + 1)));
        let (c, n) = c.unwrap_or(('&', 1));
        out.push(c);
        left = &left[n..];
    }
    out + left
}
fn field<'a>(rest: &'a str, name: &str) -> Option<&'a str> {
    rest.split_once(&format!("{name}=\""))?.1.split_once('"').map(|(v, _)| v)
}

fn android(t: &str) -> Result<Prefs, String> {
    let mut all = Prefs::new();
    let (mut map, mut set) = (false, false);
    for m in marks(t) {
        match m.name { "map" => map = true, "set" => set = !m.rest.is_empty(), "/set" => set = false, _ => {} }
        // The texts inside a set have no name of their own.
        let Some(k) = field(m.rest, "name").filter(|_| !set) else { continue };
        let v = field(m.rest, "value");
        let v = match m.name {
            "int" | "long" => v.and_then(|v| v.parse().ok()).map(Pref::Int),
            "float" => v.and_then(|v| v.parse().ok()).map(Pref::Float),
            "boolean" => v.map(|v| Pref::Bool(v == "true")),
            "string" => Some(Pref::Text(plain(m.after))),
            _ => None,
        };
        // `<string name="a" />` has no text; what follows it is the space before the next one.
        let v = match v { Some(Pref::Text(_)) if t_ends_alone(t, m.rest) => Some(Pref::Text(String::new())), v => v };
        if let Some(v) = v { all.insert(plain(k), v); }
    }
    if map { Ok(all) } else { Err("it is not a list of preferences".into()) }
}
/// This mark closes itself (`/>`). `rest` is a piece of `t`.
fn t_ends_alone(t: &str, rest: &str) -> bool {
    let end = rest.as_ptr() as usize - t.as_ptr() as usize + rest.len();
    t[end..].starts_with('/')
}

fn plist(b: &[u8]) -> Result<Prefs, String> {
    if b.starts_with(b"bplist0") { return binary(b).ok_or_else(|| "the file is damaged".into()); }
    let t = std::str::from_utf8(b).map_err(|_| "it is not text")?;
    let (mut all, mut depth, mut key, mut found) = (Prefs::new(), 0, None, false);
    for m in marks(t) {
        match m.name {
            "dict" | "array" => { if !t_ends_alone(t, m.rest_or_name()) { depth += 1; } found = true; if depth > 1 { key = None; } }
            "/dict" | "/array" => depth -= 1,
            "key" if depth == 1 => key = Some(plain(m.after)),
            "integer" | "real" | "true" | "false" | "string" if depth == 1 => {
                let v = match m.name {
                    "integer" => m.after.trim().parse().ok().map(Pref::Int),
                    "real" => m.after.trim().parse().ok().map(Pref::Float),
                    "string" if t_ends_alone(t, m.rest_or_name()) => Some(Pref::Text(String::new())),
                    "string" => Some(Pref::Text(plain(m.after))),
                    b => Some(Pref::Bool(b == "true")),
                };
                if let (Some(k), Some(v)) = (key.take(), v) { all.insert(k, v); }
            }
            _ => {}
        }
    }
    if found { Ok(all) } else { Err("it is not a list of preferences".into()) }
}
impl<'a> Mark<'a> { fn rest_or_name(&self) -> &'a str { if self.rest.is_empty() { self.name } else { self.rest } } }

/// Apple's binary list: the objects, a table with the place of each one, and 32 bytes at the end that say where the table is.
fn binary(b: &[u8]) -> Option<Prefs> {
    let num = |at: usize, n: usize| Some(b.get(at..at.checked_add(n)?)?.iter().fold(0u64, |a, c| a << 8 | *c as u64));
    let end = b.len().checked_sub(32)?;
    let (wide, link) = (num(end + 6, 1)? as usize, num(end + 7, 1)? as usize);
    let (top, table) = (num(end + 16, 8)? as usize, num(end + 24, 8)? as usize);
    if !(1..=8).contains(&wide) || !(1..=8).contains(&link) { return None; }
    let place = |i: usize| Some(num(table.checked_add(i.checked_mul(wide)?)?, wide)? as usize);
    // Kind of the object, how many things it has and where they start.
    let open = |i: usize| {
        let at = place(i)?;
        let (kind, n) = (num(at, 1)? as usize >> 4, num(at, 1)? as usize & 15);
        if n < 15 || kind < 4 { return Some((kind, n, at + 1)); }
        let size = 1usize << (num(at + 1, 1)? & 3);
        Some((kind, num(at + 2, size)? as usize, at + 2 + size))
    };
    let value = |i: usize| -> Option<Pref> {
        let (kind, n, at) = open(i)?;
        Some(match kind {
            0 if n == 8 || n == 9 => Pref::Bool(n == 9),
            // Below 8 bytes they have no sign; with 8 they do.
            1 if n <= 3 => Pref::Int(num(at, 1 << n)? as i64),
            2 if n == 2 => Pref::Float(f32::from_bits(num(at, 4)? as u32) as f64),
            2 if n == 3 => Pref::Float(f64::from_bits(num(at, 8)?)),
            5 | 7 => Pref::Text(std::str::from_utf8(b.get(at..at.checked_add(n)?)?).ok()?.into()),
            6 => Pref::Text(String::from_utf16_lossy(&b.get(at..at.checked_add(n.checked_mul(2)?)?)?.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>())),
            _ => return None,
        })
    };
    let (13, n, at) = open(top)? else { return None };
    if n > b.len() { return None; }
    Some((0..n).filter_map(|i| match value(num(at + i * link, link)? as usize)? {
        Pref::Text(k) => Some((k, value(num(at + (n + i) * link, link)? as usize)?)),
        _ => None,
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_preferences_come_with_their_types() {
        let x = "<?xml version='1.0' encoding='utf-8' standalone='yes' ?>\n<map>\n    <string name=\"Player%20Data\">%7B%22coins%22%3A12%2C%22name%22%3A%22Jo%C3%A3o%20%2B%22%7D</string>\n    \
            <int name=\"level\" value=\"-7\" />\n    <float name=\"volume\" value=\"0.75\" />\n    <string name=\"empty\"></string>\n    <string name=\"none\" />\n    \
            <long name=\"when\" value=\"1766900000000\" />\n    <boolean name=\"sound\" value=\"true\" />\n    <set name=\"tags\">\n        <string>a</string>\n    </set>\n</map>\n";
        let p = parse("com.example.app.v2.playerprefs.xml", x.as_bytes()).unwrap();
        assert_eq!(p["Player Data"], Pref::Text("{\"coins\":12,\"name\":\"João +\"}".into()));
        assert_eq!((&p["level"], &p["volume"], &p["when"]), (&Pref::Int(-7), &Pref::Float(0.75), &Pref::Int(1766900000000)));
        assert_eq!((&p["empty"], &p["none"], &p["sound"]), (&Pref::Text("".into()), &Pref::Text("".into()), &Pref::Bool(true)));
        assert_eq!(p.len(), 7);
        // Another file of the app is not written like a link: a % is a %. The marks of the XML are always undone.
        let q = parse("other.xml", b"<map><string name=\"a&amp;b\">50%25 &lt;x&gt; &#10;&quot;</string></map>").unwrap();
        assert_eq!(q["a&b"], Pref::Text("50%25 <x> \n\"".into()));
        assert!(parse("other.xml", b"hello").is_err());
    }

    #[test]
    fn text_that_is_not_well_encoded_stays() {
        assert_eq!((decode("100%"), decode("%zz%41"), decode("%ff")), ("100%".into(), "%zzA".into(), "%ff".into()));
    }

    #[test]
    fn iphone_preferences_in_text() {
        let x = "<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>a</key><string>x &amp; y</string><key>inside</key><dict><key>a</key><integer>9</integer></dict>\
            <key>n</key><integer>42</integer><key>e</key><string/><key>f</key><real>1.5</real><key>t</key><true/><key>l</key><array><string>no</string></array></dict></plist>";
        let p = parse("com.example.app.plist", x.as_bytes()).unwrap();
        assert_eq!(p, [("a", Pref::Text("x & y".into())), ("e", Pref::Text("".into())), ("f", Pref::Float(1.5)), ("n", Pref::Int(42)), ("t", Pref::Bool(true))]
            .map(|(k, v)| (k.to_string(), v)).into());
    }

    /// The same list, written by Apple's own program, and every damaged version of it: no answer, never a stop.
    #[cfg(target_os = "macos")]
    #[test]
    fn iphone_preferences_in_binary() {
        let d = std::env::temp_dir().join(format!("forja-prefs-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join("com.example.app.plist");
        let long = "0123456789abcdef".repeat(40);
        let x = format!("<?xml version=\"1.0\"?><plist version=\"1.0\"><dict><key>a</key><string>João ☂</string><key>n</key><integer>-42</integer><key>big</key><integer>70000</integer>\
            <key>f</key><real>1.5</real><key>t</key><false/><key>long</key><string>{long}</string><key>l</key><array><string>no</string></array></dict></plist>");
        std::fs::write(&f, x).unwrap();
        assert!(std::process::Command::new("plutil").args(["-convert", "binary1"]).arg(&f).status().unwrap().success());
        let (p, bad) = read(&d);
        assert!(bad.is_empty(), "{bad:?}");
        assert_eq!(p, [("a", Pref::Text("João ☂".into())), ("n", Pref::Int(-42)), ("big", Pref::Int(70000)), ("f", Pref::Float(1.5)), ("t", Pref::Bool(false)), ("long", Pref::Text(long))]
            .map(|(k, v)| (k.to_string(), v)).into());
        let b = std::fs::read(&f).unwrap();
        for i in 0..b.len() { let _ = binary(&b[..i]); for v in [0, 0x7f, 0xff] { let mut c = b.clone(); c[i] = v; let _ = binary(&c); } }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_file_of_the_old_game_wins() {
        let d = std::env::temp_dir().join(format!("forja-prefs-order-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for (f, v) in [("a_library.xml", 1), ("com.example.app.v2.playerprefs.xml", 2)] { std::fs::write(d.join(f), format!("<map><int name=\"level\" value=\"{v}\" /></map>")).unwrap(); }
        std::fs::write(d.join("broken.xml"), "?").unwrap();
        let (p, bad) = read(&d);
        assert_eq!(p["level"], Pref::Int(2));
        assert!(bad.len() == 1 && bad[0].contains("broken.xml"), "{bad:?}");
        let _ = std::fs::remove_dir_all(&d);
    }
}
