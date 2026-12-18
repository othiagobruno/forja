//! Dados do projeto para os scripts (`data/*.json`, formato em forja_core::data) e data e hora reais.
//! Os arquivos sao lidos uma vez (do disco no editor; do pacote no celular) e viram valor do Rhai so no
//! primeiro `data()` de cada um.
use bevy::asset::{AssetServer, io::AssetSourceId};
use forja_core::data as core;
use rhai::{Array, Dynamic, Map};
use std::collections::HashMap;
use std::path::Path;

struct Table {
    all: Dynamic,
    ids: Vec<String>,
    /// Posicao de cada id na lista; vazio quando o arquivo e um objeto de itens (o id e a chave).
    at: HashMap<String, usize>,
}

#[derive(Default)]
pub struct Store {
    /// Texto de cada arquivo, pelo nome sem `.json`.
    raw: HashMap<String, String>,
    /// Campo do id de cada arquivo, das regras.
    keys: HashMap<String, String>,
    ready: HashMap<String, Table>,
}

impl Store {
    /// Troca todos os arquivos. Devolve os erros de leitura (arquivo e linha).
    pub fn set(&mut self, files: Vec<(String, String)>) -> Vec<String> {
        self.raw.clear();
        self.ready.clear();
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
                self.raw.insert(name.into(), text);
            }
        }
        errors
    }

    fn table(&mut self, name: &str) -> Result<&Table, String> {
        if !self.ready.contains_key(name) {
            let text = self.raw.get(name).ok_or_else(|| {
                let mut have: Vec<&str> = self.raw.keys().map(String::as_str).collect();
                have.sort();
                if have.is_empty() { format!("the game has no data/{name}.json (the data/ folder is empty or missing)") }
                else { format!("the game has no data/{name}.json; it has: {}", have.join(", ")) }
            })?;
            let v = core::parse(&format!("{name}.json"), text).map_err(|e| format!("{}:{}: {}", e.file, e.line, e.message))?;
            let key = self.keys.get(name).map_or(core::KEY, String::as_str);
            let rows = core::rows(&v, key).unwrap_or_default();
            let ids: Vec<String> = rows.iter().filter_map(|(id, _)| id.clone()).collect();
            let at = if v.is_array() { rows.iter().enumerate().filter_map(|(i, (id, _))| Some((id.clone()?, i))).collect() } else { HashMap::new() };
            let all = rhai::serde::to_dynamic(&v).map_err(|e| format!("data/{name}.json: {e}"))?;
            self.ready.insert(name.into(), Table { all, ids, at });
        }
        Ok(&self.ready[name])
    }
    /// O arquivo inteiro.
    pub fn all(&mut self, name: &str) -> Result<Dynamic, String> { Ok(self.table(name)?.all.clone()) }
    /// Um item pelo id; () quando nao existe.
    pub fn row(&mut self, name: &str, id: &str) -> Result<Dynamic, String> {
        let t = self.table(name)?;
        let found = match t.at.get(id) {
            Some(&i) => t.all.read_lock::<Array>().and_then(|a| a.get(i).cloned()),
            None => t.all.read_lock::<Map>().and_then(|m| m.get(id).cloned()),
        };
        Ok(found.unwrap_or(Dynamic::UNIT))
    }
    pub fn ids(&mut self, name: &str) -> Result<Array, String> { Ok(self.table(name)?.ids.iter().map(|s| Dynamic::from(s.clone())).collect()) }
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
        assert!(s.all("quebrado").unwrap_err().contains("data/quebrado.json:2"));
        assert!(s.all("nada").unwrap_err().contains("it has: grupos, itens, quebrado"));
    }
}
