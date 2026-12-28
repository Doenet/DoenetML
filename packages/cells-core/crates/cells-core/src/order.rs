//! Sorting, compiled once. The standard library's sorts are generic in the
//! element and the comparison, so each call site compiles its own copy of
//! several kilobytes: over a hundred of them were 5% of the wasm. Here the
//! algorithm works on positions, and a call site adds only its comparison
//! and a swap. Every sort is stable.

use std::cmp::Ordering;

/// Sorts a slice in place, as `sort`, `sort_by` and `sort_by_key` do. The
/// core uses these in place of the standard library's, its unstable ones
/// included, for the wasm's size.
pub(crate) trait InOrder<T> {
    /// As `sort`.
    fn order(&mut self)
    where
        T: Ord;
    /// As `sort_by`.
    fn order_by(&mut self, compare: impl FnMut(&T, &T) -> Ordering);
    /// As `sort_by_key`.
    fn order_by_key<K: Ord>(&mut self, key: impl FnMut(&T) -> K);
}

impl<T> InOrder<T> for [T] {
    fn order(&mut self)
    where
        T: Ord,
    {
        self.order_by(T::cmp);
    }

    fn order_by(&mut self, mut compare: impl FnMut(&T, &T) -> Ordering) {
        let n = self.len();
        let mut few = [0; FEW];
        let mut many = Vec::new();
        let at = match few.get_mut(..n) {
            Some(few) => few,
            None => {
                many.resize(n, 0);
                &mut many[..]
            }
        };
        if !positions(at, &mut |i, j| compare(&self[i], &self[j])) {
            return;
        }
        place(at, &mut |i, j| self.swap(i, j));
    }

    fn order_by_key<K: Ord>(&mut self, mut key: impl FnMut(&T) -> K) {
        self.order_by(|a, b| key(a).cmp(&key(b)));
    }
}

/// Gathers what an iterator gives into a map or a set kept in order, one
/// entry after the other, the last of equal keys kept, as `collect` does.
/// `collect` first sorts them, by a sort compiled for each iterator it is
/// called on: the maps the core makes are small, and its copies were 1% of
/// the wasm.
pub(crate) trait Gather: Iterator + Sized {
    fn gathered<M: Default + Extend<Self::Item>>(self) -> M {
        let mut out = M::default();
        out.extend(self);
        out
    }
}

impl<I: Iterator> Gather for I {}

/// How many elements are sorted without allocating.
const FEW: usize = 20;

/// Fill `at` with the positions `0..at.len()` in the order `compare` gives
/// their elements, equal ones in their own order, in O(n log n) comparisons.
/// They are a permutation whatever `compare` says, so one that is no total
/// order gives some order of the elements. False when that is the
/// order they are in, and `at` is then not filled.
fn positions(at: &mut [u32], compare: &mut dyn FnMut(usize, usize) -> Ordering) -> bool {
    let n = at.len();
    let mut after = |i: u32, j: u32| compare(i as usize, j as usize) == Ordering::Greater;
    if !(1..n as u32).any(|i| after(i - 1, i)) {
        return false;
    }
    for (i, p) in (0..).zip(at.iter_mut()) {
        *p = i;
    }
    // Runs of `FEW` by insertion, then merged by twos.
    for run in at.chunks_mut(FEW) {
        for i in 1..run.len() {
            let p = run[i];
            let mut j = i;
            while j > 0 && after(run[j - 1], p) {
                run[j] = run[j - 1];
                j -= 1;
            }
            run[j] = p;
        }
    }
    let mut left = Vec::new();
    let mut width = FEW;
    while width < n {
        for pair in at.chunks_mut(2 * width) {
            if pair.len() <= width || !after(pair[width - 1], pair[width]) {
                continue;
            }
            left.clear();
            left.extend_from_slice(&pair[..width]);
            let (mut l, mut r, mut out) = (0, width, 0);
            while l < left.len() {
                if r < pair.len() && after(left[l], pair[r]) {
                    pair[out] = pair[r];
                    r += 1;
                } else {
                    pair[out] = left[l];
                    l += 1;
                }
                out += 1;
            }
        }
        width *= 2;
    }
    true
}

