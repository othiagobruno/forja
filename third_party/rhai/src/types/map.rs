//! Forja (`third_party/README.md`): the map of the language.

use crate::{Dynamic, Identifier, ImmutableString};
#[cfg(feature = "no_std")]
use std::prelude::v1::*;
use std::{
    collections::{btree_map, BTreeMap},
    fmt,
    hash::{Hash, Hasher},
    iter::FusedIterator,
    mem,
    sync::atomic::{AtomicU32, Ordering},
};

/// Up to this many entries a [`Map`] is one block.
const FEW: usize = 128;

type Entry = (Identifier, Dynamic);

/// A dictionary of [`Dynamic`] values with string keys, always in the order of the keys. The same functions as a
/// [`BTreeMap`].
///
/// Almost every map of a game is small: the fields of an object, a point, the line of a table. The entries of a small one are
/// side by side in one block with the space that they need, where the smallest node of a [`BTreeMap`] has space for 11. An
/// entry is found by halves, or at once by who remembers where it was the last time: see [`Place`].
///
/// A small-string type is used as the key type because most property names are ASCII and short,
/// so they can be stored inline: [`SmartString`](https://crates.io/crates/smartstring) by default,
/// or [`CompactString`](https://crates.io/crates/compact_str) under the `compact_str` feature.
#[derive(Clone)]
pub struct Map(Kind);

#[derive(Clone)]
enum Kind {
    /// In the order of the keys.
    Few(Vec<Entry>),
    /// Some hundreds, or thousands: the squares of a board by name, for example.
    Many(Box<BTreeMap<Identifier, Dynamic>>),
}

/// Where an entry was the last time that this point of a script looked for it. The maps that go through the same point most of
/// the time have the same keys (the enemies of a list, the points that a function gives), so the next one has it there too.
#[derive(Default)]
pub struct Place(AtomicU32);

impl Place {
    /// A first guess.
    #[inline(always)]
    #[must_use]
    pub const fn at(at: usize) -> Self {
        Self(AtomicU32::new(at as u32))
    }
    #[inline(always)]
    fn get(&self) -> usize {
        self.0.load(Ordering::Relaxed) as usize
    }
    #[inline(always)]
    fn set(&self, at: usize) {
        self.0.store(at as u32, Ordering::Relaxed);
    }
}

impl Clone for Place {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self(AtomicU32::new(self.0.load(Ordering::Relaxed)))
    }
}

/// It is only a hint: it says nothing about the script.
impl Hash for Place {
    #[inline(always)]
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

impl fmt::Debug for Place {
    #[cold]
    #[inline(never)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Place")
    }
}

/// Are the two keys the same?
#[inline(always)]
fn same(a: &Identifier, b: &Identifier) -> bool {
    type Words = [usize; 3];
    const _: () = assert!(mem::size_of::<Identifier>() == mem::size_of::<Words>());
    const _: () = assert!(mem::align_of::<Identifier>() == mem::align_of::<Words>());

    let words = |k: &Identifier| -> Words {
        // SAFETY: a key is three words with no space between its parts: the text itself when it is short, or else where the
        // text is, its length and its capacity.
        unsafe { *(k as *const Identifier).cast::<Words>() }
    };
    // A short text can have old letters after its end, so different words say nothing yet.
    words(a) == words(b) || a.as_str() == b.as_str()
}

impl Map {
    /// An empty map. It does not ask for memory.
    #[inline(always)]
    #[must_use]
    pub const fn new() -> Self {
        Self(Kind::Few(Vec::new()))
    }
    /// An empty map with room for this many entries.
    #[inline]
    #[must_use]
    pub fn with_capacity(entries: usize) -> Self {
        Self(if entries > FEW {
            Kind::Many(Box::default())
        } else {
            Kind::Few(Vec::with_capacity(entries))
        })
    }
    /// How many entries it has.
    #[inline(always)]
    #[must_use]
    pub fn len(&self) -> usize {
        match self.0 {
            Kind::Few(ref list) => list.len(),
            Kind::Many(ref tree) => tree.len(),
        }
    }
    /// No entries?
    #[inline(always)]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Takes all the entries out.
    #[inline]
    pub fn clear(&mut self) {
        match self.0 {
            Kind::Few(ref mut list) => list.clear(),
            Kind::Many(..) => *self = Self::new(),
        }
    }

