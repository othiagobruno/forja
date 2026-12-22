//! Goes through the steps of a function.

use super::code::{
    types, Code, Kind, Link, Name, Op, Path, Site, Step, CONSTANT, NOWHERE, ONCE, PLACE, THIS, VARIABLE,
};
use crate::ast::{Expr, OpAssignment, StmtBlock};
use crate::eval::{
    calc_data_sizes, calc_index, has_size, Caches, FnResolutionCacheEntry, GlobalRuntimeState,
    Target,
};
use crate::func::{
    apart, calc_fn_hash_full, calc_switch_value_hash, quick_binary_op, quick_op_assignment, EncapsulatedEnviron,
    FnCallArgs, Outside, RhaiFunc, ScriptFuncDef, ScriptFuncPayload,
};
use crate::packages::string_basic::print_with_func_raw;
use crate::types::cow::ItemsOf;
use crate::types::dynamic::{
    AccessMode::{ReadOnly, ReadWrite},
    Union,
};
use crate::{
    Array, Dynamic, Engine, ExclusiveRange, FnArgsVec, ImmutableString, InclusiveRange, Position,
    RhaiError, RhaiResult, RhaiResultOf, Scope, Shared, StaticVec, ERR, FLOAT, FUNC_TO_STRING, INT,
};
use std::borrow::Cow;
use std::fmt::Write;
use std::mem::{forget, replace, take};

/// A function at work.
struct Run<'a, 's> {
    engine: &'a Engine,
    global: &'a mut GlobalRuntimeState,
    caches: &'a mut Caches,
    /// The environment of a function of a module, until a step looks for something outside the function.
    environ: Option<&'a Shared<EncapsulatedEnviron>>,
    /// What was there before it went into its environment.
    outside: Option<Outside>,
    /// Where the names that are not of the function are. `None`: there are none.
    scope: Option<&'a mut Scope<'s>>,
    code: &'a Code,
    body: &'a StmtBlock,
    this: Option<&'a mut Dynamic>,
    /// The variables and what is between steps, and after them the places of the functions that it calls.
    places: &'a mut [Dynamic],
    /// The `for` that it is inside of.
    loops: StaticVec<Loop>,
    /// The errors of the `catch` that it is inside of.
    caught: Vec<RhaiError>,
}

struct Loop {
    items: Items,
    turn: INT,
    pos: Position,
}

enum Items {
    Range(ExclusiveRange),
    RangeTo(InclusiveRange),
    List(ItemsOf),
    Any(Box<dyn Iterator<Item = RhaiResultOf<Dynamic>>>),
}

/// How far the parts of a path go by themselves.
enum Found<T> {
    Item(T),
    /// It ends in a `?`.
    Nothing,
    /// Something here has rules of its own: the whole path is for the tree.
    Other,
}

/// Does it only fill its place, with nothing behind it?
#[inline(always)]
fn is_plain(value: &Dynamic) -> bool {
    matches!(
        value.0,
        Union::Unit(..) | Union::Bool(..) | Union::Int(..) | Union::Float(..) | Union::Char(..)
    )
}

#[inline(always)]
fn put(place: &mut Dynamic, value: Dynamic) {
    if is_plain(place) {
        forget(replace(place, value));
    } else {
        *place = value;
    }
}

#[inline(always)]
fn empty(place: &mut Dynamic) {
    if !is_plain(place) {
        *place = Dynamic::UNIT;
    }
}

/// The same as `clone`, that is far away.
#[inline(always)]
fn copy(value: &Dynamic) -> Dynamic {
    Dynamic(match value.0 {
        Union::Float(v, tag, _) => Union::Float(v, tag, ReadWrite),
        Union::Int(v, tag, _) => Union::Int(v, tag, ReadWrite),
        Union::Bool(v, tag, _) => Union::Bool(v, tag, ReadWrite),
        Union::Unit(v, tag, _) => Union::Unit(v, tag, ReadWrite),
        _ => return value.clone(),
    })
}

/// What a step reads.
#[inline(always)]
fn look<'v>(code: &'v Code, places: &'v [Dynamic], a: u16) -> &'v Dynamic {
    if a & CONSTANT != 0 {
        &code.values[usize::from(a & !CONSTANT)]
    } else {
        &places[usize::from(a & PLACE)]
    }
}

/// Is it a value between steps?
#[inline(always)]
const fn is_once(a: u16) -> bool {
    a & (CONSTANT | ONCE) == ONCE
}

#[inline(always)]
fn at(a: u16) -> usize {
    usize::from(a & PLACE)
}

// The same rules as `quick_binary_op`.

#[inline(always)]
fn equal(x: FLOAT, y: FLOAT) -> bool {
    apart(x, y).map_or(true, |d| d.abs() <= FLOAT::EPSILON)
}
#[inline(always)]
fn different(x: FLOAT, y: FLOAT) -> bool {
    apart(x, y).map_or(false, |d| d.abs() > FLOAT::EPSILON)
}
#[inline(always)]
fn greater(x: FLOAT, y: FLOAT) -> bool {
    apart(x, y).map_or(false, |d| d > FLOAT::EPSILON)
}
#[inline(always)]
fn greater_equal(x: FLOAT, y: FLOAT) -> bool {
    apart(x, y).map_or(true, |d| d > -FLOAT::EPSILON)
}

/// Runs a function with these values.
pub fn run(
    engine: &Engine,
    global: &mut GlobalRuntimeState,
    caches: &mut Caches,
    scope: &mut Scope,
    code: &Code,
    body: &StmtBlock,
    this: Option<&mut Dynamic>,
    args: &mut FnCallArgs,
) -> RhaiResult {
    let mut places = caches.take_places(code.places);
    for (place, arg) in places.iter_mut().zip(args) {
        let mut value = take(*arg);
        value.set_access_mode(ReadWrite);
        put(place, value);
    }
    let run = Run {
        engine,
        global,
        caches: &mut *caches,
        environ: None,
        outside: None,
        scope: Some(scope),
        code,
        body,
        this,
        places: &mut places,
        loops: StaticVec::new_const(),
        caught: Vec::new(),
    };
    let result = run.all();
    debug_assert!(places.iter().all(is_plain));
    caches.give_places(places);
    result
}

/// The short form of a function that is called from another one, when there is space for it in this many places. `bound`: with a
/// `this`.
#[inline(always)]
fn short(def: &ScriptFuncDef, space: usize, bound: bool) -> Option<&Code> {
    let code = def.code.ready()?;
    (code.places <= space && (bound || !code.uses_this)).then_some(code)
}

