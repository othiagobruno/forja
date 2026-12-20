//! A shader joined from parts that are ready (added by Forja).
//!
//! A game asks for hundreds of variants of a few shaders, and each variant goes through the same 30 or 40 files. Reading,
//! checking and renaming all of them again was most of the time that a scene took to open. Here a file with its options
//! already chosen is kept as a list of declarations in text, with a hole wherever another declaration is named. A variant is
//! then the declarations that it uses, joined, with the names written in the holes.
//!
//! The text is the one that [`crate::pass::compile`] writes, only with the files always in the same order. That function
//! still does the whole work when something is out of the ordinary: an error, an unusual option, a name that clashes.

use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    hash::{BuildHasherDefault, Hasher},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};

use wgsl_parse::{SyntaxNode, syntax::*};
use wgsl_types::idents::{BUILTIN_CONSTRUCTOR_NAMES, BUILTIN_FUNCTION_NAMES};

use crate::{
    CompileOptions, CompileResult, ManglerKind, SyntaxUtil,
    mangler::{EscapeMangler, Mangler},
    pass::{self, Feature, Features, Module, Visit},
    resolver::Resolver,
};

/// A source up to this size may be one that is written again for each variant (a list of numbers): the last `VERSIONS` of
/// it are kept. Of a bigger source only the last one is.
const SMALL: usize = 4096;
const VERSIONS: usize = 8;

/// A file with its options already chosen.
#[derive(Default)]
struct Part {
    decls: Vec<Decl>,
    by_name: HashMap<String, usize, Quick>,
    /// What its declarations name in other files: which of `paths`, and the name there.
    outside: Vec<(usize, String)>,
    paths: Vec<ModulePath>,
    /// Names that it only passes on from another file.
    passed_on: HashMap<String, (ModulePath, String), Quick>,
    directives: Vec<String>,
    entries: Vec<usize>,
}

/// A declaration. What it names has a number: the ones below `Part::decls.len()` are declarations of the same file, the
/// next ones are in `Part::outside`.
struct Decl {
    name: String,
    /// The name that other files see.
    full: String,
    text: String,
    /// Where names go in `text`, in order.
    holes: Box<[(u32, u32)]>,
    uses: Box<[u32]>,
    /// Calls whose number of arguments is checked: what is called, and how many it gets.
    calls: Box<[(u32, u32)]>,
    kind: Kind,
}

enum Kind {
    /// Takes this number of arguments.
    Function(u32),
    /// Takes one value for each member, or none.
    Struct(u32),
    /// Another name for this one.
    Alias(u32),
    /// Can be called, and nothing is checked.
    Free,
    /// Cannot be called.
    Other,
    ConstAssert,
    /// Something in it is not right.
    Wrong,
}

/// The parts that were made from a file as it was written.
struct File {
    print: Print,
    /// The options that any of the parts asked about.
    options: Vec<String>,
    /// Each part with the answers that it got. The same answers give the same part.
    parts: Vec<(Vec<(usize, Feature)>, Arc<Part>)>,
}

/// To know that a source is still the same without keeping it: its size, and four sums of its words side by side. A sum always
/// changes when one of its words does.
#[derive(PartialEq)]
struct Print {
    size: usize,
    sums: [u64; 4],
}

impl Print {
    fn of(source: &str) -> Self {
        let mut sums = [0; 4];
        let mut add = |block: &[u8; 32]| {
            for (sum, word) in sums.iter_mut().zip(block.as_chunks::<8>().0) {
                *sum = mix(*sum, u64::from_le_bytes(*word));
            }
        };
        let (blocks, rest) = source.as_bytes().as_chunks::<32>();
        blocks.iter().for_each(&mut add);
        let mut last = [0; 32];
        last[..rest.len()].copy_from_slice(rest);
        add(&last);
        Print {
            size: source.len(),
            sums,
        }
    }
}

type Files = HashMap<ModulePath, Vec<File>, Quick>;
static FILES: LazyLock<Mutex<Files>> = LazyLock::new(Default::default);

