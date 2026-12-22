//! Data size checks during evaluation.
#![cfg(not(feature = "unchecked"))]

use super::GlobalRuntimeState;
use crate::types::dynamic::Union;
use crate::{Dynamic, Engine, Position, RhaiResultOf, ERR};
use std::borrow::Borrow;
#[cfg(feature = "no_std")]
use std::prelude::v1::*;

/// Recursively calculate the sizes of an array.
///
/// Sizes returned are `(` [`Array`][crate::Array], [`Map`][crate::Map] and [`String`] `)`.
#[cfg(not(feature = "no_index"))]
#[inline]
pub fn calc_array_sizes(array: &crate::Array) -> (usize, usize, usize) {
    // Forja (third_party/README.md): the lists and maps inside keep what they counted
    crate::types::cow::Items::count(array).sizes
}

/// Recursively calculate the sizes of a value.
///
/// Sizes returned are `(` [`Array`][crate::Array], [`Map`][crate::Map] and [`String`] `)`.
///
/// # Panics
///
/// Panics if any interior data is shared (should never happen).
#[inline]
pub fn calc_data_sizes(value: &Dynamic, _top: bool) -> (usize, usize, usize) {
    match value.0 {
        #[cfg(not(feature = "no_index"))]
        Union::Array(ref arr, ..) => arr.inside().sizes,
        #[cfg(not(feature = "no_index"))]
        Union::Blob(ref blob, ..) => (blob.len(), 0, 0),
        #[cfg(not(feature = "no_object"))]
        Union::Map(ref map, ..) => map.inside().sizes,
        Union::Str(ref s, ..) => (0, 0, s.len()),
        #[cfg(not(feature = "no_closure"))]
        Union::Shared(..) if _top => calc_data_sizes(&value.read_lock::<Dynamic>().unwrap(), true),
        #[cfg(not(feature = "no_closure"))]
        Union::Shared(..) => {
            unreachable!("shared values discovered within data: {}", value)
        }
        _ => (0, 0, 0),
    }
}

/// Forja (third_party/README.md): a value with a size of its own, unlike a number or a flag.
#[inline]
pub fn has_size(value: &Dynamic) -> bool {
    match value.0 {
        #[cfg(not(feature = "no_index"))]
        Union::Array(..) | Union::Blob(..) => true,
        #[cfg(not(feature = "no_object"))]
        Union::Map(..) => true,
        #[cfg(not(feature = "no_closure"))]
        Union::Shared(..) => true,
        Union::Str(..) => true,
        _ => false,
    }
}

impl Engine {
    /// Forja (third_party/README.md): check an object map after a property changed. A number or a flag makes the map
    /// longer by one entry at most, so its own length is enough. Only a value with a size of its own makes everything
    /// inside the map be measured again, as Rhai does for any value.
    pub(crate) fn check_container_size(
        &self,
        container: &Dynamic,
        sized: bool,
        pos: Position,
    ) -> RhaiResultOf<()> {
        #[cfg(not(feature = "no_object"))]
        if !sized {
            if let Union::Map(ref map, ..) = container.0 {
                return self
                    .throw_on_size((0, map.len(), 0))
                    .map_err(|err| err.fill_position(pos));
            }
        }

        self.check_data_size(container, pos).map(|_| ())
    }

    /// Raise an error if any data size exceeds limit.
    ///
    /// [`Position`] in [`EvalAltResult`][crate::EvalAltResult] is always [`NONE`][Position::NONE]
    /// and should be set afterwards.
    #[cfg(not(feature = "unchecked"))]
    pub(crate) fn throw_on_size(&self, (_arr, _map, s): (usize, usize, usize)) -> RhaiResultOf<()> {
        if self.limits.string_len.map_or(false, |max| s > max.get()) {
            return Err(
                ERR::ErrorDataTooLarge("Length of string".to_string(), Position::NONE).into(),
            );
        }

        #[cfg(not(feature = "no_index"))]
        if self.limits.array_size.map_or(false, |max| _arr > max.get()) {
            return Err(
                ERR::ErrorDataTooLarge("Size of array/BLOB".to_string(), Position::NONE).into(),
            );
        }

        #[cfg(not(feature = "no_object"))]
        if self.limits.map_size.map_or(false, |max| _map > max.get()) {
            return Err(
                ERR::ErrorDataTooLarge("Size of object map".to_string(), Position::NONE).into(),
            );
        }

        Ok(())
    }

