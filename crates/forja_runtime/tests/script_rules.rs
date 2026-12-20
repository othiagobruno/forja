//! The rules of the script language: lists, maps, constants, `this`, numbers, errors and their places.
//!
//! `script_rules.txt` has small programs and what they answer. The answers were written by Rhai 1.27 as it is published. Ours is
//! a copy with changes that make it faster (third_party/README.md): none of them may change what a script does.
use rhai::module_resolvers::StaticModuleResolver;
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
fn answers(src: &str) -> String { answers_in(src, true, 4) }

/// `short`: with the functions in their short form (third_party/rhai/src/machine), and not in the tree of the script.
fn answers_in(src: &str, short: bool, steps: usize) -> String {
    let out = Arc::new(Mutex::new(String::new()));
    let mut e = engine(&out);
    e.set_compiled_functions(short);
    // Files that import each other
    let mut files = StaticModuleResolver::new();
    for (name, text) in FILES {
        let mut ast = e.compile(text).unwrap();
        ast.set_source(name);
        files.insert(name, Module::eval_ast_as_new(Scope::new(), &ast, &e).unwrap());
        e.set_module_resolver(files.clone());
    }
    let say = |s: String| { let mut o = out.lock().unwrap(); o.push_str(&s); o.push('\n'); };
    let ast = e.compile(src).unwrap_or_else(|x| panic!("{src}\ndoes not compile: {x}"));
    if ast.iter_functions().any(|f| f.name == "update") {
        let (mut this, mut caches) = (Dynamic::from_map(Map::new()), Caches::default());
        for i in 0..steps {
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

/// A function gets its short form the second time that it is called, and calls others straight from the third. Both ways of running
/// a script have to give the same answers, also with functions of other files that have the same names, methods, errors that go
/// through several functions, and calls that go too deep.
#[test]
fn the_short_form_answers_like_the_tree() {
    let text = include_str!("script_rules.txt").replace("\r\n", "\n");
    let programs = text.split("\n# ").map(|case| case.split_once('\n').unwrap().1.split_once("\n=>\n").unwrap().0);
    let wrong: Vec<String> = programs.chain([CALLS]).filter_map(|src| {
        let (tree, short) = (answers_in(src, false, 12), answers_in(src, true, 12));
        let first = tree.lines().zip(short.lines()).find(|(a, b)| a != b);
        (tree != short).then(|| format!("{src}\n  tree:  {first:?}"))
    }).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    let calls = answers_in(CALLS, true, 12);
    for right in [
        r#"["script script 1", "shapes 2 tools", "shapes 3", 13, 10]"#,
        "[22, 8, 12, 12, 4, 3]",
        "[3, 2.5, 4, 2, 3, 2, 3]",
        "20 \nUnknown property 'nothing' - a getter is not registered for type 'i64' @ 'shapes' (line 1, position 92)",
        "in call to function 'bad' (from 'tools') (line 4, position 32)\nin call to function 'far' (line 4, position 48)",
        "Function not found: same (i64, i64)",
        "Function not found: tools::missing (i64)",
        "Function not found: missing (map)",
        "update: Stack overflow",
        "this = #{\"size\": 1, \"turns\": 22}",
    ] { assert!(calls.contains(right), "{right}\nis not in\n{calls}"); }
}

const FILES: [(&str, &str); 2] = [
    ("shapes", "const SIDE = 2; fn same(x) { `shapes ${x}` } fn area(w) { w * global::SIDE } fn bad(x) { x.nothing.at }\
        fn deep(n) { if n == 0 { 0 } else { 1 + deep(n - 1) } } fn grow(o) { o.size += 1; o }"),
    ("tools", "import \"shapes\" as shapes; const SIDE = 5; fn same(x) { shapes::same(x) + \" tools\" }\
        fn area(w) { shapes::area(w) + global::SIDE } fn bad(x) { shapes::bad(x) } fn safe(x) { try { bad(x) } catch (e) { e.message } }"),
];
const CALLS: &str = r#"import "shapes" as shapes; import "tools" as tools;
fn same(x) { `script ${x}` }
fn turn(by) { this.turns += by; this.turns }
fn far(n) { if n == 0 { tools::bad(1) } else { far(n - 1) } }
fn start() { this.turns = 0; this.size = 1; }
fn update(dt) {
    let o = #{turns: 5, size: 3};
    print([same(same(1)), tools::same(2), shapes::same(3), tools::area(4), shapes::area(5)]);
    print([this.turn(2), o.turn(3), o.turn(4), o.turns, shapes::grow(o).size, o.size]);
    print([(-3).abs(), (-2.5).abs(), abs(-4), min(3, 2), "abc".len(), [1, 2].len(), max(o.size, 1)]);
    print(`${shapes::deep(20)} ${tools::safe(1)}`);
    try { far(3); } catch (e) { print(`${e.message} ${e.line} ${e.source}`); }
    try { same(1, 2); } catch (e) { print(e.message); }
    try { tools::missing(1); } catch (e) { print(e.message); }
    try { o.missing(); } catch (e) { print(e.message); }
    if dt > 2.5 { shapes::deep(80); }
}"#;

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
