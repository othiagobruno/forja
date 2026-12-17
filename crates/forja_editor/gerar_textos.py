#!/usr/bin/env python3
"""Gera src/ds/textos.rs a partir dos catalogos docs/TEXTOS.md e docs/TEXTOS_EN.md (dona: Lara).

Uso, na raiz do projeto: python3 crates/forja_editor/gerar_textos.py
Cada linha de tabela `| `chave` | Texto | Obs. |` vira uma constante: `inicio.criar` -> `inicio::CRIAR`,
com o portugues e o ingles: `Txt(["Criar", "Create"])`. Sem traducao, o ingles recebe o portugues.
Chave que so existe no ingles e erro.
O teste em textos.rs compara o arquivo gerado com o documento; se falhar, rode este script de novo.
"""
import re, sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]

def read(path):
    out = []
    for line in (root / path).read_text(encoding="utf-8").splitlines():
        m = re.match(r"^\| `([a-z0-9_.]+)` \| (.*?) \|", line)
        if m:
            out.append((m.group(1), m.group(2).strip()))
    return out

rows = read("docs/TEXTOS.md")
en = dict(read("docs/TEXTOS_EN.md"))
so_en = sorted(set(en) - {k for k, _ in rows})
if so_en:
    sys.exit("chaves so no TEXTOS_EN.md (crie primeiro no TEXTOS.md): " + ", ".join(so_en))

mods, names = {}, set()
for key, text in rows:
    area, _, rest = key.partition(".")
    const = re.sub(r"[^A-Z0-9]", "_", rest.upper()) or "TEXTO"
    if const[0].isdigit():
        const = "N" + const
    if (area, const) in names:
        sys.exit(f"duas chaves viram {area}::{const}: confira {key}")
    names.add((area, const))
    mods.setdefault(area, []).append((const, key, text, en.get(key) or text))

