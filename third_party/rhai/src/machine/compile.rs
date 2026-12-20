//! From the tree of a function to its short form. `None` everywhere: something that only the tree knows.

use super::code::{
    Change, Code, Kind, Link, Name, Op, Path, Record, Region, Site, Step, Switch, CONSTANT,
    MOST_PLACES, NOWHERE, ONCE, PLACE, THIS, VARIABLE,
};
use crate::ast::{
    ASTFlags, BinaryExpr, Expr, FlowControl, FnCallExpr, OpAssignment, Stmt, StmtBlock,
    SwitchCasesCollection,
};
use crate::engine::{
    KEYWORD_DEBUG, KEYWORD_EVAL, KEYWORD_FN_PTR, KEYWORD_FN_PTR_CALL, KEYWORD_FN_PTR_CURRY, KEYWORD_IS_DEF_FN,
    KEYWORD_IS_DEF_VAR, KEYWORD_IS_SHARED, KEYWORD_PRINT, KEYWORD_TYPE_OF,
};
use crate::func::ScriptFuncDef;
use crate::types::dynamic::Union;
use crate::types::map::Place;
use crate::types::Token;
use crate::{Dynamic, ImmutableString, OnceCell, Position};
use std::collections::HashMap;

/// The most that a list, a map or a text written in the script can have to be one value, ready. The engine uses the short form
/// only if its limits are not below.
pub const READY: (usize, usize, usize) = (256, 256, 4096);

/// What is done with the value of a statement or of an expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Want {
    Nothing,
    /// Where a step writes.
    At(u16),
    /// It is the one that the function gives.
    Return,
}

struct Local {
    name: ImmutableString,
    place: u16,
    constant: bool,
}

struct Loop {
    /// Of the value of the loop.
    want: Want,
    /// Steps that go on after it, and the ones that go on with the next turn.
    breaks: Vec<usize>,
    again: Vec<usize>,
    /// The first place of its variables, and of the ones of its body.
    places: usize,
    body: usize,
    /// It is a `for`.
    items: bool,
    /// How many `catch` were around it.
    caught: usize,
}

/// A link of a path, as it is in the tree.
struct Part<'e> {
    item: &'e Expr,
    /// `.`, and not `[`.
    dot: bool,
    null: bool,
    /// Who holds the connection.
    node: &'e Expr,
}

#[derive(Default)]
struct Compiler {
    code: Code,
    locals: Vec<Local>,
    /// The first free place.
    top: usize,
    loops: Vec<Loop>,
    /// How many `for` and `catch` are around.
    depth: u16,
    caught: usize,
    /// The next step can never run: it is left out.
    dead: bool,
    /// The number of each expression, by where it is.
    numbers: HashMap<usize, u32>,
}

/// A step that was left out.
const NONE: usize = usize::MAX;

/// What a name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Named {
    /// This one of the variables of the function.
    Here(usize),
    /// `global::NAME` or `module::NAME`: never changes.
    Fixed,
    /// Something that is looked for by its name.
    Other,
    /// It is not a name.
    No,
}

pub fn function(body: &StmtBlock, def: &ScriptFuncDef) -> Option<Code> {
    let mut c = Compiler::default();
    super::each_expr(body, |e, i| {
        c.numbers.insert(e as *const Expr as usize, i);
        true
    });
    for name in &def.params {
        let _ = c.local(name.clone())?;
    }
    c.block(body.statements(), Want::Return)?;
    c.unit(Want::Return)?;

    let mut code = c.code;
    let _ = u16::try_from(code.steps.len()).ok()?;
    shorten(&mut code);
    code.steps.shrink_to_fit();
    code.values.shrink_to_fit();
    code.names.shrink_to_fit();
    code.paths.shrink_to_fit();
    code.sites.shrink_to_fit();
    Some(code)
}

/// A step that goes to a step that only goes on goes straight to where that one does.
fn shorten(code: &mut Code) {
    let end = |code: &Code, mut go: u16| {
        for _ in 0..16 {
            match code.steps.get(usize::from(go)) {
                Some(Step {
                    op: Op::Jump { go: next },
                    ..
                }) => go = *next,
                _ => break,
            }
        }
        go
    };
    for i in 0..code.steps.len() {
        let mut op = code.steps[i].op;
        if let Some(go) = op.go_mut() {
            *go = end(code, *go);
        }
        code.steps[i].op = op;
        if let Op::Jump { go } = op {
            let next = code.steps[usize::from(go)];
            if matches!(next.op, Op::Back { .. } | Op::Return { .. }) {
                code.steps[i] = next;
            }
        }
    }
    for i in 0..code.switches.len() {
        let mut sw = std::mem::take(&mut code.switches[i]);
        sw.others = end(code, sw.others);
        sw.not_hashable = end(code, sw.not_hashable);
        sw.cases.values_mut().for_each(|go| *go = end(code, *go));
        code.switches[i] = sw;
    }
}

/// The place in a list, as a step has it.
fn small(n: usize) -> Option<u16> {
    u16::try_from(n).ok()
}

fn push<T>(list: &mut Vec<T>, item: T) -> Option<u16> {
    let at = small(list.len())?;
    list.push(item);
    Some(at)
}

/// A value that is the same each time.
fn ready(expr: &Expr) -> Option<Dynamic> {
    fn is(expr: &Expr) -> bool {
        match expr {
            Expr::DynamicConstant(..)
            | Expr::BoolConstant(..)
            | Expr::IntegerConstant(..)
            | Expr::FloatConstant(..)
            | Expr::CharConstant(..)
            | Expr::StringConstant(..)
            | Expr::Unit(..) => true,
            Expr::Array(x, ..) => x.iter().all(is),
            Expr::Map(x, ..) => x.0.iter().all(|(_, e)| is(e)),
            _ => false,
        }
    }
    if !is(expr) {
        return None;
    }
    let value = expr.get_literal_value(None)?;
    if matches!(expr, Expr::Array(..) | Expr::Map(..)) {
        let sizes = crate::eval::calc_data_sizes(&value, true);
        if sizes.0 > READY.0 || sizes.1 > READY.1 || sizes.2 > READY.2 {
            return None;
        }
    }
    Some(value)
}

