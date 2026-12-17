//! Historico do que mudou por fora do editor (IA pelo MCP, linha de comando).
//! Uma linha JSON por mudanca em `.forja/history.jsonl`, para ver e desfazer. Edicao de cena guarda
//! so a diferenca nos dois sentidos (o Merge Patch do [`live`]); cena criada ou apagada guarda a cena.
use crate::{Scene, live, ops};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use serde::de::IgnoredAny;
use std::{io::{BufRead, Write}, path::Path};

pub type Res<T> = Result<T, String>;

/// Caminho do historico, relativo a raiz do projeto.
pub const FILE: &str = ".forja/history.jsonl";
/// Mudancas guardadas. O arquivo e enxugado quando passa do dobro.
pub const KEEP: usize = 100;
/// Tamanho maximo do arquivo (cena criada ou apagada guarda a cena inteira). Passou disso, fica so
/// o mais novo que cabe na metade.
pub const MAX_BYTES: u64 = 4 << 20;

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
// SceneEdit e o caso comum e vive pouco na memoria; caixa nele so mudaria os matches.
#[allow(clippy::large_enum_variant)]
pub enum Change {
    /// `before` ou `after` vazio = a cena nao existia
    Scene { scene: String, before: Option<Box<Scene>>, after: Option<Box<Scene>>, created: Vec<String>, changed: Vec<String>, removed: Vec<String> },
    /// Cena que ja existia e continua existindo: so o que mudou. `redo` leva do antes ao depois,
    /// `undo` volta. `after_hash` e a impressao da cena depois, para o desfazer saber se ela mudou.
    SceneEdit { scene: String, redo: Box<live::Change>, undo: Box<live::Change>, after_hash: String, created: Vec<String>, changed: Vec<String>, removed: Vec<String> },
    /// `before` ou `after` vazio = o arquivo nao existia
    Script { path: String, before: Option<String>, after: Option<String> },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub seq: u64,
    /// Milissegundos desde 1970
    pub time: u64,
    /// Quem mudou: mcp, cli, editor
    pub by: String,
    /// Numero da mudanca que esta desfaz
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undoes: Option<u64>,
    pub change: Change,
}

impl Change {
    /// Nome da cena, quando a mudanca e de cena.
    pub fn scene(&self) -> Option<&str> {
        match self { Change::Scene { scene, .. } | Change::SceneEdit { scene, .. } => Some(scene), Change::Script { .. } => None }
    }
}

impl Entry {
    /// Resumo sem o conteudo antes/depois, para listas.
    pub fn brief(&self) -> Value { Brief::from(self).json() }
}

/// Mudanca sem o conteudo antes/depois: o que listas e o painel da IA precisam. Ler so isto nao
/// monta as cenas inteiras na memoria.
#[derive(Clone, Debug, PartialEq)]
pub struct Brief { pub seq: u64, pub time: u64, pub by: String, pub undoes: Option<u64>, pub what: What }

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Scene { scene: String, new: bool, deleted: bool, created: Vec<String>, changed: Vec<String>, removed: Vec<String> },
    Script { path: String, new: bool, deleted: bool },
}

impl Brief {
    pub fn json(&self) -> Value {
        let mut v = json!({"seq": self.seq, "time": self.time, "by": self.by});
        if let Some(u) = self.undoes { v["undoes"] = json!(u); }
        let (new, deleted) = match &self.what {
            What::Scene { scene, new, deleted, created, changed, removed } => {
                v["kind"] = json!("scene");
                v["scene"] = json!(scene);
                for (k, l) in [("created", created), ("changed", changed), ("removed", removed)] {
                    if !l.is_empty() { v[k] = json!(l); }
                }
                (*new, *deleted)
            }
            What::Script { path, new, deleted } => { v["kind"] = json!("script"); v["path"] = json!(path); (*new, *deleted) }
        };
        if new { v["new"] = json!(true); }
        if deleted { v["deleted"] = json!(true); }
        v
    }
}

