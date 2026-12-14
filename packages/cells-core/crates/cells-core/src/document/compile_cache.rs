//! The compile, kept per source (Doenet/DoenetML#3027). A [`Compiled`]
//! depends on the source alone (ADR 0015) and the few load options that
//! shape it, never on the seed, the variant or saved state, so a load of
//! wire-format bytes ([`Document::load_owned`](super::Document::load_owned))
//! that this thread has compiled before takes the compile it made then,
//! and skips both the read of the bytes and the compile: what a host pays
//! when it loads the same document again, as an editor's reload does
//! across the variants of one source, or a page showing one activity for
//! several students.
//!
//! A source is found by a hash of its bytes and confirmed by comparing
//! them, so two sources never share a compile. The cache keeps the last
//! [`DEFAULT_CAPACITY`] sources, each with its bytes, the most recently
//! used kept longest; [`set_compile_cache_capacity`] changes how many (0
//! turns it off) and [`clear_compile_cache`] empties it, for a host that
//! wants the memory back.

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use crate::compile::Compiled;

/// How many sources the cache keeps unless told otherwise.
pub(crate) const DEFAULT_CAPACITY: usize = 4;

/// The load options a compile depends on: the checks and passes it runs,
/// and the host's settings it plans in (`LoadOptions::host`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CompileKey {
    pub(crate) checks: bool,
    pub(crate) classifies: bool,
    pub(crate) prune: bool,
    pub(crate) folds: bool,
    pub(crate) shares: bool,
    /// The host's normalized `maxNumAttempts`, by its bits.
    pub(crate) max_num_attempts: Option<u64>,
    /// The words the host rendered in the document's language.
    pub(crate) words: Arc<crate::Words>,
}

struct Entry {
    hash: u64,
    key: CompileKey,
    bytes: Vec<u8>,
    compiled: Arc<Compiled>,
}

struct Cache {
    capacity: usize,
    /// Least recently used first.
    entries: Vec<Entry>,
}

thread_local! {
    static CACHE: RefCell<Cache> = const {
        RefCell::new(Cache {
            capacity: DEFAULT_CAPACITY,
            entries: Vec::new(),
        })
    };
}

fn hash(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

/// The compile of `bytes` under `key`, if this thread made one and still
/// keeps it.
pub(crate) fn get(bytes: &[u8], key: &CompileKey) -> Option<Arc<Compiled>> {
    let h = hash(bytes);
    CACHE.with_borrow_mut(|c| {
        let i = c
            .entries
            .iter()
            .position(|e| e.hash == h && e.key == *key && e.bytes == bytes)?;
        let entry = c.entries.remove(i);
        let compiled = entry.compiled.clone();
        c.entries.push(entry);
        Some(compiled)
    })
}

/// Keep `compiled`, the compile of `bytes` under `key`, dropping the least
/// recently used source when the cache is full.
pub(crate) fn put(bytes: Vec<u8>, key: CompileKey, compiled: Arc<Compiled>) {
    CACHE.with_borrow_mut(|c| {
        if c.capacity == 0 {
            return;
        }
        while c.entries.len() >= c.capacity {
            c.entries.remove(0);
        }
        c.entries.push(Entry {
            hash: hash(&bytes),
            key,
            bytes,
            compiled,
        });
    })
}

/// Whether the cache keeps anything: a load that will not keep its bytes
/// frees them before the compile.
pub(crate) fn enabled() -> bool {
    CACHE.with_borrow(|c| c.capacity > 0)
}

/// Empty this thread's compile cache.
pub fn clear_compile_cache() {
    CACHE.with_borrow_mut(|c| c.entries.clear());
}

/// Keep at most `capacity` sources in this thread's compile cache (0 turns
/// it off), dropping the least recently used beyond it.
pub fn set_compile_cache_capacity(capacity: usize) {
    CACHE.with_borrow_mut(|c| {
        c.capacity = capacity;
        let excess = c.entries.len().saturating_sub(capacity);
        c.entries.drain(..excess);
    })
}

/// How many sources this thread's compile cache keeps now.
pub fn compile_cache_len() -> usize {
    CACHE.with_borrow(|c| c.entries.len())
}
