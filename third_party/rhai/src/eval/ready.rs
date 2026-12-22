//! Forja (`third_party/README.md`): the modules and the constants of a script, ready before one of its functions is called.

use super::{GlobalRuntimeState, SharedGlobalConstants};
use crate::ast::{ASTFlags, Expr, Stmt};
use crate::Engine;

/// What the statements outside the functions of a script do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outer {
    /// They can leave something else each time.
    Changes,
    /// Only constants, always the same.
    Constants,
    /// Modules too: the same as long as the modules are.
    Modules,
}

impl Outer {
    /// Modules by their name, and constants made only of what is written there, leave the same each time.
    pub fn of(statements: &[Stmt]) -> Self {
        let mut all = Self::Constants;

        for statement in statements {
            match statement {
                Stmt::Noop(..) => (),
                Stmt::Import(x, ..) if matches!(x.0, Expr::StringConstant(..)) => {
                    all = Self::Modules;
                }
                Stmt::Var(x, options, ..)
                    if options.intersects(ASTFlags::CONSTANT) && is_written(&x.1) => {}
                _ => return Self::Changes,
            }
        }
        all
    }
}

/// Does the value come only from what is written there, and from other constants?
fn is_written(expr: &Expr) -> bool {
    match expr {
        Expr::Array(x, ..) | Expr::InterpolatedString(x, ..) => x.iter().all(is_written),
        Expr::Map(x, ..) => x.0.iter().all(|(.., e)| is_written(e)),
        // `A * 2`
        Expr::FnCall(x, ..) => x.op_token.is_some() && x.args.iter().all(is_written),
        // Outside the functions there is nothing but constants
        Expr::Variable(..) => true,
        _ => expr.is_constant(),
    }
}

/// What the statements outside the functions of a script left.
#[derive(Debug, Clone)]
pub struct Ready {
    global: GlobalRuntimeState,
    /// With these modules: see [`ModuleResolver::version`][crate::ModuleResolver::version].
    pub version: u64,
    constants: Option<SharedGlobalConstants>,
    imports: usize,
    modules: usize,
    operations: u64,
}

impl Ready {
    pub fn new(global: GlobalRuntimeState, version: u64) -> Self {
        Self {
            version,
            constants: global.constants.clone(),
            imports: global.num_imports(),
            modules: global.num_modules_loaded,
            operations: global.num_operations(),
            global,
        }
    }
    /// The state for one more call, with nothing of the call before.
    pub fn global(&mut self, engine: &Engine) -> &mut GlobalRuntimeState {
        let global = &mut self.global;

        global.truncate_imports(self.imports);
        global.lib.clear();
        global.constants.clone_from(&self.constants);
        global.num_modules_loaded = self.modules;
        global.num_operations = self.operations;
        global.walked = crate::types::cow::all_walked();
        global.level = 0;
        global.scope_level = 0;
        global.always_search_scope = false;
        global.source = None;
        global.tag = engine.default_tag().clone();
        #[cfg(feature = "machine")]
        {
            global.compiled = engine.runs_compiled();
        }
        global
    }
}
