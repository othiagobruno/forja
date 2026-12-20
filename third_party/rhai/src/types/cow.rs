//! Forja (`third_party/README.md`): lists and maps that are copied only when somebody changes them.

use super::dynamic::AccessMode;
use crate::{Dynamic, Shared};
#[cfg(feature = "no_std")]
use std::prelude::v1::*;
use std::{
    fmt,
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicU64, Ordering},
};

/// What a list or a map holds inside a [`Dynamic`].
///
/// Copying it only counts one more owner. The first change by one of the owners makes its own copy, and only of this level:
/// the lists and maps inside it go on being shared in the same way.
pub struct CopyOnWrite<T>(Shared<Held<T>>);

#[derive(Clone)]
struct Held<T> {
    /// Each item says by itself whether it can change. See [`CopyOnWrite::own_marks`].
    own_marks: bool,
    /// What is inside, counted. See [`CopyOnWrite::inside`].
    inside: Kept,
    value: T,
}

/// What a list or a map has inside, in all its levels.
#[derive(Clone, Copy, Default)]
pub struct Inside {
    /// Items of lists, entries of maps and bytes of texts, like `calc_data_sizes` counts them.
    pub sizes: (usize, usize, usize),
    /// A function or a _shared_ value is somewhere inside.
    pub functions: bool,
}

impl Inside {
    /// One more item.
    #[inline]
    fn add(&mut self, item: &Dynamic) {
        use super::dynamic::Union;

        let inner = match item.0 {
            #[cfg(not(feature = "no_index"))]
            Union::Array(ref a, ..) => a.inside(),
            #[cfg(not(feature = "no_object"))]
            Union::Map(ref m, ..) => m.inside(),
            #[cfg(not(feature = "no_index"))]
            Union::Blob(ref b, ..) => {
                self.sizes.0 += 1 + b.len();
                return;
            }
            Union::Str(ref s, ..) => {
                self.sizes.2 += s.len();
                return;
            }
            Union::FnPtr(..) => {
                self.functions = true;
                return;
            }
            #[cfg(not(feature = "no_closure"))]
            Union::Shared(..) => {
                self.functions = true;
                return;
            }
            _ => return,
        };
        self.sizes.0 += inner.sizes.0;
        self.sizes.1 += inner.sizes.1;
        self.sizes.2 += inner.sizes.2;
        self.functions |= inner.functions;
    }
}

/// [`Inside`] in one number, so that who only reads the list can keep it: 20 bits for each size, one for the functions and one
/// that says that it was counted. A size that does not fit is counted each time.
struct Kept(AtomicU64);

impl Kept {
    const BITS: u32 = 20;
    const COUNTED: u64 = 1 << 63;
    const FUNCTIONS: u64 = 1 << 62;

    #[inline(always)]
    const fn unknown() -> Self {
        Self(AtomicU64::new(0))
    }
    #[inline(always)]
    fn forget(&mut self) {
        *self.0.get_mut() = 0;
    }
    #[inline(always)]
    fn get(&self) -> Option<Inside> {
        let n = self.0.load(Ordering::Relaxed);
        let part = |i: u32| (n >> (i * Self::BITS)) as usize & ((1 << Self::BITS) - 1);
        (n & Self::COUNTED != 0).then(|| Inside {
            sizes: (part(0), part(1), part(2)),
            functions: n & Self::FUNCTIONS != 0,
        })
    }
    #[inline]
    fn set(&self, i: Inside) {
        let (a, m, s) = i.sizes;
        if (a | m | s) >> Self::BITS == 0 {
            let sizes = a as u64 | (m as u64) << Self::BITS | (s as u64) << (2 * Self::BITS);
            let functions = if i.functions { Self::FUNCTIONS } else { 0 };
            self.0.store(Self::COUNTED | functions | sizes, Ordering::Relaxed);
        }
    }
}

impl Clone for Kept {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self(AtomicU64::new(self.0.load(Ordering::Relaxed)))
    }
}

impl<T> CopyOnWrite<T> {
    /// Where the data is: two values with the same address share it.
    #[inline(always)]
    #[must_use]
    pub fn address(&self) -> usize {
        Shared::as_ptr(&self.0).cast::<()>() as usize
    }
    /// Does nobody else hold the data?
    #[inline(always)]
    #[must_use]
    pub fn is_only_owner(&self) -> bool {
        Shared::strong_count(&self.0) == 1
    }
    /// The items of a constant are constant too, but only the list or the map has the mark, so that marking it does not go
    /// through all of them (and does not copy what is shared).
    ///
    /// This is the exception: a constant that got a new property, or that is going through a function that gives its items to
    /// a closure. From there on the mark of each item is the one that counts. Only a constant is ever in this state.
    #[inline(always)]
    #[must_use]
    pub fn own_marks(&self) -> bool {
        self.0.own_marks
    }
}

