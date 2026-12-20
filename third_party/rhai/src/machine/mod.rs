//! Forja (`third_party/README.md`): the functions of a script in a shorter form, that runs faster.
//!
//! The evaluator walks the tree of the script: each value that it reads is looked for again and copied, and each small step is
//! a call of several functions. Here a function that is called more than once (or that has a loop) becomes a list of short
//! steps, with its variables and the values between them in numbered places of one list ([`compile`]), and [`run`] goes
//! through the steps one after the other.
//!
//! The rules of the language do not change. What is common and simple happens in the step itself; everything else goes through
//! the same functions that the tree uses, with the same values. A function with something that this form does not know stays
//! in the tree, whole.

mod code;
mod compile;
mod run;

#[cfg(any(
    feature = "no_index",
    feature = "no_object",
    feature = "no_float",
    feature = "no_function",
    feature = "no_module",
    feature = "no_closure",
    feature = "no_ast",
    feature = "no_std",
    feature = "unchecked",
    feature = "debugging",
    feature = "grain",
    feature = "decimal",
))]
compile_error!("`machine` knows only the whole language: no `no_*`, `unchecked`, `debugging`, `grain` or `decimal`");

pub use code::Code;
pub(crate) use run::run;

use crate::ast::{ASTNode, Expr, Stmt, StmtBlock};
use crate::eval::GlobalRuntimeState;
use crate::func::{FnCallArgs, ScriptFuncDef};
use crate::{Dynamic, Engine, OnceCell};
use std::{
    fmt,
    sync::atomic::{AtomicU8, Ordering},
};

/// Where a function keeps its short form.
#[derive(Default)]
pub struct Slot {
    /// How many times it was called before it got one.
    calls: AtomicU8,
    /// `None`: it stays in the tree.
    code: OnceCell<Option<Box<Code>>>,
}

impl Clone for Slot {
    /// Who copies a function may change it next.
    #[inline(always)]
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl fmt::Debug for Slot {
    #[cold]
    #[inline(never)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Slot")
    }
}

impl Slot {
    /// The short form of a function, for a call with these values. `None`: this call goes through the tree.
    #[inline]
    pub(crate) fn get(
        &self,
        global: &GlobalRuntimeState,
        body: &StmtBlock,
        def: &ScriptFuncDef,
        this: Option<&Dynamic>,
        args: &FnCallArgs,
    ) -> Option<&Code> {
        if !global.compiled || global.always_search_scope {
            return None;
        }
        let code = match self.code.get() {
            Some(code) => code.as_deref()?,
            None => self.first(body, def)?,
        };
        // A value that somebody else can change at any time has its own rules
        let usual = match this {
            Some(this) => !this.is_shared() && !this.is_read_only(),
            None => !code.uses_this,
        };
        (usual && args.iter().all(|a| !a.is_shared())).then_some(code)
    }

    /// The short form, if it is there already.
    #[inline(always)]
    pub(crate) fn ready(&self) -> Option<&Code> {
        self.code.get()?.as_deref()
    }

    #[cold]
    #[inline(never)]
    fn first(&self, body: &StmtBlock, def: &ScriptFuncDef) -> Option<&Code> {
        if self.calls.fetch_add(1, Ordering::Relaxed) == 0 && !has_loop(body) {
            return None;
        }
        self.code
            .get_or_init(|| compile::function(body, def).map(Box::new))
            .as_deref()
    }

    /// The short form, made now if it was not yet.
    #[cfg(feature = "internals")]
    #[must_use]
    pub fn code(&self, def: &ScriptFuncDef) -> Option<&Code> {
        let crate::func::ScriptFuncPayload::Statements(ref body) = def.body;
        self.code
            .get_or_init(|| compile::function(body, def).map(Box::new))
            .as_deref()
    }
}

/// Is there something in it that repeats?
fn has_loop(body: &StmtBlock) -> bool {
    let path = &mut Vec::new();
    !body.iter().all(|s| {
        s.walk(path, &mut |path| {
            !matches!(
                path.last(),
                Some(ASTNode::Stmt(
                    Stmt::For(..) | Stmt::While(..) | Stmt::Do(..)
                ))
            )
        })
    })
}

/// The expressions of a function, in the order that never changes.
fn each_expr<'a>(body: &'a StmtBlock, mut f: impl FnMut(&Expr, u32) -> bool) {
    let (path, mut count) = (&mut Vec::new(), 0);
    for s in body {
        let more = s.walk(path, &mut |path| {
            let Some(ASTNode::Expr(e)) = path.last() else {
                return true;
            };
            count += 1;
            f(e, count - 1)
        });
        if !more {
            return;
        }
        path.clear();
    }
}

impl Engine {
    /// Are the functions of the scripts run in their short form, with the settings of now?
    #[inline]
    #[must_use]
    pub(crate) fn runs_compiled(&self) -> bool {
        let holds = |limit: usize, ready: usize| limit == 0 || limit >= ready;

        self.compiled_functions()
            && self.fast_operators()
            && self.progress.is_none()
            && self.resolve_var.is_none()
            && self.def_var_filter.is_none()
            && !self.fail_on_invalid_map_property()
            && self.max_variables() == usize::MAX
            && holds(self.max_array_size(), compile::READY.0)
            && holds(self.max_map_size(), compile::READY.1)
            && holds(self.max_string_size(), compile::READY.2)
            && self.no_callbacks()
            && code::type_names().iter().all(|(t, name)| self.map_type_name(t) == *name)
    }
    #[cfg(feature = "internals")]
    #[inline(always)]
    fn no_callbacks(&self) -> bool {
        self.missing_function.is_none()
            && self.invalid_array_index.is_none()
            && self.missing_map_property.is_none()
    }
    #[cfg(not(feature = "internals"))]
    #[inline(always)]
    fn no_callbacks(&self) -> bool {
        true
    }
}