/// Straight to a function of the engine that was found before with these types of values. `on`: what comes before the values, and
/// whether it is a variable that the function may change. `None`: it goes the way of all the others.
#[inline]
fn native(
    engine: &Engine,
    global: &mut GlobalRuntimeState,
    caches: &mut Caches,
    site: &Site,
    (mut on, by_reference): (Option<&mut Dynamic>, bool),
    values: &mut [Dynamic],
    pos: Position,
) -> Option<RhaiResult> {
    let types = on.iter().map(|v| &**v).chain(values.iter());
    let hash = calc_fn_hash_full(site.hashes.native(), types.map(Dynamic::type_id));
    let found = caches.fn_resolution_cache_mut().dict.get(&hash)?.as_ref()?;
    let (func, source) = (&found.func, &found.source);
    let (is_pure, is_method) = (func.is_pure(), func.is_method());

    // A function gets a copy, a method the variable itself
    let mut own;
    if by_reference && !is_method {
        own = copy(on.as_deref()?);
        on = Some(&mut own);
    }
    let mut args = FnArgsVec::new_const();
    if let Some(on) = on {
        args.push(on);
    }
    for value in values {
        args.push(value);
    }
    let args = &mut *args;

    if let Some((first, others)) = args.split_first_mut() {
        if first.is_shared() || !is_pure && first.is_read_only() {
            return None;
        }
        // A function that gives the items of a list to another one has rules of its own
        if others.iter().any(|v| v.is_fnptr()) {
            return None;
        }
        for value in others {
            debug_assert!(!value.is_shared());
            value.set_access_mode(ReadWrite);
        }
    }

    if let Err(err) = engine.track_operation(global, pos) {
        return Some(Err(err));
    }
    global.level += 1;
    let context = func
        .has_context()
        .then(|| (engine, site.name.as_str(), source.as_deref(), &*global, pos).into());
    let result = match func {
        RhaiFunc::Pure { func, .. } | RhaiFunc::Method { func, .. } => func(context, args),
        RhaiFunc::Plugin { func } => func.call(context, args),
        RhaiFunc::StaticPlugin { func } => func.call(context, args),
        _ => unreachable!("a function of the engine"),
    };
    global.level -= 1;

    Some(
        result
            .and_then(|value| engine.check_data_size(value, pos))
            .map_err(|err| err.fill_position(pos))
            .and_then(|value| {
                // What it may have changed
                if by_reference && !is_pure {
                    engine.check_data_size(&*args[0], pos)?;
                }
                if args.first().map_or(false, |v| has_size(v)) {
                    engine.track_long_lists(global, pos)?;
                }
                Ok(value)
            }),
    )
}

/// Are they the same text in the same place?
#[inline(always)]
fn same(a: &Option<ImmutableString>, b: &Option<ImmutableString>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.ptr_eq(b),
        _ => false,
    }
}