impl From<&Entry> for Brief {
    fn from(e: &Entry) -> Brief {
        let what = match &e.change {
            Change::Scene { scene, before, after, created, changed, removed } => What::Scene { scene: scene.clone(), new: before.is_none(), deleted: after.is_none(),
                created: created.clone(), changed: changed.clone(), removed: removed.clone() },
            Change::SceneEdit { scene, created, changed, removed, .. } => What::Scene { scene: scene.clone(), new: false, deleted: false,
                created: created.clone(), changed: changed.clone(), removed: removed.clone() },
            Change::Script { path, before, after } => What::Script { path: path.clone(), new: before.is_none(), deleted: after.is_none() },
        };
        Brief { seq: e.seq, time: e.time, by: e.by.clone(), undoes: e.undoes, what }
    }
}

/// Uma linha lida pulando o conteudo (`IgnoredAny` nao guarda nada). Struct simples, sem `tag`,
/// para o serde nao copiar a cena inteira antes de decidir o tipo.
#[derive(Deserialize)]
struct RawBrief { seq: u64, time: u64, by: String, #[serde(default)] undoes: Option<u64>, change: RawChange }
#[derive(Deserialize)]
struct RawChange {
    kind: String,
    #[serde(default)] scene: String,
    #[serde(default)] path: String,
    #[serde(default)] before: Option<IgnoredAny>,
    #[serde(default)] after: Option<IgnoredAny>,
    #[serde(default)] created: Vec<String>,
    #[serde(default)] changed: Vec<String>,
    #[serde(default)] removed: Vec<String>,
}

fn brief_line(l: &str) -> Option<Brief> {
    let r: RawBrief = serde_json::from_str(l).ok()?;
    let c = r.change;
    let (new, deleted) = (c.before.is_none(), c.after.is_none());
    let what = match c.kind.as_str() {
        "scene" => What::Scene { scene: c.scene, new, deleted, created: c.created, changed: c.changed, removed: c.removed },
        "scene_edit" => What::Scene { scene: c.scene, new: false, deleted: false, created: c.created, changed: c.changed, removed: c.removed },
        "script" => What::Script { path: c.path, new, deleted },
        _ => return None,
    };
    Some(Brief { seq: r.seq, time: r.time, by: r.by, undoes: r.undoes, what })
}

/// Le o historico linha a linha, sem carregar o arquivo inteiro.
fn lines(root: &Path) -> impl Iterator<Item = String> {
    std::fs::File::open(root.join(FILE)).ok().into_iter().flat_map(|f| std::io::BufReader::new(f).lines().map_while(Result::ok)).filter(|l| !l.trim().is_empty())
}

/// Resumo de todas as mudancas guardadas, da mais antiga para a mais nova.
pub fn briefs(root: &Path) -> Vec<Brief> { lines(root).filter_map(|l| brief_line(&l)).collect() }

/// Uma mudanca completa, com o antes e o depois.
pub fn get(root: &Path, seq: u64) -> Option<Entry> {
    lines(root).filter(|l| brief_line(l).is_some_and(|b| b.seq == seq)).find_map(|l| serde_json::from_str(&l).ok())
}

fn now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

/// Impressao da cena (FNV-1a do JSON), sem montar o texto na memoria.
pub fn scene_hash(s: &Scene) -> String {
    struct Fnv(u64);
    impl Write for Fnv {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            for x in b { self.0 = (self.0 ^ *x as u64).wrapping_mul(0x100000001b3); }
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }
    let mut h = Fnv(0xcbf29ce484222325);
    serde_json::to_writer(&mut h, s).unwrap();
    format!("{:016x}", h.0)
}

/// Mudanca de cena, ou nada quando a cena ficou igual. `created`, `changed` e `removed` dizem quais
/// objetos a operacao tocou: so eles sao comparados (os removidos incluem os filhos). Listas vazias,
/// ou que nao batem com o numero de objetos, fazem comparar a cena inteira.
pub fn scene_change(scene: &str, before: Option<Scene>, after: &Scene, created: &[String], changed: &[String], removed: &[String]) -> Option<Change> {
    let Some(before) = before else {
        return Some(Change::Scene { scene: scene.into(), before: None, after: Some(Box::new(after.clone())), created: created.to_vec(), changed: changed.to_vec(), removed: removed.to_vec() });
    };
    let touched: Vec<String> = created.iter().chain(changed).chain(removed).cloned().collect();
    let fits = !touched.is_empty() && before.objects.len() + created.len() == after.objects.len() + removed.len();
    let (redo, undo) = if fits {
        (live::Change::scene_diff_of(scene, &before, after, &touched)?, live::Change::scene_diff_of(scene, after, &before, &touched)?)
    } else {
        (live::Change::scene_diff(scene, &before, after)?, live::Change::scene_diff(scene, after, &before)?)
    };
    Some(Change::SceneEdit { scene: scene.into(), redo: Box::new(redo), undo: Box::new(undo), after_hash: scene_hash(after), created: created.to_vec(), changed: changed.to_vec(), removed: removed.to_vec() })
}

/// Mudanca de script, ou nada quando o texto ficou igual.
pub fn script_change(path: &str, before: Option<String>, after: &str) -> Option<Change> {
    if before.as_deref() == Some(after) { return None; }
    Some(Change::Script { path: path.into(), before, after: Some(after.into()) })
}

/// Acrescenta uma mudanca e devolve o numero dela. O arquivo nunca passa de `KEEP * 2` linhas
/// nem de `MAX_BYTES`: ao passar, fica so o mais novo (ate `KEEP` linhas, ate metade do tamanho).
pub fn record(root: &Path, by: &str, undoes: Option<u64>, change: Change) -> Res<u64> {
    let file = root.join(FILE);
    let size = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
    let (mut count, mut last) = (0, 0);
    for l in lines(root) { count += 1; if let Some(b) = brief_line(&l) { last = b.seq; } }
    let seq = last + 1;
    let line = serde_json::to_string(&Entry { seq, time: now(), by: by.into(), undoes, change }).map_err(|e| e.to_string())?;
    if count + 1 > KEEP * 2 || size + line.len() as u64 + 1 > MAX_BYTES {
        let mut keep: Vec<String> = lines(root).collect();
        keep.push(line);
        // Das mais novas para as mais antigas, enquanto couber.
        let (mut n, mut bytes) = (0, 0u64);
        for l in keep.iter().rev() {
            if n > 0 && (n >= KEEP || bytes + l.len() as u64 + 1 > MAX_BYTES / 2) { break; }
            n += 1;
            bytes += l.len() as u64 + 1;
        }
        let mut text = keep[keep.len() - n..].join("\n");
        text.push('\n');
        ops::write(&file, &text)?;
    } else {
        if let Some(d) = file.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&file).map_err(|e| format!("nao consegui abrir {}: {e}", file.display()))?;
        f.write_all(format!("{line}\n").as_bytes()).map_err(|e| format!("nao consegui gravar {}: {e}", file.display()))?;
    }
    Ok(seq)
}

