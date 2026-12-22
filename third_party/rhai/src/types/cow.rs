//! Forja (`third_party/README.md`): lists and maps that are copied only when somebody changes them.

use super::dynamic::AccessMode;
use crate::{Dynamic, Shared};
#[cfg(feature = "no_std")]
use std::prelude::v1::*;
use std::{
    cell::Cell,
    fmt,
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicU64, Ordering},
};

/// A list or a map up to this size is gone through for free, as the release does.
const FREE: usize = 10_000;
/// How many items are gone through in the time of one step of a script.
pub const ITEMS_IN_A_STEP: u64 = 32;

#[cfg(not(feature = "no_std"))]
thread_local! {
    /// See [`walked`]. It only grows: each script keeps up to where it counted.
    static WALKED: Cell<u64> = const { Cell::new(0) };
}

/// These many items were copied, moved, counted or compared at once. In a long list that takes the time of a loop, so it counts as
/// steps of the script: one that never ends stops on time also when each of its steps goes through a million items.
#[inline]
pub fn walked(items: usize) {
    if items > FREE {
        add_walked(items as u64);
    }
}
/// The same, however few they are.
#[inline]
pub fn add_walked(_items: u64) {
    #[cfg(not(feature = "no_std"))]
    WALKED.set(WALKED.get() + _items);
}
/// All the items until now.
#[inline(always)]
#[must_use]
pub fn all_walked() -> u64 {
    #[cfg(not(feature = "no_std"))]
    return WALKED.get();
    #[cfg(feature = "no_std")]
    return 0;
}

/// What a list or a map holds inside a [`Dynamic`].
///
/// Copying it only counts one more owner. The first change by one of the owners makes its own copy, and only of this level:
/// the lists and maps inside it go on being shared in the same way.
pub struct CopyOnWrite<T>(Shared<Held<T>>);

struct Held<T> {
    /// Each item says by itself whether it can change. See [`CopyOnWrite::own_marks`].
    own_marks: bool,
    /// What is inside, counted. See [`CopyOnWrite::inside`].
    inside: Kept,
    value: T,
}

impl<T: Items + Clone> Clone for Held<T> {
    fn clone(&self) -> Self {
        walked(self.value.length());
        Self {
            own_marks: self.own_marks,
            inside: self.inside.clone(),
            value: self.value.clone(),
        }
    }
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
    /// One item of a list, with what is inside of it.
    #[inline]
    #[must_use]
    pub fn item(item: &Dynamic) -> Self {
        let mut one = Self::default();
        one.sizes.0 = 1;
        one.add(item);
        one
    }
    /// What is there after something came and something went. `None`: only a new count can tell.
    #[inline]
    fn after(self, came: Self, went: Self) -> Option<Self> {
        if went.functions {
            return None;
        }
        let size = |had: usize, came: usize, went: usize| (had + came).checked_sub(went);
        Some(Self {
            sizes: (
                size(self.sizes.0, came.sizes.0, went.sizes.0)?,
                size(self.sizes.1, came.sizes.1, went.sizes.1)?,
                size(self.sizes.2, came.sizes.2, went.sizes.2)?,
            ),
            functions: self.functions || came.functions,
        })
    }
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

/// [`Inside`] in one number, so that who only reads the list can keep it: 20 bits for the items, 20 for the entries, 22 for the
/// texts, one for the functions and one that says that it was counted. A size that does not fit is counted each time.
pub struct Kept(AtomicU64);

impl Kept {
    const ITEMS: u32 = 20;
    const TEXTS: u32 = 22;
    const COUNTED: u64 = 1 << 63;
    const FUNCTIONS: u64 = 1 << 62;

    #[inline(always)]
    const fn unknown() -> Self {
        Self(AtomicU64::new(0))
    }
    /// What is inside is going to change.
    #[inline(always)]
    pub fn forget(&mut self) {
        *self.0.get_mut() = 0;
    }
    #[inline(always)]
    fn get(&self) -> Option<Inside> {
        let n = self.0.load(Ordering::Relaxed);
        let part = |from: u32, bits: u32| (n >> from) as usize & ((1 << bits) - 1);
        (n & Self::COUNTED != 0).then(|| Inside {
            sizes: (
                part(0, Self::ITEMS),
                part(Self::ITEMS, Self::ITEMS),
                part(2 * Self::ITEMS, Self::TEXTS),
            ),
            functions: n & Self::FUNCTIONS != 0,
        })
    }
    #[inline]
    fn set(&self, i: Inside) {
        let (a, m, s) = i.sizes;
        if (a | m) >> Self::ITEMS == 0 && s >> Self::TEXTS == 0 {
            let sizes = a as u64 | (m as u64) << Self::ITEMS | (s as u64) << (2 * Self::ITEMS);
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

impl<T: Items + Clone> CopyOnWrite<T> {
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
    /// How many there are, without what is inside them.
    fn length(&self) -> usize;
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
    #[inline(always)]
    fn length(&self) -> usize {
        self.len()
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
    #[inline(always)]
    fn length(&self) -> usize {
        self.len()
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
            walked(self.0.value.length());
            all
        })
    }
}

impl<T: Items + Clone> CopyOnWrite<T> {
    /// The data to change it, and what was counted of it. The caller forgets the count, except when a number or a flag takes the place
    /// of another one: none of them has a size, so the count is still right.
    #[inline(always)]
    pub fn with_count(&mut self) -> (&mut T, &mut Kept) {
        let held = Shared::make_mut(&mut self.0);
        (&mut held.value, &mut held.inside)
    }
    /// Changes the list or the map and what was counted of it together, so that a long one is not counted again after each item
    /// that comes or goes. `change` also gives what came and what went.
    #[inline]
    pub fn count_along<R>(&mut self, change: impl FnOnce(&mut T) -> (R, Inside, Inside)) -> R {
        let had = self.0.inside.get();
        let (result, came, went) = change(self);
        if let Some(now) = had.and_then(|had| had.after(came, went)) {
            debug_assert!(
                self.length() > 1000 || now.sizes == self.0.value.count().sizes,
                "what came and what went"
            );
            self.0.inside.set(now);
        }
        result
    }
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

impl<T: Items + Clone> DerefMut for CopyOnWrite<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T {
        let (value, count) = self.with_count();
        count.forget();
        value
    }
}

impl<T: fmt::Debug> fmt::Debug for CopyOnWrite<T> {
    #[cold]
    #[inline(never)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}
