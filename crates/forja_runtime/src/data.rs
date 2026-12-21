//! Dados do projeto para os scripts (`data/*.json`, formato em forja_core::data) e data e hora reais.
//! Os arquivos sao lidos uma vez (do disco no editor; do pacote no celular). O que o script pede vira valor do Rhai no
//! primeiro pedido, e so isso: values take three to four times the memory of the text, and most tables are only read by id.
use bevy::asset::{AssetServer, io::AssetSourceId};
use forja_core::data as core;
use rhai::{Array, Dynamic, Map};
use std::{collections::HashMap, ops::Range, path::Path};

/// A file of `data/`.
enum File {
    /// As it came: nobody asked for it yet.
    Text(Box<str>),
    /// Asked by id only: each item becomes a value when the script asks for it.
    Items(Items),
    /// Asked whole.
    Whole(Table),
}

struct Table {
    all: Dynamic,
    ids: Vec<String>,
    /// Posicao de cada id na lista; vazio quando o arquivo e um objeto de itens (o id e a chave).
    at: HashMap<String, usize>,
}
impl Table {
    fn new(name: &str, text: &str, key: &str) -> Result<Self, String> {
        let v = read(name, text)?;
        let rows = core::rows(&v, key).unwrap_or_default();
        let ids: Vec<String> = rows.iter().filter_map(|(id, _)| id.clone()).collect();
        let at = if v.is_array() { rows.iter().enumerate().filter_map(|(i, (id, _))| Some((id.clone()?, i))).collect() } else { HashMap::new() };
        Ok(Table { all: value(name, &v)?, ids, at })
    }
    fn item(&self, id: &str) -> Dynamic {
        let found = match self.at.get(id) {
            Some(&i) => self.all.read_lock::<Array>().and_then(|a| a.get(i).cloned()),
            None => self.all.read_lock::<Map>().and_then(|m| m.get(id).cloned()),
        };
        found.unwrap_or(Dynamic::UNIT)
    }
}

fn read(name: &str, text: &str) -> Result<serde_json::Value, String> { core::parse(&format!("{name}.json"), text).map_err(|e| format!("{}:{}: {}", e.file, e.line, e.message)) }
fn value(name: &str, v: &serde_json::Value) -> Result<Dynamic, String> { rhai::serde::to_dynamic(v).map_err(|e| format!("data/{name}.json: {e}")) }

