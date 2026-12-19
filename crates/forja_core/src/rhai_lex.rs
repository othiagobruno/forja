//! Lexer pequeno de Rhai, sem dependencias: realce de codigo no editor e checagens do validate.
//! Nao precisa entender o programa todo; erra para o lado de nao avisar.
use crate::script_api;
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Keyword,
    /// true, false, this, global e NOMES_EM_MAIUSCULAS
    Const,
    /// Nome seguido de `(` ou depois de `.`: funcao ou metodo
    Func,
    /// Chamada de uma funcao da Forja (script_api)
    Api,
    Ident,
    Str,
    Num,
    Comment,
    Op,
    /// ( ) [ ] { } , ; e afins
    Punct,
    Space,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: Kind,
    /// Bytes no texto original
    pub range: Range<usize>,
}

const KEYWORDS: &[&str] = &["let", "const", "fn", "if", "else", "switch", "while", "loop", "do", "until", "for", "in", "break", "continue",
    "return", "throw", "try", "catch", "import", "export", "as", "private", "Fn", "is_shared"];
const CONSTS: &[&str] = &["true", "false", "this", "global"];

/// Quebra o texto em pedacos. Juntando todos os `range` volta o texto inteiro.
pub fn tokens(src: &str) -> Vec<Token> {
    let b = src.as_bytes();
    let mut out: Vec<Token> = vec![];
    let mut i = 0;
    while i < b.len() {
        let start = i;
        let c = b[i];
        let kind = if c.is_ascii_whitespace() {
            while i < b.len() && b[i].is_ascii_whitespace() { i += 1; }
            Kind::Space
        } else if src[i..].starts_with("//") {
            while i < b.len() && b[i] != b'\n' { i += 1; }
            Kind::Comment
        } else if src[i..].starts_with("/*") {
            // Rhai aceita comentario dentro de comentario.
            let mut depth = 0;
            while i < b.len() {
                if src[i..].starts_with("/*") { depth += 1; i += 2; } else if src[i..].starts_with("*/") { depth -= 1; i += 2; if depth == 0 { break; } } else { i += 1; }
            }
            Kind::Comment
        } else if c == b'"' || c == b'\'' || c == b'`' {
            i += 1;
            while i < b.len() && b[i] != c {
                if b[i] == b'\\' { i += 1; }
                if c != b'`' && b[i.min(b.len() - 1)] == b'\n' { break; }
                i += 1;
            }
            i = (i + 1).min(b.len());
            Kind::Str
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || (b[i] == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit))) {
                // 1e-3: o sinal depois do e faz parte do numero.
                if (b[i] == b'e' || b[i] == b'E') && matches!(b.get(i + 1), Some(b'-' | b'+')) && !src[start..i].starts_with("0x") { i += 1; }
                i += 1;
            }
            Kind::Num
        } else if c.is_ascii_alphabetic() || c == b'_' || !c.is_ascii() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || !b[i].is_ascii()) { i += 1; }
            while !src.is_char_boundary(i) { i += 1; }
            let w = &src[start..i];
            let after_dot = out.iter().rev().find(|t| t.kind != Kind::Space).is_some_and(|t| &src[t.range.clone()] == ".");
            let call = src[i..].trim_start().starts_with('(');
            if KEYWORDS.contains(&w) { Kind::Keyword }
            else if CONSTS.contains(&w) || (w.len() > 1 && w.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit())) { Kind::Const }
            else if after_dot { Kind::Func }
            else if call && script_api::is_name(w) { Kind::Api }
            else if call { Kind::Func }
            else { Kind::Ident }
        } else if b"()[]{},;#".contains(&c) || (c == b'.' && !src[i..].starts_with("..")) {
            i += 1;
            Kind::Punct
        } else {
            i += 1;
            while i < b.len() && b"+-*/%=<>!&|^?:.".contains(&b[i]) && !src[i..].starts_with("//") && !src[i..].starts_with("/*") { i += 1; }
            while !src.is_char_boundary(i) { i += 1; }
            Kind::Op
        };
        out.push(Token { kind, range: start..i });
    }
    out
}

