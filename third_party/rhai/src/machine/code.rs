//! The short form of a function.

use crate::ast::{ASTFlags, Expr, OpAssignment, StmtBlock};
use crate::eval::RangeCase;
use crate::func::{FnCallHashes, StraightHashMap};
use crate::module::Namespace;
use crate::types::map::{Map, Place};
use crate::types::Token;
use crate::{Dynamic, ImmutableString, OnceCell, Position};

// What a step reads: the number of a place, with one of these on top.

/// A constant of the function.
pub const CONSTANT: u16 = 0x8000;
/// A value between steps: who reads it leaves the place empty, or else a list that nobody needs any more would make the next
/// change of the same list copy it.
pub const ONCE: u16 = 0x4000;
/// The part with the number.
pub const PLACE: u16 = 0x3fff;

// Where a step writes: the number of a place.

/// It is a variable, that can be changed.
pub const VARIABLE: u16 = 0x8000;
/// Nobody wants the result.
pub const NOWHERE: u16 = 0x3ffe;
/// As the root of a path: `this`.
pub const THIS: u16 = 0x3fff;
/// The places that a function can have.
pub const MOST_PLACES: usize = 0x3f00;

/// One step, and where it is in the script.
#[derive(Debug, Clone, Copy)]
pub struct Step {
    pub op: Op,
    pub pos: Position,
}

/// `to`: where the result goes. `a`, `b`, `from`, `value`: what is read. `go`: the number of the next step.
#[derive(Debug, Clone, Copy)]
pub enum Op {
    Copy { to: u16, from: u16 },
    /// The variable is a constant from now on.
    Fix { place: u16 },
    /// Empties the places of variables that are gone.
    Clear { from: u16, until: u16 },
    GetSelf { to: u16 },

    Add { to: u16, a: u16, b: u16, site: u16 },
    Subtract { to: u16, a: u16, b: u16, site: u16 },
    Multiply { to: u16, a: u16, b: u16, site: u16 },
    Divide { to: u16, a: u16, b: u16, site: u16 },
    Equal { to: u16, a: u16, b: u16, site: u16 },
    Different { to: u16, a: u16, b: u16, site: u16 },
    Less { to: u16, a: u16, b: u16, site: u16 },
    LessEqual { to: u16, a: u16, b: u16, site: u16 },
    Greater { to: u16, a: u16, b: u16, site: u16 },
    GreaterEqual { to: u16, a: u16, b: u16, site: u16 },
    /// Any other operator between two values.
    Binary { to: u16, a: u16, b: u16, site: u16 },
    Not { to: u16, a: u16, site: u16 },
    Negate { to: u16, a: u16, site: u16 },
    Unary { to: u16, a: u16, site: u16 },

    // These go on at `go` when the answer is `when`.
    IfEqual { when: bool, a: u16, b: u16, site: u16, go: u16 },
    IfDifferent { when: bool, a: u16, b: u16, site: u16, go: u16 },
    IfLess { when: bool, a: u16, b: u16, site: u16, go: u16 },
    IfLessEqual { when: bool, a: u16, b: u16, site: u16, go: u16 },
    IfGreater { when: bool, a: u16, b: u16, site: u16, go: u16 },
    IfGreaterEqual { when: bool, a: u16, b: u16, site: u16, go: u16 },
    If { when: bool, a: u16, go: u16 },
    IfNot { when: bool, a: u16, site: u16, go: u16 },
    /// When the value is `()`, or when it is not. The value stays.
    IfUnit { when: bool, a: u16, go: u16 },
    Jump { go: u16 },
    /// To an earlier step: here is where a function that never ends is found out.
    Back { go: u16 },

    // `name`: in `Code::names`. `path`: the whole of it, for what is not simple.
    GetThis { to: u16, name: u16, path: u16 },
    GetProperty { to: u16, root: u16, name: u16, path: u16 },
    GetItem { to: u16, root: u16, index: u16, path: u16 },
    GetPath { to: u16, path: u16 },
    SetThis { name: u16, value: u16, path: u16 },
    SetProperty { root: u16, name: u16, value: u16, path: u16 },
    SetItem { root: u16, index: u16, value: u16, path: u16 },
    SetPath { path: u16, value: u16 },
    // `+=` and the others. `op`: in `Code::ops`.
    ChangeVariable { place: u16, value: u16, op: u16 },
    ChangeThis { name: u16, value: u16, op: u16, path: u16 },
    ChangePath { path: u16, value: u16, op: u16 },

