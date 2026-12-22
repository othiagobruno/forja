//! Varios idiomas no jogo (docs/GAME_FEATURES.md §10). Cada idioma e um arquivo
//! `languages/<codigo>.json` (projetos antigos: `idiomas/`) com `"chave": "texto"`. Texto de tela usa `@chave`; script usa `t("chave")`.
//! Valores entram com `{nome}`: `t("fase.n", #{n: 3})` com `"fase.n": "Fase {n}"`.
//! Ordem de busca: idioma escolhido, idioma base do projeto (`main_language`), e por fim `[chave]`.
use serde_json::{Map, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::Path};

pub const DIR: &str = "languages";
/// Folder of the texts in projects made before it was renamed to `languages/`. Still read when `languages/` is missing.
pub const OLD_DIR: &str = "idiomas";
/// Folder of the texts in this project: `languages/`, or `idiomas/` in an old project that only has that one.
/// One or two folder checks, when the texts are read or written (never per frame).
pub fn dir(root: &Path) -> &'static str { if !root.join(DIR).is_dir() && root.join(OLD_DIR).is_dir() { OLD_DIR } else { DIR } }
pub type Table = BTreeMap<String, String>;

/// Todos os idiomas do projeto.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Langs {
    /// Idioma base: o que vale quando falta uma chave ou o aparelho fala outro idioma.
    pub main: String,
    pub tables: BTreeMap<String, Table>,
}

impl Langs {
    /// Le `languages/*.json` (ou `idiomas/*.json` num projeto antigo) do projeto. Arquivo com erro fica de fora (a validacao avisa).
    pub fn load(root: &Path, main: &str) -> Langs {
        let files = std::fs::read_dir(root.join(dir(root))).into_iter().flatten().flatten().filter_map(|e| {
            let name = e.file_name().to_str()?.strip_suffix(".json")?.to_string();
            Some((name, std::fs::read_to_string(e.path()).ok()?))
        });
        Langs::from_files(main, files)
    }
    /// Monta a partir de (codigo, texto do arquivo), para quem le pelos assets (celular).
    pub fn from_files(main: &str, files: impl IntoIterator<Item = (String, String)>) -> Langs {
        let tables = files.into_iter().filter(|(c, _)| code_ok(c)).filter_map(|(c, t)| Some((c, parse(&t).ok()?))).collect();
        Langs { main: main.into(), tables }
    }
    pub fn codes(&self) -> Vec<&str> { self.tables.keys().map(String::as_str).collect() }

    /// O idioma a usar para `wanted` ("pt-BR", "en_US", "es"): o mesmo, ou so a lingua ("pt"), ou o base.
    pub fn pick(&self, wanted: &str) -> String {
        let w = wanted.trim().replace('_', "-").to_lowercase();
        if self.tables.contains_key(&w) { return w; }
        let short = w.split('-').next().unwrap_or("");
        if self.tables.contains_key(short) { return short.into(); }
        self.main.clone()
    }

    /// Texto da chave no idioma `lang`, com `{nome}` trocado por `vars`. Nunca vazio.
    pub fn text(&self, lang: &str, key: &str, vars: &Map<String, Value>) -> String {
        let found = self.tables.get(lang).and_then(|t| t.get(key)).or_else(|| self.tables.get(&self.main).and_then(|t| t.get(key)))
            .or_else(|| self.tables.values().find_map(|t| t.get(key)));
        match found { Some(s) => fill(s, vars), None => format!("[{key}]") }
    }

    /// Chaves que existem em algum idioma e faltam neste, por idioma.
    pub fn missing(&self) -> BTreeMap<String, Vec<String>> {
        let all: BTreeSet<&String> = self.tables.values().flat_map(|t| t.keys()).collect();
        self.tables.iter().filter_map(|(c, t)| {
            let m: Vec<String> = all.iter().filter(|k| !t.contains_key(**k)).map(|k| k.to_string()).collect();
            (!m.is_empty()).then(|| (c.clone(), m))
        }).collect()
    }
    /// Se a chave existe em algum idioma.
    pub fn has(&self, key: &str) -> bool { self.tables.values().any(|t| t.contains_key(key)) }
}