/// Chamada de funcao no texto: nome, numero de argumentos e onde esta (linha e coluna a partir de 1).
/// `module` = o apelido antes de `::` (`audio::start()` de `import "scripts/audio" as audio;`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call { pub name: String, pub args: usize, pub line: usize, pub col: usize, pub module: Option<String> }

/// Chamadas de funcao solta (nao metodo) e nomes das funcoes definidas com `fn`.
pub fn calls(src: &str) -> (Vec<Call>, Vec<String>) {
    let (calls, fns) = scan(src);
    (calls, fns.into_iter().map(|f| f.name).collect())
}

/// Funcao definida com `fn` no script: nome, numero de parametros e se e `private` (fora do modulo nao se ve).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defined { pub name: String, pub params: usize, pub private: bool }

fn scan(src: &str) -> (Vec<Call>, Vec<Defined>) {
    let t: Vec<Token> = tokens(src).into_iter().filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment)).collect();
    let text = |k: usize| &src[t[k].range.clone()];
    let (mut calls, mut defined) = (vec![], vec![]);
    for k in 0..t.len() {
        if !matches!(t[k].kind, Kind::Func | Kind::Api) || t.get(k + 1).is_none_or(|n| &src[n.range.clone()] != "(") { continue; }
        if k > 0 && text(k - 1) == "." { continue; }
        // Conta virgulas no primeiro nivel ate fechar o parentese.
        let (mut depth, mut args, mut any) = (0, 0, false);
        for j in k + 1..t.len() {
            match text(j) {
                "(" | "[" | "{" | "#{" => depth += 1,
                ")" | "]" | "}" => { depth -= 1; if depth == 0 { break; } }
                "," if depth == 1 => args += 1,
                _ => {}
            }
            if depth >= 1 && j > k + 1 { any = true; }
        }
        let args = if any { args + 1 } else { 0 };
        if k > 0 && text(k - 1) == "fn" { defined.push(Defined { name: text(k).to_string(), params: args, private: k > 1 && text(k - 2) == "private" }); continue; }
        let before = &src[..t[k].range.start];
        let line = before.matches('\n').count() + 1;
        let col = before.len() - before.rfind('\n').map_or(0, |p| p + 1) + 1;
        let module = (k > 1 && text(k - 1) == "::").then(|| text(k - 2).to_string());
        calls.push(Call { name: text(k).to_string(), args, line, col, module });
    }
    (calls, defined)
}

/// `import "caminho" as apelido;` do script: (apelido, caminho como escrito).
pub fn imports(src: &str) -> Vec<(String, String)> {
    let t: Vec<Token> = tokens(src).into_iter().filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment)).collect();
    let text = |k: usize| &src[t[k].range.clone()];
    (0..t.len().saturating_sub(3)).filter(|&k| text(k) == "import" && t[k + 1].kind == Kind::Str && text(k + 2) == "as" && t[k + 3].kind == Kind::Ident)
        .map(|k| (text(k + 3).to_string(), text(k + 1).trim_matches(|c| c == '"' || c == '\'' || c == '`').to_string())).collect()
}

