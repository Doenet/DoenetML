//! CI's performance gate for the cells core (Doenet/DoenetML#3020), in
//! three parts, none of which drifts the way a committed timing baseline
//! does. `scripts/perf-gate.sh` runs them; `packages/benchmark/METHOD.md`
//! says why each is what it is.
//!
//! - **Exact counts** (`--counts`): for each case of `CASES`, the cells,
//!   the instructions and the cells a tick changes, and from a counting
//!   allocator the bytes and allocations of a load, its peak heap, the
//!   heap the loaded document keeps, and the bytes a tick allocates. They
//!   are the same on every run of the same code with the same toolchain,
//!   so `--check-counts` fails on any difference from
//!   `perf-gate-counts/`, up or down: a change of cost updates the file
//!   in the same PR, where review sees it, and an improvement is locked in
//!   at once.
//! - **Time against the merge base** (`--time`, then `--compare`): the
//!   change and its merge base with `main`, built side by side with this
//!   same harness, run alternately on one machine; each case's load and
//!   tick medians compared, within the limits below, which the measured
//!   noise of that comparison sets. Nothing about time is committed.
//! - **Fixed budgets** (`perf-budgets.json`): absolute limits from product
//!   goals, which catch what no single comparison can see (twenty changes
//!   each 3% slower). They are edited by hand, by a decision, and never
//!   written by a run.
//!
//! And the scaling of load and tick from 10,000 to 40,000 elements, which
//! needs no baseline at all: a tick above n^1.15, or a load above its
//! limit in the budgets, fails.
//!
//! The counts are recorded from the build CI checks them with, which
//! `scripts/perf-gate.sh` makes: a release build with
//! `CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16
//! CARGO_PROFILE_RELEASE_DEBUG=0`. The workspace's own release profile
//! (fat link-time optimization, one codegen unit) gives counts a few
//! percent off, so never record them from it.
//!
//!   perf_gate --counts=<out.json | dir/>
//!   perf_gate --check-counts=<baseline.json | dir/> [--counts=<out.json | dir/>]
//!
//! Counts are one JSON file, or, for a path that is a directory or names
//! no `.json` file, a directory of one `<case>.json` per case: the
//! committed baseline is `perf-gate-counts/`, so two PRs that move
//! different cases touch different files.
//!   perf_gate --time=<out.json>
//!   perf_gate --compare --base=<a.json,...> --change=<b.json,...>
//!             --budgets=<perf-budgets.json> --counts-of=<counts.json>

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

use cells_core::testing::dast::{Element, Node, build, el};
use cells_core::{CellIdx, Document, LoadOptions, Request};
use cells_gate::shapes::{Shape, cell, shape};
use serde_json::{Value, json};

/// The heap, counted: every allocation goes through the system allocator
/// and these counters, which `Since` reads around a load or a tick.
struct Counting;

static ALLOCATED: AtomicU64 = AtomicU64::new(0);
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static LIVE: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU64 = AtomicU64::new(0);

fn grew(size: usize) {
    ALLOCATED.fetch_add(size as u64, Relaxed);
    ALLOCS.fetch_add(1, Relaxed);
    let live = LIVE.fetch_add(size as u64, Relaxed) + size as u64;
    PEAK.fetch_max(live, Relaxed);
}

// SAFETY: every call is forwarded to `System` unchanged; the counters only
// observe.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size() as u64, Relaxed);
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            LIVE.fetch_sub(layout.size() as u64, Relaxed);
            grew(new_size);
        }
        p
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// The heap's counters from a starting point: what was allocated since,
/// in bytes and in allocations, and the peak of the live heap above where
/// it started.
struct Since {
    allocated: u64,
    allocs: u64,
    live: u64,
}

impl Since {
    fn now() -> Since {
        let live = LIVE.load(Relaxed);
        PEAK.store(live, Relaxed);
        Since {
            allocated: ALLOCATED.load(Relaxed),
            allocs: ALLOCS.load(Relaxed),
            live,
        }
    }
    fn allocated(&self) -> u64 {
        ALLOCATED.load(Relaxed) - self.allocated
    }
    fn allocs(&self) -> u64 {
        ALLOCS.load(Relaxed) - self.allocs
    }
    fn peak(&self) -> u64 {
        PEAK.load(Relaxed) - self.live
    }
}