/// Gives back the memory of the parts. The next shaders make the ones that they need again.
pub fn forget() {
    *FILES.lock().unwrap_or_else(PoisonError::into_inner) = Files::default();
}

/// The shader, or nothing when it needs the whole work of [`crate::pass::compile`].
pub(crate) fn join(
    main: &ModulePath,
    options: &CompileOptions,
    resolver: &impl Resolver,
) -> Option<CompileResult> {
    let usual = options.imports
        && options.condcomp
        && options.strip
        && options.validate
        && options.mangler == ManglerKind::Escape
        && options.keep.is_none()
        && !(options.visibility
            || options.generics
            || options.lower
            || options.mangle_main
            || options.keep_main);
    if !usual || resolver.canonical_path(main) != *main {
        return None;
    }

    let mut files = FILES.lock().unwrap_or_else(PoisonError::into_inner);
    let mut join = Join {
        files: &mut files,
        resolver,
        features: &options.features,
        open: Vec::new(),
        by_path: HashMap::default(),
    };
    join.open(main)?;
    for entry in join.open[0].part.clone().entries.iter() {
        join.visit(0, *entry)?;
    }
    // The checks written in a file go with it, whatever is used of it. They may open more files.
    let mut i = 0;
    while i < join.open.len() {
        let part = join.open[i].part.clone();
        for (d, decl) in part.decls.iter().enumerate() {
            if matches!(decl.kind, Kind::ConstAssert) {
                join.visit(i, d)?;
            }
        }
        i += 1;
    }
    let text = join.write()?;

    Some(CompileResult {
        modules: join
            .open
            .into_iter()
            .map(|open| Module {
                path: open.path,
                syntax: Default::default(),
                imports: Default::default(),
            })
            .collect(),
        text: Some(text),
        ..Default::default()
    })
}

struct Join<'a, R> {
    files: &'a mut Files,
    resolver: &'a R,
    features: &'a Features,
    open: Vec<Open>,
    by_path: HashMap<ModulePath, usize, Quick>,
}

/// A file of this shader.
struct Open {
    path: ModulePath,
    part: Arc<Part>,
    state: Vec<State>,
    /// Where each of `Part::outside` is: the file and the declaration.
    outside: Vec<Option<(usize, usize)>>,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    NotUsed,
    /// Being visited: whoever arrives at it again closed a cycle.
    Ongoing,
    Used,
}

