//! A growable column stored in fixed-size chunks: what a build keeps per
//! slot while it expands.
//!
//! A build can't know how many slots it makes until it has made them: the
//! templates give a lower bound, the previous build a guess, and repeats
//! settle their counts as the build goes. A `Vec` that outgrows its guess
//! doubles, so it ends up to twice the size it needs, and while it copies,
//! the old buffer and the new one are both alive. With `sources` at 64
//! bytes a slot, that copy sets a load's peak heap, and in wasm, whose
//! linear memory never shrinks, the page's memory for as long as it is
//! open. A `ChunkVec` grows by adding a chunk and never copies, so it holds
//! at most one chunk it doesn't use.

use std::ops::{Index, IndexMut};

/// log2 of the elements per chunk: 1,024, which for `sources` is 64 KiB,
/// one wasm page.
const SHIFT: u32 = 10;
const CHUNK: usize = 1 << SHIFT;
const MASK: usize = CHUNK - 1;

/// A column of `T` indexed like a `Vec`, in chunks of [`CHUNK`] that are
/// never moved once made.
#[derive(Debug, Clone)]
pub(in crate::build) struct ChunkVec<T> {
    chunks: Vec<Vec<T>>,
    len: usize,
}

impl<T> Default for ChunkVec<T> {
    fn default() -> Self {
        ChunkVec {
            chunks: Vec::new(),
            len: 0,
        }
    }
}

impl<T> ChunkVec<T> {
    /// An empty column, with room in its chunk list for `n` elements'
    /// chunks: the list is small, but sizing it once avoids its doublings.
    pub(in crate::build) fn with_chunks_for(n: usize) -> Self {
        ChunkVec {
            chunks: Vec::with_capacity(n.div_ceil(CHUNK)),
            len: 0,
        }
    }

    #[inline]
    pub(in crate::build) fn len(&self) -> usize {
        self.len
    }

    /// The last chunk, a new one if the last is full.
    #[inline]
    fn open_chunk(&mut self) -> &mut Vec<T> {
        if self.len & MASK == 0 {
            self.chunks.push(Vec::with_capacity(CHUNK));
        }
        // A chunk was just pushed, or the last one has room.
        let last = self.chunks.len() - 1;
        &mut self.chunks[last]
    }

    #[inline]
    pub(in crate::build) fn push(&mut self, value: T) {
        self.open_chunk().push(value);
        self.len += 1;
    }

    pub(in crate::build) fn iter(&self) -> impl Iterator<Item = &T> {
        self.chunks.iter().flatten()
    }

    /// How many elements the chunks have room for, the ones in use
    /// included.
    #[cfg(test)]
    fn capacity(&self) -> usize {
        self.chunks.iter().map(Vec::capacity).sum()
    }
}

impl<T: Clone> ChunkVec<T> {
    /// Append `n` copies of `value`.
    pub(in crate::build) fn extend_repeat(&mut self, value: T, mut n: usize) {
        while n > 0 {
            let chunk = self.open_chunk();
            let k = n.min(CHUNK - chunk.len());
            chunk.extend(std::iter::repeat_n(value.clone(), k));
            self.len += k;
            n -= k;
        }
    }
}

impl<T> Index<usize> for ChunkVec<T> {
    type Output = T;

    #[inline]
    fn index(&self, i: usize) -> &T {
        // Past the length is past the last chunk, or past what the last
        // chunk holds: either index panics.
        &self.chunks[i >> SHIFT][i & MASK]
    }
}

impl<T> IndexMut<usize> for ChunkVec<T> {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.chunks[i >> SHIFT][i & MASK]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_like_a_vec_across_chunks() {
        let mut c = ChunkVec::default();
        let mut v = Vec::new();
        for i in 0..3 * CHUNK + 5 {
            c.push(i);
            v.push(i);
        }
        c.extend_repeat(7, 2 * CHUNK - 3);
        v.extend(std::iter::repeat_n(7, 2 * CHUNK - 3));
        assert_eq!(c.len(), v.len());
        for (i, x) in v.iter().enumerate() {
            assert_eq!(c[i], *x);
        }
        assert!(c.iter().eq(v.iter()));
        c[CHUNK] = 0;
        assert_eq!(c[CHUNK], 0);
    }

    #[test]
    fn holds_at_most_one_chunk_it_does_not_use() {
        let mut c = ChunkVec::with_chunks_for(0);
        for n in [1, CHUNK - 1, CHUNK, 3 * CHUNK + 1] {
            c.extend_repeat(0u8, n);
            assert!(
                c.capacity() - c.len() < CHUNK,
                "{} of {}",
                c.len(),
                c.capacity()
            );
        }
    }

    #[test]
    #[should_panic]
    fn refuses_an_index_past_its_length() {
        let mut c = ChunkVec::default();
        c.push(1);
        let _ = c[1];
    }
}
