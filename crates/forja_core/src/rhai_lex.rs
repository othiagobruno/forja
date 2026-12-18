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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call { pub name: String, pub args: usize, pub line: usize, pub col: usize }

/// Chamadas de funcao solta (nao metodo) e nomes das funcoes definidas com `fn`.
pub fn calls(src: &str) -> (Vec<Call>, Vec<String>) {
    let t: Vec<Token> = tokens(src).into_iter().filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment)).collect();
    let text = |k: usize| &src[t[k].range.clone()];
    let (mut calls, mut defined) = (vec![], vec![]);
    for k in 0..t.len() {
        if !matches!(t[k].kind, Kind::Func | Kind::Api) || t.get(k + 1).is_none_or(|n| &src[n.range.clone()] != "(") { continue; }
        if k > 0 && text(k - 1) == "." { continue; }
        if k > 0 && text(k - 1) == "fn" { defined.push(text(k).to_string()); continue; }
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
        let before = &src[..t[k].range.start];
        let line = before.matches('\n').count() + 1;
        let col = before.len() - before.rfind('\n').map_or(0, |p| p + 1) + 1;
        calls.push(Call { name: text(k).to_string(), args: if any { args + 1 } else { 0 }, line, col });
    }
    (calls, defined)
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
    fn ilha_scripts_are_clean() {
        for f in ["coin", "level", "move", "player"] {
            let src = std::fs::read_to_string(format!("{}/../../test_scenes/basic/scripts/{f}.rhai", env!("CARGO_MANIFEST_DIR"))).unwrap();
            assert!(check(&src).is_empty(), "{f}: {:?}", check(&src));
        }
    }
}
