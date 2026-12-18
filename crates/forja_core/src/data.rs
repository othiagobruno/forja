//! Dados do projeto: tabelas em `data/*.json` que o script le com `data("arquivo")`. O arquivo de regras
//! `data/_rules.json` diz, por arquivo, o campo que e o id, os campos obrigatorios, tipos, limites, valores
//! aceitos e referencias a ids de outro arquivo. O `check`, o MCP e o editor apontam arquivo e linha.
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

pub const DIR: &str = "data";
/// Arquivo de regras dentro de `data/`. Arquivos com `_` na frente nao sao tabelas.
pub const RULES: &str = "_rules.json";
/// Campo do id quando o arquivo nao tem regra.
pub const KEY: &str = "id";
/// Problemas mostrados por arquivo; o resto vira uma linha com a contagem.
const MAX_ISSUES: usize = 50;

#[derive(Deserialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct FileRule {
    /// Campo de cada item que e o id (lista de itens). Num objeto de itens, o id e o nome da chave.
    #[serde(default = "key")]
    pub key: String,
    #[serde(default)]
    pub fields: BTreeMap<String, Field>,
}
fn key() -> String { KEY.into() }

#[derive(Deserialize, Debug, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Field {
    #[serde(rename = "type")]
    pub kind: Option<Kind>,
    #[serde(default)]
    pub required: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// Valores aceitos.
    #[serde(default)]
    pub one_of: Vec<Value>,
    /// Nome de outro arquivo de `data/`: o valor (ou cada item da lista) tem que ser um id dele.
    #[serde(rename = "ref")]
    pub refs: Option<String>,
}

#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind { String, Number, Integer, Boolean, Array, Object }
impl Kind {
    fn fits(self, v: &Value) -> bool {
        match self {
            Kind::String => v.is_string(),
            Kind::Number => v.is_number(),
            Kind::Integer => v.is_i64() || v.is_u64() || v.as_f64().is_some_and(|f| f.fract() == 0.0),
            Kind::Boolean => v.is_boolean(),
            Kind::Array => v.is_array(),
            Kind::Object => v.is_object(),
        }
    }
    fn name(self) -> &'static str {
        match self { Kind::String => "text", Kind::Number => "number", Kind::Integer => "whole number", Kind::Boolean => "true or false", Kind::Array => "list", Kind::Object => "object" }
    }
}

pub type Rules = BTreeMap<String, FileRule>;

#[derive(serde::Serialize, Debug, Clone, PartialEq)]
pub struct Issue {
    pub level: &'static str,
    /// Stable name of the problem, like `data_bad_ref`; the editor shows its own text by it.
    pub code: &'static str,
    /// Caminho a partir da raiz do projeto, como `data/itens.json`.
    pub file: String,
    pub line: usize,
    pub message: String,
    pub fix: String,
}
fn err(code: &'static str, file: &str, line: usize, message: impl Into<String>, fix: impl Into<String>) -> Issue {
    Issue { level: "error", code, file: format!("{DIR}/{file}"), line, message: message.into(), fix: fix.into() }
}

/// Nome valido de arquivo de dados (sem `.json`): letras, numeros, `_` e `-`.
pub fn name_ok(n: &str) -> bool { !n.is_empty() && n.len() <= 64 && n.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-')) }

/// Arquivos de dados do projeto (sem `.json`), em ordem; o de regras fica de fora.
pub fn names(root: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(root.join(DIR)).into_iter().flatten().flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_suffix(".json").map(String::from))
        .filter(|n| !n.starts_with('_') && !n.starts_with('.')).collect();
    v.sort();
    v
}

/// Le o texto como JSON; o erro diz a linha.
pub fn parse(file: &str, text: &str) -> Result<Value, Issue> {
    serde_json::from_str(text).map_err(|e| err("data_json", file, e.line(), format!("invalid JSON: {e}"), "Check commas, quotes and braces near this line"))
}