impl Run<'_, '_> {
    /// Goes through the whole function.
    #[inline]
    fn all(mut self) -> RhaiResult {
        let mut at = 0;
        let result = loop {
            match self.steps(&mut at) {
                Err(err) => match self.catch(err, at) {
                    Ok(go) => at = go,
                    Err(err) => {
                        self.places[..self.code.places].iter_mut().for_each(empty);
                        break Err(err);
                    }
                },
                result => break result,
            }
        };
        if let Some(outside) = self.outside.take() {
            outside.leave(self.global, self.caches);
        }
        result
    }
    /// Comes before each step that looks for a function, a module or a name outside the function.
    #[inline(always)]
    fn look_outside(&mut self) {
        if let Some(environ) = self.environ.take() {
            self.outside = Some(Outside::enter(environ, self.global, self.caches));
        }
    }
    /// Goes on from this step until the function ends. On an error, `start` is the step that gave it.
    fn steps(&mut self, start: &mut usize) -> RhaiResult {
        let code = self.code;
        let mut next = *start;
        let mut count = 0_u64;

        macro_rules! or_leave {
            ($result:expr) => {
                match $result {
                    Ok(value) => value,
                    Err(err) => {
                        *start = next - 1;
                        self.global.num_operations += count / 2;
                        return Err(err);
                    }
                }
            };
        }
        macro_rules! look {
            ($a:expr) => {
                look(code, &self.places, $a)
            };
        }
        macro_rules! put {
            ($to:expr, $value:expr) => {{
                let value = $value;
                put(&mut self.places[at($to)], value)
            }};
        }
        macro_rules! math {
            ($to:ident, $a:ident, $b:ident, $site:ident, $pos:ident, $checked:ident, $op:tt) => {
                match (&look!($a).0, &look!($b).0) {
                    (Union::Float(x, ..), Union::Float(y, ..)) => {
                        put!($to, Dynamic::from_float(**x $op **y))
                    }
                    (Union::Int(x, ..), Union::Int(y, ..)) => match x.$checked(*y) {
                        Some(value) => put!($to, Dynamic::from_int(value)),
                        None => or_leave!(self.binary($to, $a, $b, $site, $pos)),
                    },
                    _ => or_leave!(self.binary($to, $a, $b, $site, $pos)),
                }
            };
        }
        macro_rules! compare {
            ($to:ident, $a:ident, $b:ident, $site:ident, $pos:ident, $float:expr, $op:tt) => {
                match (&look!($a).0, &look!($b).0) {
                    (Union::Float(x, ..), Union::Float(y, ..)) => {
                        put!($to, Dynamic::from_bool($float(**x, **y)))
                    }
                    (Union::Int(x, ..), Union::Int(y, ..)) => {
                        put!($to, Dynamic::from_bool(x $op y))
                    }
                    _ => or_leave!(self.binary($to, $a, $b, $site, $pos)),
                }
            };
        }
        macro_rules! jump {
            ($when:ident, $a:ident, $b:ident, $site:ident, $go:ident, $pos:ident, $float:expr, $op:tt) => {{
                let yes = match (&look!($a).0, &look!($b).0) {
                    (Union::Float(x, ..), Union::Float(y, ..)) => $float(**x, **y),
                    (Union::Int(x, ..), Union::Int(y, ..)) => x $op y,
                    _ => or_leave!(self.test($a, $b, $site, $pos)),
                };
                if yes == $when {
                    next = usize::from($go);
                }
            }};
        }

        loop {
            let Step { op, pos } = code.steps[next];
            next += 1;
            count += 1;

            match op {
                Op::Copy { to, from } => {
                    if is_once(from) {
                        let mut value = take(&mut self.places[at(from)]);
                        if to & VARIABLE != 0 {
                            value.set_access_mode(ReadWrite);
                        }
                        put!(to, value);
                    } else {
                        put!(to, copy(look!(from)));
                    }
                }
                Op::Fix { place } => {
                    self.places[at(place)].set_access_mode(ReadOnly);
                }
                Op::Clear { from, until } => {
                    self.places[usize::from(from)..usize::from(until)]
                        .iter_mut()
                        .for_each(empty);
                }
                Op::GetSelf { to } => {
                    put!(to, copy(self.this.as_deref().unwrap()));
                }

                Op::Add { to, a, b, site } => math!(to, a, b, site, pos, checked_add, +),
                Op::Subtract { to, a, b, site } => math!(to, a, b, site, pos, checked_sub, -),
                Op::Multiply { to, a, b, site } => math!(to, a, b, site, pos, checked_mul, *),
                Op::Divide { to, a, b, site } => match (&look!(a).0, &look!(b).0) {
                    (Union::Float(x, ..), Union::Float(y, ..)) => {
                        put!(to, Dynamic::from_float(**x / **y))
                    }
                    _ => or_leave!(self.binary(to, a, b, site, pos)),
                },
                Op::Equal { to, a, b, site } => compare!(to, a, b, site, pos, equal, ==),
                Op::Different { to, a, b, site } => compare!(to, a, b, site, pos, different, !=),
                Op::Less { to, a, b, site } => {
                    compare!(to, a, b, site, pos, |x, y| greater(y, x), <)
                }
                Op::LessEqual { to, a, b, site } => {
                    compare!(to, a, b, site, pos, |x, y| greater_equal(y, x), <=)
                }
                Op::Greater { to, a, b, site } => compare!(to, a, b, site, pos, greater, >),
                Op::GreaterEqual { to, a, b, site } => {
                    compare!(to, a, b, site, pos, greater_equal, >=)
                }
                Op::Binary { to, a, b, site } => or_leave!(self.binary(to, a, b, site, pos)),
                Op::Not { to, a, site } => match look!(a).0 {
                    Union::Bool(value, ..) => put!(to, Dynamic::from_bool(!value)),
                    _ => or_leave!(self.unary(to, a, site, pos)),
                },
                Op::Negate { to, a, site } => match look!(a).0 {
                    Union::Float(value, ..) => put!(to, Dynamic::from_float(-*value)),
                    _ => or_leave!(self.unary(to, a, site, pos)),
                },
                Op::Unary { to, a, site } => or_leave!(self.unary(to, a, site, pos)),

                Op::IfEqual { when, a, b, site, go } => {
                    jump!(when, a, b, site, go, pos, equal, ==)
                }
                Op::IfDifferent { when, a, b, site, go } => {
                    jump!(when, a, b, site, go, pos, different, !=)
                }
                Op::IfLess { when, a, b, site, go } => {
                    jump!(when, a, b, site, go, pos, |x, y| greater(y, x), <)
                }
                Op::IfLessEqual { when, a, b, site, go } => {
                    jump!(when, a, b, site, go, pos, |x, y| greater_equal(y, x), <=)
                }
                Op::IfGreater { when, a, b, site, go } => {
                    jump!(when, a, b, site, go, pos, greater, >)
                }
                Op::IfGreaterEqual { when, a, b, site, go } => {
                    jump!(when, a, b, site, go, pos, greater_equal, >=)
                }
                Op::If { when, a, go } => match look!(a).0 {
                    Union::Bool(value, ..) => {
                        if value == when {
                            next = usize::from(go);
                        }
                    }
                    _ => or_leave!(Err(self.not_bool(look!(a), pos))),
                },
                Op::IfNot { when, a, site, go } => {
                    let yes = match look!(a).0 {
                        Union::Bool(value, ..) => !value,
                        _ => or_leave!(self.test_unary(a, site, pos)),
                    };
                    if yes == when {
                        next = usize::from(go);
                    }
                }
                Op::IfUnit { when, a, go } => {
                    if look!(a).is_unit() == when {
                        next = usize::from(go);
                    }
                }
                Op::Jump { go } => next = usize::from(go),
                Op::Back { go } => {
                    next = usize::from(go);
                    if count >= 64 {
                        // The tree counts at least this many
                        self.global.num_operations += count / 2;
                        self.global.count_walked();
                        count = 0;
                        or_leave!(self.engine.track_operation(self.global, pos));
                    }
                }

                Op::GetThis { to, name, path } => {
                    let name = &code.names[usize::from(name)];
                    let found = match self.this.as_deref() {
                        Some(Dynamic(Union::Map(map, ..))) => map.get_at(&name.name, &name.place),
                        _ => None,
                    };
                    match found {
                        Some(value) if !value.is_shared() => put!(to, copy(value)),
                        _ => or_leave!(self.get_path(to, path)),
                    }
                }
                Op::GetProperty {
                    to,
                    root,
                    name,
                    path,
                } => {
                    let name = &code.names[usize::from(name)];
                    let found = match look!(root).0 {
                        Union::Map(ref map, ..) => map.get_at(&name.name, &name.place),
                        _ => None,
                    };
                    match found {
                        Some(value) if !value.is_shared() => {
                            let value = copy(value);
                            if is_once(root) {
                                self.places[at(root)] = Dynamic::UNIT;
                            }
                            put!(to, value);
                        }
                        _ => or_leave!(self.get_path(to, path)),
                    }
                }
                Op::GetItem {
                    to,
                    root,
                    index,
                    path,
                } => {
                    let found = match (&look!(root).0, &look!(index).0) {
                        (Union::Array(list, ..), Union::Int(i, ..)) => {
                            calc_index(list.len(), *i, true).map(|i| &list[i])
                        }
                        _ => None,
                    };
                    match found {
                        Some(value) if !value.is_shared() => {
                            let value = copy(value);
                            if is_once(root) {
                                self.places[at(root)] = Dynamic::UNIT;
                            }
                            put!(to, value);
                        }
                        _ => or_leave!(self.get_path(to, path)),
                    }
                }
                Op::GetPath { to, path } => or_leave!(self.get_path(to, path)),

                Op::SetThis { name, value, path } => {
                    let value = self.value(value);
                    let name = &code.names[usize::from(name)];
                    let map = self.this.as_deref_mut().unwrap();
                    if let Err(value) = set_property(self.engine, map, name, value) {
                        or_leave!(self.set_path(path, value, pos));
                    }
                }
                Op::SetProperty {
                    root,
                    name,
                    value,
                    path,
                } => {
                    let value = self.value(value);
                    let name = &code.names[usize::from(name)];
                    let map = &mut self.places[at(root)];
                    if let Err(value) = set_property(self.engine, map, name, value) {
                        or_leave!(self.set_path(path, value, pos));
                    }
                }
                Op::SetItem {
                    root,
                    index,
                    value,
                    path,
                } => {
                    let value = self.value(value);
                    let index = match look!(index).0 {
                        Union::Int(i, ..) => Some(i),
                        _ => None,
                    };
                    let list = &mut self.places[at(root)];
                    if let Err(value) = set_item(list, index, value) {
                        or_leave!(self.set_path(path, value, pos));
                    }
                }
                Op::SetPath { path, value } => {
                    let value = self.value(value);
                    or_leave!(self.set_path(path, value, pos));
                }
                Op::ChangeVariable { place, value, op } => {
                    let place = at(place);
                    let by = look!(value);
                    let done = is_plain(by) && {
                        let (by, token) = (copy(by), code.ops[usize::from(op)].token());
                        quick_op_assignment(token, &mut self.places[place], &by)
                    };
                    if !done {
                        let mut variable = take(&mut self.places[place]);
                        let result = self.change(&mut variable, value, op);
                        self.places[place] = variable;
                        or_leave!(result);
                    }
                }
                Op::ChangeThis {
                    name,
                    value,
                    op,
                    path,
                } => {
                    let name = &code.names[usize::from(name)];
                    let token = code.ops[usize::from(op)].token();
                    let found = match self.this.as_deref_mut() {
                        Some(Dynamic(Union::Map(map, _, ReadWrite))) => {
                            let most = self.engine.max_map_size();
                            if most == 0 || map.len() <= most {
                                // Only a number becomes another one here
                                map.with_count().0.get_mut_at(&name.name, &name.place)
                            } else {
                                None
                            }
                        }
                        _ => None,
                    };
                    let done = match found {
                        Some(item) => {
                            let done = quick_op_assignment(
                                token,
                                item,
                                look(code, &self.places, value),
                            );
                            if done {
                                item.set_access_mode(ReadWrite);
                            }
                            done
                        }
                        None => false,
                    };
                    if !done {
                        or_leave!(self.change_path(path, value, op, pos));
                    }
                }
                Op::ChangePath { path, value, op } => {
                    or_leave!(self.change_path(path, value, op, pos))
                }

                Op::Call { to, site, first } => {
                    or_leave!(self.call(to, site, first, None, pos))
                }
                Op::CallOn {
                    to,
                    site,
                    first,
                    root,
                } => or_leave!(self.call(to, site, first, Some(root), pos)),
                Op::CallIn { to, site, first } => {
                    or_leave!(self.call_in(to, site, first, None, pos))
                }
                Op::CallInOn {
                    to,
                    site,
                    first,
                    root,
                } => or_leave!(self.call_in(to, site, first, Some(root), pos)),
                Op::Method {
                    to,
                    site,
                    first,
                    path,
                } => or_leave!(self.method(to, site, first, path, pos)),

                Op::List {
                    to,
                    first,
                    count,
                    node,
                } => {
                    let value = or_leave!(self.list(first, count, node));
                    put!(to, value);
                }
                Op::Record { to, first, record } => {
                    let value = or_leave!(self.record(first, record));
                    put!(to, value);
                }
                Op::Text {
                    to,
                    first,
                    count,
                    node,
                } => {
                    let value = or_leave!(self.text(first, count, node));
                    put!(to, value);
                }
                Op::Find { to, name } => {
                    let value = or_leave!(self.find(&code.finds[usize::from(name)]));
                    self.give(to, value);
                }

                Op::For { value, node } => or_leave!(self.start(value, node, pos)),
                Op::Next { item, counter, go } => {
                    let l = self.loops.last_mut().unwrap();
                    let value = match l.items {
                        Items::Range(ref mut r) => r.next().map(Dynamic::from_int),
                        Items::RangeTo(ref mut r) => r.next().map(Dynamic::from_int),
                        Items::List(ref mut list) => list.next(),
                        Items::Any(ref mut items) => match items.next() {
                            Some(Err(err)) => or_leave!(Err(err.fill_position(l.pos))),
                            Some(Ok(value)) => Some(value),
                            None => None,
                        },
                    };
                    match value {
                        Some(value) => {
                            if counter != NOWHERE {
                                put!(counter, Dynamic::from_int(l.turn));
                                l.turn += 1;
                            }
                            let value = if value.is_shared() {
                                value.flatten()
                            } else {
                                value
                            };
                            put!(item, value);
                        }
                        None => {
                            self.loops.pop();
                            next = usize::from(go);
                        }
                    }
                }
                Op::Leave => {
                    self.loops.pop();
                }
                Op::Switch { value, switch } => next = self.choose(value, switch),
                Op::IfNotIn { value, range, go } => {
                    if !code.ranges[usize::from(range)].contains(&self.places[at(value)]) {
                        next = usize::from(go);
                    }
                }
                Op::Throw { value } => {
                    let value = self.value(value);
                    or_leave!(Err(ERR::ErrorRuntime(value, pos).into()));
                }
                Op::Caught => {
                    self.caught.pop();
                }
                Op::Return { value, live } => {
                    // A variable of the function is not needed any more
                    let result = if value & CONSTANT != 0 {
                        copy(look!(value))
                    } else {
                        let place = &mut self.places[at(value)];
                        if !is_once(value) && place.is_read_only() {
                            place.clone()
                        } else {
                            take(place)
                        }
                    };
                    self.places[..usize::from(live)].iter_mut().for_each(empty);
                    self.global.num_operations += count / 2;
                    return Ok(result);
                }
            }
        }
    }