impl<R: Resolver> Join<'_, R> {
    fn open(&mut self, path: &ModulePath) -> Option<usize> {
        if let Some(i) = self.by_path.get(path) {
            return Some(*i);
        }
        let source = self.resolver.resolve_source(path).ok()?;
        let part = part(self.files, path, &source, self.features)?;
        self.by_path.insert(path.clone(), self.open.len());
        self.open.push(Open {
            path: path.clone(),
            state: vec![State::NotUsed; part.decls.len()],
            outside: vec![None; part.outside.len()],
            part,
        });
        Some(self.open.len() - 1)
    }

    /// Marks a declaration and all that it needs as used.
    fn visit(&mut self, file: usize, decl: usize) -> Option<()> {
        match self.open[file].state[decl] {
            State::Used => return Some(()),
            State::Ongoing => return None,
            State::NotUsed => self.open[file].state[decl] = State::Ongoing,
        }
        let part = self.open[file].part.clone();
        let this = &part.decls[decl];
        if matches!(this.kind, Kind::Wrong) {
            return None;
        }
        for used in &this.uses {
            let (f, d) = self.find(file, *used)?;
            self.visit(f, d)?;
        }
        for (called, arguments) in &this.calls {
            let called = self.find(file, *called)?;
            self.check_call(called, *arguments)?;
        }
        self.open[file].state[decl] = State::Used;
        Some(())
    }

    /// The file and the declaration of something that a file names.
    fn find(&mut self, file: usize, number: u32) -> Option<(usize, usize)> {
        let part = self.open[file].part.clone();
        let number = number as usize;
        let Some(i) = number.checked_sub(part.decls.len()) else {
            return Some((file, number));
        };
        if let Some(found) = self.open[file].outside[i] {
            return Some(found);
        }
        let (path, name) = &part.outside[i];
        let mut path = self.resolver.canonical_path(&part.paths[*path]);
        let mut name = name.clone();
        // It may be a name that the other file only passes on from a third one, and so on.
        for _ in 0..32 {
            let other = self.open(&path)?;
            let part = self.open[other].part.clone();
            if let Some(decl) = part.by_name.get(&name) {
                self.open[file].outside[i] = Some((other, *decl));
                return Some((other, *decl));
            }
            if other == file {
                return None;
            }
            let (next_path, next_name) = part.passed_on.get(&name)?;
            path = self.resolver.canonical_path(next_path);
            name = next_name.clone();
        }
        None
    }

    /// As [`crate::pass::validate_wgsl`] checks it.
    fn check_call(&mut self, (file, decl): (usize, usize), arguments: u32) -> Option<()> {
        let part = self.open[file].part.clone();
        match part.decls[decl].kind {
            Kind::Function(n) => (n == arguments).then_some(()),
            Kind::Struct(n) => (n == arguments || arguments == 0).then_some(()),
            Kind::Alias(other) => {
                let other = self.find(file, other)?;
                self.check_call(other, arguments)
            }
            Kind::Free => Some(()),
            Kind::Other | Kind::ConstAssert | Kind::Wrong => None,
        }
    }

    fn write(&self) -> Option<String> {
        let used = |open: &'_ Open| {
            let part = open.part.clone();
            (0..part.decls.len())
                .filter(|d| open.state[*d] == State::Used)
                .collect::<Vec<_>>()
        };
        let used: Vec<Vec<usize>> = self.open.iter().map(used).collect();

        // The main file keeps its own names.
        let name = |file: usize, decl: usize| {
            let decl = &self.open[file].part.decls[decl];
            if file == 0 { &decl.name } else { &decl.full }
        };
        let main: HashSet<&str, Quick> = used[0].iter().map(|d| name(0, *d).as_str()).collect();
        let mut size = 0;
        for (file, used) in used.iter().enumerate() {
            for d in used {
                let decl = &self.open[file].part.decls[*d];
                size += decl.text.len() + decl.holes.len() * 48 + 2;
                if file > 0 && main.contains(decl.full.as_str()) {
                    return None;
                }
            }
        }

        let mut directives: Vec<&str> = self
            .open
            .iter()
            .flat_map(|open| open.part.directives.iter().map(String::as_str))
            .collect();
        directives.dedup();
        let mut out = String::with_capacity(size + 256);
        if !directives.is_empty() {
            out.push_str(&directives.join("\n"));
            out.push_str("\n\n");
        }
        let mut first = true;
        for (file, used) in used.iter().enumerate() {
            let open = &self.open[file];
            for d in used {
                if !std::mem::take(&mut first) {
                    out.push_str("\n\n");
                }
                let decl = &open.part.decls[*d];
                let mut from = 0;
                for (at, number) in &decl.holes {
                    out.push_str(&decl.text[from..*at as usize]);
                    from = *at as usize;
                    let number = *number as usize;
                    let (f, d) = match number.checked_sub(open.part.decls.len()) {
                        Some(i) => open.outside[i]?,
                        None => (file, number),
                    };
                    out.push_str(name(f, d));
                }
                out.push_str(&decl.text[from..]);
            }
        }
        out.push('\n');
        Some(out)
    }
}