/// Le as regras; o erro diz a linha.
pub fn parse_rules(text: &str) -> Result<Rules, Issue> {
    serde_json::from_str(text).map_err(|e| err("rules_json", RULES, e.line(), format!("invalid rule: {e}"),
        "Each file has {\"key\": \"id\", \"fields\": {\"field\": {\"type\": \"string|number|integer|boolean|array|object\", \"required\": true, \"min\": 0, \"max\": 10, \"one_of\": [..], \"ref\": \"other_file\"}}}"))
}

/// Itens de uma tabela: lista de objetos (id no campo `key`) ou objeto de objetos (id = nome da chave).
/// None = o arquivo nao e uma tabela (um objeto de configuracao, um numero...).
pub fn rows<'a>(v: &'a Value, key: &str) -> Option<Vec<(Option<String>, &'a Value)>> {
    match v {
        Value::Array(a) => Some(a.iter().map(|r| (r.get(key).and_then(id_text), r)).collect()),
        Value::Object(m) if !m.is_empty() && m.values().all(Value::is_object) => Some(m.iter().map(|(k, r)| (Some(k.clone()), r)).collect()),
        _ => None,
    }
}
/// Id em texto: texto ou numero.
pub fn id_text(v: &Value) -> Option<String> {
    match v { Value::String(s) => Some(s.clone()), Value::Number(n) => Some(n.to_string()), _ => None }
}

/// Onde comeca cada item do primeiro nivel e cada campo dentro dele, para dizer a linha sem outro leitor de JSON.
#[derive(Default, Debug)]
struct Spot { line: usize, name: Option<String>, fields: Vec<(String, usize)> }
fn spots(t: &str) -> Vec<Spot> {
    let b = t.as_bytes();
    let (mut line, mut i, mut fresh) = (1, 0, false);
    let mut stack: Vec<u8> = vec![];
    let mut out: Vec<Spot> = vec![];
    let start = |stack: &[u8], key: Option<&str>, line: usize, out: &mut Vec<Spot>| match (stack, key) {
        ([b'['], _) => out.push(Spot { line, ..Default::default() }),
        ([b'{'], Some(k)) => out.push(Spot { line, name: Some(k.into()), ..Default::default() }),
        ([_, b'{'], Some(k)) => if let Some(s) = out.last_mut() { s.fields.push((k.into(), line)) },
        _ => {}
    };
    while i < b.len() {
        match b[i] {
            b'\n' => line += 1,
            b' ' | b'\t' | b'\r' => {}
            b'"' => {
                let (from, at) = (i + 1, line);
                i += 1;
                while i < b.len() && b[i] != b'"' { if b[i] == b'\\' { i += 1; } else if b[i] == b'\n' { line += 1; } i += 1; }
                if std::mem::take(&mut fresh) { start(&stack, t.get(from..i.min(b.len())), at, &mut out); }
            }
            c => {
                if std::mem::take(&mut fresh) { start(&stack, None, line, &mut out); }
                match c { b'[' | b'{' => { stack.push(c); fresh = true; } b']' | b'}' => { stack.pop(); } b',' => fresh = true, _ => {} }
            }
        }
        i += 1;
    }
    out
}

/// Um arquivo lido: texto e JSON (None = nao abriu).
struct Doc { text: String, value: Option<Value> }

