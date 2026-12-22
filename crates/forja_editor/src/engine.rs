//! Text that the engine and the CLI send in English, shown in the editor's language.
//! - Problems from `validate`: catalog by `code` (`problema.<code>` and `conserto.<code>`, TEXTS.md section 14).
//! - Inspector tips (the `///` of the components): table English -> Portuguese in `assets/tips_pt.json`.
//! - Fixed CLI sentences (build steps, signing): catalog keys `cli.*`, whose English is the CLI sentence itself.
//!
//! Anything not found shows as the engine wrote it, so nothing ever shows empty.
use std::{borrow::Cow, collections::HashMap, sync::LazyLock};

use crate::ds::texts::{TODOS, Txt, aba, idioma, preencher};
use forja_core::validate::Issue;

static CHAVES: LazyLock<HashMap<&'static str, Txt>> = LazyLock::new(|| TODOS.iter().copied().collect());

/// Catalog text in the editor's language. None when the key is missing, or when the editor is in English and the key
/// has no English yet: then the engine's own English is better than Portuguese.
fn texto(chave: &str) -> Option<&'static str> {
    let t = CHAVES.get(chave)?;
    (idioma() == 0 || t.0[1] != t.0[0]).then(|| t.get())
}

/// What happened and how to fix it, in the editor's language. The engine text stays in `i.message` (hover, AI, links).
pub fn problema(i: &Issue) -> (String, String) { problema_de(i.code, &i.object, &i.message, &i.fix) }

/// Same as `problema`, from the parts (the build result brings the problems as JSON).
pub fn problema_de(code: &str, object: &str, message: &str, fix: &str) -> (String, String) {
    // `{n}`: the first number in the engine message (how many lights with shadows).
    let n = message.split(|c: char| !c.is_ascii_digit()).find(|s| !s.is_empty()).unwrap_or("");
    let objeto: &str = if object.is_empty() { aba::CENA.get() } else { object };
    let fill = |t: &str| preencher(t, &[("objeto", &objeto), ("n", &n)]);
    let m = texto(&format!("problema.{code}")).map(fill);
    let f = texto(&format!("conserto.{code}")).map(fill);
    match m {
        Some(m) => (m, f.unwrap_or_else(|| fix.to_string())),
        // Without a catalog sentence, the engine's own sentence, with the object in front as before.
        None => (if object.is_empty() { message.to_string() } else { format!("{object}: {message}") }, fix.to_string()),
    }
}

/// A `///` comment in one line: where it was wrapped in the code says nothing to who reads it on the screen.
fn one_line(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }

/// The schema of a type, with each description in one line.
pub fn schema<T: schemars::JsonSchema>() -> serde_json::Value {
    fn walk(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(m) => for (k, x) in m {
                match x {
                    serde_json::Value::String(s) if k == "description" => *s = one_line(s),
                    x => walk(x),
                }
            },
            serde_json::Value::Array(a) => a.iter_mut().for_each(walk),
            _ => {}
        }
    }
    let mut v = serde_json::to_value(schemars::schema_for!(T)).unwrap();
    walk(&mut v);
    v
}

/// English -> Portuguese of the component descriptions (the inspector tips), each in one line.
static DICAS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let all: HashMap<String, String> = serde_json::from_str(include_str!("../assets/tips_pt.json")).unwrap_or_default();
    all.iter().map(|(k, v)| (one_line(k), one_line(v))).collect()
});

/// Inspector tip in the editor's language. A description without Portuguese shows as it is.
pub fn dica(help: &str) -> &str {
    if idioma() != 0 || help.is_empty() { return help; }
    DICAS.get(help).map_or(help, String::as_str)
}