    /// Where the function goes on after this error of this step, if it does.
    #[cold]
    #[inline(never)]
    fn catch(&mut self, mut err: RhaiError, step: usize) -> Result<usize, RhaiError> {
        let code = self.code;
        for r in &code.regions {
            if !(usize::from(r.from)..usize::from(r.until)).contains(&step) {
                continue;
            }
            match r.kind {
                Kind::Catch => {
                    let first = self.caught.pop();
                    let again = match *err {
                        // `throw;`
                        ERR::ErrorRuntime(ref v, pos) if v.is_unit() => Some(pos),
                        _ => None,
                    };
                    if let (Some(pos), Some(mut first)) = (again, first) {
                        first.set_position(pos);
                        err = first;
                    }
                }
                Kind::Try { .. } if err.is_pseudo_error() || !err.is_catchable() => (),
                Kind::Try {
                    go,
                    variable,
                    places,
                    loops,
                } => {
                    self.loops.truncate(usize::from(loops));
                    self.places[usize::from(places)..code.places]
                        .iter_mut()
                        .for_each(empty);
                    if variable != NOWHERE {
                        let mut value = self.engine.caught_value(self.global, &mut err);
                        value.set_access_mode(ReadWrite);
                        self.places[usize::from(variable)] = value;
                    }
                    self.caught.push(err);
                    // Going on is a step too: it may have the same error again, for ever
                    self.engine.track_operation(self.global, code.steps[step].pos)?;
                    return Ok(usize::from(go));
                }
            }
        }
        Err(err)
    }

    /// The value for a step that keeps it.
    #[inline(always)]
    fn value(&mut self, a: u16) -> Dynamic {
        if is_once(a) {
            take(&mut self.places[at(a)])
        } else {
            copy(look(self.code, &self.places, a))
        }
    }
    /// What a function gave.
    #[inline(always)]
    fn give(&mut self, to: u16, value: Dynamic) {
        if to == NOWHERE {
            return;
        }
        let mut value = if value.is_shared() {
            value.flatten()
        } else {
            value
        };
        if to & VARIABLE != 0 {
            value.set_access_mode(ReadWrite);
        }
        put(&mut self.places[at(to)], value);
    }
    #[inline(never)]
    fn find(&mut self, name: &Expr) -> RhaiResult {
        self.look_outside();
        let mut none;
        let scope = match self.scope {
            Some(ref mut scope) => &mut **scope,
            None => {
                none = Scope::new();
                &mut none
            }
        };
        self.engine
            .search_namespace(self.global, self.caches, scope, None, name)
            .map(Target::take_or_clone)
    }
    #[cold]
    #[inline(never)]
    fn not_bool(&self, value: &Dynamic, pos: Position) -> RhaiError {
        self.engine
            .make_type_mismatch_err::<bool>(value.type_name(), pos)
    }

    // Operators.

    #[inline(never)]
    fn operate(&mut self, a: u16, b: u16, site: u16, pos: Position) -> RhaiResult {
        let site = &self.code.sites[usize::from(site)];
        let token = site.token.as_ref().unwrap();
        let quick = quick_binary_op(
            token,
            look(self.code, &self.places, a),
            look(self.code, &self.places, b),
        );
        if let Some(value) = quick {
            for a in [a, b] {
                if is_once(a) {
                    empty(&mut self.places[at(a)]);
                }
            }
            return Ok(value);
        }
        let (mut x, mut y) = (self.value(a), self.value(b));
        self.look_outside();
        self.engine.binary_operator(
            self.global,
            self.caches,
            &site.name,
            token,
            site.hashes,
            &mut x,
            &mut y,
            pos,
        )
    }
    fn binary(&mut self, to: u16, a: u16, b: u16, site: u16, pos: Position) -> RhaiResultOf<()> {
        let value = self.operate(a, b, site, pos)?;
        self.give(to, value);
        Ok(())
    }
    /// Is the answer of a comparison `true`?
    fn test(&mut self, a: u16, b: u16, site: u16, pos: Position) -> RhaiResultOf<bool> {
        let value = self.operate(a, b, site, pos)?;
        value.as_bool().map_err(|_| self.not_bool(&value, pos))
    }
    #[inline(never)]
    fn operate_unary(&mut self, a: u16, site: u16, pos: Position) -> RhaiResult {
        let mut x = self.value(a);
        let site = &self.code.sites[usize::from(site)];
        self.look_outside();
        self.engine.unary_operator(
            self.global,
            self.caches,
            &site.name,
            site.token.as_ref().unwrap(),
            site.hashes,
            &mut x,
            pos,
        )
    }
    fn unary(&mut self, to: u16, a: u16, site: u16, pos: Position) -> RhaiResultOf<()> {
        let value = self.operate_unary(a, site, pos)?;
        self.give(to, value);
        Ok(())
    }
    fn test_unary(&mut self, a: u16, site: u16, pos: Position) -> RhaiResultOf<bool> {
        let value = self.operate_unary(a, site, pos)?;
        value.as_bool().map_err(|_| self.not_bool(&value, pos))
    }
    /// `+=` and the others, when they are not between numbers.
    #[inline(never)]
    fn change(&mut self, variable: &mut Dynamic, value: u16, op: u16) -> RhaiResultOf<()> {
        let value = self.value(value);
        let change = &self.code.ops[usize::from(op)];
        let target = &mut Target::RefMut(variable);
        self.look_outside();
        self.engine.change_target(
            self.global,
            self.caches,
            &change.op,
            || change.root,
            target,
            value,
        )
    }