/// Todas as mudancas guardadas, da mais antiga para a mais nova. Linhas estragadas sao puladas.
pub fn list(root: &Path) -> Vec<Entry> { lines(root).filter_map(|l| serde_json::from_str(&l).ok()).collect() }

/// Volta uma mudanca, se o arquivo ainda esta como ela deixou. A volta entra no historico.
pub fn undo(root: &Path, seq: u64, by: &str) -> Res<Entry> {
    let e = get(root, seq).ok_or_else(|| format!("a mudanca {seq} nao esta no historico"))?;
    let later = "mudou depois desta mudanca; desfaca primeiro as mais novas";
    let change = match e.change {
        Change::Scene { scene, before, after, created, changed, removed } => {
            let path = ops::scene_path(root, &scene)?;
            let now = if path.exists() { Some(Box::new(ops::load_scene(root, &scene)?)) } else { None };
            if now.as_ref().map(|s| json!(s)) != after.as_ref().map(|s| json!(s)) { return Err(format!("a cena '{scene}' {later}")); }
            match &before {
                Some(b) => ops::save_scene(root, &scene, b)?,
                None => std::fs::remove_file(&path).map_err(|e| e.to_string())?,
            }
            // O desfazer inverte os papeis: o que foi criado sai, o que saiu volta.
            Change::Scene { scene, before: after, after: before, created: removed, changed, removed: created }
        }
        Change::SceneEdit { scene, redo, undo, after_hash, created, changed, removed } => {
            let path = ops::scene_path(root, &scene)?;
            if !path.exists() { return Err(format!("a cena '{scene}' {later}")); }
            let mut s = ops::load_scene(root, &scene)?;
            if scene_hash(&s) != after_hash { return Err(format!("a cena '{scene}' {later}")); }
            undo.apply(&mut s)?;
            ops::save_scene(root, &scene, &s)?;
            Change::SceneEdit { scene, redo: undo, undo: redo, after_hash: scene_hash(&s), created: removed, changed, removed: created }
        }
        Change::Script { path, before, after } => {
            let p = ops::inside(root, &path)?;
            if std::fs::read_to_string(&p).ok() != after { return Err(format!("o script '{path}' {later}")); }
            match &before {
                Some(b) => ops::write(&p, b)?,
                None => std::fs::remove_file(&p).map_err(|e| e.to_string())?,
            }
            Change::Script { path, before: after, after: before }
        }
    };
    let seq = record(root, by, Some(seq), change)?;
    get(root, seq).ok_or_else(|| "o historico nao gravou a volta".into())
}