/// The part of a file for these options: one that is ready, or a new one.
fn part(
    files: &mut Files,
    path: &ModulePath,
    source: &str,
    features: &Features,
) -> Option<Arc<Part>> {
    if !files.contains_key(path) {
        files.insert(path.clone(), Vec::new());
    }
    let versions = files.get_mut(path)?;
    let print = Print::of(source);
    match versions.iter().position(|file| file.print == print) {
        Some(i) => versions[..=i].rotate_right(1),
        None => {
            let small = source.len() <= SMALL && versions.iter().all(|f| f.print.size <= SMALL);
            versions.truncate(if small { VERSIONS - 1 } else { 0 });
            versions.insert(
                0,
                File {
                    print,
                    options: Vec::new(),
                    parts: Vec::new(),
                },
            );
        }
    }
    let file = versions.first_mut()?;

    let answers: Vec<Feature> = file
        .options
        .iter()
        .map(|o| *features.flags.get(o).unwrap_or(&features.default))
        .collect();
    let ready = file
        .parts
        .iter()
        .find(|(asked, _)| asked.iter().all(|(option, a)| answers[*option] == *a));
    if let Some((_, part)) = ready {
        return Some(part.clone());
    }

    let (part, asked) = make(path, source, features)?;
    let part = Arc::new(part);
    let asked = asked
        .into_iter()
        .map(|(name, answer)| {
            let known = file.options.iter().position(|o| *o == name);
            let option = known.unwrap_or_else(|| {
                file.options.push(name);
                file.options.len() - 1
            });
            (option, answer)
        })
        .collect();
    file.parts.push((asked, part.clone()));
    Some(part)
}

/// Reads a file, chooses its code and turns each declaration into text.
fn make(
    path: &ModulePath,
    source: &str,
    features: &Features,
) -> Option<(Part, Vec<(String, Feature)>)> {
    let mut tree: TranslationUnit = source.parse().ok()?;
    let (chosen, asked) = listen(|| pass::condcomp(&mut tree, features));
    chosen.ok()?;
    if asked
        .iter()
        .any(|(_, answer)| matches!(answer, Feature::Keep | Feature::Error))
    {
        return None;
    }
    pass::retarget_idents(&mut tree);
    pass::validate_wesl(&tree).ok()?;
    pass::strip_visibility(&mut tree);
    tree.global_declarations
        .retain(|decl| !matches!(decl.node(), GlobalDeclaration::Void));
    if tree
        .global_declarations
        .iter()
        .any(|decl| matches!(decl.node(), GlobalDeclaration::Compound(_)))
    {
        return None;
    }

    let mut part = Part::default();
    let count = tree.global_declarations.len();
    let mut names = Vec::with_capacity(count);
    let mut numbers: HashMap<Ident, u32> = HashMap::new();
    for (i, decl) in tree.global_declarations.iter().enumerate() {
        let Some(ident) = decl.ident() else {
            names.push(String::new());
            continue;
        };
        let name = ident.name().clone();
        if numbers.insert(ident, i as u32).is_some()
            || part.by_name.insert(name.clone(), i).is_some()
        {
            return None;
        }
        names.push(name);
    }
    part.entries = tree
        .entry_points()
        .filter_map(|ident| numbers.get(&ident).map(|i| *i as usize))
        .collect();

    // What comes from other files gets a hole in place of its name.
    let imports = pass::flatten_imports(&tree.imports, path);
    for decl in &mut tree.global_declarations {
        for ty in Visit::<TypeExpression>::visit_mut(decl.node_mut()) {
            replace_outside(ty, path, &imports, count, &mut part, &mut numbers);
        }
    }
    part.passed_on = imports
        .into_iter()
        .map(|(ident, item)| {
            let original = item.ident.name().clone();
            (ident.name().clone(), (item.path, original))
        })
        .collect();

    // What is called, if it can be checked: a declaration, or something of the language (nothing to check).
    let callee = |ident: &Ident| -> Option<Option<u32>> {
        if let Some(number) = numbers.get(ident) {
            return Some(Some(*number));
        }
        let name = ident.name();
        (BUILTIN_FUNCTION_NAMES.iter().any(|n| n == &*name)
            || BUILTIN_CONSTRUCTOR_NAMES.iter().any(|n| n == &*name))
        .then_some(None)
    };
    let mut kinds = Vec::with_capacity(count);
    for decl in &tree.global_declarations {
        let mut uses = Vec::new();
        let mut seen = HashSet::new();
        Visit::<TypeExpression>::visit_rec(decl.node(), &mut |ty| {
            if let Some(number) = numbers.get(&ty.ident)
                && seen.insert(*number)
            {
                uses.push(*number);
            }
        });
        let mut kind = match decl.node() {
            GlobalDeclaration::Function(f) => Kind::Function(f.parameters.len() as u32),
            GlobalDeclaration::Struct(s) => Kind::Struct(s.members.len() as u32),
            GlobalDeclaration::TypeAlias(a) if a.ty.template_args.is_some() => Kind::Free,
            GlobalDeclaration::TypeAlias(a) => match callee(&a.ty.ident) {
                Some(Some(number)) => Kind::Alias(number),
                Some(None) => Kind::Free,
                None => Kind::Other,
            },
            GlobalDeclaration::ConstAssert(_) => Kind::ConstAssert,
            _ => Kind::Other,
        };
        let mut calls = Vec::new();
        for expr in Visit::<ExpressionNode>::visit(decl.node()) {
            if let Expression::FunctionCall(call) = expr.node() {
                match callee(&call.ty.ident) {
                    Some(Some(number)) => calls.push((number, call.arguments.len() as u32)),
                    Some(None) => {}
                    None => kind = Kind::Wrong,
                }
            }
        }
        kinds.push((kind, uses, calls));
    }

    for (mut ident, number) in numbers {
        ident.rename(format!("{OPEN}{number}{CLOSE}"));
    }
    for ((decl, name), (kind, uses, calls)) in
        tree.global_declarations.iter().zip(names).zip(kinds)
    {
        let (text, holes) = cut(&decl.to_string())?;
        part.decls.push(Decl {
            full: EscapeMangler.mangle(path, &name),
            name,
            text,
            holes: holes.into(),
            uses: uses.into(),
            calls: calls.into(),
            kind,
        });
    }
    part.directives = tree
        .global_directives
        .iter()
        .map(|directive| directive.to_string())
        .collect();
    Some((part, asked))
}