    // Paths.

    /// The indexes of a path, as the tree takes them: the first one is the last.
    fn indexes(&self, path: &Path, values: &mut FnArgsVec<Dynamic>) {
        for link in path.links.iter().rev() {
            if let Link::Item { index, .. } = *link {
                values.push(copy(look(self.code, &self.places, index)));
            }
        }
    }
    /// The indexes that were between steps are not needed any more.
    #[inline(always)]
    fn end_path(&mut self, path: &Path) {
        if path.empties {
            for link in path.links.iter() {
                if let Link::Item { index, .. } = *link {
                    if is_once(index) {
                        empty(&mut self.places[at(index)]);
                    }
                }
            }
        }
    }
    /// Works on the root of a path, that is not in its place meanwhile.
    #[inline(always)]
    fn on_root<T>(&mut self, root: u16, f: impl FnOnce(&mut Self, &mut Dynamic) -> T) -> T {
        if root == THIS {
            let this = self.this.take().unwrap();
            let result = f(self, &mut *this);
            self.this = Some(this);
            result
        } else {
            let mut value = take(&mut self.places[at(root)]);
            let result = f(self, &mut value);
            if !is_once(root) {
                self.places[at(root)] = value;
            }
            result
        }
    }

    #[inline(never)]
    fn get_path(&mut self, to: u16, path: u16) -> RhaiResultOf<()> {
        let code = self.code;
        let path = &code.paths[usize::from(path)];
        let root = if path.root == THIS {
            self.this.as_deref().unwrap()
        } else {
            look(code, &self.places, path.root)
        };
        let value = match read(code, &self.places, &path.links, root) {
            Found::Item(value) => copy(value),
            Found::Nothing => Dynamic::UNIT,
            Found::Other => {
                let (first, part) = path.tree(self.body);
                let (Expr::Dot(x, ..) | Expr::Index(x, ..)) = part else {
                    unreachable!("a chain")
                };
                let mut values = FnArgsVec::new_const();
                self.indexes(path, &mut values);
                if let Some(environ) = self.environ.take() {
                    self.outside = Some(Outside::enter(environ, self.global, self.caches));
                }
                self.engine.eval_read_chain(
                    self.global,
                    self.caches,
                    None,
                    None,
                    first,
                    part,
                    root,
                    &x.rhs,
                    &mut values,
                )?
            }
        };
        if is_once(path.root) {
            empty(&mut self.places[at(path.root)]);
        }
        self.end_path(path);
        self.give(to, value);
        Ok(())
    }

    /// Writes in a path, the way the tree does.
    #[inline(never)]
    fn write_in_tree(
        &mut self,
        path: &Path,
        root: &mut Dynamic,
        value: Dynamic,
        op: &OpAssignment,
    ) -> RhaiResultOf<()> {
        let (first, part) = path.tree(self.body);
        let (Expr::Dot(x, ..) | Expr::Index(x, ..)) = part else {
            unreachable!("a chain")
        };
        let mut values = FnArgsVec::new_const();
        self.indexes(path, &mut values);
        let target = &mut if is_once(path.root) {
            Target::TempValue(take(root))
        } else {
            Target::RefMut(root)
        };
        self.look_outside();
        self.engine
            .eval_dot_index_chain_raw(
                self.global,
                self.caches,
                None,
                None,
                first,
                part,
                target,
                &x.rhs,
                &mut values,
                Some((value, op)),
            )
            .map(|_| ())
    }
    #[inline(never)]
    fn set_path(&mut self, path: u16, value: Dynamic, pos: Position) -> RhaiResultOf<()> {
        let path = &self.code.paths[usize::from(path)];
        let result = self.on_root(path.root, |me, root| {
            match write(me.engine, me.code, &me.places, path, root, value, pos) {
                Ok(result) => result,
                Err(value) => {
                    me.write_in_tree(path, root, value, &OpAssignment::new_assignment(pos))
                }
            }
        });
        self.end_path(path);
        result
    }
    #[inline(never)]
    fn change_path(&mut self, path: u16, value: u16, op: u16, pos: Position) -> RhaiResultOf<()> {
        let path = &self.code.paths[usize::from(path)];
        let change = &self.code.ops[usize::from(op)];
        let result = self.on_root(path.root, |me, root| {
            let token = change.token();
            let done = match last(me.code, &me.places, path, root) {
                Some((item, len)) => {
                    let most = me.engine.max_map_size();
                    (most == 0 || len <= most)
                        && quick_op_assignment(token, item, look(me.code, &me.places, value))
                }
                None => false,
            };
            if done {
                return Ok(());
            }
            let value = me.value(value);
            me.write_in_tree(path, root, value, &change.op)
        });
        let _ = pos;
        if is_once(value) {
            empty(&mut self.places[at(value)]);
        }
        self.end_path(path);
        result
    }

    // Functions.

    /// Goes into a function that has its short form: this many values are ready for it, in the places from `low` on. Gives its
    /// result, or its error as it is for who called it.
    #[inline]
    fn enter(
        &mut self,
        def: &ScriptFuncDef,
        code: &Code,
        environ: Option<&Shared<EncapsulatedEnviron>>,
        this: Option<&mut Dynamic>,
        low: usize,
        count: usize,
        pos: Position,
    ) -> RhaiResult {
        let ScriptFuncPayload::Statements(ref body) = def.body;
        let places = &mut self.places[low..];
        let level = self.global.level;
        self.global.level = level + 1;

        let mut ready = self.engine.track_operation(self.global, pos);
        if ready.is_ok() && level >= self.engine.max_call_levels() {
            ready = Err(ERR::ErrorStackOverflow(pos).into());
        }
        let result = match ready {
            Ok(()) => {
                debug_assert!(places[count..code.places].iter().all(is_plain));
                for value in &mut places[..count] {
                    debug_assert!(!value.is_shared());
                    value.set_access_mode(ReadWrite);
                }
                let run = Run {
                    engine: self.engine,
                    global: &mut *self.global,
                    caches: &mut *self.caches,
                    environ,
                    outside: None,
                    scope: None,
                    code,
                    body,
                    this,
                    places,
                    loops: StaticVec::new_const(),
                    caught: Vec::new(),
                };
                run.all().map_err(|err| {
                    self.engine
                        .error_in_function(self.global, def, environ, err, pos)
                })
            }
            Err(err) => {
                places[..count].iter_mut().for_each(empty);
                Err(err)
            }
        };
        self.global.level = level;
        result
    }
    /// The first value of a function of a script is a copy of the variable.
    #[inline(always)]
    fn copy_root(&mut self, root: Option<u16>, low: usize) {
        let value = match root {
            None => return,
            Some(THIS) => copy(self.this.as_deref().unwrap()),
            Some(root) => copy(&self.places[at(root)]),
        };
        put(&mut self.places[low], value);
    }