/// A piece of the text of a file.
type Piece = Range<u32>;
struct Items {
    text: Box<str>,
    /// In the order of the file: the id, if it has one, and the item.
    list: Vec<(Option<Piece>, Piece)>,
    /// The places in `list` of the ones with an id, in the order of the ids. Of two items with the same id the last one wins.
    by_id: Vec<u32>,
    /// The file is a table: it has a list of ids to give.
    table: bool,
    /// The items that the script asked for.
    ready: HashMap<String, Dynamic>,
}
impl Items {
    /// `Err` gives the text back: it is not a list or an object of items, it is not valid, or it writes an id in an unusual way
    /// (`"\u0061"`, `1e3`). Whoever reads the whole file deals with all of these.
    fn new(text: Box<str>, key: &str) -> Result<Self, Box<str>> {
        let named = match text.trim_start().as_bytes().first() { Some(b'{') => true, Some(b'[') => false, _ => return Err(text) };
        if u32::try_from(text.len()).is_err() || serde_json::from_str::<serde::de::IgnoredAny>(&text).is_err() { return Err(text); }
        let piece = |r: Range<usize>| r.start as u32..r.end as u32;
        let (mut list, mut plain) = (vec![], true);
        each(&text, |name, item| {
            let id = if named { name } else {
                let mut id = None;
                if text.as_bytes()[item.start] == b'{' {
                    each(&text[item.clone()], |field, v| {
                        let Some(f) = field.map(|f| &text[item.start + f.start..item.start + f.end]) else { return };
                        plain &= !f.contains('\\');
                        if f == key { id = Some(item.start + v.start..item.start + v.end); }
                    });
                }
                id.and_then(|v| match text.as_bytes()[v.start] {
                    b'"' => Some(v.start + 1..v.end - 1),
                    b'-' | b'0'..=b'9' => { plain &= usual(&text[v.clone()]); Some(v) }
                    _ => None,
                })
            };
            plain &= id.clone().is_none_or(|id| !text[id].contains('\\'));
            list.push((id.map(piece), piece(item)));
        });
        list.shrink_to_fit();
        let id = |i: &u32| list[*i as usize].0.as_ref().map(|r| &text[r.start as usize..r.end as usize]);
        let mut by_id: Vec<u32> = (0..list.len() as u32).filter(|i| id(i).is_some()).collect();
        by_id.sort_by_key(|i| id(i));
        // An object keeps one of two equal names, and in the place of the first.
        plain &= !named || by_id.windows(2).all(|w| id(&w[0]) != id(&w[1]));
        let table = !named || !list.is_empty() && list.iter().all(|(_, v)| text.as_bytes()[v.start as usize] == b'{');
        if plain { Ok(Items { list, by_id, table, ready: HashMap::new(), text }) } else { Err(text) }
    }
    fn piece(&self, r: &Piece) -> &str { &self.text[r.start as usize..r.end as usize] }
    fn id(&self, i: u32) -> Option<&str> { self.list[i as usize].0.as_ref().map(|r| self.piece(r)) }
    fn ids(&self) -> impl Iterator<Item = &str> { (0..if self.table { self.list.len() as u32 } else { 0 }).filter_map(|i| self.id(i)) }
    fn item(&mut self, name: &str, id: &str) -> Result<Dynamic, String> {
        if let Some(d) = self.ready.get(id) { return Ok(d.clone()); }
        let after = self.by_id.partition_point(|i| self.id(*i) <= Some(id));
        let Some(i) = after.checked_sub(1).map(|i| self.by_id[i]).filter(|i| self.id(*i) == Some(id)) else { return Ok(Dynamic::UNIT) };
        // What only shows in the value (a number that is too big): the whole file says the line.
        let Ok(v) = serde_json::from_str(self.piece(&self.list[i as usize].1)) else { return read(name, &self.text).map(|_| Dynamic::UNIT) };
        let d = value(name, &v)?;
        self.ready.insert(id.into(), d.clone());
        Ok(d)
    }
}
/// Is `to_string` of this number the same text?
fn usual(n: &str) -> bool { n != "-0" && (n.parse::<i64>().is_ok() || n.parse::<u64>().is_ok()) }
/// Calls `f` with the name (in an object) and the value of each item of the first level. The text is a list or an object, and
/// valid JSON.
fn each(text: &str, mut f: impl FnMut(Option<Range<usize>>, Range<usize>)) {
    let b = text.as_bytes();
    let skip = |mut i: usize, also: u8| { while matches!(b[i], b' ' | b'\n' | b'\r' | b'\t') || b[i] == also { i += 1; } i };
    let after_text = |mut i: usize| { i += 1; while b[i] != b'"' { i += 1 + (b[i] == b'\\') as usize; } i + 1 };
    let mut i = skip(0, b' ');
    let named = b[i] == b'{';
    i += 1;
    loop {
        i = skip(i, b',');
        if matches!(b[i], b']' | b'}') { return; }
        let name = named.then(|| { let end = after_text(i); let n = i + 1..end - 1; i = skip(end, b':'); n });
        let from = i;
        let mut depth = 0;
        loop {
            match b[i] {
                b'"' => i = after_text(i),
                b'[' | b'{' => { depth += 1; i += 1; }
                b']' | b'}' => { depth -= 1; i += 1; }
                _ => { i += 1; while depth == 0 && !matches!(b[i], b',' | b']' | b'}' | b' ' | b'\n' | b'\r' | b'\t') { i += 1; } }
            }
            if depth == 0 { break; }
        }
        f(name, from..i);
    }
}