    // The values for a function are in the places from `first` on.
    Call { to: u16, site: u16, first: u16 },
    /// The first value is the variable `root`, or `this`, itself.
    CallOn { to: u16, site: u16, first: u16, root: u16 },
    /// A function of a module.
    CallIn { to: u16, site: u16, first: u16 },
    CallInOn { to: u16, site: u16, first: u16, root: u16 },
    /// `path`: up to the object.
    Method { to: u16, site: u16, first: u16, path: u16 },

    List { to: u16, first: u16, count: u16, node: u16 },
    Record { to: u16, first: u16, record: u16 },
    Text { to: u16, first: u16, count: u16, node: u16 },
    /// A name that is not a variable of the function, or one of a module.
    Find { to: u16, name: u16 },

    For { value: u16, node: u16 },
    /// `counter`: [`NOWHERE`] when there is none.
    Next { item: u16, counter: u16, go: u16 },
    /// Leaves the last `for` before its end.
    Leave,
    Switch { value: u16, switch: u16 },
    /// Goes on when the value is not in the range.
    IfNotIn { value: u16, range: u16, go: u16 },
    Throw { value: u16 },
    /// The end of a `catch`.
    Caught,
    /// `live`: the places below this one can hold something.
    Return { value: u16, live: u16 },
}

impl Op {
    /// Where it goes on, when it is a step that can go somewhere else.
    pub fn go_mut(&mut self) -> Option<&mut u16> {
        match self {
            Self::IfEqual { go, .. }
            | Self::IfDifferent { go, .. }
            | Self::IfLess { go, .. }
            | Self::IfLessEqual { go, .. }
            | Self::IfGreater { go, .. }
            | Self::IfGreaterEqual { go, .. }
            | Self::If { go, .. }
            | Self::IfNot { go, .. }
            | Self::IfUnit { go, .. }
            | Self::IfNotIn { go, .. }
            | Self::Next { go, .. }
            | Self::Jump { go }
            | Self::Back { go } => Some(go),
            _ => None,
        }
    }
}

/// The name of a property.
#[derive(Debug, Clone)]
pub struct Name {
    pub name: ImmutableString,
    /// Where it was found the last time.
    pub place: Place,
}

/// A part of a path. `null`: written with a `?`, and the path ends there when the value is `()`.
#[derive(Debug, Clone, Copy)]
pub enum Link {
    Property { name: u16, null: bool },
    Item { index: u16, null: bool },
}

/// `root.a[i].b`, up to the last part, or up to the object of a method.
#[derive(Debug, Clone)]
pub struct Path {
    /// What a step reads, or [`THIS`].
    pub root: u16,
    /// Without the method, when there is one at the end.
    pub links: Box<[Link]>,
    /// The method at the end is written with a `?`.
    pub null: bool,
    /// An index is a value between steps.
    pub empties: bool,
    /// The places from this one on are free when a method is called: the values of the next ones can come after its own.
    pub free: u16,
    /// Where it is in the tree: the number of the whole chain, the number of the part that begins here, and how many links of it
    /// are in this path, with the method.
    pub whole: u32,
    pub node: u32,
    pub count: u16,
    /// The root and this part, as they are in the tree, when they were needed.
    pub tree: OnceCell<Box<(Expr, Expr)>>,
}

impl Path {
    /// The root and this part, as they are in the tree.
    #[inline]
    pub fn tree(&self, body: &StmtBlock) -> &(Expr, Expr) {
        self.tree.get_or_init(|| {
            let root = Code::node(body, self.whole, |e| match e {
                Expr::Dot(x, ..) | Expr::Index(x, ..) => x.lhs.clone(),
                _ => Expr::default(),
            });
            let mut part = Code::node(body, self.node, Expr::clone);
            cut(&mut part, self.count);
            Box::new((root, part))
        })
    }
}

/// Leaves only these links of a chain: the rest is for another step.
fn cut(chain: &mut Expr, links: u16) {
    let ends = chain.options().intersects(ASTFlags::BREAK);

    if let Expr::Dot(x, ..) | Expr::Index(x, ..) = chain {
        if links > 1 {
            cut(&mut x.rhs, links - 1);
        } else if !ends {
            if let Expr::Dot(y, ..) | Expr::Index(y, ..) = &mut x.rhs {
                let item = std::mem::take(&mut y.lhs);
                x.rhs = item;
            }
        }
    }
}

/// `+=` and the others.
#[derive(Debug, Clone)]
pub struct Change {
    pub op: OpAssignment,
    /// Where the name that changes is.
    pub root: Position,
}