/// A function that the language itself knows, when it is called in this way.
fn is_special(name: &str, args: usize) -> bool {
    match name {
        KEYWORD_FN_PTR_CALL => args >= 1,
        KEYWORD_FN_PTR_CURRY => args > 1,
        KEYWORD_FN_PTR | KEYWORD_IS_SHARED | KEYWORD_IS_DEF_VAR | KEYWORD_EVAL => args == 1,
        _ => false,
    }
}

/// A name that the language looks at before it looks for a function, or after the function answers.
fn has_rules(name: &str) -> bool {
    matches!(
        name,
        KEYWORD_PRINT
            | KEYWORD_DEBUG
            | KEYWORD_TYPE_OF
            | KEYWORD_IS_SHARED
            | KEYWORD_IS_DEF_FN
            | KEYWORD_IS_DEF_VAR
            | KEYWORD_FN_PTR
            | KEYWORD_EVAL
            | KEYWORD_FN_PTR_CALL
            | KEYWORD_FN_PTR_CURRY
    )
}

/// The root of a path, and its links.
fn split(expr: &Expr) -> Option<(&Expr, Vec<Part<'_>>)> {
    let (Expr::Dot(x, ..) | Expr::Index(x, ..)) = expr else {
        return None;
    };
    let root = &x.lhs;
    let mut parts = Vec::new();
    let (mut node, mut x) = (expr, &**x);
    loop {
        let (flags, dot) = (node.options(), matches!(node, Expr::Dot(..)));
        let null = flags.intersects(ASTFlags::NEGATED);
        let next = match &x.rhs {
            Expr::Dot(y, ..) | Expr::Index(y, ..) if !flags.intersects(ASTFlags::BREAK) => Some(y),
            _ => None,
        };
        let item = next.map_or(&x.rhs, |y| &y.lhs);
        if dot && !matches!(item, Expr::Property(..) | Expr::MethodCall(..)) {
            return None;
        }
        parts.push(Part {
            item,
            dot,
            null,
            node,
        });
        let Some(y) = next else {
            return Some((root, parts));
        };
        node = &x.rhs;
        x = y;
    }
}

impl Part<'_> {
    fn method(&self) -> Option<(&FnCallExpr, Position)> {
        match self.item {
            Expr::MethodCall(f, pos) if self.dot => Some((f, *pos)),
            _ => None,
        }
    }
    /// What is evaluated before the path.
    fn values(&self) -> &[Expr] {
        match (self.item, self.method()) {
            (_, Some((f, _))) => &f.args,
            (item, _) if !self.dot => std::slice::from_ref(item),
            _ => &[],
        }
    }
}

impl Compiler {
    // Steps.

    fn emit(&mut self, op: Op, pos: Position) -> usize {
        if self.dead {
            return NONE;
        }
        self.code.steps.push(Step { op, pos });
        self.code.steps.len() - 1
    }
    /// A step that never goes on with the next one.
    fn end(&mut self, op: Op, pos: Position) -> usize {
        let at = self.emit(op, pos);
        self.dead = true;
        at
    }
    fn here(&self) -> Option<u16> {
        small(self.code.steps.len())
    }
    /// These steps go on here.
    fn patch(&mut self, steps: impl IntoIterator<Item = usize>) -> Option<()> {
        let here = self.here()?;
        for i in steps {
            if i != NONE {
                *self.code.steps[i].op.go_mut()? = here;
                self.dead = false;
            }
        }
        Some(())
    }

    // Places.

    fn temp(&mut self) -> Option<u16> {
        let at = self.top;
        self.top += 1;
        self.code.places = self.code.places.max(self.top);
        (self.top < MOST_PLACES).then_some(at as u16)
    }
    fn local(&mut self, name: ImmutableString) -> Option<u16> {
        let place = self.temp()?;
        self.locals.push(Local {
            name,
            place,
            constant: false,
        });
        Some(place)
    }
    /// The variables after these are gone.
    fn forget(&mut self, locals: usize, top: usize) {
        if self.locals.len() > locals {
            let last = self.locals.last().map_or(0, |l| usize::from(l.place) + 1);
            self.clear(top, last);
            self.locals.truncate(locals);
        }
        self.top = top;
    }
    fn clear(&mut self, from: usize, until: usize) {
        if until > from {
            let (from, until) = (from as u16, until as u16);
            self.emit(Op::Clear { from, until }, Position::NONE);
        }
    }
    fn named(&self, expr: &Expr) -> Option<Named> {
        let Expr::Variable(v, short, ..) = expr else {
            return Some(Named::No);
        };
        if !v.2.is_empty() {
            return Some(Named::Fixed);
        }
        let index = match short {
            Some(n) => usize::from(n.get()),
            None => v.0.map_or(0, |n| n.get()),
        };
        if index == 0 {
            // What an anonymous function takes from outside is one of its parameters, and goes by its name
            let found = self.locals.iter().rposition(|l| l.name == v.1);
            return Some(found.map_or(Named::Other, Named::Here));
        }
        let i = self.locals.len().checked_sub(index)?;
        (self.locals[i].name == v.1).then_some(Named::Here(i))
    }
    /// Can this expression change the variable in this place?
    fn touches(&self, expr: &Expr, place: u16) -> bool {
        let is = |e: &Expr| match self.named(e) {
            Some(Named::Here(i)) => self.locals[i].place == place,
            Some(_) => false,
            None => true,
        };
        let any = |list: &[Expr]| list.iter().any(|e| self.touches(e, place));
        match expr {
            Expr::DynamicConstant(..)
            | Expr::BoolConstant(..)
            | Expr::IntegerConstant(..)
            | Expr::FloatConstant(..)
            | Expr::CharConstant(..)
            | Expr::StringConstant(..)
            | Expr::Unit(..)
            | Expr::Variable(..)
            | Expr::ThisPtr(..)
            | Expr::Property(..) => false,
            Expr::InterpolatedString(x, ..) | Expr::Array(x, ..) => any(x),
            Expr::Map(x, ..) => x.0.iter().any(|(_, e)| self.touches(e, place)),
            Expr::And(x, ..) | Expr::Or(x, ..) | Expr::Coalesce(x, ..) => any(x),
            Expr::FnCall(x, ..) => {
                x.op_token.is_none() && x.args.first().map_or(false, is) || any(&x.args)
            }
            Expr::Dot(..) | Expr::Index(..) => match split(expr) {
                Some((root, parts)) => {
                    is(root) && parts.iter().any(|p| p.method().is_some())
                        || self.touches(root, place)
                        || parts.iter().any(|p| any(p.values()))
                }
                None => true,
            },
            _ => true,
        }
    }