#[derive(Default)]
pub struct Store {
    /// Pelo nome sem `.json`.
    files: HashMap<String, File>,
    /// Campo do id de cada arquivo, das regras.
    keys: HashMap<String, String>,
}

impl Store {
    /// Troca todos os arquivos. Devolve os erros de leitura (arquivo e linha).
    pub fn set(&mut self, files: Vec<(String, String)>) -> Vec<String> {
        self.files.clear();
        self.keys.clear();
        let mut errors = vec![];
        for (file, text) in files {
            let Some(name) = file.strip_suffix(".json") else { continue };
            if file == core::RULES {
                match core::parse_rules(&text) {
                    Ok(r) => self.keys = r.into_iter().map(|(f, r)| (f, r.key)).collect(),
                    Err(e) => errors.push(format!("{}:{}: {}", e.file, e.line, e.message)),
                }
            } else if !name.starts_with('_') {
                self.files.insert(name.into(), File::Text(text.into()));
            }
        }
        errors
    }

    /// O arquivo inteiro.
    pub fn all(&mut self, name: &str) -> Result<Dynamic, String> {
        let Some(f) = self.files.get_mut(name) else { return Err(missing(&self.files, name)) };
        let text = match f { File::Whole(t) => return Ok(t.all.clone()), File::Text(t) => &*t, File::Items(i) => &i.text };
        let t = Table::new(name, text, field(&self.keys, name))?;
        let all = t.all.clone();
        *f = File::Whole(t);
        Ok(all)
    }
    /// Um item pelo id; () quando nao existe.
    pub fn row(&mut self, name: &str, id: &str) -> Result<Dynamic, String> {
        let Some(f) = self.files.get_mut(name) else { return Err(missing(&self.files, name)) };
        match f.by_id(name, &self.keys)? { File::Items(i) => i.item(name, id), File::Whole(t) => Ok(t.item(id)), File::Text(_) => Ok(Dynamic::UNIT) }
    }
    pub fn ids(&mut self, name: &str) -> Result<Array, String> {
        let Some(f) = self.files.get_mut(name) else { return Err(missing(&self.files, name)) };
        Ok(match f.by_id(name, &self.keys)? {
            File::Items(i) => i.ids().map(|s| Dynamic::from(s.to_string())).collect(),
            File::Whole(t) => t.ids.iter().map(|s| Dynamic::from(s.clone())).collect(),
            File::Text(_) => Array::new(),
        })
    }
}
impl File {
    /// The file, ready for who asks for an item, or for the ids.
    fn by_id(&mut self, name: &str, keys: &HashMap<String, String>) -> Result<&mut Self, String> {
        if let File::Text(text) = self {
            let key = field(keys, name);
            *self = match Items::new(std::mem::take(text), key) {
                Ok(i) => File::Items(i),
                Err(t) => { *text = t; File::Whole(Table::new(name, text, key)?) }
            };
        }
        Ok(self)
    }
}
/// The field with the ids of a file.
fn field<'a>(keys: &'a HashMap<String, String>, name: &str) -> &'a str { keys.get(name).map_or(core::KEY, String::as_str) }
fn missing(files: &HashMap<String, File>, name: &str) -> String {
    let mut have: Vec<&str> = files.keys().map(String::as_str).collect();
    have.sort();
    if have.is_empty() { format!("the game has no data/{name}.json (the data/ folder is empty or missing)") }
    else { format!("the game has no data/{name}.json; it has: {}", have.join(", ")) }
}

/// Os arquivos de `data/` do disco (editor e pasta do projeto).
pub fn from_disk(root: &Path) -> Vec<(String, String)> {
    let dir = root.join(core::DIR);
    let mut v: Vec<(String, String)> = std::fs::read_dir(&dir).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_str()?.to_string();
        if !n.ends_with(".json") || n.starts_with('.') { return None; }
        Some((n, std::fs::read_to_string(e.path()).ok()?))
    }).collect();
    v.sort();
    v
}