/// Move each element from position `at[i]` to `i`, by swaps. Linear: a swap
/// moves one element out of its place, and the loop inside follows the
/// moves of the one element that belongs at `i`.
fn place(at: &mut [u32], swap: &mut dyn FnMut(usize, usize)) {
    for i in 0..at.len() {
        // Where the swaps so far left the element that belongs here.
        let mut from = at[i] as usize;
        while from < i {
            from = at[from] as usize;
        }
        at[i] = from as u32;
        if from != i {
            swap(i, from);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::InOrder as _;
    use std::cmp::{Ordering, Reverse};
    use std::path::{Path, PathBuf};

    /// A linear congruential generator: the same numbers on every run.
    fn random(x: &mut u64) -> u64 {
        *x = x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        *x >> 33
    }

    /// (key, position) for `n` elements in several shapes: random with few
    /// and many equal keys, in order, reversed, all equal, and in order but
    /// for the last or the first.
    fn shapes(n: u64, x: &mut u64) -> Vec<Vec<(u64, u64)>> {
        let mut out: Vec<Vec<(u64, u64)>> = [3, 50, u64::MAX]
            .into_iter()
            .map(|keys| (0..n).map(|i| (random(x) % keys, i)).collect())
            .collect();
        let made: [&dyn Fn(u64) -> u64; 5] = [&|i| i, &|i| n - i, &|_| 1, &|i| (i + 1) % n, &|i| {
            (i + n - 1) % n
        }];
        out.extend(made.map(|key| (0..n).map(|i| (key(i), i)).collect()));
        out
    }

    /// The same order as the standard library's stable sort, at every
    /// length around the runs' and at 100,000.
    #[test]
    fn sorts_as_the_standard_library_does() {
        let mut x = 7;
        for n in (0..70).chain([127, 128, 129, 160, 161, 1000, 100_000]) {
            for v in shapes(n, &mut x) {
                let (mut ours, mut theirs) = (v.clone(), v.clone());
                ours.order_by_key(|p| p.0);
                theirs.sort_by_key(|p| p.0);
                assert!(ours == theirs, "{n} elements, by key");
                let (mut ours, mut theirs) = (v.clone(), v);
                ours.order_by(|a, b| b.0.cmp(&a.0));
                theirs.sort_by_key(|p| Reverse(p.0));
                assert!(ours == theirs, "{n} elements, reversed");
                ours.order();
                theirs.sort();
                assert!(ours == theirs, "{n} elements, plain");
            }
        }
    }

    /// No input takes more than n log2 n comparisons and a few per element,
    /// a comparison that answers at random included.
    #[test]
    fn compares_n_log_n_times() {
        let mut x = 7;
        let n = 100_000;
        let most = n * 17 + n * 12;
        for mut v in shapes(n, &mut x) {
            let mut compared = 0;
            v.order_by(|a, b| {
                compared += 1;
                a.0.cmp(&b.0)
            });
            assert!(compared <= most, "{compared} comparisons");
        }
        let mut v: Vec<u64> = (0..n).collect();
        let mut compared = 0;
        v.order_by(|_, _| {
            compared += 1;
            random(&mut x).cmp(&random(&mut x))
        });
        assert!(compared <= most, "{compared} comparisons, at random");
    }

    /// A comparison that is no total order leaves the same elements, in
    /// some order: one that puts NaN equal to everything, one that calls
    /// everything greater, and one that answers at random.
    #[test]
    fn takes_a_comparison_that_is_no_order() {
        let mut x = 7;
        for n in [2, 3, 19, 20, 21, 40, 41, 1000] {
            let made: Vec<f64> = (0..n)
                .map(|_| match random(&mut x) % 4 {
                    0 => f64::NAN,
                    k => (random(&mut x) % 100 * k) as f64,
                })
                .collect();
            let bits = |v: &[f64]| {
                let mut bits: Vec<u64> = v.iter().map(|f| f.to_bits()).collect();
                bits.sort_unstable();
                bits
            };
            let check = |compare: &mut dyn FnMut(&f64, &f64) -> Ordering| {
                let mut v = made.clone();
                v.order_by(compare);
                assert_eq!(bits(&v), bits(&made), "{n} elements");
            };
            check(&mut |a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            check(&mut |_, _| Ordering::Greater);
            check(&mut |_, _| random(&mut x).cmp(&random(&mut x)));
        }
    }

    /// The core's own code sorts with this module: each `sort` of the
    /// standard library's is several kilobytes of wasm more.
    #[test]
    fn the_core_uses_no_other_sort() {
        fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if path.is_dir() {
                    if name != "testing" {
                        sources(&path, out);
                    }
                } else if name.ends_with(".rs") && !name.contains("test") && !name.contains("spec.")
                {
                    out.push(path);
                }
            }
        }
        let mut files = Vec::new();
        sources(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut files,
        );
        assert!(files.len() > 100, "few sources found");
        let mut found = Vec::new();
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            let mut in_tests = false;
            let mut after_cfg = false;
            for (n, line) in (1..).zip(text.lines()) {
                if after_cfg && line.starts_with("mod ") && line.ends_with('{') {
                    in_tests = true;
                } else if line == "}" {
                    in_tests = false;
                }
                after_cfg = line == "#[cfg(test)]";
                let sorts = [".sort(", ".sort_by", ".sort_unstable"];
                if !in_tests && sorts.iter().any(|s| line.contains(s)) {
                    found.push(format!("{}:{n}: {}", path.display(), line.trim()));
                }
            }
        }
        assert!(
            found.is_empty(),
            "use `order`, `order_by` or `order_by_key` (crate::order::InOrder), which is \
             compiled once:\n{}",
            found.join("\n")
        );
    }
}