/// Ultimo contato da IA pelo MCP, para o editor mostrar "conectada".
pub const MCP_SEEN: &str = ".forja/mcp.json";

/// Marca que o MCP atendeu uma ferramenta agora. Falha aqui nao atrapalha a ferramenta.
pub fn touch_mcp(root: &Path, tool: &str) {
    if root.join("forja.json").is_file() { let _ = ops::write(&root.join(MCP_SEEN), &json!({"time": now(), "tool": tool}).to_string()); }
}

/// Quando (milissegundos desde 1970) e qual ferramenta o MCP atendeu por ultimo.
pub fn mcp_seen(root: &Path) -> Option<(u64, String)> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(root.join(MCP_SEEN)).ok()?).ok()?;
    Some((v["time"].as_u64()?, v["tool"].as_str().unwrap_or("").to_string()))
}

/// Agora, em milissegundos desde 1970 (para comparar com `time` das mudancas).
pub fn now_ms() -> u64 { now() }

/// Mudancas que ainda valem, da mais antiga para a mais nova, com `true` quando ja foram desfeitas.
/// As voltas (entradas com `undoes`) nao aparecem: elas marcam a original como desfeita, e refazer
/// (desfazer a volta) desmarca.
pub fn timeline(root: &Path) -> Vec<(Brief, bool)> {
    let all = briefs(root);
    let mut undone = std::collections::HashSet::new();
    for e in &all {
        let Some(s) = e.undoes else { continue };
        match all.iter().find(|x| x.seq == s).and_then(|x| x.undoes) {
            Some(original) => { undone.remove(&original); }
            None => { undone.insert(s); }
        }
    }
    all.into_iter().filter(|e| e.undoes.is_none()).map(|e| { let u = undone.contains(&e.seq); (e, u) }).collect()
}

/// Mudancas que ainda valem e vieram depois de `seq`: as que `undo_to(seq)` tambem desfaz.
pub fn newer(root: &Path, seq: u64) -> Vec<u64> {
    timeline(root).into_iter().filter(|(e, u)| !u && e.seq > seq).map(|(e, _)| e.seq).collect()
}