/// The cases: a shape of `cells_bench::shapes` at a size. A shape at
/// 40,000 is also at 10,000, for its scaling.
const CASES: &[(&str, usize)] = &[
    ("depth", 1000),
    ("depth", 10000),
    ("depth", 40000),
    ("breadth", 1000),
    ("breadth", 10000),
    ("refs", 1000),
    ("refs", 10000),
    ("refs", 40000),
    ("coords", 1000),
    ("coords", 10000),
    ("poly", 1000),
    ("poly", 10000),
    ("symbolic", 1000),
    ("symbolic", 10000),
    ("symrepeat", 1000),
    ("symrepeat", 10000),
];
/// Loads per case in a timing run; the median is kept.
const LOADS: usize = 3;
/// Timed ticks per case in a timing run, after 3 warm-up ticks.
const TICKS: usize = 41;
/// A slow case's timed ticks stop once they add up to this, after at
/// least `MIN_TICKS`: a symbolic tick at 10,000 takes hundreds of ms.
const TICK_BUDGET_MS: f64 = 2000.0;
const MIN_TICKS: usize = 5;

/// A change's median over the merge base's, beyond which `--compare`
/// fails: a load, a tick. Set from the noise of the comparison itself
/// (METHOD.md, "The performance gate").
const LOAD_RATIO: f64 = 1.20;
const TICK_RATIO: f64 = 1.25;
/// A tick shorter than this is not compared: its median moves by more
/// than the limit between runs.
const MIN_TICK_MS: f64 = 0.05;
/// A tick's scaling from 10,000 to 40,000 elements.
const TICK_EXPONENT: f64 = 1.15;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn key(name: &str, n: usize) -> String {
    format!("{name}-{n}")
}

/// Shape `name` at size `n`, and its document element; a load builds the
/// DAST from it first, outside what is counted and timed.
fn shaped(name: &str, n: usize) -> (Shape, Element) {
    let s = shape(name, n).unwrap_or_else(|| panic!("no shape {name}"));
    let doc = s
        .elements
        .iter()
        .cloned()
        .fold(el("document"), |d, e| d.child(e));
    (s, doc)
}

/// Drag the shape's point to its check value and check what it computes;
/// the document is then ready to tick.
fn check(doc: &mut Document, s: &Shape, what: &str) -> CellIdx {
    let drag = cell(doc, s.drag);
    let (value, values) = &s.check;
    doc.request(&[Request {
        cell: drag,
        value: *value,
    }]);
    for (path, v) in values {
        let got = doc.cells[cell(doc, path).index()];
        assert_eq!(got, *v, "{what}: {path}");
    }
    drag
}

/// One case's exact counts.
fn counts(name: &str, n: usize) -> Value {
    let (s, element) = shaped(name, n);
    let d = build([Node::from(element)]);
    let at = Since::now();
    let mut doc = Document::load_dast(d, LoadOptions::default()).unwrap().0;
    let (load_bytes, load_allocs, load_peak) = (at.allocated(), at.allocs(), at.peak());
    let drag = check(&mut doc, &s, &key(name, n));
    // Two warm-up ticks, then one each way, counted.
    let mut changed = 0;
    let mut tick_bytes = 0;
    for (k, x) in [2.0, 3.0, 2.0, 3.0].into_iter().enumerate() {
        let at = Since::now();
        let t = doc.request(&[Request {
            cell: drag,
            value: x,
        }]);
        assert!(!t.changed.is_empty() && !t.rebuilt);
        if k >= 2 {
            changed = changed.max(t.changed.len());
            tick_bytes = tick_bytes.max(at.allocated());
        }
    }
    // What the document keeps: the live heap its drop frees. (The load
    // consumes the DAST, which it keeps in its compile, so a difference of
    // the live heap across the load would take the DAST off.)
    let (cells, instructions) = (doc.cells.len(), doc.program.len());
    let live = LIVE.load(Relaxed);
    drop(doc);
    let kept = live - LIVE.load(Relaxed);
    json!({
        "cells": cells,
        "instructions": instructions,
        "changed": changed,
        "load_bytes": load_bytes,
        "load_allocs": load_allocs,
        "load_peak_bytes": load_peak,
        "kept_bytes": kept,
        "tick_bytes": tick_bytes,
    })
}

