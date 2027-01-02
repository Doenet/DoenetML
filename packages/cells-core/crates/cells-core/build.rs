//! The release id: the DoenetML release's version and the source revision,
//! so saved state names the core that made it. The version is the one the
//! published npm packages share (one versioning system says what is
//! backwards incompatible, ADR 0148), read from `@doenet/standalone`'s
//! manifest; the crate's own version means nothing. `CELLS_CORE_RELEASE` overrides it; a
//! tree with uncommitted changes is marked `.dirty`, and with no revision
//! known it is the version and `unknown`.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// A published package's manifest: they all have the release's version
/// (the fixed group of `.changeset/config.json`).
const MANIFEST: &str = "../../../standalone/package.json";

fn release_version() -> String {
    let text = std::fs::read_to_string(MANIFEST)
        .unwrap_or_else(|e| panic!("the release's version, from {MANIFEST}: {e}"));
    text.lines()
        .find_map(|l| l.trim().strip_prefix(r#""version": ""#)?.split('"').next())
        .unwrap_or_else(|| panic!("no version in {MANIFEST}"))
        .to_string()
}

fn main() {
    println!("cargo:rerun-if-env-changed=CELLS_CORE_RELEASE");
    // A change to the source or the locked dependencies, or a new commit,
    // is a new release.
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=../../Cargo.lock");
    println!("cargo:rerun-if-changed={MANIFEST}");
    if let Some(dir) = git(&["rev-parse", "--git-dir"]) {
        println!("cargo:rerun-if-changed={dir}/HEAD");
        println!("cargo:rerun-if-changed={dir}/index");
    }
    let release = std::env::var("CELLS_CORE_RELEASE").unwrap_or_else(|_| {
        let version = release_version();
        match git(&["rev-parse", "HEAD"]) {
            Some(rev) => {
                let dirty = git(&["status", "--porcelain", "--", ".", "../../Cargo.lock"])
                    .is_some_and(|s| !s.is_empty());
                format!("{version}+{rev}{}", if dirty { ".dirty" } else { "" })
            }
            None => format!("{version}+unknown"),
        }
    });
    println!("cargo:rustc-env=CELLS_CORE_RELEASE={release}");
}
