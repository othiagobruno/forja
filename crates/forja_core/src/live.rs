//! Tempo real: toda mudanca (editor, IA pelo MCP, arquivo no disco, celular) vira um [`Patch`] e
//! passa pelo [`Hub`]. Quem mostra o jogo (editor, jogo rodando, player no celular) assina o hub e
//! aplica so o que mudou, sem reiniciar. Ver docs/TEMPO_REAL.md.
//!
//! Formato (uma linha JSON por patch, igual na memoria e na rede):
//! ```json
//! {"seq":7,"at":1765900000000,"by":"mcp","kind":"scene","scene":"main",
//!  "upsert":[{"id":"moeda","position":[0,2,0],"components":{"light":null}}],"remove":["inimigo"]}
//! ```
//! - `upsert` e JSON Merge Patch por objeto (o mesmo do MCP `scene_edit`): campo ausente = nao
//!   mudou; `null` = campo removido, volta ao padrao; objeto com id novo = criado.
//! - `remove` leva os ids pedidos. Os filhos vao junto (como em [`ops::remove`]).
//! - `order` so vem quando a ordem dos objetos que ja existiam mudou: a lista completa de ids.
//! - `place` so vem quando um objeto novo nao entra no fim: id -> posicao na lista (0 = primeiro).
//!   Desfazer um "apagar" no meio de 10 mil objetos manda 1 posicao, nao 10 mil ids.
pub mod net;

use crate::{ops, Scene};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

/// What changed.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    /// Objects or settings of a scene.
    Scene {
        /// Scene name, without folder or extension
        scene: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        upsert: Vec<Value>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        remove: Vec<String>,
        /// Merge Patch of the scene settings (gravity, sky, ambient light...)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        settings: Option<Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        order: Option<Vec<String>>,
        /// Position (0 = first) of new objects that don't go at the end.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        place: BTreeMap<String, usize>,
    },
    /// New or changed script, with the whole text (scripts are small).
    Script { path: String, source: String },
    /// Image, sound or model changed on disk: whoever uses it reloads (the phone downloads it again).
    Asset { path: String },
    /// File deleted or moved to the trash.
    Removed { path: String },
    /// Merge Patch of forja.json.
    Project { patch: Value },
    /// Content of a project file, in base64, for those who don't read the editor's disk (the phone).
    /// The network server swaps `Asset` for this for clients that ask for files.
    File { path: String, data: String },
    /// Device connected to the hub over the network: state is connected, reconnecting or gone (status bar).
    Peer { name: String, device: String, state: String },
    /// Message from the game on another device to the editor Console: level is info, warn or error.
    Log { level: String, text: String },
}

/// A change with a sequence number, time and author.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct Patch {
    /// Goes up by 1 with each hub patch. The phone uses it to know if it missed one.
    pub seq: u64,
    /// Milliseconds since 1970, to measure latency.
    pub at: u64,
    /// Who changed it: "editor", "mcp", "disco", "celular"... Subscribers ignore their own echo.
    pub by: String,
    #[serde(flatten)]
    pub change: Change,
}

impl Patch {
    /// Uma linha de JSON, sem quebra no meio: o formato da rede.
    pub fn to_line(&self) -> String { serde_json::to_string(self).unwrap() }
    pub fn from_line(s: &str) -> Result<Self, String> { serde_json::from_str(s.trim()).map_err(|e| format!("patch is not valid: {e}")) }
    /// Ids de objetos que este patch toca (criados, alterados ou removidos).
    pub fn objects(&self) -> Vec<&str> {
        match &self.change {
            Change::Scene { upsert, remove, .. } => upsert.iter().filter_map(|o| o["id"].as_str()).chain(remove.iter().map(String::as_str)).collect(),
            _ => vec![],
        }
    }
}

impl Change {
    /// O patch de cena que leva `before` a `after`. `None` quando nada mudou.
    pub fn scene_diff(scene: &str, before: &Scene, after: &Scene) -> Option<Change> { Self::diff_of(scene, before, after, None) }

    /// Como [`Change::scene_diff`], mas so compara os objetos `ids` (os que a operacao tocou), as
    /// configuracoes e a ordem. Numa cena de 10 mil objetos, mudar 1 nao serializa os outros.
    /// Quem chama garante que os outros objetos nao mudaram.
    pub fn scene_diff_of(scene: &str, before: &Scene, after: &Scene, ids: &[String]) -> Option<Change> {
        Self::diff_of(scene, before, after, Some(&ids.iter().map(String::as_str).collect()))
    }