    /// Where the key is in the block, or where it goes.
    #[inline]
    fn find(list: &[Entry], key: &str) -> Result<usize, usize> {
        list.binary_search_by(|(k, _)| k.as_str().cmp(key))
    }

    /// The value of a key.
    #[inline]
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Dynamic> {
        match self.0 {
            Kind::Few(ref list) => Self::find(list, key).ok().map(|i| &list[i].1),
            Kind::Many(ref tree) => tree.get(key),
        }
    }
    /// The value of a key, to change it.
    #[inline]
    #[must_use]
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Dynamic> {
        match self.0 {
            Kind::Few(ref mut list) => match Self::find(list, key) {
                Ok(i) => Some(&mut list[i].1),
                Err(_) => None,
            },
            Kind::Many(ref mut tree) => tree.get_mut(key),
        }
    }
    /// Where the key is in the block: the place of the last time first.
    #[inline(always)]
    fn find_at(list: &[Entry], key: &ImmutableString, place: &Place) -> Option<usize> {
        let at = place.get();
        if list.get(at).map_or(false, |(k, _)| same(k, key.text())) {
            return Some(at);
        }
        Self::find_again(list, key, place)
    }
    #[inline(never)]
    fn find_again(list: &[Entry], key: &ImmutableString, place: &Place) -> Option<usize> {
        let at = Self::find(list, key.as_str()).ok()?;
        place.set(at);
        Some(at)
    }
    /// The value of a key that the same point of a script looked for before.
    #[inline(always)]
    #[must_use]
    pub fn get_at(&self, key: &ImmutableString, place: &Place) -> Option<&Dynamic> {
        match self.0 {
            Kind::Few(ref list) => Self::find_at(list, key, place).map(|i| &list[i].1),
            Kind::Many(ref tree) => tree.get(key.as_str()),
        }
    }
    /// The value of a key that the same point of a script looked for before, to change it.
    #[inline(always)]
    #[must_use]
    pub fn get_mut_at(&mut self, key: &ImmutableString, place: &Place) -> Option<&mut Dynamic> {
        match self.0 {
            Kind::Few(ref mut list) => match Self::find_at(list, key, place) {
                Some(i) => Some(&mut list[i].1),
                None => None,
            },
            Kind::Many(ref mut tree) => tree.get_mut(key.as_str()),
        }
    }
    /// Does it have this key?
    #[inline]
    #[must_use]
    pub fn contains_key(&self, key: &str) -> bool {
        match self.0 {
            Kind::Few(ref list) => Self::find(list, key).is_ok(),
            Kind::Many(ref tree) => tree.contains_key(key),
        }
    }

