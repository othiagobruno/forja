#!/usr/bin/env python3
"""Gera src/ds/textos.rs a partir do catalogo docs/TEXTOS.md (dona: Lara).

Uso, na raiz do projeto: python3 crates/forja_editor/gerar_textos.py
Cada linha de tabela `| `chave` | Texto | Obs. |` vira uma constante: `inicio.criar` -> `inicio::CRIAR`.
O teste em textos.rs compara o arquivo gerado com o documento; se falhar, rode este script de novo.
"""
import re, sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
doc = (root / "docs/TEXTOS.md").read_text(encoding="utf-8")
rows = []
for line in doc.splitlines():
    m = re.match(r"^\| `([a-z0-9_.]+)` \| (.*?) \|", line)
    if m:
        rows.append((m.group(1), m.group(2).strip()))

mods, names = {}, set()
for key, text in rows:
    area, _, rest = key.partition(".")
    const = re.sub(r"[^A-Z0-9]", "_", rest.upper()) or "TEXTO"
    if const[0].isdigit():
        const = "N" + const
    if (area, const) in names:
        sys.exit(f"duas chaves viram {area}::{const}: confira {key}")
    names.add((area, const))
    mods.setdefault(area, []).append((const, key, text))

TAIL = r"""
/// Troca cada `{nome}` do texto pelo valor: `preencher(status::FPS, &[("n", &60)])`.
pub fn preencher(texto: &str, valores: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut t = texto.to_string();
    for (k, v) in valores { t = t.replace(&format!("{{{k}}}"), &v.to_string()); }
    t
}
/// Escolhe a forma `_um` ou `_varios` pela quantidade.
pub fn plural<'a>(n: usize, um: &'a str, varios: &'a str) -> &'a str { if n == 1 { um } else { varios } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn igual_ao_catalogo() {
        let doc = include_str!("../../../../docs/TEXTOS.md");
        let linhas: Vec<(String, String)> = doc.lines().filter_map(|l| {
            let r = l.strip_prefix("| `")?;
            let (k, resto) = r.split_once("` | ")?;
            let t = resto.split(" |").next()?.trim().replace("\\n", "\n");
            k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.').then(|| (k.to_string(), t))
        }).collect();
        let gerado: Vec<(String, String)> = TODOS.iter().map(|(k, t)| (k.to_string(), t.to_string())).collect();
        assert_eq!(gerado, linhas, "docs/TEXTOS.md mudou: rode python3 crates/forja_editor/gerar_textos.py");
    }
    #[test]
    fn preenche_e_escolhe_plural() {
        assert_eq!(preencher("{cena} · {n} objetos", &[("cena", &"main"), ("n", &3)]), "main · 3 objetos");
        assert_eq!(plural(1, "um", "varios"), "um");
    }
    #[test]
    fn quebra_de_linha_do_catalogo_vira_quebra_de_verdade() {
        assert!(codigo::NOVO_SCRIPT_MODELO.contains("\nfn on_start()"));
        assert!(!codigo::NOVO_SCRIPT_MODELO.contains("\\n"));
    }
}
"""

def lit(s):
    # No catalogo, "\n" escrito na tabela e uma quebra de linha de verdade.
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"').replace("\\\\n", "\\n") + '"'

out = [
    "//! Textos da interface, gerados de docs/TEXTOS.md por crates/forja_editor/gerar_textos.py.",
    "//! Nao edite a mao: mude o catalogo (Lara) e rode o script. `{nome}` e trocado por `preencher`.",
    "// O catalogo cobre todas as telas; cada tela passa a usar o seu texto conforme e refeita.",
    "#![allow(dead_code)]",
    "",
]
for area in sorted(mods):
    out.append(f"pub mod {area} {{")
    for const, key, text in mods[area]:
        out.append(f"    /// `{key}`")
        out.append(f"    pub const {const}: &str = {lit(text)};")
    out.append("}")
    out.append("")
out.append("/// Todas as chaves com o texto, na ordem do catalogo. Usado pelo teste e pela paleta de comandos.")
out.append("pub const TODOS: &[(&str, &str)] = &[")
for key, text in rows:
    area, _, rest = key.partition(".")
    const = re.sub(r"[^A-Z0-9]", "_", rest.upper()) or "TEXTO"
    if const[0].isdigit():
        const = "N" + const
    out.append(f"    ({lit(key)}, {area}::{const}),")
out.append("];")
out.append("")
out.append(TAIL.rstrip("\n"))
(root / "crates/forja_editor/src/ds/textos.rs").write_text("\n".join(out) + "\n", encoding="utf-8")
print(f"{len(rows)} textos em {len(mods)} areas")
