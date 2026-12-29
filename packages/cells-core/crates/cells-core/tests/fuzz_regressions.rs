//! The fuzz targets' inputs, replayed on stable Rust in every test run:
//! each crash the fuzzer found (`fuzz/regressions/<target>/`, minimized
//! and kept once fixed) and each seed (`fuzz/seeds/<target>/`). A target
//! is a function of `cells_core::testing::fuzz`, the one the nightly
//! fuzzer (`fuzz/`, `.github/workflows/cells-core-fuzz.yml`) runs, so a
//! crash it finds is fixed here first and stays fixed.
//!
//! Why it earns CI time: a crash the fuzzer found is a panic, a stack
//! overflow or an allocation trap a host's bytes or a student's acts can
//! cause, which ends the wasm instance. Replaying each one costs
//! milliseconds; the seeds, every golden document loaded and ticked, a
//! few seconds.

use std::path::{Path, PathBuf};

use cells_core::testing::fuzz;
use cells_core::testing::test_utils::repo_root;

/// The files in `fuzz/<dir>/<target>/`, in order; none when it is absent.
fn inputs(dir: &str, target: &str) -> Vec<PathBuf> {
    let at = repo_root().join("fuzz").join(dir).join(target);
    let Ok(entries) = std::fs::read_dir(&at) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    files.retain(|p| p.is_file());
    files.sort();
    files
}

/// Runs `run` on every input of `target`, naming the one that panics.
fn replay(target: &str, run: impl Fn(&[u8])) -> usize {
    let files: Vec<PathBuf> = ["regressions", "seeds"]
        .iter()
        .flat_map(|dir| inputs(dir, target))
        .collect();
    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        let name = path.strip_prefix(repo_root()).unwrap_or(Path::new(""));
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&bytes)));
        assert!(outcome.is_ok(), "{} panics", name.display());
    }
    files.len()
}

#[test]
fn load_json_inputs_load_or_are_refused() {
    let n = replay("load_json", |b| {
        if !b.starts_with(b"CDST") {
            fuzz::load(b)
        }
    });
    assert!(n > 0, "no seeds: run scripts/fuzz-seeds.sh");
}

#[test]
fn load_binary_inputs_load_or_are_refused() {
    let n = replay("load_binary", |b| {
        let mut bytes = b"CDST".to_vec();
        bytes.extend_from_slice(b.strip_prefix(b"CDST").unwrap_or(b));
        fuzz::load(&bytes)
    });
    assert!(n > 0, "no seeds: run scripts/fuzz-seeds.sh");
}

#[test]
fn math_text_inputs_load_or_are_refused() {
    let n = replay("math_text", |b| {
        if let Ok(text) = std::str::from_utf8(b) {
            fuzz::math_text(text)
        }
    });
    assert!(n > 0, "no seeds");
}

#[test]
fn load_and_tick_inputs_never_panic() {
    let n = replay("load_and_tick", fuzz::load_and_tick);
    assert!(n > 0, "no seeds: run scripts/fuzz-seeds.sh");
}