fn replace_outside(
    ty: &mut TypeExpression,
    path: &ModulePath,
    imports: &pass::Imports,
    count: usize,
    part: &mut Part,
    numbers: &mut HashMap<Ident, u32>,
) {
    for inner in Visit::<TypeExpression>::visit_mut(ty) {
        replace_outside(inner, path, imports, count, part, numbers);
    }
    let Some((from, ident)) = pass::imported_item_path(ty, path, imports) else {
        return;
    };
    let name = ident.name();
    let from = part
        .paths
        .iter()
        .position(|p| *p == from)
        .unwrap_or_else(|| {
            part.paths.push(from);
            part.paths.len() - 1
        });
    let known = part
        .outside
        .iter()
        .position(|(p, n)| *p == from && *n == *name);
    let i = known.unwrap_or_else(|| {
        part.outside.push((from, name.clone()));
        part.outside.len() - 1
    });
    let number = (count + i) as u32;
    let hole = Ident::new(String::new());
    numbers.insert(hole.clone(), number);
    ty.path = None;
    ty.ident = hole;
}

/// Marks of a hole. No shader has them: they are not characters of the language.
const OPEN: char = '\u{1}';
const CLOSE: char = '\u{2}';

fn cut(marked: &str) -> Option<(String, Vec<(u32, u32)>)> {
    let mut text = String::with_capacity(marked.len());
    let mut holes = Vec::new();
    let mut rest = marked;
    while let Some((before, after)) = rest.split_once(OPEN) {
        let (number, after) = after.split_once(CLOSE)?;
        text.push_str(before);
        holes.push((text.len() as u32, number.parse().ok()?));
        rest = after;
    }
    text.push_str(rest);
    text.shrink_to_fit();
    Some((text, holes))
}

thread_local! {
    static ASKED: RefCell<Option<Vec<(String, Feature)>>> = const { RefCell::new(None) };
}

/// Runs `f` and also gives the options that it asked about, with the answers.
fn listen<T>(f: impl FnOnce() -> T) -> (T, Vec<(String, Feature)>) {
    ASKED.set(Some(Vec::new()));
    let result = f();
    (result, ASKED.take().unwrap_or_default())
}

/// Each option that decides about code comes through here.
pub(crate) fn asked(name: &str, answer: Feature) {
    ASKED.with_borrow_mut(|list| {
        if let Some(list) = list
            && !list.iter().any(|(known, _)| known == name)
        {
            list.push((name.to_string(), answer));
        }
    });
}