/// Os arquivos de `data/` lidos pela fonte de arquivos do jogo (pacote do celular, Modo de teste, `forja run`).
/// Poucos arquivos pequenos, uma vez ao abrir: ler na hora custa menos que um passo a mais no carregamento.
pub fn from_assets(server: &AssetServer) -> Vec<(String, String)> { json_files(server, core::DIR) }

/// Os `.json` de uma pasta do jogo pela fonte de arquivos (nome do arquivo, texto). `data/` e `idiomas/` no celular.
pub fn json_files(server: &AssetServer, dir: &str) -> Vec<(String, String)> {
    use bevy::tasks::futures_lite::{AsyncReadExt, StreamExt};
    let Ok(src) = server.get_source(AssetSourceId::Default) else { return vec![] };
    let reader = src.reader();
    bevy::tasks::block_on(async {
        let mut out = vec![];
        let Ok(mut list) = reader.read_directory(Path::new(dir)).await else { return out };
        while let Some(p) = list.next().await {
            let Some(n) = p.file_name().and_then(|n| n.to_str()).map(String::from) else { continue };
            if !n.ends_with(".json") || n.starts_with('.') { continue; }
            let Ok(mut r) = reader.read(&p).await else { continue };
            let mut b = vec![];
            if r.read_to_end(&mut b).await.is_ok() && let Ok(t) = String::from_utf8(b) { out.push((n, t)); }
        }
        out.sort();
        out
    })
}

// ---------- Data e hora ----------

/// Partes de um instante na hora do aparelho.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parts { pub year: i64, pub month: i64, pub day: i64, pub hour: i64, pub minute: i64, pub second: i64, pub weekday: i64, pub yearday: i64 }

/// Dias desde 1970-01-01 de uma data do calendario (algoritmo de Howard Hinnant).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }, m, d)
}
/// Partes de um instante deslocado `offset` segundos do UTC.
pub fn parts_at(t: i64, offset: i64) -> Parts {
    let l = t + offset;
    let days = l.div_euclid(86400);
    let s = l.rem_euclid(86400);
    let (year, month, day) = civil_from_days(days);
    Parts { year, month, day, hour: s / 3600, minute: s / 60 % 60, second: s % 60, weekday: (days + 4).rem_euclid(7), yearday: days - days_from_civil(year, 1, 1) + 1 }
}