/// Engine and CLI sentences (keys `cli.*`): the English of each key is the sentence the engine writes, with
/// `{name}` where a value goes. Exact sentences go in a map; sentences with values are matched piece by piece.
struct Frases { exatas: HashMap<&'static str, &'static str>, modelos: Vec<(Vec<Parte>, &'static str)> }
#[derive(Clone, Copy)]
enum Parte { Texto(&'static str), Valor(&'static str) }

/// Splits "rule for '{nome}', but" into text and `{name}` pieces. `{ }` and `{"hello"...}` stay text.
fn partes(s: &'static str) -> Vec<Parte> {
    let valido = |n: &&str| !n.is_empty() && n.chars().all(|c| c.is_ascii_lowercase() || c == '_');
    let (mut v, mut ini, mut i) = (vec![], 0, 0);
    while let Some(a) = s[i..].find('{').map(|a| a + i) {
        match s[a + 1..].find('}').map(|b| &s[a + 1..a + 1 + b]).filter(valido) {
            Some(n) => {
                if a > ini { v.push(Parte::Texto(&s[ini..a])); }
                v.push(Parte::Valor(n));
                (i, ini) = (a + n.len() + 2, a + n.len() + 2);
            }
            None => i = a + 1,
        }
    }
    if ini < s.len() { v.push(Parte::Texto(&s[ini..])); }
    v
}

static FRASES: LazyLock<Frases> = LazyLock::new(|| {
    let mut f = Frases { exatas: HashMap::new(), modelos: vec![] };
    for (_, t) in TODOS.iter().filter(|(k, t)| k.starts_with("cli.") && t.0[1] != t.0[0]) {
        let p = partes(t.0[1]);
        if p.iter().any(|p| matches!(p, Parte::Valor(_))) { f.modelos.push((p, t.0[0])); } else { f.exatas.insert(t.0[1], t.0[0]); }
    }
    f
});

/// The values of `s` if it is the sentence `modelo`. Each value goes up to the next text piece.
fn casar<'a>(modelo: &[Parte], s: &'a str) -> Option<Vec<(&'static str, &'a str)>> {
    let (mut pos, mut vals) = (0, vec![]);
    for (i, p) in modelo.iter().enumerate() {
        match *p {
            Parte::Texto(t) => { if !s[pos..].starts_with(t) { return None; } pos += t.len(); }
            Parte::Valor(n) => {
                let fim = match modelo.get(i + 1) { Some(Parte::Texto(t)) => pos + s[pos..].find(t)?, None => s.len(), Some(Parte::Valor(_)) => return None };
                vals.push((n, &s[pos..fim]));
                pos = fim;
            }
        }
    }
    (pos == s.len()).then_some(vals)
}

/// Values that are sentences themselves ("could not read x: {erro}", "{what} failed:") and get translated too.
const FRASE_DENTRO: [&str; 6] = ["erro", "motivo", "depois", "tipo", "tipo_b", "what"];

fn traduzir(s: &str, fundo: u8) -> Option<String> {
    let s = s.trim_end();
    // Script errors end with the place in the code: translate the sentence and keep the place as it is
    // (the Console link reads it).
    if let Some(i) = s.rfind(" (line ") && s.ends_with(')') && s[i..].contains("position") {
        return traduzir(&s[..i], fundo).map(|t| format!("{t}{}", &s[i..]));
    }
    let f = &*FRASES;
    if let Some(pt) = f.exatas.get(s) { return Some(pt.to_string()); }
    f.modelos.iter().find_map(|(m, pt)| {
        let vals = casar(m, s)?;
        let vals: Vec<(&str, String)> = vals.into_iter().map(|(n, v)| {
            let dentro = (fundo < 3 && FRASE_DENTRO.contains(&n)).then(|| traduzir(v, fundo + 1)).flatten();
            (n, dentro.unwrap_or_else(|| v.to_string()))
        }).collect();
        let refs: Vec<(&str, &dyn std::fmt::Display)> = vals.iter().map(|(n, v)| (*n, v as &dyn std::fmt::Display)).collect();
        Some(preencher(pt, &refs))
    })
}

/// Last translations: the Problems tab and the settings panels ask for the same sentences every frame.
static FEITAS: std::sync::Mutex<Option<HashMap<String, Option<String>>>> = std::sync::Mutex::new(None);

/// An engine or CLI sentence in the editor's language. A sentence not in the catalog shows as the engine wrote it.
pub fn cli(s: &str) -> Cow<'_, str> {
    if idioma() != 0 || s.is_empty() { return Cow::Borrowed(s); }
    let mut g = FEITAS.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    if m.len() > 512 { m.clear(); }
    match m.entry(s.to_string()).or_insert_with(|| traduzir(s, 0)) { Some(pt) => Cow::Owned(pt.clone()), None => Cow::Borrowed(s) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ds::texts::trocar_idioma;

    fn issue(code: &'static str, object: &str, message: &str) -> Issue {
        Issue { level: "error", code, object: object.into(), message: message.into(), fix: "engine fix".into() }
    }

    #[test]
    fn problema_vem_do_catalogo_pelo_code() {
        trocar_idioma(0);
        let (m, f) = problema(&issue("bad_scale", "caixa", "scale must be greater than 0"));
        assert_eq!(m, "A escala de \"caixa\" precisa ser maior que zero.");
        assert!(!f.contains("engine"), "{f}");
        let (m, _) = problema(&issue("mobile_shadows", "", "3 lights with shadows are heavy on phones"));
        assert!(m.starts_with("3 "), "{m}");
        // Code with no catalog sentence: the engine's, with the object in front.
        let (m, f) = problema(&issue("codigo_novo", "caixa", "something new"));
        assert_eq!((m.as_str(), f.as_str()), ("caixa: something new", "engine fix"));
        // In English, a key with no English shows the engine sentence, never Portuguese.
        trocar_idioma(1);
        let (m, f) = problema(&issue("bad_scale", "caixa", "scale must be greater than 0"));
        assert_eq!((m.as_str(), f.as_str()), ("caixa: scale must be greater than 0", "engine fix"));
        trocar_idioma(0);
    }

    /// Every code that `validate` can give has Portuguese in the catalog: a new code without text fails here.
    #[test]
    fn todo_code_do_validate_tem_portugues() {
        let fonte = [include_str!("../../forja_core/src/validate.rs"), include_str!("../../forja_core/src/lightmap.rs")].concat();
        let mut codes: Vec<&str> = vec!["wrong_arity", "unknown_function"];
        for (i, _) in fonte.match_indices("add(\"") {
            let rest = &fonte[i..];
            if let Some(c) = rest.split('"').nth(3) && c.chars().all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit()) { codes.push(c); }
        }
        for (i, _) in fonte.match_indices("code: \"") { codes.push(fonte[i + 7..].split('"').next().unwrap()); }
        codes.sort_unstable();
        codes.dedup();
        assert!(codes.len() > 80, "{codes:?}");
        let faltam: Vec<_> = codes.iter().filter(|c| !CHAVES.contains_key(format!("problema.{c}").as_str()) || !CHAVES.contains_key(format!("conserto.{c}").as_str())).collect();
        assert!(faltam.is_empty(), "codes sem texto em docs/TEXTS.md, secao 14: {faltam:?}");
    }