fn mix(sum: u64, word: u64) -> u64 {
    (sum.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95)
}

/// A simple hash for names and paths, the same on every run.
#[derive(Clone, Copy, Default)]
struct QuickHasher(u64);

type Quick = BuildHasherDefault<QuickHasher>;

impl Hasher for QuickHasher {
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(word));
        }
    }
    fn write_u8(&mut self, n: u8) {
        self.write_u64(n as u64);
    }
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = mix(self.0, n);
    }
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{compile, resolver::VirtualResolver};

    type Shader = Result<String, String>;

    fn path(name: &str) -> ModulePath {
        format!("package::{name}").parse().unwrap()
    }

    /// The same shader in the two ways: joined from parts, and with the whole work (asking for what to keep does that).
    fn both(files: &[(&str, &str)], options: &[(&str, bool)]) -> (Shader, Shader) {
        let mut resolver = VirtualResolver::new();
        for (name, source) in files {
            resolver.add_module(path(name), (*source).into());
        }
        let mut asked = CompileOptions {
            visibility: false,
            ..Default::default()
        };
        for (name, on) in options {
            asked.features.set(name, *on);
        }
        let main = path(files[0].0);
        let joined = join(&main, &asked, &resolver).map(|result| result.to_string());
        let text = |options: &CompileOptions| {
            compile(&main, options, &resolver)
                .map(|result| result.to_string())
                .map_err(|e| e.diagnostic().render_plain())
        };
        let new = text(&asked);
        assert_eq!(joined, new.clone().ok(), "only an error needs the whole work");
        let whole = text(&CompileOptions {
            keep: Some(vec!["main".into()]),
            ..asked
        });
        (new, whole)
    }

    /// The whole work writes the files in any order.
    fn sorted(shader: Shader) -> Result<Vec<String>, String> {
        shader.map(|text| {
            let mut blocks: Vec<String> = text.trim_end().split("\n\n").map(Into::into).collect();
            blocks.sort();
            blocks
        })
    }

    const SHADER: &[(&str, &str)] = &[
        (
            "surface",
            "
            import package::colors::{tint as dye, Paint, LEVELS};
            import package::math;
            import package::shared::twice;
            enable f16;

            @group(0) @binding(0) var<uniform> paint: Paint;
            @if(RED) const base = vec3<f32>(1.0, 0.0, 0.0);
            @else const base = vec3(0.5);
            var<private> seen: array<u32, LEVELS>;

            struct Out { @location(0) color: vec4<f32>, @if(DEPTH) @builtin(frag_depth) depth: f32, }

            fn unused() -> f32 { return package::heavy::never(); }

            @fragment
            fn main(@builtin(position) at: vec4<f32>, @if(SIDE) @builtin(front_facing) front: bool) -> Out {
                var out: Out;
                let paint_again = paint;
                var color = dye(base, paint_again);
                for (var i = 0u; i < LEVELS; i++) { seen[i] = i; }
                @if(RED && !DEPTH) { color *= 2.0; let math = 1.0; color.x += math; }
                @elif(DEPTH) { color = math::half(color); }
                @else { color = vec3(twice(color.x)); }
                @if(SIDE) { if front { color = -color; } }
                out.color = vec4(color, math::PI);
                @if(DEPTH) out.depth = Paint().strength + math::half(vec3(1.0)).x;
                return out;
            }",
        ),
        (
            "colors",
            "
            import package::math::PI;
            struct Paint { color: vec3<f32>, strength: f32 }
            alias Color = vec3<f32>;
            alias Same = Paint;
            @if(MANY) const LEVELS = 8u;
            @else const LEVELS = 4u;
            fn tint(a: Color, p: Paint) -> Color {
                let copy = Same(p.color, p.strength * PI);
                return package::shared::twice3(a * copy.color);
            }
            const_assert LEVELS > 2;",
        ),
        (
            "math",
            "
            enable f16;
            const PI = 3.14;
            fn half(v: vec3<f32>) -> vec3<f32> { return v * 0.5 * one(); }
            fn one() -> f32 { return 1.0; }",
        ),
        // Only passes names on.
        ("shared", "import package::doubles::{twice, thrice as twice3};"),
        (
            "doubles",
            "
            fn twice(x: f32) -> f32 { return x * 2.0; }
            fn thrice(x: vec3<f32>) -> vec3<f32> { return x * 3.0; }",
        ),
    ];

    #[test]
    fn every_variant_has_the_same_text() {
        let names = ["RED", "DEPTH", "SIDE", "MANY"];
        let mut different = HashSet::new();
        for bits in 0..16 {
            let options: Vec<_> = (0..4).map(|i| (names[i], bits >> i & 1 == 1)).collect();
            let (joined, whole) = both(SHADER, &options);
            let text = joined.clone().unwrap();
            assert!(!text.contains("never") && text.contains("package_math_PI"), "{text}");
            assert_eq!(sorted(joined), sorted(whole), "{options:?}");
            different.insert(text);
        }
        assert_eq!(different.len(), 16);
    }

    #[test]
    fn errors_have_the_same_words() {
        let wrong = [
            // a name that does not exist, here and in another file
            ("fn main() { let x = nothing; }", ""),
            ("import package::other::nothing; @fragment fn main() { nothing(); }", "fn a() {}"),
            ("import package::missing::a; @fragment fn main() { a(); }", ""),
            // a cycle, in one file and across two
            ("@fragment fn main() { a(); } fn a() { b(); } fn b() { a(); }", ""),
            (
                "import package::other::a; @fragment fn main() { a(); } fn back() { a(); }",
                "import package::wrong::back; fn a() { back(); }",
            ),
            // the number of arguments, also by another name, and something that is not a function
            ("import package::other::a; @fragment fn main() { let x = a(1.0); }", "fn a() -> f32 { return 1.0; }"),
            ("import package::other::B; @fragment fn main() { let x = B(1.0); }", "struct A { x: f32, y: f32 } alias B = A;"),
            ("import package::other::a; @fragment fn main() { let x = a(); }", "const a = 1.0;"),
            ("@fragment fn main() { let f = 1.0; let x = f(2.0); }", ""),
            // the grammar, and an option that is not one
            ("@fragment fn main() { let = ; }", ""),
            ("@if(A + 1) const x = 1; @fragment fn main() {}", ""),
            ("const x = 1; const x = 2; @fragment fn main() {}", ""),
        ];
        for (main, other) in wrong {
            let (joined, whole) = both(&[("wrong", main), ("other", other)], &[]);
            assert!(joined.is_err(), "{main}");
            assert_eq!(joined, whole, "{main}");
        }
    }

    /// Only what a file asks about makes another part of it, and a file that changes starts again.
    #[test]
    fn parts_are_used_again() {
        let main = "import package::again_lib::a; @fragment fn main() { @if(ONE) a(); }";
        let lib = "fn a() { @if(TWO) let x = 1; @if(THREE) { let y = 2; } }";
        let parts = |name: &str| {
            let files = FILES.lock().unwrap();
            files[&path(name)].iter().map(|file| file.parts.len()).collect::<Vec<_>>()
        };
        for bits in 0..8 {
            let options: Vec<_> =
                ["ONE", "TWO", "THREE"].iter().enumerate().map(|(i, n)| (*n, bits >> i & 1 == 1)).collect();
            let (joined, whole) = both(&[("again", main), ("again_lib", lib)], &options);
            assert_eq!(sorted(joined), sorted(whole));
        }
        // `a` is only opened by the variants that use it.
        assert_eq!((parts("again"), parts("again_lib")), (vec![2], vec![4]));
        let changed = lib.replace("= 2", "= 3");
        let (joined, _) = both(&[("again", main), ("again_lib", &changed)], &[("ONE", true), ("THREE", true)]);
        assert!(joined.unwrap().contains("let y = 3"));
        assert_eq!(parts("again_lib"), [1, 4], "a small file keeps its last versions");
        let big = format!("{changed}\n//{}", "-".repeat(SMALL));
        both(&[("again", main), ("again_lib", &big)], &[("ONE", true)]).0.unwrap();
        assert_eq!(parts("again_lib"), [1], "a big one only the last");
    }
}