impl Change {
    #[inline(always)]
    pub fn token(&self) -> &Token {
        self.op.get_op_assignment_info().expect("`+=` or another one").2
    }
}

/// The types that a method is usually called on: a map, a list, a text and the two numbers. By the name that they have here, and by
/// the one that scripts see.
pub fn type_names() -> [(&'static str, &'static str); 5] {
    use std::any::type_name;
    [
        (type_name::<crate::Map>(), "map"),
        (type_name::<crate::Array>(), "array"),
        (type_name::<ImmutableString>(), "string"),
        (type_name::<crate::INT>(), type_name::<crate::INT>()),
        (type_name::<crate::FLOAT>(), type_name::<crate::FLOAT>()),
    ]
}
/// What a method that is only for one of these types goes by, together with the function of that name.
pub fn types() -> &'static [u64; 5] {
    static HASHES: std::sync::OnceLock<[u64; 5]> = std::sync::OnceLock::new();
    HASHES.get_or_init(|| type_names().map(|(_, name)| crate::func::calc_typed_method_hash(0, name)))
}

/// A call, or an operator that is not a simple one.
#[derive(Debug, Clone)]
pub struct Site {
    pub name: ImmutableString,
    pub hashes: FnCallHashes,
    /// What a function of a script with this name goes by, if the language has no rules of its own for the name.
    pub script: Option<u64>,
    pub token: Option<Token>,
    pub namespace: Namespace,
    /// How many values it takes, without the one of `root`.
    pub count: u16,
    /// Where the first one is in the script.
    pub first: Position,
}

/// `#{…}`
#[derive(Debug, Clone)]
pub struct Record {
    /// With all the names, and no values.
    pub map: Map,
    pub keys: Box<[(ImmutableString, Place)]>,
    pub node: u32,
}

/// Where a `switch` goes on.
#[derive(Debug, Clone, Default)]
pub struct Switch {
    pub cases: StraightHashMap<u16>,
    /// None of them, and the ranges come next.
    pub others: u16,
    /// A value that cannot be one of them.
    pub not_hashable: u16,
}

/// Steps where an error does not leave the function.
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub from: u16,
    pub until: u16,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    /// The steps of a `try`.
    Try {
        go: u16,
        /// The variable with the error, or [`NOWHERE`].
        variable: u16,
        /// The first place that the `try` can have filled.
        places: u16,
        /// How many `for` are around it.
        loops: u16,
    },
    /// The steps of a `catch`: `throw;` there gives the first error again.
    Catch,
}

/// What a function was turned into.
#[derive(Debug, Clone, Default)]
pub struct Code {
    pub steps: Vec<Step>,
    pub values: Vec<Dynamic>,
    pub names: Vec<Name>,
    pub paths: Vec<Path>,
    pub sites: Vec<Site>,
    pub ops: Vec<Change>,
    pub records: Vec<Record>,
    pub switches: Vec<Switch>,
    pub ranges: Vec<RangeCase>,
    pub finds: Vec<Expr>,
    pub nodes: Vec<u32>,
    /// In the order that they end: the ones inside another come first.
    pub regions: Vec<Region>,
    /// How many places it needs.
    pub places: usize,
    pub uses_this: bool,
}

impl Code {
    /// How much memory it takes, more or less.
    #[cfg(feature = "internals")]
    #[must_use]
    pub fn bytes(&self) -> usize {
        use std::mem::size_of_val as size;

        let links: usize = self.paths.iter().map(|p| size(&*p.links)).sum();
        let keys: usize = self.records.iter().map(|r| size(&*r.keys)).sum();

        size(self)
            + size(&*self.steps)
            + size(&*self.values)
            + size(&*self.names)
            + size(&*self.paths)
            + size(&*self.sites)
            + size(&*self.ops)
            + size(&*self.records)
            + size(&*self.switches)
            + size(&*self.finds)
            + size(&*self.nodes)
            + size(&*self.regions)
            + links
            + keys
    }

    /// An expression of the function, by its number.
    #[cold]
    #[inline(never)]
    pub fn node<T>(body: &StmtBlock, number: u32, f: impl FnOnce(&Expr) -> T) -> T {
        let (mut f, mut result) = (Some(f), None);
        super::each_expr(body, |e, i| {
            if i == number {
                result = f.take().map(|f| f(e));
            }
            i != number
        });
        result.expect("the number of an expression of this function")
    }
}
