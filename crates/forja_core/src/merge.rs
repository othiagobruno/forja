//! Junta duas mudancas feitas ao mesmo tempo na mesma cena: a da pessoa e a da IA.
use crate::Scene;
use serde_json::{Map, Value};

/// `base` e a cena de onde as duas partiram. Campo mudado so por um lado fica com a mudanca dele;
/// mudado pelos dois, vale `mine`. Um objeto removido so continua se o outro lado mexeu nele.
pub fn scenes(base: &Scene, mine: &Scene, theirs: &Scene) -> Scene { try_scenes(base, mine, theirs).unwrap_or_else(|| mine.clone()) }

/// Como `scenes`, mas devolve None quando a mistura nao forma uma cena valida (o editor guarda uma copia
/// da versao da pessoa e fica com a do disco, em vez de gravar a da pessoa por cima).
pub fn try_scenes(base: &Scene, mine: &Scene, theirs: &Scene) -> Option<Scene> {
    let obj = |s: &Scene| -> Map<String, Value> { s.objects.iter().map(|o| (o.id.clone(), serde_json::to_value(o).unwrap())).collect() };
    let set = |s: &Scene| serde_json::to_value(&s.settings).unwrap();
    let settings = value(&set(base), &set(mine), &set(theirs));
    let objects = value(&obj(base).into(), &obj(mine).into(), &obj(theirs).into());
    // Os dois lados sao validos, mas a mistura pode nao ser; ai vale a da pessoa.
    let list: Vec<Value> = objects.as_object().unwrap().values().cloned().collect();
    serde_json::from_value(serde_json::json!({"settings": settings, "objects": list})).ok()
}

fn value(base: &Value, mine: &Value, theirs: &Value) -> Value {
    if mine == base { return theirs.clone(); }
    if theirs == base || mine == theirs { return mine.clone(); }
    let (Some(b), Some(m), Some(t)) = (base.as_object(), mine.as_object(), theirs.as_object()) else { return mine.clone() };
    let mut out = Map::new();
    for k in m.keys().chain(t.keys().filter(|k| !m.contains_key(*k))) {
        let v = match (b.get(k), m.get(k), t.get(k)) {
            (Some(b), Some(m), Some(t)) => Some(value(b, m, t)),
            (None, Some(m), Some(t)) => Some(value(&Value::Null, m, t)),
            // Removido de um lado: sai, a menos que o outro tenha mudado.
            (Some(b), Some(x), None) | (Some(b), None, Some(x)) => (x != b).then(|| x.clone()),
            (None, x, y) => x.or(y).cloned(),
            (Some(_), None, None) => None,
        };
        if let Some(v) = v { out.insert(k.clone(), v); }
    }
    out.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ops;
    use serde_json::json;

    fn scene(v: Value) -> Scene { let mut s = Scene { settings: Default::default(), objects: vec![] }; ops::upsert(&mut s, v.as_array().unwrap()).unwrap(); s }
    fn ids(s: &Scene) -> Vec<&str> { s.objects.iter().map(|o| o.id.as_str()).collect() }

    #[test]
    fn both_sides_survive() {
        let base = scene(json!([{"id": "a"}, {"id": "b"}, {"id": "c"}, {"id": "d"}]));
        let mut mine = base.clone();
        mine.objects[0].position = [5.0, 0.0, 0.0];
        mine.objects[3].position = [9.0, 0.0, 0.0];
        mine.objects.remove(1);
        let mut theirs = base.clone();
        theirs.objects[0].rotation = [0.0, 90.0, 0.0];
        theirs.objects[0].position = [7.0, 0.0, 0.0];
        theirs.objects.remove(3);
        theirs.objects.remove(2);
        theirs.objects.extend(scene(json!([{"id": "torre"}])).objects);
        let r = scenes(&base, &mine, &theirs);
        assert_eq!(ids(&r), ["a", "d", "torre"], "b saiu por mim, c pela IA, d ficou porque eu mexi");
        assert_eq!((r.objects[0].position, r.objects[0].rotation), ([5.0, 0.0, 0.0], [0.0, 90.0, 0.0]));
    }
    #[test]
    fn one_side_only() {
        let base = scene(json!([{"id": "a"}]));
        let other = scene(json!([{"id": "a", "position": [1, 2, 3]}, {"id": "b"}]));
        assert_eq!(ids(&scenes(&base, &base, &other)), ["a", "b"]);
        assert_eq!(scenes(&base, &other, &base).objects[0].position, [1.0, 2.0, 3.0]);
    }
}