/// Calls like `audio::start()` checked against the module file of `import "..." as audio;`. `read` gets the import
/// path as written and returns the module's text (None = not found: nothing is said, the game shows that error).
pub fn check_modules(src: &str, read: &dyn Fn(&str) -> Option<String>) -> Vec<(&'static str, usize, usize, String)> {
    let alias = imports(src);
    if alias.is_empty() { return vec![]; }
    let mut fns: std::collections::HashMap<&str, Option<Vec<Defined>>> = Default::default();
    let mut out = vec![];
    for c in scan(src).0 {
        let Some(m) = &c.module else { continue };
        let Some((_, path)) = alias.iter().find(|(a, _)| a == m) else { continue };
        let Some(list) = fns.entry(path).or_insert_with(|| read(path).map(|t| scan(&t).1.into_iter().filter(|f| !f.private).collect())) else { continue };
        let same: Vec<&Defined> = list.iter().filter(|f| f.name == c.name).collect();
        if same.is_empty() {
            let near = list.iter().map(|f| f.name.as_str()).filter(|n| distance(n, &c.name) <= 2).min_by_key(|n| distance(n, &c.name));
            let mut all: Vec<&str> = list.iter().map(|f| f.name.as_str()).collect();
            all.sort_unstable();
            all.dedup();
            let hint = match near { Some(n) => format!("did you mean {m}::{n}?"), None if all.is_empty() => "the module has no public functions".into(), None => format!("it has: {}", all.join(", ")) };
            out.push(("unknown_function", c.line, c.col, format!("function '{}' does not exist in module '{m}' ({path}); {hint}", c.name)));
        } else if !same.iter().any(|f| f.params == c.args) {
            let n: Vec<String> = same.iter().map(|f| f.params.to_string()).collect();
            out.push(("wrong_arity", c.line, c.col, format!("{m}::{} takes {} parameters, not {}", c.name, n.join(" or "), c.args)));
        }
    }
    out
}

pub(crate) fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for j in 0..b.len() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != b[j])).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// Nome da API da Forja mais parecido (ate 2 letras de diferenca), para "quis dizer ...?".
pub fn near(name: &str) -> Option<&'static str> {
    script_api::name_list().iter().copied().filter(|n| *n != name && distance(n, name) <= 2).min_by_key(|n| distance(n, name))
}

/// Funcoes comuns da biblioteca do Rhai que parecem com nomes da Forja e nao devem virar aviso.
const RHAI_STD: &[&str] = &["len", "abs", "sign", "min", "max", "floor", "ceiling", "round", "sqrt", "sin", "cos", "tan", "print", "debug",
    "type_of", "to_int", "to_float", "to_string", "parse_int", "parse_float", "range", "set_bit", "get_bit", "contains", "is_def_fn", "is_def_var"];

