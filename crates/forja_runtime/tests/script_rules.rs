//! The rules of the script language: lists, maps, constants, `this`, numbers, errors and their places.
//!
//! `script_rules.txt` has small programs and what they answer. The answers were written by Rhai 1.27 as it is published. Ours is
//! a copy with changes that make it faster (third_party/README.md): none of them may change what a script does.
use rhai::{Array, Caches, CallFnOptions, Dynamic, Engine, EvalAltResult, FnPtr, FuncRegistration, INT, ImmutableString, Map, Module, NativeCallContext, Scope};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

type R<T> = Result<T, Box<EvalAltResult>>;

const MODULE: &str = "const TABLE = #{a: #{b: 1, c: [1, 2]}, b: [1, #{a: 1}], d: \"t\"};\
    const LIST = [[1, 2], #{a: [3]}, 4];\
    fn give(x) { if x == 1 { global::TABLE } else { [x, global::LIST] } }\
    fn change(x) { x.a = 5; x }";

fn engine(out: &Arc<Mutex<String>>) -> Engine {
    let mut e = Engine::new();
    e.set_max_operations(2_000_000).set_max_string_size(65_536).set_max_array_size(10_000).set_max_map_size(10_000).set_max_call_levels(64).set_max_expr_depths(64, 32);
    let o = out.clone();
    e.on_print(move |s| { let mut o = o.lock().unwrap(); o.push_str(s); o.push('\n'); });
    let o = out.clone();
    e.on_debug(move |s, _, p| o.lock().unwrap().push_str(&format!("{p} {s}\n")));
    e.register_fn("place", |id: &str| -> R<Map> {
        if id.is_empty() { return Err("no object".into()); }
        Ok(Map::from([("x".into(), (id.len() as f32).into()), ("y".into(), 2.0f32.into()), ("z".into(), 3.0f32.into())]))
    });
    e.register_fn("boxed", |x: Dynamic| -> Array { vec![x.clone(), x] });
    e.register_fn("sum", |l: Array| -> INT { l.iter().filter_map(|x| x.as_int().ok()).sum() });
    e.register_fn("names", |m: Map| -> Array { m.keys().map(|k| k.clone().into()).collect() });
    e.register_fn("grow", |l: &mut Array, x: Dynamic| l.push(x));
    FuncRegistration::new("put").with_purity(false).register_into_engine(&mut e, |m: &mut Map, k: ImmutableString, x: Dynamic| { m.insert(k.as_str().into(), x); });
    e.register_fn("twice", |ctx: NativeCallContext, f: FnPtr, x: Dynamic| -> R<Dynamic> {
        let y: Dynamic = f.call_within_context(&ctx, (x,))?;
        f.call_within_context(&ctx, (y,))
    });
    let module = e.compile(MODULE).unwrap();
    let module = Module::eval_ast_as_new(Scope::new(), &module, &e).unwrap();
    e.register_static_module("lib", module.into());
    e
}

/// What a program prints, gives back and leaves in its variables. One with `start` and `update` runs like the script of an object:
/// several steps with the same `this`, and the functions found in one step are kept for the next.
fn answers(src: &str) -> String {
    let out = Arc::new(Mutex::new(String::new()));
    let e = engine(&out);
    let say = |s: String| { let mut o = out.lock().unwrap(); o.push_str(&s); o.push('\n'); };
    let ast = e.compile(src).unwrap_or_else(|x| panic!("{src}\ndoes not compile: {x}"));
    if ast.iter_functions().any(|f| f.name == "update") {
        let (mut this, mut caches) = (Dynamic::from_map(Map::new()), Caches::default());
        for i in 0..4 {
            let (f, args) = if i == 0 { ("start", vec![]) } else { ("update", vec![Dynamic::from(0.25f32 * i as f32)]) };
            if !ast.iter_functions().any(|x| x.name == f) { continue; }
            let options = CallFnOptions::new().eval_ast(true).bind_this_ptr(&mut this);
            say(match e.call_fn_with_caches::<Dynamic>(options, &mut caches, &mut Scope::new(), &ast, f, args) { Ok(v) => format!("{f} = {v:?}"), Err(x) => format!("{f}: {x}") });
        }
        say(format!("this = {this:?}"));
    } else {
        let mut scope = Scope::new();
        say(match e.eval_ast_with_scope::<Dynamic>(&mut scope, &ast) { Ok(v) => format!("= {v:?}"), Err(x) => format!("error: {x}") });
        for (n, c, v) in scope.iter_raw() { say(format!("{n}{} = {v:?}", if c { " (constant)" } else { "" })); }
    }
    // A function without a name gets another one in each run
    let o = out.lock().unwrap();
    let mut parts = o.trim_end().split("anon$");
    let first = parts.next().unwrap_or_default().to_string();
    parts.fold(first, |s, x| s + "anon" + x.trim_start_matches(|c: char| c.is_ascii_hexdigit()))
}