/// Confere todos os arquivos de `data/`: JSON valido e, com regras, cada item contra a regra do arquivo.
pub fn check(root: &Path) -> Vec<Issue> {
    let dir = root.join(DIR);
    if !dir.is_dir() { return vec![]; }
    let mut out = vec![];
    let mut docs: BTreeMap<String, Doc> = BTreeMap::new();
    for n in names(root) {
        let file = format!("{n}.json");
        let text = std::fs::read_to_string(dir.join(&file)).unwrap_or_default();
        let value = match parse(&file, &text) { Ok(v) => Some(v), Err(e) => { out.push(e); None } };
        if !name_ok(&n) { out.push(err("data_name", &file, 1, format!("invalid name '{n}'"), "Use letters, numbers, _ or - in the file name")); }
        docs.insert(n, Doc { text, value });
    }
    let Ok(rules_text) = std::fs::read_to_string(dir.join(RULES)) else { return out };
    let rules = match parse_rules(&rules_text) { Ok(r) => r, Err(e) => { out.push(e); return out } };
    let rule_spots = spots(&rules_text);
    let rule_line = |name: &str| rule_spots.iter().find(|s| s.name.as_deref() == Some(name)).map_or(1, |s| s.line);
    let keys: HashMap<&str, &str> = rules.iter().map(|(f, r)| (f.as_str(), r.key.as_str())).collect();
    // Ids de cada tabela, para as referencias.
    let ids: HashMap<&str, HashSet<String>> = docs.iter().filter_map(|(n, d)| {
        let rows = rows(d.value.as_ref()?, keys.get(n.as_str()).copied().unwrap_or(KEY))?;
        Some((n.as_str(), rows.into_iter().filter_map(|(id, _)| id).collect()))
    }).collect();
    for (name, rule) in &rules {
        let line = rule_line(name);
        let Some(doc) = docs.get(name) else {
            out.push(err("rule_no_file", RULES, line, format!("rule for '{name}', but data/{name}.json does not exist"), closest(name, docs.keys()).map_or("Create the file or delete the rule".into(), |c| format!("Did you mean '{c}'?"))));
            continue;
        };
        for (field, f) in &rule.fields {
            if let Some(r) = &f.refs && !docs.contains_key(r) {
                out.push(err("rule_bad_ref", RULES, line, format!("'{name}.{field}' points to '{r}', but data/{r}.json does not exist"), closest(r, docs.keys()).map_or("Create the file or fix the ref".into(), |c| format!("Did you mean '{c}'?"))));
            }
            if let (Some(a), Some(b)) = (f.min, f.max) && a > b { out.push(err("rule_min_max", RULES, line, format!("'{name}.{field}': min ({a}) is greater than max ({b})"), "Swap the two values")); }
        }
        let Some(v) = &doc.value else { continue };
        out.extend(check_file(name, rule, v, &doc.text, &ids));
    }
    out
}

