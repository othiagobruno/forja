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
//! - `order` so vem quando a ordem dos objetos mudou: a lista completa de ids, na ordem nova.
pub mod net;

use crate::{ops, Scene};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

/// O que mudou.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Change {
    /// Objetos ou configuracoes de uma cena.
    Scene {
        /// Nome da cena, sem pasta nem extensao
        scene: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        upsert: Vec<Value>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        remove: Vec<String>,
        /// Merge Patch das configuracoes da cena (gravidade, ceu, luz ambiente...)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        settings: Option<Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        order: Option<Vec<String>>,
    },
    /// Script novo ou alterado, com o texto inteiro (scripts sao pequenos).
    Script { path: String, source: String },
    /// Imagem, som ou modelo mudou no disco: quem usa recarrega (o celular baixa de novo).
    Asset { path: String },
    /// Arquivo apagado ou movido para a lixeira.
    Removed { path: String },
    /// Merge Patch do forja.json.
    Project { patch: Value },
}

/// Uma mudanca com numero de ordem, hora e autor.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
pub struct Patch {
    /// Sobe 1 a cada patch do hub. O celular usa para saber se perdeu algum.
    pub seq: u64,
    /// Milissegundos desde 1970, para medir latencia.
    pub at: u64,
    /// Quem mudou: "editor", "mcp", "disco", "celular"... Quem assina ignora o proprio eco.
    pub by: String,
    #[serde(flatten)]
    pub change: Change,
}

impl Patch {
    /// Uma linha de JSON, sem quebra no meio: o formato da rede.
    pub fn to_line(&self) -> String { serde_json::to_string(self).unwrap() }
    pub fn from_line(s: &str) -> Result<Self, String> { serde_json::from_str(s.trim()).map_err(|e| format!("patch invalido: {e}")) }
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
    pub fn scene_diff(scene: &str, before: &Scene, after: &Scene) -> Option<Change> {
        let old: Vec<(&str, Value)> = before.objects.iter().map(|o| (o.id.as_str(), serde_json::to_value(o).unwrap())).collect();
        let new_ids: Vec<&str> = after.objects.iter().map(|o| o.id.as_str()).collect();
        let mut upsert = vec![];
        for o in &after.objects {
            let v = serde_json::to_value(o).unwrap();
            match old.iter().find(|(id, _)| *id == o.id) {
                None => upsert.push(v),
                Some((_, was)) => if let Some(Value::Object(mut d)) = diff(was, &v) {
                    d.insert("id".into(), Value::String(o.id.clone()));
                    upsert.push(Value::Object(d));
                },
            }
        }
        let remove: Vec<String> = old.iter().filter(|(id, _)| !new_ids.contains(id)).map(|(id, _)| id.to_string()).collect();
        let settings = diff(&serde_json::to_value(&before.settings).unwrap(), &serde_json::to_value(&after.settings).unwrap());
        // A ordem so importa entre os que ja existiam; os novos entram no fim, como no upsert.
        let kept: Vec<&str> = old.iter().map(|(id, _)| *id).filter(|id| new_ids.contains(id)).collect();
        let order = (new_ids.iter().filter(|id| kept.contains(id)).copied().collect::<Vec<_>>() != kept
            || new_ids.iter().position(|id| !kept.contains(id)).is_some_and(|first_new| new_ids[first_new..].iter().any(|id| kept.contains(id))))
            .then(|| new_ids.iter().map(|s| s.to_string()).collect());
        if upsert.is_empty() && remove.is_empty() && settings.is_none() && order.is_none() { return None; }
        Some(Change::Scene { scene: scene.into(), upsert, remove, settings, order })
    }

    /// Aplica um patch de cena. Tudo ou nada, como no MCP. Outros tipos nao mexem na cena.
    pub fn apply(&self, s: &mut Scene) -> ops::Res<()> {
        let Change::Scene { upsert, remove, settings, order, .. } = self else { return Ok(()) };
        let mut w = s.clone();
        let gone: Vec<String> = remove.iter().filter(|id| w.objects.iter().any(|o| &o.id == *id)).cloned().collect();
        if !gone.is_empty() { ops::remove(&mut w, &gone)?; }
        ops::upsert(&mut w, upsert)?;
        if let Some(p) = settings {
            let mut v = serde_json::to_value(&w.settings).unwrap();
            ops::merge(&mut v, p);
            w.settings = serde_json::from_value(v).map_err(|e| format!("settings: {e}"))?;
        }
        if let Some(ids) = order {
            w.objects.sort_by_key(|o| ids.iter().position(|i| *i == o.id).unwrap_or(usize::MAX));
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
    fn apply_is_all_or_nothing() {
        let mut s = scene(json!([{"id":"a"}]));
        let bad = Change::Scene { scene: "main".into(), upsert: vec![json!({"id":"a","position":"longe"})], remove: vec![], settings: None, order: None };
        assert!(bad.apply(&mut s).is_err());
        assert_eq!(s.objects[0].position, [0.0; 3]);
    }

    #[test]
    fn line_format_round_trips() {
        let p = Patch { seq: 3, at: 10, by: "mcp".into(), change: Change::Scene { scene: "main".into(), upsert: vec![json!({"id":"a"})], remove: vec!["b".into()], settings: None, order: None } };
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