impl<T: Clone> CopyOnWrite<T> {
    /// The data itself, without copying it when this is the only owner.
    #[inline]
    #[must_use]
    pub fn into_inner(self) -> T {
        crate::func::shared_take_or_clone(self.0).value
    }
}

/// The items of a list or of a map.
pub trait Items {
    /// Calls the function with each item.
    fn each(&mut self, f: impl FnMut(&mut Dynamic));
    /// Counts the items, and what is inside them.
    fn count(&self) -> Inside;
}

#[cfg(not(feature = "no_index"))]
impl Items for crate::Array {
    #[inline]
    fn each(&mut self, f: impl FnMut(&mut Dynamic)) {
        self.iter_mut().for_each(f);
    }
    #[inline]
    fn count(&self) -> Inside {
        let mut all = Inside::default();
        all.sizes.0 = self.len();
        self.iter().for_each(|v| all.add(v));
        all
    }
}

#[cfg(not(feature = "no_object"))]
impl Items for crate::Map {
    #[inline]
    fn each(&mut self, f: impl FnMut(&mut Dynamic)) {
        self.values_mut().for_each(f);
    }
    #[inline]
    fn count(&self) -> Inside {
        let mut all = Inside::default();
        all.sizes.1 = self.len();
        self.values().for_each(|v| all.add(v));
        all
    }
}

impl<T: Items> CopyOnWrite<T> {
    /// What is inside, in all the levels. It is counted once, and kept until somebody takes the data to change it: who changes
    /// something inside takes each list and map on the way like that, so theirs is forgotten too.
    #[inline]
    #[must_use]
    pub fn inside(&self) -> Inside {
        self.0.inside.get().unwrap_or_else(|| {
            let all = self.0.value.count();
            self.0.inside.set(all);
            all
        })
    }
}

impl<T: Items + Clone> CopyOnWrite<T> {
    /// From here on each item of this constant says by itself whether it can change: all of them start as constants.
    pub fn mark_items(&mut self) {
        if !self.own_marks() {
            let held = Shared::make_mut(&mut self.0);
            held.own_marks = true;
            held.value.each(|v| {
                v.set_access_mode(AccessMode::ReadOnly);
            });
        }
    }
    /// The mark of the list or of the map counts for all the items again.
    #[inline(always)]
    pub fn unmark_items(&mut self) {
        if self.own_marks() {
            let held = Shared::make_mut(&mut self.0);
            held.own_marks = false;
            held.value.each(|v| {
                v.set_access_mode(AccessMode::ReadWrite);
            });
        }
    }
    /// A copy that can be changed.
    #[inline(always)]
    #[must_use]
    pub fn copy(&self) -> Self {
        let mut copy = Self(self.0.clone());
        copy.unmark_items();
        copy
    }
}

#[cfg(not(feature = "no_index"))]
impl CopyOnWrite<crate::Array> {
    /// The items one by one, for a `for` loop. When others also hold the list, each item is copied when its turn comes, not all
    /// of them before the first one.
    #[must_use]
    pub fn into_items(self) -> ItemsOf {
        if self.is_only_owner() {
            ItemsOf::Own(self.into_inner().into_iter())
        } else {
            ItemsOf::Shared(self, 0)
        }
    }
}

/// See [`CopyOnWrite::into_items`].
#[cfg(not(feature = "no_index"))]
pub enum ItemsOf {
    /// This loop is the only one that had the list.
    Own(<crate::Array as IntoIterator>::IntoIter),
    /// The list, and the place of the next item.
    Shared(CopyOnWrite<crate::Array>, usize),
}

#[cfg(not(feature = "no_index"))]
impl Iterator for ItemsOf {
    type Item = Dynamic;

    #[inline]
    fn next(&mut self) -> Option<Dynamic> {
        match self {
            Self::Own(items) => items.next().map(|mut item| {
                item.set_access_mode(AccessMode::ReadWrite);
                item
            }),
            Self::Shared(list, at) => {
                let item = list.get(*at)?.clone();
                *at += 1;
                Some(item)
            }
        }
    }
}

impl<T> From<T> for CopyOnWrite<T> {
    #[inline(always)]
    fn from(value: T) -> Self {
        Self(Shared::new(Held {
            own_marks: false,
            inside: Kept::unknown(),
            value,
        }))
    }
}

impl<T> Deref for CopyOnWrite<T> {
    type Target = T;

    #[inline(always)]
    fn deref(&self) -> &T {
        &self.0.value
    }
}

impl<T: Clone> DerefMut for CopyOnWrite<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        let held = Shared::make_mut(&mut self.0);
        held.inside.forget();
        &mut held.value
    }
}

impl<T: fmt::Debug> fmt::Debug for CopyOnWrite<T> {
    #[cold]
    #[inline(never)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}