/// One case's times in ms: the median load (from the DAST) and the median
/// tick.
fn time(name: &str, n: usize) -> Value {
    let mut loads = Vec::new();
    let mut last = None;
    for _ in 0..LOADS {
        let (s, element) = shaped(name, n);
        let d = build([Node::from(element)]);
        let t = Instant::now();
        let doc = Document::load_dast(d, LoadOptions::default()).unwrap().0;
        loads.push(t.elapsed().as_secs_f64() * 1e3);
        last = Some((doc, s));
    }
    let (mut doc, s) = last.unwrap();
    let drag = check(&mut doc, &s, &key(name, n));
    let mut ticks = Vec::new();
    let mut x = 2.0;
    for k in 0..TICKS + 3 {
        let t = Instant::now();
        doc.request(&[Request {
            cell: drag,
            value: x,
        }]);
        if k >= 3 {
            ticks.push(t.elapsed().as_secs_f64() * 1e3);
            if ticks.len() >= MIN_TICKS && ticks.iter().sum::<f64>() > TICK_BUDGET_MS {
                break;
            }
        }
        x = if x == 2.0 { 3.0 } else { 2.0 };
    }
    json!({ "load_ms": median(loads), "tick_ms": median(ticks) })
}

fn arg(name: &str) -> Option<String> {
    std::env::args()
        .skip(1)
        .find_map(|a| a.strip_prefix(&format!("--{name}=")).map(String::from))
}

fn flag(name: &str) -> bool {
    std::env::args().skip(1).any(|a| a == format!("--{name}"))
}

fn read(path: &str) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn write(path: &str, v: &Value) {
    std::fs::write(path, serde_json::to_string_pretty(v).unwrap() + "\n").unwrap();
}

/// Whether counts at `path` are a directory of one file per case
/// (`perf-gate-counts/`, so two changes to different cases touch different
/// files): a path that is a directory, or that names no `.json` file.
fn counts_dir(path: &str) -> bool {
    let p = std::path::Path::new(path);
    p.is_dir() || p.extension().is_none_or(|e| e != "json")
}

/// Counts as `{"cases": {...}}`, from one file or from a directory of
/// `<case>.json` files, each one case's counts.
fn read_counts(path: &str) -> Value {
    if !counts_dir(path) {
        return read(path);
    }
    let mut cases = serde_json::Map::new();
    let entries = std::fs::read_dir(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    for entry in entries {
        let file = entry.unwrap().path();
        if file.extension().is_some_and(|e| e == "json") {
            let name = file.file_stem().unwrap().to_string_lossy().into_owned();
            cases.insert(name, read(file.to_str().unwrap()));
        }
    }
    json!({ "cases": cases })
}

/// Counts written to one file, or to a directory of one file per case,
/// whose other `.json` files (a case no longer run) are removed.
fn write_counts(path: &str, counts: &Value) {
    if !counts_dir(path) {
        return write(path, counts);
    }
    std::fs::create_dir_all(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let cases = counts["cases"].as_object().unwrap();
    for entry in std::fs::read_dir(path).unwrap() {
        let file = entry.unwrap().path();
        let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
        if file.extension().is_some_and(|e| e == "json") && !cases.contains_key(&stem) {
            std::fs::remove_file(&file).unwrap();
        }
    }
    for (name, case) in cases {
        write(&format!("{path}/{name}.json"), case);
    }
}

/// Append `text` to the job's summary, when there is one.
fn summary(text: &str) {
    if let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY") {
        let mut s = std::fs::read_to_string(&path).unwrap_or_default();
        s += text;
        s += "\n";
        std::fs::write(&path, s).unwrap();
    }
}

/// Print the result, and exit 1 when something is over its limit.
fn finish(title: &str, table: &str, fails: &[String], advice: &str) {
    println!("## {title}\n\n{table}");
    summary(&format!("## {title}\n\n{table}"));
    if fails.is_empty() {
        println!("Within every limit.\n");
        summary("Within every limit.\n");
        return;
    }
    let list: String = fails.iter().map(|f| format!("- ❌ {f}\n")).collect();
    println!("{list}\n{advice}");
    summary(&format!("{list}\n{advice}\n"));
    std::process::exit(1);
}

const COUNT_FIELDS: &[&str] = &[
    "cells",
    "instructions",
    "changed",
    "load_bytes",
    "load_allocs",
    "load_peak_bytes",
    "kept_bytes",
    "tick_bytes",
];

/// The cases to time: every case, or those `PERF_GATE_CASES` names
/// (`refs-10000,depth-1000`), to profile one. A name that is no case's
/// stops the run. The counts always run every case: a case's counts
/// depend on the cases run before it in the process (the first pays the
/// core's one-time setup, and the math parser's cache of texts outlives a
/// load), so a case run alone counts differently from
/// `perf-gate-counts/`.
fn selected_cases() -> impl Iterator<Item = &'static (&'static str, usize)> {
    let only: Option<Vec<String>> = std::env::var("PERF_GATE_CASES")
        .ok()
        .map(|v| v.split(',').map(String::from).collect());
    for name in only.iter().flatten() {
        if !CASES.iter().any(|c| key(c.0, c.1) == *name) {
            let all: Vec<String> = CASES.iter().map(|c| key(c.0, c.1)).collect();
            panic!(
                "PERF_GATE_CASES: no case {name:?}; the cases are {}",
                all.join(",")
            );
        }
    }
    CASES
        .iter()
        .filter(move |c| only.as_ref().is_none_or(|o| o.contains(&key(c.0, c.1))))
}