    fn diff_of(scene: &str, before: &Scene, after: &Scene, only: Option<&HashSet<&str>>) -> Option<Change> {
        let look = |id: &str| only.is_none_or(|o| o.contains(id));
        let old: HashMap<&str, &crate::GameObject> = before.objects.iter().filter(|o| look(&o.id)).map(|o| (o.id.as_str(), o)).collect();
        let mut upsert = vec![];
        for o in after.objects.iter().filter(|o| look(&o.id)) {
            match old.get(o.id.as_str()) {
                None => upsert.push(serde_json::to_value(o).unwrap()),
                // So quem mudou vira JSON: comparar os objetos direto e muito mais barato.
                Some(was) if *was == o => {}
                Some(was) => if let Some(Value::Object(mut d)) = diff(&serde_json::to_value(was).unwrap(), &serde_json::to_value(o).unwrap()) {
                    d.insert("id".into(), Value::String(o.id.clone()));
                    upsert.push(Value::Object(d));
                },
            }
        }
        let new_ids: Vec<&str> = after.objects.iter().map(|o| o.id.as_str()).collect();
        let new_set: HashSet<&str> = new_ids.iter().copied().collect();
        let old_ids: Vec<&str> = before.objects.iter().map(|o| o.id.as_str()).collect();
        let old_set: HashSet<&str> = old_ids.iter().copied().collect();
        let remove: Vec<String> = old_ids.iter().filter(|id| look(id) && !new_set.contains(*id)).map(|id| id.to_string()).collect();
        let settings = diff(&serde_json::to_value(&before.settings).unwrap(), &serde_json::to_value(&after.settings).unwrap());
        // Os que ja existiam mudaram de ordem: lista inteira. Senao, os novos entram no fim (como no
        // upsert), e so os que nao ficam no fim levam a posicao.
        let kept_old = old_ids.iter().copied().filter(|id| new_set.contains(id));
        let kept_new = new_ids.iter().copied().filter(|id| old_set.contains(id));
        let order = (!kept_new.eq(kept_old)).then(|| new_ids.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let mut place = BTreeMap::new();
        if order.is_none() && new_ids.iter().position(|id| !old_set.contains(id)).is_some_and(|first| new_ids[first..].iter().any(|id| old_set.contains(id))) {
            place = new_ids.iter().enumerate().filter(|(_, id)| !old_set.contains(*id)).map(|(i, id)| (id.to_string(), i)).collect();
        }
        if upsert.is_empty() && remove.is_empty() && settings.is_none() && order.is_none() && place.is_empty() { return None; }
        Some(Change::Scene { scene: scene.into(), upsert, remove, settings, order, place })
    }

    /// Aplica um patch de cena. Tudo ou nada, como no MCP. Outros tipos nao mexem na cena.
    pub fn apply(&self, s: &mut Scene) -> ops::Res<()> {
        let Change::Scene { upsert, remove, settings, order, place, .. } = self else { return Ok(()) };
        let mut w = s.clone();
        let gone: Vec<String> = if remove.is_empty() { vec![] } else {
            let all: HashSet<&str> = w.objects.iter().map(|o| o.id.as_str()).collect();
            remove.iter().filter(|id| all.contains(id.as_str())).cloned().collect()
        };
        if !gone.is_empty() { ops::remove(&mut w, &gone)?; }
        ops::upsert(&mut w, upsert)?;
        if let Some(p) = settings {
            let mut v = serde_json::to_value(&w.settings).unwrap();
            ops::merge(&mut v, p);
            w.settings = serde_json::from_value(v).map_err(|e| format!("settings: {e}"))?;
        }
        if let Some(ids) = order {
            let at: HashMap<&str, usize> = ids.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect();
            w.objects.sort_by_key(|o| at.get(o.id.as_str()).copied().unwrap_or(usize::MAX));
        }
        if !place.is_empty() {
            // Tira os novos e devolve cada um na posicao, da menor para a maior.
            let mut moved: Vec<(usize, crate::GameObject)> = vec![];
            w.objects.retain(|o| match place.get(&o.id) { Some(i) => { moved.push((*i, o.clone())); false } None => true });
            moved.sort_by_key(|m| m.0);
            for (i, o) in moved { let i = i.min(w.objects.len()); w.objects.insert(i, o); }
        }
        *s = w;
        Ok(())
    }
}

/// Merge Patch que leva `a` a `b`. `None` quando sao iguais.
pub fn diff(a: &Value, b: &Value) -> Option<Value> {
    if a == b { return None; }
    let (Value::Object(a), Value::Object(b)) = (a, b) else { return Some(b.clone()) };
    let mut out = Map::new();
    for (k, vb) in b {
        match a.get(k) {
            // Um null de verdade dentro de um objeto nao cabe no Merge Patch; o modelo da Forja
            // nao grava null (Option e pulado), entao aqui ele so aparece como remocao.
            Some(va) => if let Some(d) = diff(va, vb) { out.insert(k.clone(), d); },
            None => { out.insert(k.clone(), vb.clone()); }
        }
    }
    for k in a.keys() { if !b.contains_key(k) { out.insert(k.clone(), Value::Null); } }
    Some(Value::Object(out))
}

/// Ponto unico por onde as mudancas passam dentro de um processo. Thread-safe e sem travar quem
/// publica: cada assinante tem a sua fila.
#[derive(Default)]
pub struct Hub { inner: Mutex<Inner> }
#[derive(Default)]
struct Inner { seq: u64, next: u64, subs: Vec<(u64, String, mpsc::Sender<Arc<Patch>>)> }

impl Hub {
    /// O hub do processo. Editor, jogo rodando e servidor de rede usam este.
    pub fn global() -> &'static Hub { static H: OnceLock<Hub> = OnceLock::new(); H.get_or_init(Hub::default) }