    #[test]
    fn dica_e_cli_sem_traducao_ficam_como_estao() {
        trocar_idioma(0);
        assert_eq!(dica("a sentence nobody translated"), "a sentence nobody translated");
        assert_eq!(cli("Some CLI line /tmp/x"), "Some CLI line /tmp/x");
    }

    /// Every description in the schema, by its place in the schema ("/$defs/Mesh/properties/size/description" without
    /// the last part), as `forja guide components` and `forja guide settings` give it.
    fn descricoes() -> Vec<(String, String)> {
        fn andar(v: &serde_json::Value, onde: String, out: &mut Vec<(String, String)>) {
            match v {
                serde_json::Value::Object(m) => {
                    if let Some(d) = m.get("description").and_then(|d| d.as_str()) { out.push((onde.clone(), d.to_string())); }
                    for (k, x) in m { andar(x, format!("{onde}/{k}"), out); }
                }
                serde_json::Value::Array(a) => for (i, x) in a.iter().enumerate() { andar(x, format!("{onde}/{i}"), out); },
                _ => {}
            }
        }
        let mut out = vec![];
        for (nome, s) in [("components", schema::<forja_core::Components>()), ("settings", schema::<forja_core::SceneSettings>())] {
            andar(&s, nome.to_string(), &mut out);
        }
        out
    }

    /// Every inspector tip has Portuguese: a description that changed needs its new sentence in the table too.
    /// FORJA_DICAS=<file> writes the descriptions to build the table.
    #[test]
    fn dicas_do_inspetor_em_portugues() {
        let todas = descricoes();
        if let Some(f) = std::env::var_os("FORJA_DICAS") {
            std::fs::write(f, serde_json::to_string_pretty(&todas.iter().cloned().collect::<std::collections::BTreeMap<_, _>>()).unwrap()).unwrap();
        }
        // By the key, not by the text: "1 = normal" is the same in both languages.
        let sem: Vec<_> = todas.iter().filter(|(_, d)| !DICAS.contains_key(d)).map(|(o, d)| format!("{o}: {d}")).collect();
        assert!(todas.len() > 300 && todas.iter().all(|(_, d)| !d.contains('\n')));
        assert!(sem.is_empty(), "{} of {} tips have no Portuguese. Add each sentence to crates/forja_editor/assets/tips_pt.json: {sem:#?}", sem.len(), todas.len());
    }