/// The counts of every case.
fn all_counts() -> Value {
    let mut cases = serde_json::Map::new();
    for &(name, n) in CASES {
        cases.insert(key(name, n), counts(name, n));
    }
    json!({ "cases": cases })
}

/// `--check-counts`: any difference from the baseline fails.
fn check_counts(now: &Value, base: &Value) {
    let mut fails = Vec::new();
    let mut table = String::from("| case | measure | baseline | now |\n|---|---|---:|---:|\n");
    for (k, c) in now["cases"].as_object().unwrap() {
        for &f in COUNT_FIELDS {
            let (x, y) = (&c[f], &base["cases"][k][f]);
            if x != y {
                fails.push(format!("{k}: {f} {y} → {x}"));
                table += &format!("| {k} | {f} | {y} | {x} |\n");
            }
        }
    }
    if fails.is_empty() {
        table = format!(
            "Every count of the {} cases equals `perf-gate-counts/`.\n",
            now["cases"].as_object().unwrap().len()
        );
    }
    finish(
        "Cells core: exact counts",
        &table,
        &fails,
        "These counts are the same on every run of the same code, toolchain and build \
         profile; another build (fat link-time optimization, other codegen units) moves \
         them by a few percent. A change that moves one, up or down, updates \
         `crates/cells-gate/perf-gate-counts/` in the same PR, recorded from CI's build: \
         `CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
         CARGO_PROFILE_RELEASE_DEBUG=0 cargo run --release -p cells-gate --bin perf_gate -- \
         --counts=crates/cells-gate/perf-gate-counts/` (as `scripts/perf-gate.sh` builds it), \
         where review sees the difference.",
    );
}

/// `--compare`: the change's timing runs against the merge base's, the
/// fixed budgets, and the scaling.
fn compare(base: &[Value], change: &[Value], budgets: &Value, counts: &Value) {
    // The scaling and the budgets read cases by name.
    assert!(
        std::env::var_os("PERF_GATE_CASES").is_none(),
        "--compare reads every case: unset PERF_GATE_CASES"
    );
    let med = |runs: &[Value], k: &str, f: &str| {
        median(runs.iter().map(|r| r[k][f].as_f64().unwrap()).collect())
    };
    let mut fails = Vec::new();
    let mut table = String::from(
        "| case | load, base → change (ms) | ratio | tick, base → change (ms) | ratio |\n\
         |---|---|---:|---|---:|\n",
    );
    for &(name, n) in CASES {
        let k = key(name, n);
        let (lb, lc) = (med(base, &k, "load_ms"), med(change, &k, "load_ms"));
        let (tb, tc) = (med(base, &k, "tick_ms"), med(change, &k, "tick_ms"));
        let (lr, tr) = (lc / lb, tc / tb);
        if lr > LOAD_RATIO {
            fails.push(format!(
                "{k}: load {lr:.2}× the merge base's (limit {LOAD_RATIO}×)"
            ));
        }
        let timed = tb >= MIN_TICK_MS && tc >= MIN_TICK_MS;
        if timed && tr > TICK_RATIO {
            fails.push(format!(
                "{k}: tick {tr:.2}× the merge base's (limit {TICK_RATIO}×)"
            ));
        }
        table += &format!(
            "| {k} | {lb:.1} → {lc:.1} | {lr:.2} | {tb:.3} → {tc:.3} | {}{tr:.2} |\n",
            if timed { "" } else { "(untimed) " }
        );
    }
    // The scaling, of the change alone.
    table += "\n| shape | load scaling, 10k → 40k | limit | tick scaling | limit |\n\
              |---|---:|---:|---:|---:|\n";
    let load_limit = budgets["load_exponent"].as_f64().unwrap();
    for &(name, n) in CASES.iter().filter(|c| c.1 == 40000) {
        let e = |f: &str| {
            cells_core::fmath::ln(med(change, &key(name, n), f) / med(change, &key(name, 10000), f))
                / cells_core::fmath::ln(4.0)
        };
        let (le, te) = (e("load_ms"), e("tick_ms"));
        if le > load_limit {
            fails.push(format!(
                "{name}: load scales as n^{le:.2} (limit {load_limit})"
            ));
        }
        if te > TICK_EXPONENT {
            fails.push(format!(
                "{name}: tick scales as n^{te:.2} (limit {TICK_EXPONENT})"
            ));
        }
        table += &format!("| {name} | {le:.2} | {load_limit} | {te:.2} | {TICK_EXPONENT} |\n");
    }
    // The fixed budgets.
    table += "\n| budget | now | limit |\n|---|---:|---:|\n";
    for (k, limit) in budgets["peak_heap_bytes_per_element"].as_object().unwrap() {
        let n: f64 = k.rsplit('-').next().unwrap().parse().unwrap();
        let per = counts["cases"][k]["load_peak_bytes"].as_f64().unwrap() / n;
        let limit = limit.as_f64().unwrap();
        if per > limit {
            fails.push(format!(
                "{k}: peak heap {per:.0} bytes per element (budget {limit})"
            ));
        }
        table += &format!("| {k}, peak heap per element (bytes) | {per:.0} | {limit} |\n");
    }
    for field in ["load_ms", "tick_ms"] {
        for (k, limit) in budgets[field].as_object().unwrap() {
            let now = med(change, k, field);
            let limit = limit.as_f64().unwrap();
            if now > limit {
                fails.push(format!("{k}: {field} {now:.2} (budget {limit})"));
            }
            table += &format!("| {k}, {field} | {now:.2} | {limit} |\n");
        }
    }
    finish(
        &format!(
            "Cells core: time against the merge base ({} runs each)",
            change.len()
        ),
        &table,
        &fails,
        "A change slower than its merge base, or one scaling above its limit, is a regression \
         to fix. A budget (`crates/cells-gate/perf-budgets.json`) moves only by a decision, \
         reviewed in the PR's diff, never to make a run pass.",
    );
}

fn main() {
    if let Some(path) = arg("check-counts") {
        let now = all_counts();
        if let Some(out) = arg("counts") {
            write_counts(&out, &now);
        }
        check_counts(&now, &read_counts(&path));
    } else if let Some(out) = arg("counts") {
        write_counts(&out, &all_counts());
    } else if let Some(out) = arg("time") {
        let mut cases = serde_json::Map::new();
        for &(name, n) in selected_cases() {
            cases.insert(key(name, n), time(name, n));
        }
        write(&out, &Value::Object(cases));
    } else if flag("compare") {
        let runs = |a: &str| -> Vec<Value> {
            arg(a)
                .unwrap_or_else(|| panic!("--{a}"))
                .split(',')
                .map(read)
                .collect()
        };
        compare(
            &runs("base"),
            &runs("change"),
            &read(&arg("budgets").expect("--budgets")),
            &read_counts(&arg("counts-of").expect("--counts-of")),
        );
    } else {
        eprintln!(
            "perf_gate: --counts, --check-counts, --time or --compare (see the file's header)"
        );
        std::process::exit(2);
    }
}
