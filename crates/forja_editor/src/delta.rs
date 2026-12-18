//! Passo de desfazer que guarda so o que mudou na cena (docs/LIGHTWEIGHT.md, projetos grandes).
//!
//! Antes cada passo era uma copia da cena inteira: 100 passos numa cena de 10 mil objetos ocupavam
//! 1,3 GB. Agora o passo guarda os objetos que mudaram ou sumiram, os ids dos que foram criados e,
//! so quando a hierarquia foi reordenada, a ordem dos ids.
use forja_core::{GameObject, Scene, SceneSettings};
use std::collections::{HashMap, HashSet};

/// Como voltar de uma cena `b` (a de agora) para a cena `a` (a de antes).
pub enum Delta {
    Parts {
        /// Objetos de `a` que mudaram ou sumiram em `b`: lugar em `a`, objeto e se o id existe em `b`.
        old: Vec<(usize, GameObject, bool)>,
        /// Ids que so existem em `b`.
        new: Vec<String>,
        /// Ordem dos ids de `a`, so quando os ids que ficaram mudaram de ordem.
        order: Option<Vec<String>>,
        settings: Option<SceneSettings>,
    },
    /// Cena com id repetido: os ids nao bastam para achar cada objeto, entao guarda tudo.
    Whole(Scene),
}

/// O que muda de uma cena para outra, por id.
#[derive(Default)]
pub struct Diff { pub add: Vec<String>, pub change: Vec<String>, pub remove: Vec<String> }

impl Diff {
    pub fn text(&self, create: &str) -> String {
        let names = |v: &[String]| if v.len() > 4 { format!("{} e mais {}", v[..4].join(", "), v.len() - 4) } else { v.join(", ") };
        let p: Vec<String> = [(create, &self.add), ("mudou", &self.change), ("removeu", &self.remove)].into_iter().filter(|(_, v)| !v.is_empty()).map(|(w, v)| format!("{w} {}", names(v))).collect();
        if p.is_empty() { "configurações".into() } else { p.join("; ") }
    }
}

fn ids(s: &Scene) -> Option<HashMap<&str, usize>> {
    let m: HashMap<&str, usize> = s.objects.iter().enumerate().map(|(i, o)| (o.id.as_str(), i)).collect();
    (m.len() == s.objects.len()).then_some(m)
}

impl Delta {
    /// O passo que leva `b` de volta para `a`. `None` quando as duas sao iguais.
    pub fn new(a: &Scene, b: &Scene) -> Option<Delta> {
        let (Some(ia), Some(ib)) = (ids(a), ids(b)) else { return Some(Delta::Whole(a.clone())) };
        let old: Vec<_> = a.objects.iter().enumerate().filter_map(|(i, o)| match ib.get(o.id.as_str()) {
            Some(&j) if b.objects[j] == *o => None,
            j => Some((i, o.clone(), j.is_some())),
        }).collect();
        let new: Vec<String> = b.objects.iter().filter(|o| !ia.contains_key(o.id.as_str())).map(|o| o.id.clone()).collect();
        let settings = (a.settings != b.settings).then(|| a.settings.clone());
        // Os ids que existem nas duas na mesma ordem: tirar os novos e reinserir os que sumiram, cada um
        // no seu lugar de `a`, ja refaz `a`. Se a ordem mudou, guarda a ordem.
        let order = (!same_order(a, b, &ia, &ib)).then(|| a.objects.iter().map(|o| o.id.clone()).collect());
        if old.is_empty() && new.is_empty() && settings.is_none() && order.is_none() { return None; }
        Some(Delta::Parts { old, new, order, settings })
    }

    /// Volta `s` para a cena de antes e devolve o passo contrario (para refazer).
    pub fn apply(self, s: &mut Scene) -> Delta {
        let (old, new, order, settings) = match self {
            Delta::Whole(a) => return Delta::Whole(std::mem::replace(s, a)),
            Delta::Parts { old, new, order, settings } => (old, new, order, settings),
        };
        let back_order = order.as_ref().map(|_| s.objects.iter().map(|o| o.id.clone()).collect());
        let gone: HashSet<String> = new.into_iter().collect();
        let mut changed: HashMap<String, GameObject> = HashMap::new();
        let mut back_new = vec![];
        let mut added = vec![];
        for (i, o, in_b) in old {
            if in_b { changed.insert(o.id.clone(), o); } else { back_new.push(o.id.clone()); added.push((i, o)); }
        }
        let mut back_old = vec![];
        let mut out = Vec::with_capacity(s.objects.len() + added.len());
        for (j, o) in std::mem::take(&mut s.objects).into_iter().enumerate() {
            if gone.contains(&o.id) { back_old.push((j, o, false)); continue; }
            match changed.remove(&o.id) {
                Some(x) => { out.push(x); back_old.push((j, o, true)); }
                None => out.push(o),
            }
        }
        for (i, o) in added { out.insert(i.min(out.len()), o); }
        if let Some(order) = order {
            let at: HashMap<&str, usize> = order.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect();
            out.sort_by_key(|o| at.get(o.id.as_str()).copied().unwrap_or(usize::MAX));
        }
        s.objects = out;
        let back_settings = settings.map(|x| std::mem::replace(&mut s.settings, x));
        Delta::Parts { old: back_old, new: back_new, order: back_order, settings: back_settings }
    }