    /// Real engine sentences, from the engine functions themselves: if the English changes, the test shows it.
    #[test]
    fn frases_do_motor_em_portugues() {
        trocar_idioma(0);
        let dir = std::env::temp_dir().join(format!("forja-motor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("data")).unwrap();
        // The same files as the engine test (`rules_types_limits_and_refs`): 8 different data problems.
        for (f, s) in [
            ("_rules.json", r#"{"itens": {"fields": {"nome": {"type": "string", "required": true}, "preco": {"type": "integer", "min": 0},
                "tipo": {"type": "string", "one_of": ["comum", "raro"]}, "grupo": {"ref": "grupos", "required": true}, "kits": {"type": "array", "ref": "grupos"}}},
                "grupos": {}, "sumiu": {}}"#),
            ("grupos.json", r#"{"frutas": {}, "pedras": {}}"#),
            ("itens.json", r#"[{"id": "a", "nome": "A", "preco": 3, "tipo": "raro", "grupo": "frutas", "kits": ["pedras"]},
                {"id": "b", "preco": -1.5, "tipo": "rara", "grupo": "fruta", "kits": ["nada"]}, {"id": "a", "nome": 4, "grupo": "pedras"}]"#),
        ] { std::fs::write(dir.join("data").join(f), s).unwrap(); }
        let dados = forja_core::data::check(&dir);
        assert!(dados.len() >= 8, "{dados:#?}");
        for i in &dados {
            let (m, f) = (cli(&i.message), cli(&i.fix));
            assert!(m != i.message && f != i.fix, "sem portugues: {} / {}", i.message, i.fix);
        }
        let mut p: forja_core::Project = serde_json::from_str(r#"{"name": "", "bundle_id": "com.x", "version": "x", "start_scene": "nenhuma"}"#).unwrap();
        for i in forja_core::project::check(&dir, &p) {
            assert!(cli(&i.message) != i.message && cli(&i.fix) != i.fix, "sem portugues: {} / {}", i.message, i.fix);
        }
        // Sentence inside a sentence: the bundle id reason.
        p.bundle_id = "semponto".into();
        let i = forja_core::project::check(&dir, &p).into_iter().find(|i| i.field == "bundle_id").unwrap();
        let pt = cli(&i.message);
        assert!(pt.starts_with("id do pacote 'semponto' inválido: precisa de"), "{pt}");
        let e = forja_core::rename::check_name("").unwrap_err();
        assert_eq!(cli(&e), "O nome não pode ficar vazio.");
        let e = forja_core::ops::inside(&dir, "../fora").unwrap_err();
        assert!(cli(&e).starts_with("caminho inválido"), "{e}");
        // CLI sentences (build steps, signing), with and without values inside.
        assert_eq!(cli("Building the APK (Gradle)"), "Montando o APK (Gradle)");
        assert_eq!(cli("Starting the Pixel_7 emulator (it can take a minute)"), "Ligando o emulador Pixel_7 (pode levar um minuto)");
        assert_eq!(cli("Key password"), "Senha da chave");
        // Desktop targets (U10): the failed step is translated inside "{what} failed:".
        assert_eq!(cli("compile for Mac failed:"), "compilar para Mac falhou:");
        assert_eq!(cli("compress the game folder failed: no space left"), "compactar a pasta do jogo falhou: no space left");
        assert_eq!(cli("built in 95 s, 48.1 MB"), "gerado em 95 s, 48.1 MB");
        assert_eq!(cli("Done"), "Pronto");
        // The phone tag stays as is: the Build panel filters the game messages by it.
        assert_eq!(cli("[phone] texture not found: a.png"), "[phone] texture not found: a.png");
        // Game and script errors (forja_runtime, runtime_error), with the place in the code kept.
        assert_eq!(cli("mesh has no UV"), "malha sem UV");
        assert_eq!(cli("scripts/a.rhai (bola) in on_update: expected decimal number, got text (line 3, position 7)"),
            "scripts/a.rhai (bola) em on_update: esperava número com vírgula, veio texto (line 3, position 7)");
        for ((_, e), pt) in forja_core::validate::TOO_LARGE.iter().zip(["um texto ficou longo demais", "uma lista ficou longa demais", "um mapa ficou grande demais", "uma lista ou um mapa tem texto demais"]) {
            let m = cli(&format!("scripts/a.rhai (bola) in on_update: {e} (line 3, position 7)")).into_owned();
            assert!(m.starts_with(&format!("scripts/a.rhai (bola) em on_update: {pt}")) && m.ends_with(" (line 3, position 7)"), "{m}");
        }
        // In English, nothing changes.
        trocar_idioma(1);
        assert_eq!(cli(&e), e);
        trocar_idioma(0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