    #[inline(never)]
    fn call(
        &mut self,
        to: u16,
        site: u16,
        first: u16,
        root: Option<u16>,
        pos: Position,
    ) -> RhaiResultOf<()> {
        let site = &self.code.sites[usize::from(site)];
        let more = usize::from(root.is_some());
        let (low, count) = (usize::from(first) - more, usize::from(site.count) + more);
        self.look_outside();

        if let (Some(hash), false) = (site.script, self.global.always_search_scope) {
            match self.caches.fn_resolution_cache_mut().dict.get(&hash) {
                // Straight to another function of the same script
                Some(Some(FnResolutionCacheEntry {
                    func: RhaiFunc::Script { fn_def, env: None },
                    source,
                })) if short(fn_def, self.places.len() - low, false).is_some() => {
                    let def = fn_def.clone();
                    let other = (!same(&self.global.source, source))
                        .then(|| replace(&mut self.global.source, source.clone()));

                    self.copy_root(root, low);
                    let code = def.code.ready().unwrap();
                    let result = self.enter(&def, code, None, None, low, count, pos);
                    if let Some(source) = other {
                        self.global.source = source;
                    }
                    self.give(to, result?);
                    return Ok(());
                }
                // No script has a function with this name
                Some(None) => {
                    let (before, values) = self.places.split_at_mut(usize::from(first));
                    let values = &mut values[..usize::from(site.count)];
                    let on = match root {
                        None => None,
                        Some(THIS) => self.this.as_deref_mut(),
                        Some(root) => Some(&mut before[at(root)]),
                    };
                    if on.as_ref().map_or(true, |v| !v.is_read_only()) {
                        let (engine, global, caches) =
                            (self.engine, &mut *self.global, &mut *self.caches);
                        let on = (on, root.is_some());
                        let result = native(engine, global, caches, site, on, values, pos);
                        if let Some(result) = result {
                            values.iter_mut().for_each(empty);
                            self.give(to, result?);
                            return Ok(());
                        }
                    }
                }
                _ => (),
            }
        }
        self.call_around(to, site, first, root, pos)
    }
    /// The way of all the other functions.
    #[inline(never)]
    fn call_around(
        &mut self,
        to: u16,
        site: &Site,
        first: u16,
        root: Option<u16>,
        pos: Position,
    ) -> RhaiResultOf<()> {
        let (low, high) = self.places.split_at_mut(usize::from(first));
        let high = &mut high[..usize::from(site.count)];

        let mut own;
        let mut args = FnArgsVec::with_capacity(high.len() + 1);
        let mut by_reference = false;
        match root {
            None => (),
            Some(THIS) => {
                args.push(&mut **self.this.as_mut().unwrap());
                by_reference = true;
            }
            Some(root) => {
                let variable = &mut low[at(root)];
                if variable.is_read_only() {
                    own = variable.clone();
                    args.push(&mut own);
                } else {
                    args.push(variable);
                    by_reference = true;
                }
            }
        }
        args.extend(high.iter_mut());

        let result = self.engine.exec_fn_call(
            self.global,
            self.caches,
            None,
            &site.name,
            None,
            site.hashes,
            &mut args,
            by_reference,
            false,
            pos,
        );
        drop(args);
        high.iter_mut().for_each(empty);
        let (value, _) = result?;
        self.give(to, value);
        Ok(())
    }
    #[inline(never)]
    fn call_in(
        &mut self,
        to: u16,
        site: u16,
        first: u16,
        root: Option<u16>,
        pos: Position,
    ) -> RhaiResultOf<()> {
        let site = &self.code.sites[usize::from(site)];
        let more = usize::from(root.is_some());
        let (low, count) = (usize::from(first) - more, usize::from(site.count) + more);
        self.look_outside();

        if site.namespace.index.is_none() && !self.global.always_search_scope {
            // Straight to a function of a script that was imported
            let module = self.global.module_named(site.namespace.root());
            let found = module.and_then(|m| m.get_qualified_fn(site.hashes.native()));
            if let Some(Cow::Borrowed(RhaiFunc::Script { fn_def, env })) = found {
                if short(fn_def, self.places.len() - low, false).is_some() {
                    let (def, environ) = (fn_def.clone(), env.clone());
                    let source = module.and_then(|m| m.id_raw().cloned());
                    let source = replace(&mut self.global.source, source);

                    self.copy_root(root, low);
                    let code = def.code.ready().unwrap();
                    let result =
                        self.enter(&def, code, environ.as_ref(), None, low, count, pos);
                    self.global.source = source;
                    self.give(to, result?);
                    return Ok(());
                }
            }
        }
        self.call_in_around(to, site, first, root, pos)
    }
    #[inline(never)]
    fn call_in_around(
        &mut self,
        to: u16,
        site: &Site,
        first: u16,
        root: Option<u16>,
        pos: Position,
    ) -> RhaiResultOf<()> {
        let Some(module) = self.engine.search_imports(self.global, &site.namespace) else {
            return Err(ERR::ErrorModuleNotFound(
                site.namespace.to_string(),
                site.namespace.position(),
            )
            .into());
        };
        let names = site
            .namespace
            .path
            .iter()
            .map(|s| s.as_str())
            .collect::<StaticVec<_>>();

        let (low, high) = self.places.split_at_mut(usize::from(first));
        let high = &mut high[..usize::from(site.count)];

        let mut own = Dynamic::UNIT;
        let mut args = FnArgsVec::with_capacity(high.len() + 1);
        let mut spare = None;
        match root {
            None => (),
            Some(THIS) => {
                args.push(&mut **self.this.as_mut().unwrap());
                spare = Some(&mut own);
            }
            Some(root) => {
                args.push(&mut low[at(root)]);
                spare = Some(&mut own);
            }
        }
        args.extend(high.iter_mut());

        let result = self.engine.exec_qualified_fn_call_raw(
            self.global,
            self.caches,
            &module,
            &names,
            &site.name,
            spare,
            &mut args,
            site.hashes.native(),
            pos,
        );
        drop(args);
        high.iter_mut().for_each(empty);
        let value = result?;
        self.give(to, value);
        Ok(())
    }
    /// Straight to a method of the same script or of the engine. `None`: it goes the way of all the others.
    #[inline(always)]
    fn method_of_script(
        &mut self,
        site: &Site,
        (item, is_value): (&mut Dynamic, bool),
        (first, free): (usize, usize),
        pos: Position,
    ) -> Option<RhaiResult> {
        let hash = site.script?;
        let count = usize::from(site.count);
        let low = if first + count == free { first } else { free };
        let item_type = match item.0 {
            // A property can hold a function with this name
            Union::Map(ref map, ..) if map.contains_key(&site.name) => return None,
            Union::Map(..) => 0,
            Union::Array(..) => 1,
            Union::Str(..) => 2,
            Union::Int(..) => 3,
            Union::Float(..) => 4,
            _ => return None,
        };
        if self.global.always_search_scope {
            return None;
        }
        let functions = &self.caches.fn_resolution_cache_mut().dict;
        let found = match functions.get(&(types()[item_type] ^ hash))? {
            Some(found) => Some(found),
            None => functions.get(&hash)?.as_ref(),
        };
        let Some(found) = found else {
            // No script has a function with this name
            let values = &mut self.places[first..first + count];
            let (global, caches) = (&mut *self.global, &mut *self.caches);
            let on = (Some(item), !is_value);
            return native(self.engine, global, caches, site, on, values, pos);
        };
        let FnResolutionCacheEntry {
            func: RhaiFunc::Script { fn_def, env: None },
            source,
        } = found
        else {
            return None;
        };
        let _ = short(fn_def, self.places.len() - low, true)?;
        let def = fn_def.clone();
        let other = (!same(&self.global.source, source))
            .then(|| replace(&mut self.global.source, source.clone()));

        if low != first {
            for i in 0..count {
                let value = take(&mut self.places[first + i]);
                put(&mut self.places[low + i], value);
            }
        }
        let code = def.code.ready().unwrap();
        let result = self.enter(&def, code, None, Some(item), low, count, pos);
        if let Some(source) = other {
            self.global.source = source;
        }
        Some(result)
    }
    #[inline(never)]
    fn method(
        &mut self,
        to: u16,
        site: u16,
        first: u16,
        path: u16,
        pos: Position,
    ) -> RhaiResultOf<()> {
        let code = self.code;
        let site = &code.sites[usize::from(site)];
        let path = &code.paths[usize::from(path)];
        let args = usize::from(first)..usize::from(first) + usize::from(site.count);
        self.look_outside();

        let result = self.on_root(path.root, |me, root| {
            let is_value = path.links.is_empty() && is_once(path.root);
            let found = match reach(code, &me.places, &path.links, root, true, false) {
                Found::Item(item) if path.null && item.is_unit() => Found::Nothing,
                found => found,
            };
            match found {
                Found::Nothing => Ok(Dynamic::UNIT),
                Found::Item(item) => {
                    let at = (args.start, usize::from(path.free));
                    if let Some(result) = me.method_of_script(site, (&mut *item, is_value), at, pos) {
                        return result;
                    }
                    let target = &mut if is_value {
                        Target::TempValue(take(item))
                    } else {
                        Target::RefMut(item)
                    };
                    let result = me.engine.make_method_call(
                        me.global,
                        me.caches,
                        &site.name,
                        site.hashes,
                        target,
                        &mut me.places[args.clone()],
                        site.first,
                        pos,
                    );
                    result.map(|(value, _)| value)
                }
                Found::Other => {
                    let (first, part) = path.tree(me.body);
                    let (Expr::Dot(x, ..) | Expr::Index(x, ..)) = part else {
                        unreachable!("a chain")
                    };
                    let mut values: FnArgsVec<_> =
                        me.places[args.clone()].iter_mut().map(take).collect();
                    me.indexes(path, &mut values);
                    let target = &mut if is_once(path.root) {
                        Target::TempValue(take(root))
                    } else {
                        Target::RefMut(root)
                    };
                    me.engine
                        .eval_dot_index_chain_raw(
                            me.global,
                            me.caches,
                            None,
                            None,
                            first,
                            part,
                            target,
                            &x.rhs,
                            &mut values,
                            None,
                        )
                        .map(|(value, _)| value)
                }
            }
        });
        self.places[args].iter_mut().for_each(empty);
        self.end_path(path);
        self.give(to, result?);
        Ok(())
    }