/// Problemas achados nas chamadas: (codigo, linha, coluna, mensagem). Sem falso alarme para funcoes do Rhai.
pub fn check(src: &str) -> Vec<(&'static str, usize, usize, String)> {
    let (calls, defined) = calls(src);
    let mut out = vec![];
    for c in calls {
        // Function of an imported module: check_modules looks inside the module file.
        if c.module.is_some() { continue; }
        if defined.contains(&c.name) || script_api::CALLBACKS.iter().any(|f| f.name == c.name) || RHAI_STD.contains(&c.name.as_str()) { continue; }
        let same: Vec<_> = script_api::FUNCS.iter().filter(|f| f.name == c.name).collect();
        if !same.is_empty() {
            if !same.iter().any(|f| f.params.len() == c.args) {
                let sigs: Vec<String> = same.iter().map(|f| f.signature()).collect();
                out.push(("wrong_arity", c.line, c.col, format!("{} takes other parameters: use {}", c.name, sigs.join(" or "))));
            }
            continue;
        }
        if c.name.len() < 5 { continue; }
        if let Some(near) = near(&c.name) {
            out.push(("unknown_function", c.line, c.col, format!("function '{}' does not exist; did you mean {near}?", c.name)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<(Kind, &str)> {
        tokens(src).into_iter().filter(|t| t.kind != Kind::Space).map(|t| (t.kind, &src[t.range])).collect()
    }

    #[test]
    fn covers_the_whole_text() {
        let src = "fn on_update(dt) {\n  let a = axis(\"move\"); // anda\n  x.abs(); /* um /* dois */ */ const MAX = 1.5e-3; `t ${a}` 'c' é\n}";
        let t = tokens(src);
        assert_eq!(t.iter().map(|t| &src[t.range.clone()]).collect::<String>(), src);
        assert!(t.windows(2).all(|w| w[0].range.end == w[1].range.start));
    }
    #[test]
    fn classifies() {
        let k = kinds("fn on_start() { let v = velocity(this.id); helper(v.x, 2); log(\"oi\"); } // fim");
        assert!(k.contains(&(Kind::Keyword, "fn")) && k.contains(&(Kind::Keyword, "let")));
        assert!(k.contains(&(Kind::Func, "on_start")) && k.contains(&(Kind::Func, "helper")));
        assert!(k.contains(&(Kind::Api, "velocity")) && k.contains(&(Kind::Api, "log")));
        assert!(k.contains(&(Kind::Const, "this")) && k.contains(&(Kind::Ident, "v")));
        assert!(k.contains(&(Kind::Str, "\"oi\"")) && k.contains(&(Kind::Num, "2")) && k.contains(&(Kind::Comment, "// fim")));
        assert_eq!(kinds("a.len()")[2], (Kind::Func, "len"));
        assert_eq!(kinds("x = 1.5e-3 + 0x1F")[2], (Kind::Num, "1.5e-3"));
        assert_eq!(kinds("for i in 0..10 {}")[4], (Kind::Op, ".."));
    }
    #[test]
    fn counts_arguments() {
        let (c, d) = calls("fn f(a, b) { g(); }\nlet p = position(this.id);\nset_position(id, p.x, [1, 2][0], h(1, 2));\nx.push(1);");
        assert_eq!(d, ["f"]);
        let n: Vec<_> = c.iter().map(|c| (c.name.as_str(), c.args, c.line)).collect();
        assert_eq!(n, [("g", 0, 1), ("position", 1, 2), ("set_position", 4, 3), ("h", 2, 3)]);
        assert_eq!(c[2].col, 1);
    }
    #[test]
    fn finds_typos_and_wrong_arity() {
        let p = check("fn on_update(dt) {\n  set_postion(this.id, 0, 1, 0);\n  play_sound(\"a.wav\", 1, 2);\n  helper(1);\n  let n = len(x) + abs(-1);\n}\nfn helper(v) { set_velocity(this.id, v, 0, 0); }");
        assert_eq!(p.len(), 2, "{p:?}");
        assert_eq!((p[0].0, p[0].1), ("unknown_function", 2));
        assert!(p[0].3.contains("set_position"));
        assert_eq!((p[1].0, p[1].1), ("wrong_arity", 3));
        assert!(p[1].3.contains("play_sound("), "{p:?}");
    }
    #[test]
    fn module_calls_are_checked_in_the_module() {
        let src = "import \"scripts/car_sound\" as car_sound;\nfn on_start() {\n  car_sound::start(this.id);\n  car_sound::stopp();\n  car_sound::start();\n  car_sound::helper();\n}";
        // Not a Forja function named start (did you mean state?): it is the module's.
        assert!(check(src).is_empty(), "{:?}", check(src));
        let module = "fn start(id) { }\nfn stop() { }\nprivate fn helper() { }";
        let read = |p: &str| (p == "scripts/car_sound").then(|| module.to_string());
        let p = check_modules(src, &read);
        assert_eq!(p.len(), 3, "{p:?}");
        assert_eq!((p[0].0, p[0].1), ("unknown_function", 4));
        assert!(p[0].3.contains("did you mean car_sound::stop?"), "{p:?}");
        assert_eq!((p[1].0, p[1].1), ("wrong_arity", 5));
        assert!(p[2].3.contains("'helper' does not exist in module"), "a private fn is not seen outside: {p:?}");
        assert!(check_modules(src, &|_| None).is_empty(), "module not found: the game says it");
        assert_eq!(imports(src), [("car_sound".to_string(), "scripts/car_sound".to_string())]);
    }
    #[test]
    fn ilha_scripts_are_clean() {
        for f in ["coin", "level", "move", "player"] {
            let src = std::fs::read_to_string(format!("{}/../../test_scenes/basic/scripts/{f}.rhai", env!("CARGO_MANIFEST_DIR"))).unwrap();
            assert!(check(&src).is_empty(), "{f}: {:?}", check(&src));
        }
    }
}
