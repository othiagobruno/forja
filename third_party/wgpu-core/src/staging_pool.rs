//! Upload buffers that the graphics card is done with, kept for the next writes. (Added by Forja.)
//!
//! Every write to a buffer of the card goes through one that the processor can write and the card can read. The released
//! crate makes a new one for each write and frees it when the card is done: two requests to the system, 5 to 20 microseconds
//! each on a fast computer, for what is often a copy of 100 bytes. A game makes from 50 to some hundreds of these writes in
//! every frame.

use alloc::vec::Vec;
use core::array;

/// Room in the smallest buffer. Each size has twice the room of the one before.
const SMALLEST: u64 = 256;
/// How many sizes there are: the biggest has 1 MiB. A bigger write is rare (a model or an image that arrives), and its buffer
/// is freed as always.
const SIZES: usize = 13;
/// The most that the free buffers hold together. A scene that opens writes hundreds of megabytes at once: only a part of
/// them is kept.
const MOST: u64 = 8 << 20;
/// After how many submissions the ones that nobody needed are freed: 2 to 4 seconds of a game.
const LOOK: u64 = 256;

#[derive(Debug)]
struct Size<B> {
    free: Vec<B>,
    /// The fewest free ones at any moment since the last look: without them nothing would have been missing.
    spare: usize,
}

/// The room of the buffer for a write of `size` bytes. `None` = too big to keep: make one with that size, and free it.
pub(crate) fn room(size: u64) -> Option<u64> {
    let room = size.max(SMALLEST).checked_next_power_of_two()?;
    (room <= SMALLEST << (SIZES - 1)).then_some(room)
}

/// The free buffers of a device, by size. It only keeps them: making and freeing is with who calls.
#[derive(Debug)]
pub(crate) struct StagingPool<B> {
    sizes: [Size<B>; SIZES],
    bytes: u64,
    looked: u64,
}

impl<B> StagingPool<B> {
    pub fn new() -> Self {
        Self {
            sizes: array::from_fn(|_| Size { free: Vec::new(), spare: 0 }),
            bytes: 0,
            looked: 0,
        }
    }

    /// `room` is what `room()` gave.
    fn size(&mut self, room: u64) -> &mut Size<B> {
        &mut self.sizes[(room / SMALLEST).trailing_zeros() as usize]
    }

    /// A free buffer with exactly this room.
    pub fn take(&mut self, room: u64) -> Option<B> {
        let size = self.size(room);
        let buffer = size.free.pop();
        size.spare = size.spare.min(size.free.len());
        if buffer.is_some() {
            self.bytes -= room;
        }
        buffer
    }

    /// The card is done with a buffer. Gives it back when there are enough already: free it.
    pub fn give(&mut self, room: u64, buffer: B) -> Option<B> {
        if self.bytes + room > MOST {
            return Some(buffer);
        }
        self.bytes += room;
        self.size(room).free.push(buffer);
        None
    }

    /// `submission` is the last one that the card finished. From time to time, takes out the buffers that nobody needed since
    /// the last look: free them.
    pub fn look(&mut self, submission: u64) -> Vec<B> {
        if submission < self.looked.saturating_add(LOOK) {
            return Vec::new();
        }
        self.looked = submission;
        let mut out = Vec::new();
        for (i, size) in self.sizes.iter_mut().enumerate() {
            // The oldest ones go.
            out.extend(size.free.drain(..size.spare));
            self.bytes -= size.spare as u64 * (SMALLEST << i);
            size.spare = size.free.len();
        }
        out
    }

    /// All of them, when the device ends.
    pub fn drain(&mut self) -> Vec<B> {
        self.bytes = 0;
        self.sizes
            .iter_mut()
            .flat_map(|size| {
                size.spare = 0;
                size.free.drain(..)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Pool = StagingPool<u32>;

    #[test]
    fn a_write_gets_a_buffer_with_room() {
        assert_eq!(
            [1, 256, 257, 4096, 1 << 20].map(room),
            [256, 256, 512, 4096, 1 << 20].map(Some)
        );
        assert_eq!([(1 << 20) + 1, u64::MAX].map(room), [None, None]);
        let mut pool = Pool::new();
        assert_eq!(pool.take(256), None);
        assert_eq!((pool.give(256, 1), pool.give(1 << 20, 2)), (None, None));
        assert_eq!((pool.take(512), pool.take(1 << 20), pool.take(256), pool.take(256)), (None, Some(2), Some(1), None));
        assert_eq!(pool.bytes, 0);
    }

    #[test]
    fn it_holds_only_some_megabytes() {
        let mut pool = Pool::new();
        for i in 0..8 {
            assert_eq!(pool.give(1 << 20, i), None);
        }
        assert_eq!(pool.give(256, 8), Some(8), "full");
        assert!(pool.take(1 << 20).is_some());
        assert_eq!(pool.give(256, 8), None);
        assert_eq!(pool.drain().len(), 8);
        assert_eq!((pool.bytes, pool.take(256)), (0, None));
    }

    /// Three buffers go around in every frame; the other ones were only for the start.
    #[test]
    fn what_nobody_needs_leaves() {
        let mut pool = Pool::new();
        for i in 0..20 {
            assert_eq!(pool.give(1024, i), None);
        }
        let mut gone = 0;
        for submission in 0..LOOK * 3 {
            let used: Vec<u32> = (0..3).map(|_| pool.take(1024).expect("there is always one")).collect();
            gone += pool.look(submission).len();
            for buffer in used {
                assert_eq!(pool.give(1024, buffer), None);
            }
        }
        assert_eq!((gone, pool.bytes), (17, 3 * 1024));
    }
}
