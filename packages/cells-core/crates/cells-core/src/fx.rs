//! The core's hash maps and sets: keyed by its small ids and short texts,
//! hashed a word at a time (the rotate and multiply of rustc's
//! `FxHasher`) rather than by the standard library's SipHash, which a
//! load spent an eighth of its time in. No key comes from outside the
//! document's own source, so no flooding attack applies; and an order
//! read from one is no more fixed than before (none is relied on).

/// A word-at-a-time hasher for the core's small keys.
#[derive(Default, Clone, Copy)]
pub struct Fx(u64);

impl std::hash::Hasher for Fx {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut w = [0u8; 8];
            w[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(w));
        }
    }
    fn write_u8(&mut self, n: u8) {
        self.write_u64(n as u64);
    }
    fn write_u16(&mut self, n: u16) {
        self.write_u64(n as u64);
    }
    fn write_u32(&mut self, n: u32) {
        self.write_u64(n as u64);
    }
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
    fn finish(&self) -> u64 {
        // The multiply leaves the entropy in the high bits, and a hash
        // table picks its bucket by the low ones: rotated, as rustc-hash
        // does, keys that differ only high (two ids of one key) don't pile
        // into one bucket.
        self.0.rotate_left(26)
    }
}

/// What builds an [`Fx`].
pub type FxBuild = std::hash::BuildHasherDefault<Fx>;

/// A hash map of the core's.
pub type HashMap<K, V> = std::collections::HashMap<K, V, FxBuild>;

/// A hash set of the core's.
pub type HashSet<T> = std::collections::HashSet<T, FxBuild>;

/// The name the compile's maps went by.
pub(crate) type FxMap<K, V> = HashMap<K, V>;