TAIL = r"""
/// Idioma do editor: 0 = portugues, 1 = ingles. Muda na hora (Preferencias > Geral); nada roda por quadro.
#[cfg(not(test))]
static IDIOMA: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
#[cfg(not(test))]
pub fn idioma() -> usize { IDIOMA.load(std::sync::atomic::Ordering::Relaxed) as usize }
#[cfg(not(test))]
pub fn trocar_idioma(i: usize) { IDIOMA.store(i.min(1) as u8, std::sync::atomic::Ordering::Relaxed); }
// Nos testes, o idioma vale so na linha de execucao do teste: a foto em ingles nao troca o texto dos outros.
#[cfg(test)]
thread_local! { static IDIOMA: std::cell::Cell<u8> = const { std::cell::Cell::new(0) }; }
#[cfg(test)]
pub fn idioma() -> usize { IDIOMA.with(|i| i.get()) as usize }
#[cfg(test)]
pub fn trocar_idioma(i: usize) { IDIOMA.with(|c| c.set(i.min(1) as u8)); }

/// Um texto da interface em portugues e ingles. Vira `&str` sozinho (Deref) no idioma atual; onde precisa
/// de `&'static str`, use `.get()`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Txt(pub [&'static str; 2]);
impl Txt {
    pub fn get(self) -> &'static str { self.0[idioma()] }
    pub fn pt(self) -> &'static str { self.0[0] }
}
impl std::ops::Deref for Txt { type Target = str; fn deref(&self) -> &str { self.get() } }
impl AsRef<str> for Txt { fn as_ref(&self) -> &str { self.get() } }
impl std::fmt::Display for Txt { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(self.get()) } }
impl From<Txt> for String { fn from(t: Txt) -> String { t.get().into() } }
impl From<Txt> for &'static str { fn from(t: Txt) -> &'static str { t.get() } }
impl From<Txt> for bevy_egui::egui::WidgetText { fn from(t: Txt) -> Self { t.get().into() } }
impl From<Txt> for bevy_egui::egui::RichText { fn from(t: Txt) -> Self { t.get().into() } }
impl PartialEq<str> for Txt { fn eq(&self, o: &str) -> bool { self.get() == o } }
impl PartialEq<&str> for Txt { fn eq(&self, o: &&str) -> bool { self.get() == *o } }
impl PartialEq<Txt> for &str { fn eq(&self, o: &Txt) -> bool { *self == o.get() } }
impl serde::Serialize for Txt { fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> { s.serialize_str(self.get()) } }

/// Troca cada `{nome}` do texto pelo valor: `preencher(status::FPS, &[("n", &60)])`.
pub fn preencher(texto: impl AsRef<str>, valores: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut t = texto.as_ref().to_string();
    for (k, v) in valores { t = t.replace(&format!("{{{k}}}"), &v.to_string()); }
    t
}
/// Escolhe a forma `_um` ou `_varios` pela quantidade.
pub fn plural<T>(n: usize, um: T, varios: T) -> T { if n == 1 { um } else { varios } }

#[cfg(test)]
mod tests {
    use super::*;
    fn catalogo(doc: &str) -> Vec<(String, String)> {
        doc.lines().filter_map(|l| {
            let r = l.strip_prefix("| `")?;
            let (k, resto) = r.split_once("` | ")?;
            let t = resto.split(" |").next()?.trim().replace("\\n", "\n");
            k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.').then(|| (k.to_string(), t))
        }).collect()
    }
    #[test]
    fn igual_ao_catalogo() {
        let linhas = catalogo(include_str!("../../../../docs/TEXTOS.md"));
        let gerado: Vec<(String, String)> = TODOS.iter().map(|(k, t)| (k.to_string(), t.pt().to_string())).collect();
        assert_eq!(gerado, linhas, "docs/TEXTOS.md mudou: rode python3 crates/forja_editor/gerar_textos.py");
    }
    /// Ingles: so chaves que existem no portugues, as mesmas {variaveis} e nunca vazio; o que falta cai no
    /// portugues.
    #[test]
    fn ingles_bate_com_o_portugues() {
        let en = catalogo(include_str!("../../../../docs/TEXTOS_EN.md"));
        let vars = |t: &str| { let mut v: Vec<String> = t.split('{').skip(1).filter_map(|x| x.split_once('}').map(|y| y.0.to_string())).collect(); v.sort(); v };
        for (k, t) in &en {
            let Some((_, pt)) = TODOS.iter().find(|(c, _)| c == k) else { panic!("{k} existe so no TEXTOS_EN.md") };
            assert_eq!(vars(t), vars(pt.pt()), "{k}: as variaveis do ingles e do portugues sao diferentes");
            assert_eq!(pt.0[1], t, "{k}: rode python3 crates/forja_editor/gerar_textos.py");
        }
        for (k, t) in TODOS { assert!(!t.0[0].is_empty() && !t.0[1].is_empty(), "{k} vazio"); }
    }
    /// Sem mexer no idioma global (os testes rodam juntos): cada texto guarda os dois idiomas.
    #[test]
    fn cada_texto_tem_os_dois_idiomas() {
        assert_eq!(comum::CANCELAR.0, ["Cancelar", "Cancel"]);
        assert_eq!(comum::CANCELAR.0[idioma()], comum::CANCELAR.get());
        trocar_idioma(1);
        assert_eq!(&*comum::CANCELAR, "Cancel");
        trocar_idioma(0);
        assert_eq!(comum::CANCELAR.to_string(), "Cancelar");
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
    "//! Textos da interface, gerados de docs/TEXTOS.md e docs/TEXTOS_EN.md por crates/forja_editor/gerar_textos.py.",
    "//! Nao edite a mao: mude o catalogo (Lara) e rode o script. `{nome}` e trocado por `preencher`.",
    "// O catalogo cobre todas as telas; cada tela passa a usar o seu texto conforme e refeita.",
    "#![allow(dead_code)]",
    "",
]
for area in sorted(mods):
    out.append(f"pub mod {area} {{")
    out.append("    use super::Txt;")
    for const, key, text, eng in mods[area]:
        out.append(f"    /// `{key}`")
        out.append(f"    pub const {const}: Txt = Txt([{lit(text)}, {lit(eng)}]);")
    out.append("}")
    out.append("")
out.append("/// Todas as chaves com o texto, na ordem do catalogo. Usado pelo teste e pela paleta de comandos.")
out.append("pub const TODOS: &[(&str, Txt)] = &[")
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
print(f"{len(rows)} textos em {len(mods)} areas, {sum(1 for k, _ in rows if k in en)} com ingles")
