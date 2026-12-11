//! The erasure check (`cells_core::testing::erasure`, ADR 0105 §2) for
//! numeric lowering: each document loaded as the core loads it and with
//! every math kept symbolic, and every way the two disagree in what a
//! student or author sees, at load and after each request of the round
//! trip.
//!
//! Documents: the golden set, `fixtures/sir.doenet` and the smallest
//! fixture of each shape; with `--snippets`, also every DoenetML snippet
//! written as a raw string (`r#"<…"#`) in `crates/cells-core/tests/*.rs`;
//! or the documents named on the command line.
//!
//! Prints a count of divergences by kind, then each document's
//! divergences (at most `ERASURE_SHOW`, default 5, of each kind per
//! document). `ERASURE_NO_REQUESTS=1` skips the requests.
//!
//!   cargo run --release -p cells-bench --example erasure [-- --snippets | doc.doenet ...]

use std::collections::BTreeMap;
use std::path::Path;

use cells_bench::script::sources;
use cells_core::testing::erasure::{Divergence, compare_with};
use cells_core::testing::test_utils::{dast_json, repo_root};

/// Every raw-string DoenetML snippet in the test files under `dir`, named
/// `file:line`.
fn snippets(dir: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect();
    files.sort();
    for p in files {
        let text = std::fs::read_to_string(&p).unwrap();
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        let mut rest = text.as_str();
        let mut offset = 0;
        while let Some(i) = rest.find("r#\"") {
            let start = i + 3;
            let Some(len) = rest[start..].find("\"#") else {
                break;
            };
            let body = &rest[start..start + len];
            let line = text[..offset + i].lines().count() + 1;
            // DoenetML, not a format string with holes or a fragment of
            // JSON.
            if body.trim_start().starts_with('<') && !body.contains("{}") {
                out.push((format!("{name}:{line}"), body.to_string()));
            }
            offset += start + len + 2;
            rest = &rest[start + len + 2..];
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let show: usize = std::env::var("ERASURE_SHOW")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let requests = std::env::var("ERASURE_NO_REQUESTS").is_err();
    let root = repo_root();
    let mut docs: Vec<(String, String)> = Vec::new();
    let named: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if named.is_empty() {
        for (name, path) in sources(&root) {
            docs.push((name, std::fs::read_to_string(path).unwrap()));
        }
    } else {
        for p in named {
            docs.push((p.clone(), std::fs::read_to_string(p).unwrap()));
        }
    }
    if args.iter().any(|a| a == "--snippets") {
        docs.extend(snippets(&root.join("crates/cells-core/tests")));
    }
    let results = cells_core::testing::par_map(&docs, |(_, source)| {
        let json = dast_json(source);
        std::panic::catch_unwind(|| compare_with(json.as_bytes(), requests))
            .map_err(|_| "panicked".to_string())
    });
    let mut kinds: BTreeMap<&'static str, (usize, usize)> = BTreeMap::new();
    let mut agreeing = 0;
    let mut panicked = Vec::new();
    for ((name, _), result) in docs.iter().zip(&results) {
        let found = match result {
            Ok(found) => found,
            Err(_) => {
                panicked.push(name.clone());
                continue;
            }
        };
        if found.is_empty() {
            agreeing += 1;
            continue;
        }
        let mut per: BTreeMap<&'static str, Vec<&Divergence>> = BTreeMap::new();
        for d in found {
            per.entry(d.kind()).or_default().push(d);
        }
        println!("== {name}");
        for (kind, ds) in &per {
            let e = kinds.entry(kind).or_default();
            e.0 += 1;
            e.1 += ds.len();
            for d in ds.iter().take(show) {
                println!("{d}");
            }
            if ds.len() > show {
                println!("… {} more {kind}", ds.len() - show);
            }
        }
    }
    println!();
    println!(
        "{} documents: {agreeing} agree, {} diverge, {} panicked",
        docs.len(),
        docs.len() - agreeing - panicked.len(),
        panicked.len()
    );
    println!("| kind | documents | divergences |");
    println!("|---|---:|---:|");
    for (kind, (d, n)) in &kinds {
        println!("| {kind} | {d} | {n} |");
    }
    if !panicked.is_empty() {
        println!("panicked: {}", panicked.join(", "));
    }
}