    /// Publica uma mudanca e devolve o patch numerado. Assinantes com o mesmo nome de `by` nao
    /// recebem o proprio eco.
    pub fn publish(&self, by: &str, change: Change) -> Arc<Patch> {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.seq += 1;
        let p = Arc::new(Patch { seq: g.seq, at: crate::history::now_ms(), by: by.into(), change });
        g.subs.retain(|(_, name, tx)| name == by || tx.send(p.clone()).is_ok());
        p
    }

    /// Repassa um patch que veio de fora (rede, outro processo) mantendo autor e hora; ganha um
    /// numero novo deste hub.
    pub fn forward(&self, p: Patch) -> Arc<Patch> {
        let at = p.at;
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.seq += 1;
        let p = Arc::new(Patch { seq: g.seq, at, ..p });
        g.subs.retain(|(_, name, tx)| *name == p.by || tx.send(p.clone()).is_ok());
        p
    }

    /// Assina com um nome ("editor", "jogo", "rede"...). Patches publicados com `by` igual a esse
    /// nome nao chegam. Leia com `try_recv` a cada quadro; a fila some quando o Receiver cai.
    pub fn subscribe(&self, name: &str) -> mpsc::Receiver<Arc<Patch>> { self.subscribe_id(name).1 }

    /// Como `subscribe`, com um numero para `unsubscribe` (quem sai antes do proximo patch, como uma
    /// conexao de rede que caiu, nao deixa a assinatura e a thread esperando).
    pub fn subscribe_id(&self, name: &str) -> (u64, mpsc::Receiver<Arc<Patch>>) {
        let (tx, rx) = mpsc::channel();
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.next += 1;
        let id = g.next;
        g.subs.push((id, name.into(), tx));
        (id, rx)
    }

    /// Tira a assinatura: o Receiver dela para de esperar (recv devolve erro).
    pub fn unsubscribe(&self, id: u64) { self.inner.lock().unwrap_or_else(|e| e.into_inner()).subs.retain(|(i, _, _)| *i != id); }

    /// Quantas assinaturas o hub tem agora.
    pub fn subscribers(&self) -> usize { self.inner.lock().unwrap_or_else(|e| e.into_inner()).subs.len() }

    /// Ultimo numero publicado.
    pub fn seq(&self) -> u64 { self.inner.lock().unwrap_or_else(|e| e.into_inner()).seq }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn scene(objs: Value) -> Scene { serde_json::from_value(json!({"objects": objs})).unwrap() }

    #[test]
    fn diff_has_only_what_changed_and_null_for_removed() {
        let a = scene(json!([{"id":"moeda","position":[0,1,0],"components":{"mesh":{"shape":"sphere"},"light":{"kind":"point","intensity":100}}},{"id":"chao"}]));
        let b = scene(json!([{"id":"moeda","position":[0,2,0],"components":{"mesh":{"shape":"sphere"}}},{"id":"chao"}]));
        let Some(Change::Scene { upsert, remove, settings, order, .. }) = Change::scene_diff("main", &a, &b) else { panic!() };
        assert_eq!(upsert, vec![json!({"position":[0.0,2.0,0.0],"components":{"light":null},"id":"moeda"})]);
        assert!(remove.is_empty() && settings.is_none() && order.is_none());
        assert_eq!(Change::scene_diff("main", &a, &a), None);
    }