    // Values.

    fn value(&mut self, value: Dynamic) -> Option<u16> {
        let same = |v: &Dynamic| match (&v.0, &value.0) {
            (Union::Unit(..), Union::Unit(..)) => true,
            (Union::Bool(a, ..), Union::Bool(b, ..)) => a == b,
            (Union::Int(a, ..), Union::Int(b, ..)) => a == b,
            (Union::Float(a, ..), Union::Float(b, ..)) => a.to_bits() == b.to_bits(),
            (Union::Char(a, ..), Union::Char(b, ..)) => a == b,
            (Union::Str(a, ..), Union::Str(b, ..)) => a.as_str() == b.as_str(),
            _ => false,
        };
        let recent = self.code.values.len().saturating_sub(64);
        let at = match self.code.values[recent..].iter().position(same) {
            Some(i) if value.tag() == 0 => small(recent + i)?,
            _ => push(&mut self.code.values, value)?,
        };
        (at < ONCE).then_some(at | CONSTANT)
    }
    /// Gives `()` to who wants it.
    fn unit(&mut self, want: Want) -> Option<()> {
        match want {
            Want::Nothing => (),
            Want::At(to) => {
                let from = self.value(Dynamic::UNIT)?;
                self.emit(Op::Copy { to, from }, Position::NONE);
            }
            Want::Return => {
                let value = self.value(Dynamic::UNIT)?;
                let live = small(self.top)?;
                self.end(Op::Return { value, live }, Position::NONE);
            }
        }
        Some(())
    }
    /// What a step reads for this expression. `later`: what is evaluated between now and that step.
    fn operand(&mut self, expr: &Expr, later: &[&Expr]) -> Option<u16> {
        if let Some(value) = ready(expr) {
            return self.value(value);
        }
        if let Named::Here(i) = self.named(expr)? {
            let place = self.locals[i].place;
            if !later.iter().any(|e| self.touches(e, place)) {
                return Some(place);
            }
        }
        let t = self.temp()?;
        self.put(expr, t)?;
        Some(t | ONCE)
    }
    /// The values of these, in places that follow each other. Gives the first place.
    fn in_line<'e>(&mut self, list: impl IntoIterator<Item = &'e Expr>) -> Option<u16> {
        let first = small(self.top)?;
        for expr in list {
            let t = self.temp()?;
            self.put(expr, t)?;
        }
        Some(first)
    }
    /// Evaluates for what it does, and not for its value.
    fn run(&mut self, expr: &Expr) -> Option<()> {
        let top = self.top;
        match expr {
            Expr::FnCall(x, pos) => self.call(x, *pos, NOWHERE)?,
            Expr::Dot(..) | Expr::Index(..)
                if split(expr)?.1.last().map_or(false, |p| p.method().is_some()) =>
            {
                self.path(expr, NOWHERE, None)?
            }
            Expr::Stmt(x) => self.block(x.statements(), Want::Nothing)?,
            _ if ready(expr).is_some() || matches!(self.named(expr)?, Named::Here(_)) => (),
            _ => {
                let t = self.temp()?;
                self.put(expr, t)?;
                let (from, until) = (t, t + 1);
                self.emit(Op::Clear { from, until }, Position::NONE);
            }
        }
        self.top = top;
        Some(())
    }
    fn give(&mut self, expr: &Expr, want: Want) -> Option<()> {
        match (want, expr) {
            (Want::Nothing, _) => self.run(expr),
            (Want::At(to), _) => self.put(expr, to),
            (Want::Return, Expr::Stmt(x)) => self.block(x.statements(), want),
            (Want::Return, _) => {
                let (top, live) = (self.top, small(self.top)?);
                let value = self.operand(expr, &[])?;
                self.end(Op::Return { value, live }, expr.position());
                self.top = top;
                Some(())
            }
        }
    }
    /// The value goes to a place. It is written when nothing of the expression is left to evaluate: the place can be a variable
    /// that the expression reads.
    fn put(&mut self, expr: &Expr, to: u16) -> Option<()> {
        if self.dead {
            return Some(());
        }
        let (top, pos) = (self.top, expr.position());

        if let Some(value) = ready(expr) {
            let from = self.value(value)?;
            self.emit(Op::Copy { to, from }, pos);
            return Some(());
        }
        match expr {
            Expr::Variable(..) => {
                let op = match self.named(expr)? {
                    Named::Here(i) => Op::Copy {
                        to,
                        from: self.locals[i].place,
                    },
                    _ => Op::Find {
                        to,
                        name: push(&mut self.code.finds, expr.clone())?,
                    },
                };
                self.emit(op, pos);
            }
            Expr::ThisPtr(..) => {
                self.code.uses_this = true;
                self.emit(Op::GetSelf { to }, pos);
            }
            Expr::InterpolatedString(x, ..) => {
                let (first, count) = (self.in_line(&**x)?, small(x.len())?);
                let node = self.node(expr)?;
                self.emit(
                    Op::Text {
                        to,
                        first,
                        count,
                        node,
                    },
                    pos,
                );
            }
            Expr::Array(x, ..) => {
                let (first, count) = (self.in_line(&**x)?, small(x.len())?);
                let node = self.node(expr)?;
                self.emit(
                    Op::List {
                        to,
                        first,
                        count,
                        node,
                    },
                    pos,
                );
            }
            Expr::Map(x, ..) => {
                let first = self.in_line(x.0.iter().map(|(_, e)| e))?;
                let record = Record {
                    map: x.1.clone(),
                    keys: x.0.iter().enumerate().map(|(i, (key, _))| (key.name.clone(), Place::at(i))).collect(),
                    node: self.number(expr)?,
                };
                let record = push(&mut self.code.records, record)?;
                self.emit(Op::Record { to, first, record }, pos);
            }
            Expr::And(..) | Expr::Or(..) => {
                let (yes, no) = (self.value(Dynamic::TRUE)?, self.value(Dynamic::FALSE)?);
                let mut list = Vec::new();
                self.jump(expr, false, &mut list)?;
                self.emit(Op::Copy { to, from: yes }, pos);
                let done = self.end(Op::Jump { go: 0 }, pos);
                self.patch(list)?;
                self.emit(Op::Copy { to, from: no }, pos);
                self.patch([done])?;
            }
            Expr::Coalesce(x, ..) => {
                // The next one can read the variable
                let known = |l: &Local| to == l.place | VARIABLE;
                let at = if self.locals.iter().any(known) {
                    self.temp()?
                } else {
                    to
                };
                let mut done = Vec::new();
                for (i, e) in x.iter().enumerate() {
                    self.put(e, at)?;
                    if i + 1 < x.len() {
                        let a = at & PLACE;
                        let op = Op::IfUnit {
                            when: false,
                            a,
                            go: 0,
                        };
                        done.push(self.emit(op, pos));
                    }
                }
                self.patch(done)?;
                if at != to {
                    let from = at | ONCE;
                    self.emit(Op::Copy { to, from }, pos);
                }
            }
            Expr::Stmt(x) => self.block(x.statements(), Want::At(to))?,
            Expr::FnCall(x, pos) => self.call(x, *pos, to)?,
            Expr::Dot(..) | Expr::Index(..) => self.path(expr, to, None)?,
            _ => return None,
        }
        self.top = top;
        Some(())
    }
    fn number(&self, expr: &Expr) -> Option<u32> {
        self.numbers.get(&(expr as *const Expr as usize)).copied()
    }
    fn node(&mut self, expr: &Expr) -> Option<u16> {
        let number = self.number(expr)?;
        push(&mut self.code.nodes, number)
    }
    /// Goes on somewhere else when the answer is `when`.
    fn jump(&mut self, expr: &Expr, when: bool, list: &mut Vec<usize>) -> Option<()> {
        if self.dead {
            return Some(());
        }
        let (top, pos) = (self.top, expr.position());
        match expr {
            Expr::BoolConstant(b, ..) => {
                if *b == when {
                    let at = self.end(Op::Jump { go: 0 }, pos);
                    list.push(at);
                }
            }
            Expr::And(x, ..) | Expr::Or(x, ..) => {
                // One that decides it all
                let ends = matches!(expr, Expr::Or(..));
                if when == ends {
                    for e in x.iter() {
                        self.jump(e, when, list)?;
                    }
                } else {
                    let (last, first) = x.split_last()?;
                    let mut skip = Vec::new();
                    for e in first {
                        self.jump(e, ends, &mut skip)?;
                    }
                    self.jump(last, when, list)?;
                    self.patch(skip)?;
                }
            }
            Expr::FnCall(x, pos) if x.op_token == Some(Token::Bang) && x.args.len() == 1 => {
                let a = self.operand(&x.args[0], &[])?;
                let site = self.site(x, 1)?;
                let op = Op::IfNot {
                    when,
                    a,
                    site,
                    go: 0,
                };
                let at = self.emit(op, *pos);
                list.push(at);
            }
            Expr::FnCall(x, pos) if is_comparison(x) => {
                let a = self.operand(&x.args[0], &[&x.args[1]])?;
                let b = self.operand(&x.args[1], &[])?;
                let (site, go) = (self.site(x, 2)?, 0);
                let op = match x.op_token {
                    Some(Token::EqualsTo) => Op::IfEqual { when, a, b, site, go },
                    Some(Token::NotEqualsTo) => Op::IfDifferent { when, a, b, site, go },
                    Some(Token::LessThan) => Op::IfLess { when, a, b, site, go },
                    Some(Token::LessThanEqualsTo) => Op::IfLessEqual { when, a, b, site, go },
                    Some(Token::GreaterThan) => Op::IfGreater { when, a, b, site, go },
                    _ => Op::IfGreaterEqual { when, a, b, site, go },
                };
                let at = self.emit(op, *pos);
                list.push(at);
            }
            _ => {
                let a = self.operand(expr, &[])?;
                let at = self.emit(Op::If { when, a, go: 0 }, pos);
                list.push(at);
            }
        }
        self.top = top;
        Some(())
    }

    // Calls.

    fn site(&mut self, x: &FnCallExpr, count: usize) -> Option<u16> {
        let usual = !x.hashes.is_native_only() && !has_rules(&x.name);
        let site = Site {
            name: x.name.clone(),
            hashes: x.hashes,
            script: usual.then(|| x.hashes.script()),
            token: x.op_token.clone(),
            namespace: x.namespace.clone(),
            count: small(count)?,
            first: x.args.first().map_or(Position::NONE, Expr::position),
        };
        let same = |s: &Site| {
            s.name == site.name
                && s.hashes == site.hashes
                && s.token == site.token
                && s.count == site.count
                && s.namespace.is_empty()
                && site.namespace.is_empty()
                && (s.token.is_some() || s.first == site.first)
        };
        match self.code.sites.iter().position(same) {
            Some(i) => small(i),
            None => push(&mut self.code.sites, site),
        }
    }
    fn call(&mut self, x: &FnCallExpr, pos: Position, to: u16) -> Option<()> {
        if x.capture_parent_scope {
            return None;
        }
        if x.op_token.is_some() {
            if to != NOWHERE {
                return self.operator(x, pos, to);
            }
            let t = self.temp()?;
            self.operator(x, pos, t)?;
            self.clear(usize::from(t), usize::from(t) + 1);
            return Some(());
        }
        if !x.is_qualified() && is_special(&x.name, x.args.len()) {
            return None;
        }
        // The first value is the variable itself, when it is one
        let (mut root, mut find) = (None, false);
        match x.args.first() {
            Some(Expr::ThisPtr(..)) => {
                self.code.uses_this = true;
                root = Some(THIS);
            }
            Some(e @ Expr::Variable(..)) => match self.named(e)? {
                Named::Here(i) => root = Some(self.locals[i].place),
                Named::Fixed => find = true,
                // The function can change it
                _ => return None,
            },
            _ => (),
        }
        let first = if find {
            // And another name is looked for after the other values
            let first = self.temp()?;
            let _ = self.in_line(&x.args[1..])?;
            self.put(&x.args[0], first)?;
            first
        } else {
            if root.is_some() {
                // For the copy of the variable, when the function is one of a script
                let _ = self.temp()?;
            }
            self.in_line(&x.args[usize::from(root.is_some())..])?
        };
        let site = self.site(x, x.args.len() - usize::from(root.is_some()))?;
        self.emit(
            match (root, x.is_qualified()) {
                (None, false) => Op::Call { to, site, first },
                (None, true) => Op::CallIn { to, site, first },
                (Some(root), false) => Op::CallOn {
                    to,
                    site,
                    first,
                    root,
                },
                (Some(root), true) => Op::CallInOn {
                    to,
                    site,
                    first,
                    root,
                },
            },
            pos,
        );
        Some(())
    }
    fn operator(&mut self, x: &FnCallExpr, pos: Position, to: u16) -> Option<()> {
        let op = match &*x.args {
            [a] => {
                let a = self.operand(a, &[])?;
                let site = self.site(x, 1)?;
                match x.op_token.as_ref()? {
                    Token::Bang => Op::Not { to, a, site },
                    Token::Minus | Token::UnaryMinus => Op::Negate { to, a, site },
                    _ => Op::Unary { to, a, site },
                }
            }
            [a, b] => {
                let a = self.operand(a, &[b])?;
                let b = self.operand(b, &[])?;
                let site = self.site(x, 2)?;
                match x.op_token.as_ref()? {
                    Token::Plus => Op::Add { to, a, b, site },
                    Token::Minus => Op::Subtract { to, a, b, site },
                    Token::Multiply => Op::Multiply { to, a, b, site },
                    Token::Divide => Op::Divide { to, a, b, site },
                    Token::EqualsTo => Op::Equal { to, a, b, site },
                    Token::NotEqualsTo => Op::Different { to, a, b, site },
                    Token::LessThan => Op::Less { to, a, b, site },
                    Token::LessThanEqualsTo => Op::LessEqual { to, a, b, site },
                    Token::GreaterThan => Op::Greater { to, a, b, site },
                    Token::GreaterThanEqualsTo => Op::GreaterEqual { to, a, b, site },
                    _ => Op::Binary { to, a, b, site },
                }
            }
            _ => return None,
        };
        self.emit(op, pos);
        Some(())
    }

    // Paths.

    /// Reads a path, or writes a value in it.
    fn path(&mut self, expr: &Expr, to: u16, write: Option<(&OpAssignment, &Expr)>) -> Option<()> {
        let (root_expr, parts) = split(expr)?;
        let methods = parts.iter().filter(|p| p.method().is_some()).count();
        // After a method, a `?` would have to leave the rest of the path out
        let last = parts.last().map_or(false, |p| p.method().is_some());
        if methods > 0 && parts.iter().any(|p| p.null) && !(methods == 1 && last) {
            return None;
        }

        // What is written comes first, then what is between the links, and the root is the last one.
        let changes = methods > 0 || write.is_some();
        let mut later: Vec<&Expr> = parts.iter().flat_map(Part::values).collect();
        let (mut root, mut other) = (THIS, false);
        match root_expr {
            Expr::ThisPtr(..) => self.code.uses_this = true,
            _ => match self.named(root_expr)? {
                Named::Here(i) if write.is_some() && methods == 0 && self.locals[i].constant => {
                    return None
                }
                Named::Here(i) => root = self.locals[i].place,
                // What changes is the variable itself
                Named::Other if changes => return None,
                Named::Fixed if write.is_some() && methods == 0 => return None,
                _ => {
                    root = self.temp()? | ONCE;
                    other = true;
                    later.push(root_expr);
                }
            },
        }
        // The root is not in its place while it changes
        let aside = |me: &mut Self, a: u16, pos: Position| {
            if !changes || a != root {
                return Some(a);
            }
            let t = me.temp()?;
            me.emit(Op::Copy { to: t, from: a }, pos);
            Some(t | ONCE)
        };
        let value = match write {
            Some((_, value)) => {
                let a = self.operand(value, &later)?;
                aside(self, a, value.position())?
            }
            None => 0,
        };
        let mut given = Vec::with_capacity(parts.len());
        let mut later = &later[..];
        for p in &parts {
            later = &later[p.values().len()..];
            given.push(if p.method().is_some() {
                self.in_line(p.values())?
            } else if let [index] = p.values() {
                let a = self.operand(index, later)?;
                aside(self, a, index.position())?
            } else {
                0
            });
        }
        if other {
            self.put(root_expr, root & PLACE)?;
        }

        // Up to each method, and then the rest
        let mut start = 0;
        for (i, p) in parts.iter().enumerate() {
            let Some((f, pos)) = p.method() else { continue };
            let path = self.links(expr, root, &parts[start..=i], &given[start..=i])?;
            let site = self.site(f, f.args.len())?;
            let first = given[i];
            let to = if i + 1 == parts.len() {
                to
            } else {
                self.temp()?
            };
            self.emit(
                Op::Method {
                    to,
                    site,
                    first,
                    path,
                },
                pos,
            );
            root = to | ONCE;
            start = i + 1;
        }
        let (parts, given) = (&parts[start..], &given[start..]);
        let Some(p) = parts.first() else {
            return Some(());
        };
        let path = self.links(expr, root, parts, given)?;
        // A single link has a step of its own
        let single = parts.len() == 1 && !p.null;
        let name = match p.item {
            Expr::Property(x, ..) if single && p.dot => Some(self.name(&x.2, &x.3)?),
            _ => None,
        };
        let index = (single && !p.dot && root != THIS).then(|| given[0]);

        let (op, pos) = match write {
            None => (
                match (name, index) {
                    (Some(name), _) if root == THIS => Op::GetThis { to, name, path },
                    (Some(name), _) => Op::GetProperty {
                        to,
                        root,
                        name,
                        path,
                    },
                    (_, Some(index)) => Op::GetItem {
                        to,
                        root,
                        index,
                        path,
                    },
                    _ => Op::GetPath { to, path },
                },
                expr.position(),
            ),
            Some((op, _)) if op.is_op_assignment() => {
                let (pos, op) = (op.position(), self.change(op, root_expr.position())?);
                (
                    match name {
                        Some(name) if root == THIS => Op::ChangeThis {
                            name,
                            value,
                            op,
                            path,
                        },
                        _ => Op::ChangePath { path, value, op },
                    },
                    pos,
                )
            }
            Some((op, _)) => (
                match (name, index) {
                    (Some(name), _) if root == THIS => Op::SetThis { name, value, path },
                    (Some(name), _) => Op::SetProperty {
                        root,
                        name,
                        value,
                        path,
                    },
                    (_, Some(index)) => Op::SetItem {
                        root,
                        index,
                        value,
                        path,
                    },
                    _ => Op::SetPath { path, value },
                },
                op.position(),
            ),
        };
        self.emit(op, pos);
        Some(())
    }
    fn change(&mut self, op: &OpAssignment, root: Position) -> Option<u16> {
        let op = op.clone();
        push(&mut self.code.ops, Change { op, root })
    }
    fn name(&mut self, name: &ImmutableString, place: &Place) -> Option<u16> {
        let (name, place) = (name.clone(), place.clone());
        push(&mut self.code.names, Name { name, place })
    }
    /// These links of a path. A method at the end is not one of them, but it is in its part of the tree.
    fn links(&mut self, whole: &Expr, root: u16, parts: &[Part], given: &[u16]) -> Option<u16> {
        let mut links = Vec::with_capacity(parts.len());
        for (p, index) in parts.iter().zip(given) {
            let null = p.null;
            links.push(match p.item {
                _ if p.method().is_some() => break,
                Expr::Property(x, ..) if p.dot => Link::Property {
                    name: self.name(&x.2, &x.3)?,
                    null,
                },
                _ => Link::Item {
                    index: *index,
                    null,
                },
            });
        }
        let once = |l: &Link| matches!(l, Link::Item { index, .. } if index & (ONCE | CONSTANT) == ONCE);
        let path = Path {
            root,
            empties: links.iter().any(once),
            free: small(self.top)?,
            links: links.into(),
            null: parts.last().map_or(false, |p| p.null && p.method().is_some()),
            whole: self.number(whole)?,
            node: self.number(parts.first()?.node)?,
            count: small(parts.len())?,
            tree: OnceCell::new(),
        };
        push(&mut self.code.paths, path)
    }

    // Statements.

    fn block(&mut self, list: &[Stmt], want: Want) -> Option<()> {
        let (locals, top) = (self.locals.len(), self.top);
        let Some((last, first)) = list.split_last() else {
            return self.unit(want);
        };
        for s in first {
            self.statement(s, Want::Nothing)?;
        }
        self.statement(last, want)?;
        self.forget(locals, top);
        Some(())
    }
    fn statement(&mut self, stmt: &Stmt, want: Want) -> Option<()> {
        if self.dead {
            // What comes after a `return` never runs
            return Some(());
        }
        let top = self.top;
        match stmt {
            Stmt::Noop(..) => self.unit(want)?,
            Stmt::Expr(e) => self.give(e, want)?,
            Stmt::Block(x) => self.block(x.statements(), want)?,
            Stmt::FnCall(x, pos) => match want {
                Want::Nothing => self.call(x, *pos, NOWHERE)?,
                Want::At(to) => self.call(x, *pos, to)?,
                Want::Return => {
                    let (live, t) = (small(top)?, self.temp()?);
                    self.call(x, *pos, t)?;
                    let value = t | ONCE;
                    self.end(Op::Return { value, live }, *pos);
                }
            },
            Stmt::Assignment(x) => {
                let (op, BinaryExpr { lhs, rhs }) = &**x;
                self.assign(op, lhs, rhs)?;
                self.unit(want)?;
            }
            Stmt::Var(x, options, pos) => {
                let (name, expr, index) = &**x;
                if options.contains(ASTFlags::EXPORTED) {
                    return None;
                }
                let constant = options.contains(ASTFlags::CONSTANT);
                let (i, place) = match index {
                    // Another one with the same name takes its place
                    Some(n) => {
                        let i = self.locals.len().checked_sub(n.get())?;
                        if self.locals[i].name != name.name {
                            return None;
                        }
                        (i, self.locals[i].place)
                    }
                    None => (self.locals.len(), self.temp()?),
                };
                self.put(expr, place | VARIABLE)?;
                if constant {
                    self.emit(Op::Fix { place }, *pos);
                }
                if i == self.locals.len() {
                    self.locals.push(Local {
                        name: name.name.clone(),
                        place,
                        constant,
                    });
                    self.top = usize::from(place) + 1;
                } else {
                    self.locals[i].constant = constant;
                    self.top = top;
                }
                return self.unit(want);
            }
            Stmt::If(x, ..) => {
                let FlowControl { expr, body, branch } = &**x;
                let mut no = Vec::new();
                self.jump(expr, false, &mut no)?;
                self.block(body.statements(), want)?;
                if branch.is_empty() && want == Want::Nothing {
                    self.patch(no)?;
                } else {
                    let done = self.end(Op::Jump { go: 0 }, Position::NONE);
                    self.patch(no)?;
                    self.block(branch.statements(), want)?;
                    self.patch([done])?;
                }
            }
            Stmt::Switch(x, ..) => self.switch(&x.0, &x.1, want)?,
            Stmt::While(x, ..) => {
                let FlowControl { expr, body, .. } = &**x;
                let start = self.here()?;
                // A `break` in the condition is for the loop around this one
                let mut out = Vec::new();
                if !matches!(expr, Expr::Unit(..)) {
                    self.jump(expr, false, &mut out)?;
                }
                self.enter(want, false);
                self.block(body.statements(), Want::Nothing)?;
                self.leave(start, out, body.position(), want)?;
            }
            Stmt::Do(x, options, ..) => {
                let FlowControl { expr, body, .. } = &**x;
                let start = self.here()?;
                self.enter(want, false);
                self.block(body.statements(), Want::Nothing)?;
                let l = self.loops.pop()?;
                let mut out = Vec::new();
                self.jump(expr, options.contains(ASTFlags::NEGATED), &mut out)?;
                self.loops.push(l);
                self.leave(start, out, body.position(), want)?;
            }
            Stmt::For(x, ..) => {
                let (item, counter, FlowControl { expr, body, .. }) = &**x;
                if body.is_empty() {
                    return None;
                }
                let value = self.operand(expr, &[])?;
                let node = self.node(expr)?;
                self.emit(Op::For { value, node }, expr.position());
                self.top = top;

                let locals = self.locals.len();
                self.enter(want, true);
                self.depth += 1;
                let counter = match counter {
                    Some(c) => self.local(c.name.clone())?,
                    None => NOWHERE,
                };
                let place = self.local(item.name.clone())?;
                self.loops.last_mut()?.body = self.top;

                let start = self.here()?;
                let op = Op::Next {
                    item: place,
                    counter,
                    go: 0,
                };
                let out = self.emit(op, item.pos);
                self.block(body.statements(), Want::Nothing)?;
                self.depth -= 1;
                self.next_turn(start, body.position())?;
                self.patch([out])?;
                self.forget(locals, top);
                self.unit(want)?;
                let l = self.loops.pop()?;
                self.patch(l.breaks)?;
            }
            Stmt::BreakLoop(expr, options, pos) => {
                let is_break = options.contains(ASTFlags::BREAK);
                let l = self.loops.last()?;
                let (want, items, caught) = (l.want, l.items, l.caught);
                let from = if is_break { l.places } else { l.body };
                match expr {
                    Some(e) => self.give(e, if is_break { want } else { Want::Nothing })?,
                    None if is_break => self.unit(want)?,
                    None => (),
                }
                // With the values of what was being evaluated
                self.clear(from, top);
                for _ in caught..self.caught {
                    self.emit(Op::Caught, *pos);
                }
                if is_break && items {
                    self.emit(Op::Leave, *pos);
                }
                let at = self.end(Op::Jump { go: 0 }, *pos);
                let l = self.loops.last_mut()?;
                if is_break {
                    l.breaks.push(at);
                } else {
                    l.again.push(at);
                }
            }
            Stmt::TryCatch(x, ..) => self.catch(x, want)?,
            Stmt::Return(expr, options, pos) => {
                let throws = options.contains(ASTFlags::BREAK);
                match expr {
                    Some(e) if throws => {
                        let value = self.operand(e, &[])?;
                        self.end(Op::Throw { value }, *pos);
                    }
                    Some(e) => self.give(e, Want::Return)?,
                    None if throws => {
                        let value = self.value(Dynamic::UNIT)?;
                        self.end(Op::Throw { value }, *pos);
                    }
                    None => self.unit(Want::Return)?,
                }
            }
            _ => return None,
        }
        self.top = top;
        Some(())
    }
    fn assign(&mut self, op: &OpAssignment, lhs: &Expr, rhs: &Expr) -> Option<()> {
        match lhs {
            Expr::Dot(..) | Expr::Index(..) => self.path(lhs, NOWHERE, Some((op, rhs))),
            Expr::Variable(..) => {
                let Named::Here(i) = self.named(lhs)? else {
                    return None;
                };
                let place = self.locals[i].place;
                if self.locals[i].constant {
                    return None;
                }
                if op.is_op_assignment() {
                    let mut value = self.operand(rhs, &[])?;
                    if value == place {
                        // It is not in its place while it changes
                        let to = self.temp()?;
                        self.emit(Op::Copy { to, from: value }, rhs.position());
                        value = to | ONCE;
                    }
                    let (pos, op) = (op.position(), self.change(op, lhs.position())?);
                    self.emit(Op::ChangeVariable { place, value, op }, pos);
                    Some(())
                } else {
                    self.put(rhs, place | VARIABLE)
                }
            }
            _ => None,
        }
    }
    fn enter(&mut self, want: Want, items: bool) {
        self.loops.push(Loop {
            want,
            breaks: Vec::new(),
            again: Vec::new(),
            places: self.top,
            body: self.top,
            items,
            caught: self.caught,
        });
    }
    /// The end of the body of a loop.
    fn next_turn(&mut self, start: u16, pos: Position) -> Option<()> {
        let again = std::mem::take(&mut self.loops.last_mut()?.again);
        self.patch(again)?;
        self.end(Op::Back { go: start }, pos);
        Some(())
    }
    /// The end of a loop without items.
    fn leave(&mut self, start: u16, out: Vec<usize>, pos: Position, want: Want) -> Option<()> {
        self.next_turn(start, pos)?;
        self.patch(out)?;
        self.unit(want)?;
        let l = self.loops.pop()?;
        self.patch(l.breaks)
    }
    fn switch(&mut self, expr: &Expr, sw: &SwitchCasesCollection, want: Want) -> Option<()> {
        let SwitchCasesCollection {
            expressions,
            cases,
            ranges,
            def_case,
        } = sw;
        let top = self.top;
        // Who looks at ranges reads it again
        let value = if ranges.is_empty() {
            self.operand(expr, &[])?
        } else {
            let t = self.temp()?;
            self.put(expr, t)?;
            t | ONCE
        };
        let table = small(self.code.switches.len())?;
        self.code.switches.push(Switch {
            cases: Default::default(),
            others: 0,
            not_hashable: 0,
        });
        self.end(
            Op::Switch {
                value,
                switch: table,
            },
            expr.position(),
        );

        // Where each body is wanted from: steps, and cases that go straight to it
        let mut bodies: Vec<(Vec<usize>, Vec<u64>)> = expressions.iter().map(|_| <_>::default()).collect();
        let mut others = Vec::new();
        let mut sorted: Vec<_> = cases.iter().collect();
        sorted.sort_unstable_by_key(|(hash, case)| (case.blocks.first().copied(), **hash));

        for (hash, case) in sorted {
            let (&first, _) = case.blocks.split_first()?;
            if matches!(expressions[first].lhs, Expr::BoolConstant(true, ..)) {
                bodies[first].1.push(*hash);
                continue;
            }
            let label = self.here()?;
            self.code.switches[usize::from(table)].cases.insert(*hash, label);
            self.dead = false;
            for &i in &case.blocks {
                self.jump(&expressions[i].lhs, true, &mut bodies[i].0)?;
            }
            others.push(self.end(Op::Jump { go: 0 }, Position::NONE));
        }

        let label = self.here()?;
        self.code.switches[usize::from(table)].others = label;
        self.dead = false;
        self.patch(others)?;
        for r in ranges {
            let range = push(&mut self.code.ranges, r.clone())?;
            let value = value & PLACE;
            let next = self.emit(
                Op::IfNotIn {
                    value,
                    range,
                    go: 0,
                },
                Position::NONE,
            );
            let i = r.index();
            self.jump(&expressions[i].lhs, true, &mut bodies[i].0)?;
            self.patch([next])?;
        }
        self.top = top;

        let label = self.here()?;
        self.code.switches[usize::from(table)].not_hashable = label;
        self.dead = false;
        match def_case {
            Some(i) => {
                let at = self.end(Op::Jump { go: 0 }, Position::NONE);
                bodies[*i].0.push(at);
            }
            None => self.unit(want)?,
        }
        let mut done = vec![self.end(Op::Jump { go: 0 }, Position::NONE)];

        for (block, (from, hashes)) in expressions.iter().zip(bodies) {
            if from.iter().all(|i| *i == NONE) && hashes.is_empty() {
                continue;
            }
            let label = self.here()?;
            for hash in hashes {
                self.code.switches[usize::from(table)].cases.insert(hash, label);
                self.dead = false;
            }
            self.patch(from)?;
            self.give(&block.rhs, want)?;
            done.push(self.end(Op::Jump { go: 0 }, Position::NONE));
        }
        self.patch(done)
    }
    fn catch(&mut self, x: &FlowControl, want: Want) -> Option<()> {
        let FlowControl {
            body,
            expr: name,
            branch,
        } = x;
        let (locals, top) = (self.locals.len(), self.top);

        let from = self.here()?;
        self.block(body.statements(), want)?;
        let done = self.end(Op::Jump { go: 0 }, Position::NONE);
        let until = self.here()?;
        self.dead = false;
        let variable = match name {
            Expr::Variable(v, ..) => self.local(v.1.clone())?,
            _ => NOWHERE,
        };
        let kind = Kind::Try {
            go: until,
            variable,
            places: small(top)?,
            loops: self.depth,
        };
        self.code.regions.push(Region { from, until, kind });

        self.caught += 1;
        self.block(branch.statements(), Want::Nothing)?;
        self.caught -= 1;
        let end = self.here()?;
        if end > until {
            self.code.regions.push(Region {
                from: until,
                until: end,
                kind: Kind::Catch,
            });
        }
        self.emit(Op::Caught, Position::NONE);
        self.forget(locals, top);
        self.unit(want)?;
        self.patch([done])
    }
}

fn is_comparison(x: &FnCallExpr) -> bool {
    x.args.len() == 2
        && matches!(
            x.op_token,
            Some(
                Token::EqualsTo
                    | Token::NotEqualsTo
                    | Token::LessThan
                    | Token::LessThanEqualsTo
                    | Token::GreaterThan
                    | Token::GreaterThanEqualsTo
            )
        )
}