#[test]
fn scripts_answer_the_same() {
    let text = include_str!("script_rules.txt").replace("\r\n", "\n");
    let (mut seen, mut wrong) = (0, String::new());
    for case in text.split("\n# ") {
        let (name, rest) = case.trim_start_matches("# ").split_once('\n').unwrap();
        let (src, right) = rest.split_once("\n=>\n").unwrap();
        seen += 1;
        let got = answers(src);
        if got != right.trim_end() {
            let (a, b) = right.trim_end().lines().zip(got.lines()).find(|(a, b)| a != b).unwrap_or(("", "another number of lines"));
            wrong += &format!("\n{name}\n  right: {a}\n  now:   {b}");
        }
    }
    assert!(seen > 50, "only {seen} programs");
    assert!(wrong.is_empty(), "{wrong}");
}

/// Two faults of the release that are fixed in our copy, so its answers are not in the file: a letter counted from the end was written in
/// another place, and `n..=n` had nothing.
#[test]
fn letters_counted_from_the_end() {
    let right = "hellx\nxello\nhel-o\nl\no\n\n= ()\nt = \"hel-o\"\ns = \"hello\"";
    assert_eq!(answers("let s = \"hello\"; let t = s; t[-1] = 'x'; print(t); t = s; t[-5] = 'x'; print(t); t = s; t[-2] = '-'; print(t); print(s[2..=2]); print(s[-1..=-1]); print(s[0..=-6]);"), right);
}

/// A map with few names is one list in their order, and one with many is a tree: the same answers as the tree of the standard
/// library, also while it goes from one to the other.
#[test]
fn maps_are_like_trees() {
    let mut seed = 7u32;
    let mut next = move |n: u32| { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; seed % n };
    for names in [3, 20, 400] {
        let (mut map, mut tree) = (Map::new(), BTreeMap::<String, Dynamic>::new());
        for step in 0..6000u32 {
            let key = format!("name{}", next(names));
            match next(10) {
                0..5 => assert_eq!(map.insert(key.as_str().into(), (step as INT).into()).map(|v| v.as_int()), tree.insert(key.clone(), (step as INT).into()).map(|v| v.as_int())),
                5..7 => assert_eq!(map.remove(&key).map(|v| v.as_int()), tree.remove(&key).map(|v| v.as_int())),
                7 => {
                    if let Some(v) = map.get_mut(&key) { *v = (-1 as INT).into(); }
                    if let Some(v) = tree.get_mut(&key) { *v = (-1 as INT).into(); }
                }
                8 if step % 500 == 0 => { let left = next(5); map.retain(|k, _| k.len() as u32 % 5 != left); tree.retain(|k, _| k.len() as u32 % 5 != left); }
                _ => assert_eq!((map.get(&key).map(|v| v.as_int()), map.contains_key(&key)), (tree.get(&key).map(|v| v.as_int()), tree.contains_key(&key))),
            }
            assert_eq!((map.len(), map.is_empty()), (tree.len(), tree.is_empty()));
        }
        let right: Vec<String> = tree.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let text = |m: &Map| m.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>();
        assert_eq!(text(&map), right);
        assert_eq!(text(&map.clone()), right);
        assert_eq!(map.iter().rev().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>(), right.iter().rev().cloned().collect::<Vec<_>>());
        assert_eq!(text(&tree.iter().rev().map(|(k, v)| (k.as_str().into(), v.clone())).collect()), right, "written in another order");
        assert_eq!(map.into_iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>(), right);
    }
}