    // Lists, maps and texts.

    /// Where the expression of an item is: the first one that makes it too big.
    #[cold]
    #[inline(never)]
    fn too_big(&self, node: u32, sizes: &[(usize, usize, usize)]) -> RhaiError {
        let mut total = (0, 0, 0);
        for (i, s) in sizes.iter().enumerate() {
            total = (total.0 + s.0, total.1 + s.1, total.2 + s.2);
            if let Err(err) = self.engine.throw_on_inside(total) {
                let pos = Code::node(self.body, node, |e| match e {
                    Expr::Array(x, ..) | Expr::InterpolatedString(x, ..) => x[i].position(),
                    Expr::Map(x, ..) => x.0[i].1.position(),
                    _ => Position::NONE,
                });
                return err.fill_position(pos);
            }
        }
        unreachable!("too big")
    }
    #[inline(never)]
    fn list(&mut self, first: u16, count: u16, node: u16) -> RhaiResult {
        let items = usize::from(first)..usize::from(first) + usize::from(count);
        let mut total = (items.len(), 0, 0);
        let mut array = Array::with_capacity(items.len());
        for item in &mut self.places[items] {
            let mut value = take(item);
            value.set_access_mode(ReadWrite);
            if !is_plain(&value) {
                let s = calc_data_sizes(&value, true);
                total = (total.0 + s.0, total.1 + s.1, total.2 + s.2);
            }
            array.push(value);
        }
        if self.engine.throw_on_inside(total).is_err() {
            let sizes: Vec<_> = array
                .iter()
                .map(|v| calc_data_sizes(v, true))
                .map(|s| (s.0 + 1, s.1, s.2))
                .collect();
            return Err(self.too_big(self.code.nodes[usize::from(node)], &sizes));
        }
        Ok(Dynamic::from_array(array))
    }
    #[inline(never)]
    fn record(&mut self, first: u16, record: u16) -> RhaiResult {
        let record = &self.code.records[usize::from(record)];
        let items = usize::from(first)..usize::from(first) + record.keys.len();
        let mut total = (0, items.len(), 0);
        let mut map = record.map.clone();
        for (item, (name, place)) in self.places[items].iter_mut().zip(record.keys.iter()) {
            let mut value = take(item);
            value.set_access_mode(ReadWrite);
            if !is_plain(&value) {
                let s = calc_data_sizes(&value, true);
                total = (total.0 + s.0, total.1 + s.1, total.2 + s.2);
            }
            *map.get_mut_at(name, place).unwrap() = value;
        }
        if self.engine.throw_on_inside(total).is_err() {
            let sizes: Vec<_> = record
                .keys
                .iter()
                .map(|(name, place)| calc_data_sizes(map.get_at(name, place).unwrap(), true))
                .map(|s| (s.0, s.1 + 1, s.2))
                .collect();
            return Err(self.too_big(record.node, &sizes));
        }
        Ok(Dynamic::from_map(map))
    }
    #[inline(never)]
    fn text(&mut self, first: u16, count: u16, node: u16) -> RhaiResult {
        let node = self.code.nodes[usize::from(node)];
        let mut text = crate::new_smart_string();
        for i in 0..usize::from(count) {
            let mut item = take(&mut self.places[usize::from(first) + i]);
            match item.0 {
                Union::Str(ref s, ..) => text.push_str(s),
                _ => {
                    self.look_outside();
                    // Only an error says where it is
                    let item = print_with_func_raw(
                        self.engine,
                        self.global,
                        self.caches,
                        FUNC_TO_STRING,
                        &mut item,
                        Position::NONE,
                    );
                    write!(text, "{item}").unwrap();
                }
            }
            if let Err(err) = self.engine.throw_on_size((0, 0, text.len())) {
                let pos = Code::node(self.body, node, |e| match e {
                    Expr::InterpolatedString(x, ..) => x[i].position(),
                    _ => Position::NONE,
                });
                return Err(err.fill_position(pos));
            }
        }
        Ok(text.into())
    }

    // Where to go on.

    #[inline(never)]
    fn start(&mut self, value: u16, node: u16, pos: Position) -> RhaiResultOf<()> {
        let value = self.value(value);
        let mut items = self.engine.items_of(None, value.type_id());
        if items.is_none() {
            self.look_outside();
            items = self.engine.items_of(Some(&*self.global), value.type_id());
        }
        let Some(items) = items else {
            let node = self.code.nodes[usize::from(node)];
            let start = Code::node(self.body, node, Expr::start_position);
            return Err(ERR::ErrorFor(start).into());
        };
        let items = match value.0 {
            Union::Array(list, ..) => Items::List(list.into_items()),
            Union::Variant(..) if value.is::<ExclusiveRange>() => Items::Range(value.cast()),
            Union::Variant(..) if value.is::<InclusiveRange>() => Items::RangeTo(value.cast()),
            _ => Items::Any(items(value)),
        };
        self.loops.push(Loop {
            items,
            turn: 0,
            pos,
        });
        Ok(())
    }
    #[inline(never)]
    fn choose(&mut self, value: u16, switch: u16) -> usize {
        let switch = &self.code.switches[usize::from(switch)];
        let v = look(self.code, &self.places, value);
        let go = if v.is_hashable() {
            let hash = calc_switch_value_hash(v);
            switch.cases.get(&hash).copied().unwrap_or(switch.others)
        } else {
            switch.not_hashable
        };
        if is_once(value) {
            empty(&mut self.places[at(value)]);
        }
        usize::from(go)
    }
}