    /// O que `apply` vai mudar na cena de agora `b`.
    pub fn diff(&self, b: &Scene) -> Diff {
        match self {
            Delta::Parts { old, new, .. } => {
                let (mut d, of) = (Diff { remove: new.clone(), ..default() }, |v: bool| old.iter().filter(move |o| o.2 == v).map(|o| o.1.id.clone()));
                d.add = of(false).collect();
                d.change = of(true).collect();
                d
            }
            Delta::Whole(a) => {
                let (ia, ib): (HashSet<&str>, HashSet<&str>) = (a.objects.iter().map(|o| o.id.as_str()).collect(), b.objects.iter().map(|o| o.id.as_str()).collect());
                Diff { add: ia.difference(&ib).map(|s| s.to_string()).collect(), remove: ib.difference(&ia).map(|s| s.to_string()).collect(), change: vec![] }
            }
        }
    }

    /// O que mudou de `a` para `b` (o contrario de `diff`), para avisar o que chegou de fora.
    pub fn forward(&self, b: &Scene) -> Diff {
        let d = self.diff(b);
        Diff { add: d.remove, change: d.change, remove: d.add }
    }

    /// Nome de agora e o que volta, quando a unica troca foi um renomear: mesmo lugar e mesmo conteudo.
    pub fn renamed(&self, b: &Scene) -> Option<(String, String)> {
        let Delta::Parts { old, new, .. } = self else { return None };
        let ([(i, x, false)], [now]) = (&old[..], &new[..]) else { return None };
        let y = b.objects.get(*i).filter(|y| &y.id == now)?;
        (y.components == x.components && y.position == x.position).then(|| (now.clone(), x.id.clone()))
    }

    /// Ids que mudam, nascem ou somem ao aplicar: a tela so precisa refazer esses.
    #[allow(dead_code)]
    pub fn touched(&self) -> Option<Vec<&str>> {
        let Delta::Parts { old, new, .. } = self else { return None };
        Some(old.iter().map(|o| o.1.id.as_str()).chain(new.iter().map(|s| s.as_str())).collect())
    }
}

fn default<T: Default>() -> T { T::default() }

fn same_order(a: &Scene, b: &Scene, ia: &HashMap<&str, usize>, ib: &HashMap<&str, usize>) -> bool {
    let mut x = a.objects.iter().map(|o| o.id.as_str()).filter(|id| ib.contains_key(id));
    let mut y = b.objects.iter().map(|o| o.id.as_str()).filter(|id| ia.contains_key(id));
    loop {
        match (x.next(), y.next()) { (None, None) => return true, (p, q) if p == q => continue, _ => return false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(ids: &[(&str, f32)]) -> Scene {
        serde_json::from_value(serde_json::json!({"objects": ids.iter().map(|(id, x)| serde_json::json!({"id": id, "position": [x, 0.0, 0.0]})).collect::<Vec<_>>()})).unwrap()
    }
    fn text(s: &Scene) -> String { serde_json::to_string(s).unwrap() }
    /// Desfazer de b volta para a, e refazer de a volta para b, para cada par.
    fn round(a: &Scene, b: &Scene) {
        let d = Delta::new(a, b).expect("cenas diferentes");
        let mut s = b.clone();
        let back = d.apply(&mut s);
        assert_eq!(text(&s), text(a), "desfazer");
        back.apply(&mut s);
        assert_eq!(text(&s), text(b), "refazer");
    }

    #[test]
    fn volta_e_refaz_cada_tipo_de_mudanca() {
        let a = scene(&[("a", 0.0), ("b", 0.0), ("c", 0.0), ("d", 0.0)]);
        round(&a, &scene(&[("a", 0.0), ("b", 5.0), ("c", 0.0), ("d", 0.0)]));
        round(&a, &scene(&[("a", 0.0), ("c", 0.0), ("d", 0.0)]));
        round(&a, &scene(&[("x", 1.0), ("a", 0.0), ("b", 0.0), ("y", 1.0), ("c", 0.0), ("d", 0.0), ("z", 1.0)]));
        round(&a, &scene(&[("d", 0.0), ("b", 0.0), ("a", 0.0), ("c", 0.0)]));
        round(&a, &scene(&[("a", 0.0), ("novo", 0.0), ("c", 3.0)]));
        round(&a, &scene(&[]));
        round(&scene(&[]), &a);
        let mut s = a.clone();
        s.settings.bloom = true;
        round(&a, &s);
        assert!(Delta::new(&a, &a.clone()).is_none(), "nada mudou");
    }
    #[test]
    fn id_repetido_guarda_a_cena_toda() {
        let a = scene(&[("a", 0.0), ("a", 1.0)]);
        let b = scene(&[("a", 0.0)]);
        assert!(matches!(Delta::new(&a, &b), Some(Delta::Whole(_))));
        round(&a, &b);
        round(&b, &a);
    }
    #[test]
    fn passo_guarda_so_o_que_mudou() {
        let a: Scene = serde_json::from_value(serde_json::json!({"objects": (0..1000).map(|i| serde_json::json!({"id": format!("o{i}")})).collect::<Vec<_>>()})).unwrap();
        let mut b = a.clone();
        b.objects[500].position[0] = 9.0;
        let Some(Delta::Parts { old, new, order, settings }) = Delta::new(&a, &b) else { panic!() };
        assert_eq!((old.len(), new.len(), order.is_none(), settings.is_none()), (1, 0, true, true));
        let d = Delta::new(&a, &b).unwrap();
        assert_eq!(d.diff(&b).change, vec!["o500".to_string()]);
    }
    #[test]
    fn renomear_e_reconhecido() {
        let a = scene(&[("a", 0.0), ("chao", 0.0), ("c", 0.0)]);
        let b = scene(&[("a", 0.0), ("piso", 0.0), ("c", 0.0)]);
        assert_eq!(Delta::new(&a, &b).unwrap().renamed(&b), Some(("piso".into(), "chao".into())));
    }
}