fn check_file(name: &str, rule: &FileRule, v: &Value, text: &str, ids: &HashMap<&str, HashSet<String>>) -> Vec<Issue> {
    let file = format!("{name}.json");
    let Some(rows) = rows(v, &rule.key) else {
        return vec![err("data_not_table", &file, 1, "is not a table", format!("Use a list of objects, each with the field '{}', or an object where each key is the id of an item", rule.key))];
    };
    let spots = spots(text);
    let by_name = matches!(v, Value::Object(_));
    let mut out = vec![];
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut more = 0;
    let mut push = |out: &mut Vec<Issue>, i: Issue| if out.len() < MAX_ISSUES { out.push(i) } else { more += 1 };
    // Chave repetida num objeto: o JSON fica so com a ultima, entao so o leitor de linhas ve.
    if by_name {
        let mut names: HashMap<&str, usize> = HashMap::new();
        for s in &spots {
            let Some(n) = s.name.as_deref() else { continue };
            if let Some(first) = names.insert(n, s.line) { push(&mut out, err("data_id_repeated", &file, s.line, format!("id '{n}' is repeated (first time on line {first})"), "Each item needs a different id")); }
        }
    }
    for (i, (id, row)) in rows.iter().enumerate() {
        let spot = if by_name { id.as_deref().and_then(|n| spots.iter().rev().find(|s| s.name.as_deref() == Some(n))) } else { spots.get(i) };
        let line = spot.map_or(1, |s| s.line);
        let at = |f: &str| spot.and_then(|s| s.fields.iter().find(|(n, _)| n == f)).map_or(line, |(_, l)| *l);
        let what = id.as_deref().map_or(format!("item {}", i + 1), |id| format!("'{id}'"));
        let Some(obj) = row.as_object() else { push(&mut out, err("data_item_not_object", &file, line, format!("item {} is not an object", i + 1), "Each item in the list is an object between { }")); continue };
        match id {
            None => push(&mut out, err("data_no_id", &file, line, format!("item {} has no '{}'", i + 1, rule.key), format!("Give each item a text id in the field '{}'", rule.key))),
            Some(id) if !by_name => if let Some(first) = seen.insert(id.clone(), line) { push(&mut out, err("data_id_repeated", &file, line, format!("id '{id}' is repeated (first time on line {first})"), "Each item needs a different id")); },
            _ => {}
        }
        for (field, f) in &rule.fields {
            let line = at(field);
            let v = obj.get(field).filter(|v| !v.is_null());
            let Some(v) = v else {
                if f.required { push(&mut out, err("data_missing_field", &file, line, format!("{what}: '{field}' is missing"), format!("Every item needs '{field}'"))); }
                continue;
            };
            if let Some(k) = f.kind && !k.fits(v) { push(&mut out, err("data_wrong_type", &file, line, format!("{what}: '{field}' must be {}, but is {v}", k.name()), format!("Change it to a value of type {}", k.name()))); continue; }
            if let Some(n) = v.as_f64() {
                if let Some(m) = f.min && n < m { push(&mut out, err("data_below_min", &file, line, format!("{what}: '{field}' = {n}, below the minimum {m}"), format!("Use {m} or more"))); }
                if let Some(m) = f.max && n > m { push(&mut out, err("data_above_max", &file, line, format!("{what}: '{field}' = {n}, above the maximum {m}"), format!("Use {m} or less"))); }
            }
            if !f.one_of.is_empty() && !f.one_of.contains(v) {
                let ok: Vec<String> = f.one_of.iter().map(|x| x.to_string()).collect();
                let near = v.as_str().and_then(|s| closest(s, f.one_of.iter().filter_map(Value::as_str)));
                push(&mut out, err("data_not_allowed", &file, line, format!("{what}: '{field}' = {v} is not one of the allowed values"), near.map_or(format!("Use one of: {}", ok.join(", ")), |c| format!("Did you mean \"{c}\"?"))));
            }
            if let Some(r) = &f.refs && let Some(known) = ids.get(r.as_str()) {
                let list: Vec<&Value> = match v { Value::Array(a) => a.iter().collect(), v => vec![v] };
                for x in list {
                    let Some(t) = id_text(x) else { push(&mut out, err("data_ref_not_text", &file, line, format!("{what}: '{field}' must be an id from {r} (text), but is {x}"), "Use the id as text")); continue };
                    if !known.contains(&t) {
                        push(&mut out, err("data_bad_ref", &file, line, format!("{what}: '{field}' points to '{t}', which does not exist in data/{r}.json"), closest(&t, known.iter()).map_or(format!("Use an id from data/{r}.json"), |c| format!("Did you mean '{c}'?"))));
                    }
                }
            }
        }
    }
    if more > 0 { out.push(err("data_more", &file, 1, format!("{more} more problems in this file"), "Fix the ones above and check again")); }
    out
}