    /// Puts a value in, and gives back the one that the key had.
    pub fn insert(&mut self, key: Identifier, value: Dynamic) -> Option<Dynamic> {
        match self.0 {
            Kind::Few(ref mut list) => {
                // Most of the time who fills a map goes in the order of the keys
                let at = match list.last() {
                    Some((last, _)) if last.as_str() >= key.as_str() => {
                        match Self::find(list, &key) {
                            Ok(i) => return Some(mem::replace(&mut list[i].1, value)),
                            Err(i) => i,
                        }
                    }
                    _ => list.len(),
                };
                if list.len() < FEW {
                    list.insert(at, (key, value));
                    return None;
                }
                let mut tree: BTreeMap<_, _> = mem::take(list).into_iter().collect();
                tree.insert(key, value);
                self.0 = Kind::Many(tree.into());
                None
            }
            Kind::Many(ref mut tree) => tree.insert(key, value),
        }
    }
    /// Takes an entry out, and gives back its value.
    pub fn remove(&mut self, key: &str) -> Option<Dynamic> {
        match self.0 {
            Kind::Few(ref mut list) => Self::find(list, key).ok().map(|i| list.remove(i).1),
            Kind::Many(ref mut tree) => tree.remove(key),
        }
    }
    /// Keeps only the entries that the function accepts.
    pub fn retain(&mut self, mut keep: impl FnMut(&Identifier, &mut Dynamic) -> bool) {
        match self.0 {
            Kind::Few(ref mut list) => list.retain_mut(|(k, v)| keep(k, v)),
            Kind::Many(ref mut tree) => tree.retain(keep),
        }
    }

    /// The entries, in the order of the keys.
    #[inline]
    #[must_use]
    pub fn iter(&self) -> Iter<'_> {
        Iter(match self.0 {
            Kind::Few(ref list) => IterKind::Few(list.iter()),
            Kind::Many(ref tree) => IterKind::Many(tree.iter()),
        })
    }
    /// The entries, in the order of the keys, to change the values.
    #[inline]
    #[must_use]
    pub fn iter_mut(&mut self) -> IterMut<'_> {
        IterMut(match self.0 {
            Kind::Few(ref mut list) => IterMutKind::Few(list.iter_mut()),
            Kind::Many(ref mut tree) => IterMutKind::Many(tree.iter_mut()),
        })
    }
    /// The keys, in order.
    #[inline]
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &Identifier> + ExactSizeIterator + Clone {
        self.iter().map(|(k, _)| k)
    }
    /// The values, in the order of the keys.
    #[inline]
    pub fn values(&self) -> impl DoubleEndedIterator<Item = &Dynamic> + ExactSizeIterator + Clone {
        self.iter().map(|(_, v)| v)
    }
    /// The values, in the order of the keys, to change them.
    #[inline]
    pub fn values_mut(&mut self) -> impl DoubleEndedIterator<Item = &mut Dynamic> + ExactSizeIterator {
        self.iter_mut().map(|(_, v)| v)
    }
    /// The keys, in order, without the values.
    #[inline]
    pub fn into_keys(self) -> impl DoubleEndedIterator<Item = Identifier> + ExactSizeIterator {
        self.into_iter().map(|(k, _)| k)
    }
    /// The values, in the order of the keys, without the keys.
    #[inline]
    pub fn into_values(self) -> impl DoubleEndedIterator<Item = Dynamic> + ExactSizeIterator {
        self.into_iter().map(|(_, v)| v)
    }
}

impl Default for Map {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Map {
    #[cold]
    #[inline(never)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(self.iter()).finish()
    }
}

/// The same for the same entries, in one block or not.
impl Hash for Map {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.len().hash(state);
        self.iter().for_each(|entry| entry.hash(state));
    }
}

impl FromIterator<Entry> for Map {
    fn from_iter<I: IntoIterator<Item = Entry>>(iter: I) -> Self {
        let mut list: Vec<Entry> = iter.into_iter().collect();

        if !list.windows(2).all(|w| w[0].0.as_str() < w[1].0.as_str()) {
            // The order of two equal keys stays, and the last one wins
            list.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
            list.dedup_by(|later, kept| {
                let equal = later.0.as_str() == kept.0.as_str();
                if equal {
                    mem::swap(&mut later.1, &mut kept.1);
                }
                equal
            });
        }
        Self(if list.len() > FEW {
            Kind::Many(Box::new(list.into_iter().collect()))
        } else {
            Kind::Few(list)
        })
    }
}

impl<const N: usize> From<[Entry; N]> for Map {
    #[inline]
    fn from(entries: [Entry; N]) -> Self {
        entries.into_iter().collect()
    }
}