    #[test]
    fn diff_then_apply_gives_the_same_scene() {
        let a = scene(json!([{"id":"a"},{"id":"b","parent":"a"},{"id":"c","tags":["x"]}]));
        let b = scene(json!([{"id":"c"},{"id":"novo","position":[1,1,1]},{"id":"a","rotation":[0,90,0]}]));
        let mut s = a.clone();
        let d = Change::scene_diff("main", &a, &b).unwrap();
        d.apply(&mut s).unwrap();
        assert_eq!(serde_json::to_value(&s).unwrap(), serde_json::to_value(&b).unwrap());
        // Mudar so a ordem tambem vira patch.
        let c = scene(json!([{"id":"c"},{"id":"a"},{"id":"b","parent":"a"}]));
        let mut s = a.clone();
        Change::scene_diff("main", &a, &c).unwrap().apply(&mut s).unwrap();
        assert_eq!(s.objects.iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["c", "a", "b"]);
    }

    #[test]
    fn diff_of_touched_objects_matches_the_full_diff() {
        let a = scene(json!([{"id":"a"},{"id":"b","parent":"a"},{"id":"c","tags":["x"]},{"id":"d"}]));
        let mut b = a.clone();
        ops::remove(&mut b, &["a".into()]).unwrap();
        ops::upsert(&mut b, &[json!({"id":"c","tags":null}), json!({"id":"e"})]).unwrap();
        let ids: Vec<String> = ["a", "b", "c", "e"].map(String::from).to_vec();
        assert_eq!(Change::scene_diff_of("main", &a, &b, &ids), Change::scene_diff("main", &a, &b));
        let back = Change::scene_diff_of("main", &b, &a, &ids).unwrap();
        back.apply(&mut b).unwrap();
        assert_eq!(serde_json::to_value(&b).unwrap(), serde_json::to_value(&a).unwrap(), "o caminho de volta refaz a ordem");
    }

    #[test]
    fn apply_is_all_or_nothing() {
        let mut s = scene(json!([{"id":"a"}]));
        let bad = Change::Scene { scene: "main".into(), upsert: vec![json!({"id":"a","position":"longe"})], remove: vec![], settings: None, order: None, place: Default::default() };
        assert!(bad.apply(&mut s).is_err());
        assert_eq!(s.objects[0].position, [0.0; 3]);
    }

    #[test]
    fn line_format_round_trips() {
        let p = Patch { seq: 3, at: 10, by: "mcp".into(), change: Change::Scene { scene: "main".into(), upsert: vec![json!({"id":"a"})], remove: vec!["b".into()], settings: None, order: None, place: Default::default() } };
        let l = p.to_line();
        assert!(!l.contains('\n'));
        assert_eq!(l, r#"{"seq":3,"at":10,"by":"mcp","kind":"scene","scene":"main","upsert":[{"id":"a"}],"remove":["b"]}"#);
        assert_eq!(Patch::from_line(&l).unwrap(), p);
        assert_eq!(p.objects(), ["a", "b"]);
        let s = Patch { seq: 1, at: 1, by: "disco".into(), change: Change::Script { path: "scripts/a.rhai".into(), source: "fn on_start() {}\n".into() } };
        assert_eq!(Patch::from_line(&s.to_line()).unwrap(), s);
    }

    #[test]
    fn hub_delivers_in_order_without_echo() {
        let h = Hub::default();
        let jogo = h.subscribe("jogo");
        let editor = h.subscribe("editor");
        let gone = h.subscribe("x");
        drop(gone);
        h.publish("editor", Change::Asset { path: "images/a.png".into() });
        h.publish("mcp", Change::Removed { path: "sounds/b.ogg".into() });
        let got: Vec<u64> = jogo.try_iter().map(|p| p.seq).collect();
        assert_eq!(got, [1, 2]);
        let got: Vec<String> = editor.try_iter().map(|p| p.by.clone()).collect();
        assert_eq!(got, ["mcp"]);
        assert_eq!(h.inner.lock().unwrap().subs.len(), 2);
        let f = h.forward(Patch { seq: 99, at: 5, by: "celular".into(), change: Change::Asset { path: "a".into() } });
        assert_eq!((f.seq, f.at), (3, 5));
    }

    #[test]
    fn hub_is_shared_across_threads() {
        let rx = Hub::global().subscribe("teste_threads");
        let start = Hub::global().seq();
        let t: Vec<_> = (0..4).map(|_| std::thread::spawn(|| for _ in 0..50 { Hub::global().publish("outro", Change::Asset { path: "x".into() }); })).collect();
        for t in t { t.join().unwrap(); }
        let seqs: Vec<u64> = rx.try_iter().filter(|p| p.by == "outro").map(|p| p.seq).collect();
        assert!(seqs.len() >= 200 && seqs.windows(2).all(|w| w[0] < w[1]), "{start} {}", seqs.len());
    }
}