/// Puts a number, or another value with nothing behind it, in a property that is there. If it is not so simple, gives the value
/// back.
#[inline(always)]
fn set_property(
    engine: &Engine,
    map: &mut Dynamic,
    name: &Name,
    mut value: Dynamic,
) -> Result<(), Dynamic> {
    let Union::Map(ref mut map, _, ReadWrite) = map.0 else {
        return Err(value);
    };
    let most = engine.max_map_size();
    // One with too many has an error for each change
    if !is_plain(&value) || most > 0 && map.len() > most {
        return Err(value);
    }
    let (map, count) = map.with_count();
    match map.get_mut_at(&name.name, &name.place) {
        Some(item) if !item.is_shared() => {
            if !is_plain(item) {
                count.forget();
            }
            value.set_access_mode(ReadWrite);
            put(item, value);
            Ok(())
        }
        _ => Err(value),
    }
}
/// The same for an item of a list.
#[inline(always)]
fn set_item(list: &mut Dynamic, index: Option<INT>, mut value: Dynamic) -> Result<(), Dynamic> {
    let (Union::Array(ref mut list, _, ReadWrite), Some(index)) = (&mut list.0, index) else {
        return Err(value);
    };
    if !is_plain(&value) {
        return Err(value);
    }
    let (list, count) = list.with_count();
    match calc_index(list.len(), index, true).and_then(|i| list.get_mut(i)) {
        Some(item) if !item.is_shared() => {
            if !is_plain(item) {
                count.forget();
            }
            value.set_access_mode(ReadWrite);
            put(item, value);
            Ok(())
        }
        _ => Err(value),
    }
}

/// Goes through lists and maps that nobody is going to change.
#[inline]
fn read<'v>(
    code: &Code,
    places: &[Dynamic],
    links: &[Link],
    root: &'v Dynamic,
) -> Found<&'v Dynamic> {
    let mut at = root;
    // The property before this one does not exist
    let mut missing = false;
    for link in links {
        let (Link::Property { null, .. } | Link::Item { null, .. }) = *link;
        if null && (missing || at.is_unit()) {
            return Found::Nothing;
        }
        if missing {
            return Found::Other;
        }
        let item = match (*link, &at.0) {
            (Link::Property { name, .. }, Union::Map(map, ..)) => {
                let name = &code.names[usize::from(name)];
                map.get_at(&name.name, &name.place)
            }
            (Link::Item { index, .. }, Union::Array(list, ..)) => match look(code, places, index).0
            {
                Union::Int(i, ..) => match calc_index(list.len(), i, true) {
                    Some(i) => Some(&list[i]),
                    None => return Found::Other,
                },
                _ => return Found::Other,
            },
            (Link::Item { index, .. }, Union::Map(map, ..)) => match look(code, places, index).0 {
                Union::Str(ref key, ..) => map.get(key.as_str()),
                _ => return Found::Other,
            },
            _ => return Found::Other,
        };
        match item {
            Some(item) if item.is_shared() => return Found::Other,
            Some(item) => at = item,
            None => missing = true,
        }
    }
    if missing {
        Found::Nothing
    } else {
        Found::Item(at)
    }
}

/// Goes through lists and maps to something that is going to change. `alone`: only if nobody else has them, because it may not
/// change after all. `keep`: a number or a flag takes the place of another one, so what was counted of them is still right.
#[inline]
fn reach<'v>(
    code: &Code,
    places: &[Dynamic],
    links: &[Link],
    root: &'v mut Dynamic,
    alone: bool,
    keep: bool,
) -> Found<&'v mut Dynamic> {
    let mut at = root;
    for link in links {
        let (Link::Property { null, .. } | Link::Item { null, .. }) = *link;
        if null && at.is_unit() {
            return Found::Nothing;
        }
        let item = match at.0 {
            Union::Map(ref mut map, _, ReadWrite) => {
                if alone && !map.is_only_owner() {
                    return Found::Other;
                }
                let (map, count) = map.with_count();
                if !keep {
                    count.forget();
                }
                match *link {
                    Link::Property { name, .. } => {
                        let name = &code.names[usize::from(name)];
                        map.get_mut_at(&name.name, &name.place)
                    }
                    Link::Item { index, .. } => match look(code, places, index).0 {
                        Union::Str(ref key, ..) => map.get_mut(key.as_str()),
                        _ => None,
                    },
                }
            }
            Union::Array(ref mut list, _, ReadWrite) => {
                if alone && !list.is_only_owner() {
                    return Found::Other;
                }
                let (list, count) = list.with_count();
                if !keep {
                    count.forget();
                }
                match *link {
                    Link::Item { index, .. } => match look(code, places, index).0 {
                        Union::Int(i, ..) => {
                            calc_index(list.len(), i, true).and_then(|i| list.get_mut(i))
                        }
                        _ => None,
                    },
                    Link::Property { .. } => None,
                }
            }
            _ => None,
        };
        let Some(item) = item else {
            return Found::Other;
        };
        if item.is_shared() {
            return Found::Other;
        }
        if item.is_read_only() {
            // A copy of a constant that a function put here
            item.set_access_mode(ReadWrite);
        }
        at = item;
    }
    Found::Item(at)
}

/// What the last part of a path is, when it can change here, for a number that becomes another one. And how many items the map that
/// holds it has.
#[inline]
fn last<'v>(
    code: &Code,
    places: &[Dynamic],
    path: &Path,
    root: &'v mut Dynamic,
) -> Option<(&'v mut Dynamic, usize)> {
    let (end, links) = path.links.split_last()?;
    let Found::Item(holder) = reach(code, places, links, root, false, true) else {
        return None;
    };
    let len = match (end, &holder.0) {
        (Link::Property { .. }, Union::Map(map, ..)) => map.len(),
        _ => 0,
    };
    match reach(code, places, std::slice::from_ref(end), holder, false, true) {
        Found::Item(item) => Some((item, len)),
        _ => None,
    }
}

/// Writes in a path when there is nothing special in it. If there is, gives the value back.
#[inline]
fn write(
    engine: &Engine,
    code: &Code,
    places: &[Dynamic],
    path: &Path,
    root: &mut Dynamic,
    mut value: Dynamic,
    pos: Position,
) -> Result<RhaiResultOf<()>, Dynamic> {
    let Some((end, links)) = path.links.split_last() else {
        return Err(value);
    };
    let (sized, mut keep) = (has_size(&value), is_plain(&value));
    loop {
        let Found::Item(holder) = reach(code, places, links, root, false, keep) else {
            return Err(value);
        };
        let end_only = std::slice::from_ref(end);
        let Found::Item(item) = reach(code, places, end_only, holder, false, keep) else {
            return Err(value);
        };
        if keep && !is_plain(item) {
            keep = false;
            continue;
        }
        value.set_access_mode(ReadWrite);
        put(item, value);
        return Ok(match end {
            // The whole map counts
            Link::Property { .. } => engine.check_container_size(holder, sized, pos),
            Link::Item { .. } if sized => engine.check_data_size(&*item, pos).map(|_| ()),
            Link::Item { .. } => Ok(()),
        });
    }
}