/// `@loja.comprar` -> `loja.comprar`. Texto comum (ou `@` sozinho) nao e chave.
pub fn key_of(s: &str) -> Option<&str> {
    let k = s.strip_prefix('@')?;
    (!k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))).then_some(k)
}

/// Troca `{nome}` pelos valores; numero inteiro sai sem ".0".
pub fn fill(s: &str, vars: &Map<String, Value>) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        let v = match v { Value::String(s) => s.clone(), Value::Number(n) if n.as_f64().is_some_and(|f| f.fract() == 0.0) => format!("{}", n.as_f64().unwrap() as i64), other => other.to_string() };
        out = out.replace(&format!("{{{k}}}"), &v);
    }
    out
}

/// Codigo de idioma valido: "pt", "en", "pt-br", "zh-hant".
pub fn code_ok(c: &str) -> bool {
    let mut parts = c.split('-');
    parts.next().is_some_and(|p| (2..=3).contains(&p.len()) && p.chars().all(|c| c.is_ascii_lowercase()))
        && parts.all(|p| (2..=4).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// Le um arquivo de idioma: objeto de texto em texto.
pub fn parse(text: &str) -> Result<Table, String> {
    let v: Map<String, Value> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    v.into_iter().map(|(k, v)| match v { Value::String(s) => Ok((k, s)), other => Err(format!("\"{k}\" must be text, got {other}")) }).collect()
}

/// Junta `entries` no arquivo do idioma (null apaga a chave) e grava em ordem alfabetica.
/// Devolve quantas chaves o idioma tem depois.
pub fn set(root: &Path, code: &str, entries: &Map<String, Value>) -> Result<usize, String> {
    if !code_ok(code) { return Err(format!("invalid language code: '{code}'. Use one like pt, en, es or pt-br")); }
    let d = dir(root);
    let p = root.join(d).join(format!("{code}.json"));
    let mut t = match std::fs::read_to_string(&p) { Ok(s) => parse(&s).map_err(|e| format!("{d}/{code}.json: {e}"))?, Err(_) => Table::new() };
    for (k, v) in entries {
        if k.trim().is_empty() { return Err("empty key".into()); }
        match v { Value::Null => { t.remove(k); } Value::String(s) => { t.insert(k.clone(), s.clone()); } other => return Err(format!("\"{k}\" must be text, got {other}")) }
    }
    crate::ops::write(&p, &(serde_json::to_string_pretty(&t).unwrap() + "\n"))?;
    Ok(t.len())
}

/// Keys used in the text of a script: `t("key")` with a fixed text. Rhai itself reads the ones with a `\`, so that `\n` and
/// `\"` give the same key as in the game.
pub fn script_keys(src: &str) -> Vec<(String, usize)> {
    use crate::rhai_lex::{Kind, tokens};
    let toks: Vec<_> = tokens(src).into_iter().filter(|t| t.kind != Kind::Space && t.kind != Kind::Comment).collect();
    let mut out = vec![];
    for w in toks.windows(3) {
        if &src[w[0].range.clone()] == "t" && &src[w[1].range.clone()] == "(" && w[2].kind == Kind::Str {
            let s = &src[w[2].range.clone()];
            if s.len() >= 2 && s.starts_with('"') {
                let read = s.contains('\\').then(|| rhai::Engine::new_raw().eval_expression::<String>(s).ok()).flatten();
                out.push((read.unwrap_or_else(|| s[1..s.len() - 1].to_string()), src[..w[0].range.start].matches('\n').count() + 1));
            }
        }
    }
    out
}

/// Chaves `@...` usadas em qualquer texto da cena: (id do objeto, chave).
pub fn scene_keys(scene: &crate::Scene) -> Vec<(String, String)> {
    fn walk(v: &Value, id: &str, out: &mut Vec<(String, String)>) {
        match v {
            Value::String(s) => if let Some(k) = key_of(s) { out.push((id.into(), k.into())); },
            Value::Array(a) => for x in a { walk(x, id, out); },
            Value::Object(m) => for x in m.values() { walk(x, id, out); },
            _ => {}
        }
    }
    let mut out = vec![];
    // Quase nenhum objeto tem texto traduzido: procura o `"@` antes de abrir o objeto inteiro.
    let mut text = vec![];
    for o in &scene.objects {
        text.clear();
        serde_json::to_writer(&mut text, &o.components).unwrap();
        if text.windows(2).any(|w| w == b"\"@") { walk(&serde_json::to_value(&o.components).unwrap(), &o.id, &mut out); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn langs() -> Langs {
        Langs::from_files("pt", [
            ("pt".into(), r#"{"loja.comprar": "Comprar", "fase.n": "Fase {n}", "so.pt": "Só aqui"}"#.into()),
            ("en".into(), r#"{"loja.comprar": "Buy", "fase.n": "Level {n}"}"#.into()),
            ("ruim".into(), "{}".into()), ("es".into(), "nao e json".into()),
        ])
    }

    #[test]
    fn picks_the_device_language_or_the_main_one() {
        let l = langs();
        assert_eq!(l.codes(), ["en", "pt"], "arquivo invalido e nome invalido ficam de fora");
        assert_eq!(l.pick("en-US"), "en");
        assert_eq!(l.pick("pt_BR"), "pt");
        assert_eq!(l.pick("ja"), "pt");
    }

    #[test]
    fn texts_fall_back_and_never_come_out_empty() {
        let l = langs();
        let n = json!({"n": 3}).as_object().unwrap().clone();
        assert_eq!(l.text("en", "fase.n", &n), "Level 3");
        assert_eq!(l.text("en", "so.pt", &Map::new()), "Só aqui", "falta no en: usa o base");
        assert_eq!(l.text("en", "nada", &Map::new()), "[nada]");
        assert_eq!(l.missing(), BTreeMap::from([("en".to_string(), vec!["so.pt".to_string()])]));
    }

    #[test]
    fn finds_keys_in_scripts_and_scenes() {
        assert_eq!(script_keys("// t(\"x\")\nlet a = t(\"loja.comprar\");\nset_text(\"b\", t(\"fase.n\", #{n: 1}));"), [("loja.comprar".to_string(), 2), ("fase.n".to_string(), 3)]);
        let s: crate::Scene = serde_json::from_value(json!({"objects": [{"id": "titulo", "tags": ["@nao"], "components": {}}]})).unwrap();
        assert!(scene_keys(&s).is_empty());
        // The key is what the script hands to the game, not how it was typed: a `\n` there is a line break in the file too.
        assert_eq!(script_keys(r#"t("Cars: {0}\nMoney: \"{1}\"");"#), [("Cars: {0}\nMoney: \"{1}\"".to_string(), 1)]);
        assert_eq!(key_of("@loja.comprar"), Some("loja.comprar"));
        assert_eq!(key_of("me@ail"), None);
        assert_eq!(key_of("@ com espaço"), None);
    }

    #[test]
    fn old_projects_keep_the_idiomas_folder() {
        let root = std::env::temp_dir().join(format!("forja-lang-old-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(dir(&root), DIR, "new project: languages/");
        std::fs::create_dir_all(root.join(OLD_DIR)).unwrap();
        std::fs::write(root.join(OLD_DIR).join("pt.json"), "{\"a\": \"A\"}").unwrap();
        assert_eq!(Langs::load(&root, "pt").tables["pt"]["a"], "A", "old project still reads idiomas/");
        set(&root, "pt", json!({"b": "B"}).as_object().unwrap()).unwrap();
        assert!(root.join(OLD_DIR).join("pt.json").is_file() && !root.join(DIR).exists(), "writes where the texts already are");
        std::fs::create_dir_all(root.join(DIR)).unwrap();
        assert_eq!(dir(&root), DIR, "once languages/ exists, it wins");
        let _ = std::fs::remove_dir_all(&root);
    }
    #[test]
    fn set_merges_and_removes() {
        let root = std::env::temp_dir().join(format!("forja-lang-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(set(&root, "en", json!({"b": "B", "a": "A"}).as_object().unwrap()).unwrap(), 2);
        assert_eq!(set(&root, "en", json!({"a": null}).as_object().unwrap()).unwrap(), 1);
        assert!(set(&root, "EN!", &Map::new()).is_err());
        assert!(set(&root, "en", json!({"c": 1}).as_object().unwrap()).is_err());
        assert_eq!(Langs::load(&root, "en").tables["en"], Table::from([("b".into(), "B".into())]));
        let _ = std::fs::remove_dir_all(&root);
    }
}
