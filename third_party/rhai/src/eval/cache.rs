//! System caches.

use crate::func::{RhaiFunc, StraightHashMap};
use crate::types::BloomFilterU64;
use crate::{ImmutableString, Scope, StaticVec};
#[cfg(not(feature = "no_function"))]
use crate::{func::EncapsulatedEnviron, Shared};
#[cfg(feature = "no_std")]
use std::prelude::v1::*;

/// _(internals)_ An entry in a function resolution cache.
/// Exported under the `internals` feature only.
#[derive(Debug, Clone)]
pub struct FnResolutionCacheEntry {
    /// Function.
    pub func: RhaiFunc,
    /// Optional source.
    pub source: Option<ImmutableString>,
}

/// _(internals)_ A function resolution cache with a bloom filter.
/// Exported under the `internals` feature only.
///
/// The [bloom filter][`BloomFilterU64`] is used to rapidly check whether a function hash has never been encountered.
/// It enables caching a hash only during the second encounter to avoid "one-hit wonders".
#[derive(Debug, Clone, Default)]
pub struct FnResolutionCache {
    /// Hash map containing cached functions.
    pub dict: StraightHashMap<Option<FnResolutionCacheEntry>>,
    /// Bloom filter to avoid caching "one-hit wonders".
    ///
    /// Default to 64 bytes (512 bits) which hopefully is enough for different function calls in a script.
    pub bloom_filter: BloomFilterU64<64>,
    /// Forja (`third_party/README.md`): the environment that this cache is for, when it is the one of a function of a module.
    #[cfg(not(feature = "no_function"))]
    environ: Option<Shared<EncapsulatedEnviron>>,
    /// Forja: the caches of the environments that were entered from here, for the next time.
    #[cfg(not(feature = "no_function"))]
    entered: Vec<FnResolutionCache>,
}

impl FnResolutionCache {
    /// Clear the [`FnResolutionCache`].
    #[inline(always)]
    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.dict.clear();
        self.bloom_filter.clear();
        #[cfg(not(feature = "no_function"))]
        self.entered.clear();
    }
    /// Where the cache of this environment is, if it was entered from here before.
    #[cfg(not(feature = "no_function"))]
    #[inline]
    fn place(&self, environ: &Shared<EncapsulatedEnviron>) -> Option<usize> {
        self.entered
            .iter()
            .position(|c| c.environ.as_ref().map_or(false, |e| Shared::ptr_eq(e, environ)))
    }
}

/// _(internals)_ A type containing system-wide caches.
/// Exported under the `internals` feature only.
///
/// The following caches are contained inside this type:
/// * A stack of [function resolution caches][FnResolutionCache]
#[derive(Debug, Clone, Default)]
pub struct Caches {
    fn_resolution: StaticVec<FnResolutionCache>,
    /// Forja: empty spaces for variables, so that each call of a script function does not ask for memory.
    scopes: Vec<Scope<'static>>,
    /// Forja: the places of functions in their short form, for the next call.
    #[cfg(feature = "machine")]
    places: Vec<Vec<crate::Dynamic>>,
    /// Forja: the script that the caches are for. See [`Caches::keep_for`].
    #[cfg(not(feature = "no_function"))]
    script: Option<crate::SharedModule>,
    /// Forja: what the statements outside the functions of that script do.
    #[cfg(not(any(feature = "no_ast", feature = "no_function", feature = "no_module")))]
    pub(crate) outer: Option<super::Outer>,
    /// Forja: what they left the last time.
    #[cfg(not(any(feature = "no_ast", feature = "no_function", feature = "no_module")))]
    pub(crate) ready: Option<Box<super::Ready>>,
}