#[cfg(unix)]
mod sys {
    use std::os::raw::{c_int, c_long};
    /// `struct tm`: os 9 primeiros campos sao iguais em macOS, iOS, Linux e Android; o resto fica de folga.
    #[repr(C)]
    #[derive(Default)]
    struct Tm { sec: c_int, min: c_int, hour: c_int, mday: c_int, mon: c_int, year: c_int, wday: c_int, yday: c_int, isdst: c_int, rest: [c_long; 4] }
    unsafe extern "C" {
        fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
        fn mktime(tm: *mut Tm) -> i64;
    }
    /// Diferenca da hora do aparelho para o UTC nesse instante, em segundos (com horario de verao).
    pub fn offset(t: i64) -> i64 {
        let mut tm = Tm::default();
        // SAFETY: localtime_r so escreve no tm que passamos e e segura entre threads.
        if unsafe { localtime_r(&t, &mut tm) }.is_null() { return 0; }
        let local = super::days_from_civil(tm.year as i64 + 1900, tm.mon as i64 + 1, tm.mday as i64) * 86400 + tm.hour as i64 * 3600 + tm.min as i64 * 60 + tm.sec as i64;
        local - t
    }
    /// Instante de uma data e hora do aparelho.
    pub fn make(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> i64 {
        let mut tm = Tm { year: (y - 1900) as c_int, mon: (mo - 1) as c_int, mday: d as c_int, hour: h as c_int, min: mi as c_int, sec: s as c_int, isdst: -1, ..Default::default() };
        // SAFETY: mktime le e normaliza so o tm que passamos.
        unsafe { mktime(&mut tm) }
    }
}
#[cfg(not(unix))]
mod sys {
    pub fn offset(_: i64) -> i64 { 0 }
    pub fn make(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> i64 { super::days_from_civil(y, mo, d) * 86400 + h * 3600 + mi * 60 + s }
}

pub fn system_now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }
/// Partes do instante na hora do aparelho.
pub fn local(t: i64) -> Parts { parts_at(t, sys::offset(t)) }
/// Dias do calendario do aparelho entre dois instantes (b - a): de 23:59 a 00:01 do outro dia e 1.
pub fn days_between(a: i64, b: i64) -> i64 {
    let day = |t: i64| { let p = local(t); days_from_civil(p.year, p.month, p.day) };
    day(b) - day(a)
}
pub fn make(y: i64, mo: i64, d: i64, h: i64, mi: i64, s: i64) -> Result<i64, String> {
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || !(0..=23).contains(&h) || !(0..=59).contains(&mi) || !(0..=59).contains(&s) {
        return Err(format!("invalid date {y}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}: month from 1 to 12, day from 1 to 31, hour from 0 to 23, minute and second from 0 to 59"));
    }
    Ok(sys::make(y, mo, d, h, mi, s))
}
pub fn map(p: Parts) -> Map {
    let mut m = Map::new();
    for (k, v) in [("year", p.year), ("month", p.month), ("day", p.day), ("hour", p.hour), ("minute", p.minute), ("second", p.second), ("weekday", p.weekday), ("yearday", p.yearday)] {
        m.insert(k.into(), Dynamic::from_int(v));
    }
    m.insert("text".into(), format!("{:04}-{:02}-{:02}", p.year, p.month, p.day).into());
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_math() {
        for (y, m, d) in [(1970, 1, 1), (2000, 2, 29), (2026, 12, 17), (2100, 3, 1), (1969, 12, 31)] {
            assert_eq!(civil_from_days(days_from_civil(y, m, d)), (y, m, d));
        }
        // 2026-12-17 12:00 UTC: quinta-feira, dia 351 do ano.
        let t = days_from_civil(2026, 12, 17) * 86400 + 12 * 3600;
        assert_eq!(parts_at(t, 0), Parts { year: 2026, month: 12, day: 17, hour: 12, minute: 0, second: 0, weekday: 4, yearday: 351 });
        // Em Sao Paulo (-3 h), 01:00 UTC ainda e o dia anterior.
        assert_eq!(parts_at(t - 11 * 3600, -3 * 3600).day, 16);
        // Hora local de volta para o instante, ida e volta.
        let p = local(t);
        assert_eq!(make(p.year, p.month, p.day, p.hour, p.minute, p.second).unwrap(), t);
        assert_eq!(days_between(t, t + 86400 * 3), 3);
        assert!(make(2026, 13, 1, 0, 0, 0).is_err());
    }

    #[test]
    fn tables_by_id_and_by_key() {
        let mut s = Store::default();
        let errs = s.set(vec![
            ("_rules.json".into(), r#"{"itens": {"key": "codigo"}}"#.into()),
            ("itens.json".into(), r#"[{"codigo": "a", "n": 1}, {"codigo": "b", "n": 2}]"#.into()),
            ("grupos.json".into(), r#"{"x": {"cor": "azul"}}"#.into()),
            ("quebrado.json".into(), "[\n{]".into()),
        ]);
        assert!(errs.is_empty());
        assert_eq!(s.ids("itens").unwrap().len(), 2);
        assert_eq!(s.row("itens", "b").unwrap().read_lock::<Map>().unwrap()["n"].as_int().unwrap(), 2);
        assert!(s.row("itens", "z").unwrap().is_unit());
        assert_eq!(s.row("grupos", "x").unwrap().read_lock::<Map>().unwrap()["cor"].clone().into_string().unwrap(), "azul");
        for r in [s.all("quebrado").map(|_| ()), s.row("quebrado", "x").map(|_| ()), s.ids("quebrado").map(|_| ())] { assert!(r.unwrap_err().contains("data/quebrado.json:2")); }
        assert!(s.all("nada").unwrap_err().contains("it has: grupos, itens, quebrado"));
    }

    /// Asking by id gives the same as reading the whole file, for every kind of file, and leaves the rest as text.
    #[test]
    fn an_item_by_id_is_the_same_as_in_the_whole_file() {
        let files = [
            r#"[{"id": "a", "n": 1, "deep": {"id": "z", "l": [1, 2.5, "x]", {"q": "\"}\\"}]}}, {"n": 2}, 7, {"id": 5, "x": null}, {"id": "a", "n": 3}, {"id": "", "n": 4}, {"id": true}, {"id": "last", "id": "b"}]"#,
            r#" { "a" : { "n" : 1 } , "b" : { } } "#, r#"{"a": 1, "b": [1, 2], "c": "t", "d": {"id": 1}, "e": null, "f": -2.5e3, "g": true}"#, "[]", "{}", " [ ] ", "[[1], [2]]", r#"[{"id": -7}, {"id": 18446744073709551615}, {"id": "çã"}]"#,
            // Read whole: not a list or an object, an id that is not written in the usual way, two names that are the same.
            "7", r#""text""#, "null", r#"[{"id": "\u0061"}, {"id": "b"}]"#, r#"{"\u0061": {"n": 1}, "b": {"n": 2}}"#, r#"[{"\u0069d": "a"}, {"id": "b"}]"#, r#"[{"id": 1.0}, {"id": 1e3}, {"id": -0}]"#, r#"[{"id": 99999999999999999999}]"#,
            r#"{"a": {"n": 1}, "b": {"n": 2}, "a": {"n": 3}}"#,
            // Not valid.
            "[1 2]", r#"[{"id": "a"}"#, r#"{"a": tru}"#, "", "  ", "[1,]", "\u{feff}[]",
        ];
        let asked = ["a", "b", "c", "d", "e", "f", "g", "5", "", "z", "last", "true", "çã", r"\u0061", "1", "1.0", "1000", "1000.0", "1e3", "-0", "-0.0", "-7", "18446744073709551615", "1e20", "100000000000000000000", "id", "0"];
        let (mut pieces, text_of) = (0, |d: Result<Dynamic, String>| d.map(|d| d.to_string()));
        for text in files {
            let store = || { let mut s = Store::default(); s.set(vec![("t.json".into(), text.into())]); s };
            let (mut whole, mut by_id) = (store(), store());
            let all = text_of(whole.all("t"));
            for _ in 0..2 {
                for id in asked { assert_eq!(text_of(by_id.row("t", id)), text_of(whole.row("t", id)), "{id:?} of {text}"); }
                assert_eq!(text_of(by_id.ids("t").map(Dynamic::from)), text_of(whole.ids("t").map(Dynamic::from)), "{text}");
            }
            pieces += matches!(by_id.files["t"], File::Items(_)) as usize;
            // Whoever asks for the whole file later gets it, and the items go on.
            assert_eq!(text_of(by_id.all("t")), all, "{text}");
            for id in asked { assert_eq!(text_of(by_id.row("t", id)), text_of(whole.row("t", id)), "{id:?} of {text}, after all"); }
        }
        assert_eq!(pieces, 8, "the usual files stay as text");
        // Only the item with the fault is lost, and the message has the line in the file.
        let mut s = Store::default();
        s.set(vec![("big.json".into(), "[{\"id\": \"a\", \"n\": 1},\n\n{\"id\": \"b\", \"n\": 1e999}]".into())]);
        assert!(!s.row("big", "a").unwrap().is_unit());
        assert!(s.row("big", "b").unwrap_err().contains("data/big.json:3"));
    }
}