    /// Forja (third_party/README.md): the same for what is inside of a list or of a map. All its texts together can have a limit of
    /// their own: [`set_max_texts_size`][Engine::set_max_texts_size].
    #[cfg(not(feature = "unchecked"))]
    #[inline]
    pub(crate) fn throw_on_inside(&self, sizes: (usize, usize, usize)) -> RhaiResultOf<()> {
        let Some(max) = self.limits.texts_len else {
            return self.throw_on_size(sizes);
        };
        if sizes.2 > max.get() {
            return Err(ERR::ErrorDataTooLarge(
                "Length of all strings inside".to_string(),
                Position::NONE,
            )
            .into());
        }
        self.throw_on_size((sizes.0, sizes.1, 0))
    }

    /// Forja (third_party/README.md): after a function of the engine that went through millions of items, they count as steps right away.
    #[inline(always)]
    pub(crate) fn track_long_lists(
        &self,
        global: &mut GlobalRuntimeState,
        pos: Position,
    ) -> RhaiResultOf<()> {
        if global.walked_now() >> 20 == 0 {
            return Ok(());
        }
        global.count_walked();
        self.track_operation(global, pos)
    }

    /// Check whether the size of a [`Dynamic`] is within limits.
    #[cfg(not(feature = "unchecked"))]
    #[inline]
    pub(crate) fn check_data_size<T: Borrow<Dynamic>>(
        &self,
        value: T,
        pos: Position,
    ) -> RhaiResultOf<T> {
        // If no data size limits, just return
        if !self.has_data_size_limit() {
            return Ok(value);
        }

        let sizes = calc_data_sizes(value.borrow(), true);

        if value.borrow().is_string() {
            self.throw_on_size(sizes)
        } else {
            self.throw_on_inside(sizes)
        }
        .map_err(|err| err.fill_position(pos))?;

        Ok(value)
    }

    /// Raise an error if the size of a [`Dynamic`] is out of limits (if any).
    ///
    /// Not available under `unchecked`.
    #[cfg(not(feature = "unchecked"))]
    #[inline(always)]
    pub fn ensure_data_size_within_limits(&self, value: &Dynamic) -> RhaiResultOf<()> {
        self.check_data_size(value, Position::NONE).map(|_| ())
    }

    /// Forja (third_party/README.md): [`track_operation`][Self::track_operation] that only looks up the position for an error.
    #[inline(always)]
    pub(crate) fn track(
        &self,
        global: &mut GlobalRuntimeState,
        pos: impl FnOnce() -> Position,
    ) -> RhaiResultOf<()> {
        #[cfg(not(atomic_ops_count))]
        #[cfg(not(feature = "unchecked"))]
        if self.progress.is_none() {
            let most = self.max_operations();
            if most > 0 {
                if global.step() > most {
                    return Err(ERR::ErrorTooManyOperations(pos()).into());
                }
            }
            return Ok(());
        }
        self.track_operation(global, pos())
    }
    /// Check if the number of operations stay within limit.
    #[inline(always)]
    pub(crate) fn track_operation(
        &self,
        global: &mut GlobalRuntimeState,
        pos: Position,
    ) -> RhaiResultOf<()> {
        let mut num_ops = None;

        let mut num_operations = || {
            *num_ops.get_or_insert_with(|| {
                // Increment operations count
                #[cfg(atomic_ops_count)]
                return global
                    .num_operations
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                    + 1;

                #[cfg(not(atomic_ops_count))]
                return global.step();
            })
        };

        // Guard against too many operations
        #[cfg(not(feature = "unchecked"))]
        if self.max_operations() > 0 && num_operations() > self.max_operations() {
            return Err(ERR::ErrorTooManyOperations(pos).into());
        }

        if let Some(progress) = self.progress.as_ref() {
            return progress(num_operations())
                .map(|token| Err(ERR::ErrorTerminated(token, pos).into()))
                .unwrap_or(Ok(()));
        }

        Ok(())
    }
}