impl Caches {
    /// Create an empty [`Caches`].
    #[inline(always)]
    #[must_use]
    pub const fn new() -> Self {
        Self {
            fn_resolution: StaticVec::new_const(),
            scopes: Vec::new(),
            #[cfg(feature = "machine")]
            places: Vec::new(),
            #[cfg(not(feature = "no_function"))]
            script: None,
            #[cfg(not(any(feature = "no_ast", feature = "no_function", feature = "no_module")))]
            outer: None,
            #[cfg(not(any(feature = "no_ast", feature = "no_function", feature = "no_module")))]
            ready: None,
        }
    }
    /// Forja: these caches go through several calls of one script. Its functions, all together, say which script it is: after
    /// the script was read again, nothing from before counts.
    #[cfg(not(feature = "no_function"))]
    pub(crate) fn keep_for(&mut self, script: &crate::SharedModule) {
        if self.script.as_ref().map_or(false, |s| Shared::ptr_eq(s, script)) {
            self.rewind_fn_resolution_caches(1);
        } else {
            self.rewind_fn_resolution_caches(0);
            self.script = Some(script.clone());
            #[cfg(not(any(feature = "no_ast", feature = "no_module")))]
            {
                self.outer = None;
                self.ready = None;
            }
        }
    }
    /// Forja: enter the environment of a function of a module. The answers of a cache are for one set of functions, so it has
    /// its own, the same one each time that it is entered from the same place.
    ///
    /// Gives back whether [`leave`][Self::leave] has to come after: a function that calls one of the same module goes on with
    /// the same set.
    #[cfg(not(feature = "no_function"))]
    #[must_use]
    pub(crate) fn enter(&mut self, environ: &Shared<EncapsulatedEnviron>) -> bool {
        let from = self.fn_resolution_cache_mut();
        if from.environ.as_ref().map_or(false, |e| Shared::ptr_eq(e, environ)) {
            return false;
        }
        let mut cache = match from.place(environ) {
            Some(i) => from.entered.swap_remove(i),
            None => FnResolutionCache::default(),
        };
        cache.environ = Some(environ.clone());
        self.fn_resolution.push(cache);
        true
    }
    /// Forja: leave the environment that [`enter`][Self::enter] entered. Its cache stays for the next time.
    #[cfg(not(feature = "no_function"))]
    pub(crate) fn leave(&mut self) {
        /// More modules than this, called from one place: a script that was read again and again.
        const MOST: usize = 64;

        if let Some(cache) = self.fn_resolution.pop() {
            let from = self.fn_resolution_cache_mut();
            if from.entered.len() >= MOST {
                from.entered.clear();
            }
            from.entered.push(cache);
        }
    }
    /// Forja: an empty space for the variables of a function.
    #[inline(always)]
    #[must_use]
    pub(crate) fn take_scope(&mut self) -> Scope<'static> {
        self.scopes.pop().unwrap_or_default()
    }
    /// Forja: the function ended, the next one uses its space.
    #[inline(always)]
    pub(crate) fn give_scope(&mut self, scope: Scope) {
        self.scopes.push(scope.into_empty());
    }
    /// Forja: at least this many places, for a function in its short form. They hold nothing that matters.
    #[cfg(feature = "machine")]
    #[inline(always)]
    #[must_use]
    pub(crate) fn take_places(&mut self, count: usize) -> Vec<crate::Dynamic> {
        let mut places = self.places.pop().unwrap_or_default();
        if places.len() < count {
            // With space for the functions that this one calls
            places.resize(count + 96, crate::Dynamic::UNIT);
        }
        places
    }
    /// Forja: the function ended, the next one uses its places. They are empty again.
    #[cfg(feature = "machine")]
    #[inline(always)]
    pub(crate) fn give_places(&mut self, places: Vec<crate::Dynamic>) {
        self.places.push(places);
    }
    /// Get the number of function resolution cache(s) in the stack.
    #[inline(always)]
    #[must_use]
    pub fn fn_resolution_caches_len(&self) -> usize {
        self.fn_resolution.len()
    }
    /// Get a mutable reference to the current function resolution cache.
    ///
    /// A new function resolution cache is pushed onto the stack if the stack is empty.
    #[inline]
    #[must_use]
    pub fn fn_resolution_cache_mut(&mut self) -> &mut FnResolutionCache {
        // Push a new function resolution cache if the stack is empty
        if self.fn_resolution.is_empty() {
            self.push_fn_resolution_cache();
        }
        self.fn_resolution.last_mut().unwrap()
    }
    /// Push an empty function resolution cache onto the stack and make it current.
    #[inline(always)]
    pub fn push_fn_resolution_cache(&mut self) {
        self.fn_resolution.push(<_>::default());
    }
    /// Rewind the function resolution caches stack to a particular size.
    #[inline(always)]
    pub fn rewind_fn_resolution_caches(&mut self, len: usize) {
        self.fn_resolution.truncate(len);
    }
}