/// Desfaz `seq` e todas as que ainda valem depois dela, da mais nova para a mais antiga.
/// Para no primeiro arquivo que mudou por fora e devolve quantas voltou junto com o erro.
pub fn undo_to(root: &Path, seq: u64, by: &str) -> Result<usize, (usize, String)> {
    let mut todo: Vec<u64> = timeline(root).into_iter().filter(|(e, u)| !u && e.seq >= seq).map(|(e, _)| e.seq).collect();
    if !todo.contains(&seq) { return Err((0, format!("a mudanca {seq} nao esta no historico ou ja foi desfeita"))); }
    todo.sort_unstable_by(|a, b| b.cmp(a));
    for (n, s) in todo.iter().enumerate() {
        if let Err(e) = undo(root, *s, by) { return Err((n, e)); }
    }
    Ok(todo.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn project(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("forja-history-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        ops::create_project(&root, "Teste", "com.teste.jogo").unwrap();
        root
    }
    fn edit(root: &Path, id: &str) -> u64 {
        let before = ops::load_scene(root, "main").unwrap();
        let mut s = before.clone();
        let (created, changed) = ops::upsert(&mut s, &[json!({"id": id, "position": [1, 2, 3]})]).unwrap();
        ops::save_scene(root, "main", &s).unwrap();
        record(root, "mcp", None, scene_change("main", Some(before), &s, &created, &changed, &[]).unwrap()).unwrap()
    }
    fn has(root: &Path, id: &str) -> bool { ops::load_scene(root, "main").unwrap().objects.iter().any(|o| o.id == id) }

    #[test]
    fn records_in_order() {
        let root = project("order");
        assert_eq!(edit(&root, "a"), 1);
        assert_eq!(edit(&root, "b"), 2);
        let l = list(&root);
        assert_eq!(l.iter().map(|e| e.seq).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(l[1].brief()["created"], json!(["b"]));
        assert!(l[1].brief().get("after").is_none(), "o resumo nao leva a cena inteira");
    }
    #[test]
    fn same_content_is_not_a_change() {
        let s = Scene { settings: Default::default(), objects: vec![] };
        assert!(scene_change("main", Some(s.clone()), &s, &[], &[], &[]).is_none());
        assert!(script_change("scripts/a.rhai", Some("x".into()), "x").is_none());
    }
    #[test]
    fn undo_restores_and_is_recorded() {
        let root = project("undo");
        let seq = edit(&root, "torre");
        assert!(has(&root, "torre"));
        let back = undo(&root, seq, "editor").unwrap();
        assert!(!has(&root, "torre"));
        assert_eq!(back.undoes, Some(seq));
        assert_eq!(back.brief()["removed"], json!(["torre"]));
        assert!(undo(&root, seq, "editor").is_err(), "nao desfaz duas vezes");
        undo(&root, back.seq, "editor").unwrap();
        assert!(has(&root, "torre"), "desfazer a volta refaz");
    }
    #[test]
    fn undo_refuses_after_later_change() {
        let root = project("later");
        let first = edit(&root, "a");
        edit(&root, "b");
        let e = undo(&root, first, "editor").unwrap_err();
        assert!(e.contains("mais novas"), "{e}");
        assert!(has(&root, "a") && has(&root, "b"));
    }
    #[test]
    fn undo_new_files_removes_them() {
        let root = project("new");
        let p = root.join("scripts/novo.rhai");
        ops::write(&p, "fn on_start() {}").unwrap();
        let seq = record(&root, "mcp", None, script_change("scripts/novo.rhai", None, "fn on_start() {}").unwrap()).unwrap();
        let back = undo(&root, seq, "editor").unwrap();
        assert!(!p.exists());
        assert_eq!(back.brief()["deleted"], json!(true));
        undo(&root, back.seq, "editor").unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "fn on_start() {}", "refaz o arquivo novo");

        let s = Scene { settings: Default::default(), objects: vec![] };
        ops::save_scene(&root, "fase2", &s).unwrap();
        let seq = record(&root, "mcp", None, scene_change("fase2", None, &s, &[], &[], &[]).unwrap()).unwrap();
        undo(&root, seq, "editor").unwrap();
        assert!(!ops::scene_path(&root, "fase2").unwrap().exists());
    }
    #[test]
    fn timeline_marks_undone_and_redone() {
        let root = project("timeline");
        let a = edit(&root, "a");
        let back = undo(&root, a, "editor").unwrap();
        assert_eq!(timeline(&root).iter().map(|(e, u)| (e.seq, *u)).collect::<Vec<_>>(), [(a, true)]);
        undo(&root, back.seq, "editor").unwrap();
        assert_eq!(timeline(&root).iter().map(|(e, u)| (e.seq, *u)).collect::<Vec<_>>(), [(a, false)], "refazer desmarca");
    }
    #[test]
    fn undo_to_goes_back_in_order() {
        let root = project("undo_to");
        let a = edit(&root, "a");
        let b = edit(&root, "b");
        let c = edit(&root, "c");
        assert_eq!(newer(&root, a), [b, c]);
        assert_eq!(undo_to(&root, b, "editor"), Ok(2));
        assert!(has(&root, "a") && !has(&root, "b") && !has(&root, "c"));
        assert!(newer(&root, a).is_empty());
        assert!(undo_to(&root, b, "editor").is_err(), "ja desfeita");
    }
    #[test]
    fn undo_to_stops_at_outside_change() {
        let root = project("undo_to_stop");
        let a = edit(&root, "a");
        let b = edit(&root, "b");
        // A pessoa mexe na cena pelo editor depois da IA.
        let mut s = ops::load_scene(&root, "main").unwrap();
        ops::upsert(&mut s, &[json!({"id": "pessoa"})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let (n, e) = undo_to(&root, a, "editor").unwrap_err();
        assert_eq!(n, 0);
        assert!(e.contains("mais novas"), "{e}");
        assert!(has(&root, "b"), "nada foi desfeito");
        let _ = b;
    }
    #[test]
    fn remembers_mcp_contact() {
        let root = project("mcp");
        assert!(mcp_seen(&root).is_none());
        touch_mcp(&root, "scene_get");
        let (t, tool) = mcp_seen(&root).unwrap();
        assert_eq!(tool, "scene_get");
        assert!(now_ms() >= t && now_ms() - t < 60_000);
        touch_mcp(&root.join("nao_e_projeto"), "x");
        assert!(!root.join("nao_e_projeto").exists(), "fora de um projeto nao cria nada");
    }
    #[test]
    fn briefs_match_the_full_entries() {
        let root = project("briefs");
        edit(&root, "a");
        record(&root, "cli", None, script_change("scripts/a.rhai", None, "x").unwrap()).unwrap();
        let s = ops::load_scene(&root, "main").unwrap();
        record(&root, "mcp", None, Change::Scene { scene: "velha".into(), before: Some(Box::new(s)), after: None, created: vec![], changed: vec![], removed: vec!["camera".into()] }).unwrap();
        let full: Vec<Brief> = list(&root).iter().map(Brief::from).collect();
        assert_eq!(briefs(&root), full);
        assert_eq!(full.iter().map(|b| b.json()).collect::<Vec<_>>(), list(&root).iter().map(Entry::brief).collect::<Vec<_>>());
        assert!(matches!(&full[2].what, What::Scene { deleted: true, new: false, .. }));
        assert_eq!(get(&root, 2).unwrap().seq, 2);
    }
    #[test]
    fn big_scenes_keep_the_file_small() {
        let root = project("bytes");
        let mut s = ops::load_scene(&root, "main").unwrap();
        // Cena criada guarda a cena inteira: ~600 KB por linha passam do limite em poucas mudancas.
        let objs: Vec<Value> = (0..4000).map(|i| json!({"id": format!("obj_{i:04}"), "position": [i, 1, 2], "tags": ["um_texto_comprido_para_pesar"]})).collect();
        ops::upsert(&mut s, &objs).unwrap();
        for i in 0..20 {
            record(&root, "mcp", None, scene_change(&format!("fase{i}"), None, &s, &[], &[], &[]).unwrap()).unwrap();
            assert!(std::fs::metadata(root.join(FILE)).unwrap().len() <= MAX_BYTES, "passou do limite na mudanca {i}");
        }
        let b = briefs(&root);
        assert_eq!(b.last().unwrap().seq, 20, "a numeracao continua");
        assert!(b.len() >= 2 && b.len() < 20, "{}", b.len());
    }
    /// Custo de uma edicao pequena numa cena de 10 mil objetos (a meta da frente LEVE).
    /// `cargo test -p forja_core --release medir_cena_grande -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn medir_cena_grande() {
        let root = project("grande");
        let mut s = ops::load_scene(&root, "main").unwrap();
        let objs: Vec<Value> = (0..10_000).map(|i| json!({"id": format!("obj_{i:05}"), "position": [i % 100, 0, i / 100],
            "components": {"mesh": {"shape": "box"}}, "tags": ["chao"]})).collect();
        ops::upsert(&mut s, &objs).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let mut seq = 0;
        let mut edit = std::time::Duration::ZERO;
        for i in 0..10 {
            let before = s.clone();
            ops::upsert(&mut s, &[json!({"id": "obj_00042", "position": [i, 5, 0]})]).unwrap();
            ops::save_scene(&root, "main", &s).unwrap();
            let t = std::time::Instant::now();
            seq = record(&root, "mcp", None, scene_change("main", Some(before), &s, &[], &["obj_00042".into()], &[]).unwrap()).unwrap();
            edit += t.elapsed();
        }
        let edit = edit / 10;
        let size = std::fs::metadata(root.join(FILE)).unwrap().len();
        let lines = list(&root).len();
        let t = std::time::Instant::now();
        undo(&root, seq, "editor").unwrap();
        let back = t.elapsed();
        let t = std::time::Instant::now();
        let n = timeline(&root).len();
        let tl = t.elapsed();
        println!("MEDIDA historico por edicao {edit:?} | arquivo {} KB em {lines} linhas ({} KB por edicao) | desfazer {back:?} | painel {n} itens {tl:?}",
            size / 1024, size / 1024 / lines as u64);
    }
    #[test]
    fn edits_keep_only_the_difference() {
        let root = project("diff");
        let mut s = ops::load_scene(&root, "main").unwrap();
        let objs: Vec<Value> = (0..1500).map(|i| json!({"id": format!("obj_{i:04}"), "position": [i, 1, 2], "tags": ["um_texto_comprido_para_pesar"]})).collect();
        ops::upsert(&mut s, &objs).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let start = json!(s);
        let before = s.clone();
        let removed = ops::remove(&mut s, &["obj_0003".into()]).unwrap();
        let (created, changed) = ops::upsert(&mut s, &[json!({"id": "obj_0007", "position": [9, 9, 9], "tags": null}), json!({"id": "novo"})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        let after = json!(s);
        let seq = record(&root, "mcp", None, scene_change("main", Some(before), &s, &created, &changed, &removed).unwrap()).unwrap();
        let size = std::fs::metadata(root.join(FILE)).unwrap().len();
        assert!(size < 2_000, "uma edicao pequena grava pouco: {size} bytes");
        assert_eq!(briefs(&root)[0].json(), json!({"seq": 1, "time": briefs(&root)[0].time, "by": "mcp", "kind": "scene", "scene": "main",
            "created": ["novo"], "changed": ["obj_0007"], "removed": ["obj_0003"]}));
        let back = undo(&root, seq, "editor").unwrap();
        assert_eq!(json!(ops::load_scene(&root, "main").unwrap()), start, "desfazer volta exatamente, ordem inclusive");
        undo(&root, back.seq, "editor").unwrap();
        assert_eq!(json!(ops::load_scene(&root, "main").unwrap()), after, "refazer tambem");
        // Listas vazias: compara a cena inteira e ainda guarda so a diferenca.
        let before = ops::load_scene(&root, "main").unwrap();
        let mut s = before.clone();
        s.objects[10].position = [0.0, 0.0, 7.0];
        let Change::SceneEdit { redo, .. } = scene_change("main", Some(before), &s, &[], &[], &[]).unwrap() else { panic!() };
        let id = s.objects[10].id.clone();
        assert_eq!(*redo, live::Change::Scene { scene: "main".into(), upsert: vec![json!({"id": id, "position": [0.0, 0.0, 7.0]})], remove: vec![], settings: None, order: None, place: Default::default() });
    }
    #[test]
    fn old_lines_with_whole_scenes_still_work() {
        let root = project("old");
        let before = ops::load_scene(&root, "main").unwrap();
        let mut s = before.clone();
        ops::upsert(&mut s, &[json!({"id": "antigo"})]).unwrap();
        ops::save_scene(&root, "main", &s).unwrap();
        // Formato de antes do 16/12: a cena inteira antes e depois.
        let seq = record(&root, "mcp", None, Change::Scene { scene: "main".into(), before: Some(Box::new(before)), after: Some(Box::new(s)),
            created: vec!["antigo".into()], changed: vec![], removed: vec![] }).unwrap();
        assert!(matches!(&briefs(&root)[0].what, What::Scene { new: false, deleted: false, .. }));
        undo(&root, seq, "editor").unwrap();
        assert!(!has(&root, "antigo"));
    }
    #[test]
    fn keeps_only_recent() {
        let root = project("trim");
        for i in 0..KEEP * 2 + 5 { record(&root, "cli", None, script_change("scripts/a.rhai", None, &i.to_string()).unwrap()).unwrap(); }
        let l = list(&root);
        assert!(l.len() <= KEEP * 2 && l.len() >= KEEP, "{}", l.len());
        assert_eq!(l.last().unwrap().seq as usize, KEEP * 2 + 5, "a numeracao continua depois de enxugar");
    }
}