impl From<BTreeMap<Identifier, Dynamic>> for Map {
    #[inline]
    fn from(tree: BTreeMap<Identifier, Dynamic>) -> Self {
        tree.into_iter().collect()
    }
}

impl Extend<Entry> for Map {
    #[inline]
    fn extend<I: IntoIterator<Item = Entry>>(&mut self, iter: I) {
        iter.into_iter().for_each(|(k, v)| {
            self.insert(k, v);
        });
    }
}

impl std::ops::Index<&str> for Map {
    type Output = Dynamic;

    #[inline]
    fn index(&self, key: &str) -> &Dynamic {
        self.get(key).expect("no entry found for key")
    }
}

/// See [`Map::iter`].
#[derive(Clone)]
pub struct Iter<'a>(IterKind<'a>);
#[derive(Clone)]
enum IterKind<'a> {
    Few(std::slice::Iter<'a, Entry>),
    Many(btree_map::Iter<'a, Identifier, Dynamic>),
}

/// See [`Map::iter_mut`].
pub struct IterMut<'a>(IterMutKind<'a>);
enum IterMutKind<'a> {
    Few(std::slice::IterMut<'a, Entry>),
    Many(btree_map::IterMut<'a, Identifier, Dynamic>),
}

/// The entries of a [`Map`], one by one, in the order of the keys.
pub struct IntoIter(IntoIterKind);
enum IntoIterKind {
    Few(std::vec::IntoIter<Entry>),
    Many(btree_map::IntoIter<Identifier, Dynamic>),
}

macro_rules! entries {
    ($name:ident $(<$life:lifetime>)?, $kind:ident, $item:ty, $entry:pat => $out:expr) => {
        impl $(<$life>)? Iterator for $name $(<$life>)? {
            type Item = $item;

            #[inline]
            fn next(&mut self) -> Option<$item> {
                match self.0 {
                    $kind::Few(ref mut i) => i.next().map(|$entry| $out),
                    $kind::Many(ref mut i) => i.next(),
                }
            }
            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                match self.0 {
                    $kind::Few(ref i) => i.size_hint(),
                    $kind::Many(ref i) => i.size_hint(),
                }
            }
        }
        impl $(<$life>)? DoubleEndedIterator for $name $(<$life>)? {
            #[inline]
            fn next_back(&mut self) -> Option<$item> {
                match self.0 {
                    $kind::Few(ref mut i) => i.next_back().map(|$entry| $out),
                    $kind::Many(ref mut i) => i.next_back(),
                }
            }
        }
        impl $(<$life>)? ExactSizeIterator for $name $(<$life>)? {}
        impl $(<$life>)? FusedIterator for $name $(<$life>)? {}
    };
}

entries!(Iter<'a>, IterKind, (&'a Identifier, &'a Dynamic), (k, v) => (k, v));
entries!(IterMut<'a>, IterMutKind, (&'a Identifier, &'a mut Dynamic), (k, v) => (&*k, v));
entries!(IntoIter, IntoIterKind, (Identifier, Dynamic), entry => entry);

impl<'a> IntoIterator for &'a Map {
    type Item = (&'a Identifier, &'a Dynamic);
    type IntoIter = Iter<'a>;

    #[inline(always)]
    fn into_iter(self) -> Iter<'a> {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Map {
    type Item = (&'a Identifier, &'a mut Dynamic);
    type IntoIter = IterMut<'a>;

    #[inline(always)]
    fn into_iter(self) -> IterMut<'a> {
        self.iter_mut()
    }
}

impl IntoIterator for Map {
    type Item = Entry;
    type IntoIter = IntoIter;

    #[inline]
    fn into_iter(self) -> IntoIter {
        IntoIter(match self.0 {
            Kind::Few(list) => IntoIterKind::Few(list.into_iter()),
            Kind::Many(tree) => IntoIterKind::Many(tree.into_iter()),
        })
    }
}