/// O nome mais parecido (ate 3 letras de diferenca).
fn closest<'a, S: AsRef<str> + 'a>(name: &str, cands: impl IntoIterator<Item = S>) -> Option<String> {
    cands.into_iter().map(|c| (crate::rhai_lex::distance(c.as_ref(), name), c.as_ref().to_string())).filter(|(d, _)| *d <= 3).min_by_key(|(d, _)| *d).map(|(_, c)| c)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(std::path::PathBuf);
    impl Tmp { fn path(&self) -> &Path { &self.0 } }
    impl Drop for Tmp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    fn project(files: &[(&str, &str)]) -> Tmp {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let d = Tmp(std::env::temp_dir().join(format!("forja-dados-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))));
        let _ = std::fs::remove_dir_all(d.path());
        std::fs::create_dir_all(d.path().join(DIR)).unwrap();
        for (n, t) in files { std::fs::write(d.path().join(DIR).join(n), t).unwrap(); }
        d
    }

    #[test]
    fn lines_of_items_and_fields() {
        let s = spots("[\n  {\"id\": \"a\",\n   \"n\": 1},\n  {\"id\": \"b\", \"t\": \"x,{y}\"}\n]");
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].line, s[0].fields.clone()), (2, vec![("id".into(), 2), ("n".into(), 3)]));
        assert_eq!(s[1].line, 4);
        let s = spots("{\n \"a\": {\"x\": [1, {\"z\": 2}]},\n \"b\": {}\n}");
        assert_eq!(s.iter().map(|s| (s.name.clone().unwrap(), s.line)).collect::<Vec<_>>(), vec![("a".into(), 2), ("b".into(), 3)]);
        assert_eq!(s[0].fields, vec![("x".to_string(), 2)]);
    }

    #[test]
    fn rules_types_limits_and_refs() {
        let d = project(&[
            ("_rules.json", r#"{
  "itens": {"fields": {
    "nome": {"type": "string", "required": true},
    "preco": {"type": "integer", "min": 0},
    "tipo": {"type": "string", "one_of": ["comum", "raro"]},
    "grupo": {"ref": "grupos", "required": true},
    "kits": {"type": "array", "ref": "grupos"}
  }},
  "grupos": {},
  "sumiu": {}
}"#),
            ("grupos.json", r#"{"frutas": {}, "pedras": {}}"#),
            ("itens.json", "[\n {\"id\": \"a\", \"nome\": \"A\", \"preco\": 3, \"tipo\": \"raro\", \"grupo\": \"frutas\", \"kits\": [\"pedras\"]},\n {\"id\": \"b\", \"preco\": -1.5, \"tipo\": \"rara\",\n  \"grupo\": \"fruta\", \"kits\": [\"nada\"]},\n {\"id\": \"a\", \"nome\": 4, \"grupo\": \"pedras\"}\n]"),
            ("solto.json", r#"{"gravidade": 9.8}"#),
        ]);
        let v = check(d.path());
        let has = |line: usize, s: &str| v.iter().any(|i| i.line == line && i.message.contains(s));
        assert!(has(10, "'sumiu'"), "{v:#?}");
        assert!(has(3, "'nome' is missing") && has(3, "must be whole number") && has(3, "is not one of the allowed values"));
        assert!(v.iter().any(|i| i.fix == "Did you mean \"raro\"?"));
        assert!(has(4, "points to 'fruta'") && v.iter().any(|i| i.fix == "Did you mean 'frutas'?"));
        assert!(has(4, "points to 'nada'"));
        assert!(has(5, "id 'a' is repeated") && has(5, "'nome' must be text"));
        assert_eq!(v.len(), 8, "{v:#?}");
        assert!(v.iter().all(|i| i.file.starts_with("data/")));
    }

    #[test]
    fn broken_json_and_bad_rules_say_the_line() {
        let d = project(&[("a.json", "[\n {\"id\": 1},\n {\"id\" 2}\n]")]);
        let v = check(d.path());
        assert_eq!((v.len(), v[0].line, v[0].file.as_str()), (1, 3, "data/a.json"), "{v:#?}");
        let d = project(&[("a.json", "[]"), ("_rules.json", "{\n \"a\": {\"fields\": {\"x\": {\"tipe\": \"string\"}}}\n}")]);
        let v = check(d.path());
        assert_eq!((v.len(), v[0].line), (1, 2), "{v:#?}");
        let d = project(&[("a.json", "{\"b\": {}, \"b\": {}}"), ("_rules.json", "{\"a\": {}}")]);
        assert!(check(d.path()).iter().any(|i| i.message.contains("'b' is repeated")));
    }
}
