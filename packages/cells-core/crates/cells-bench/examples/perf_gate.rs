//! CI's performance gate for the cells core: counts first, wall time only
//! where it is stable.
//!
//! For each case of `CASES` (a shape and a size of `cells_bench::shapes`),
//! loads the document and drags its point back and forth, and records:
//!
//! - the **counts**, which are deterministic: cells, instructions, and the
//!   cells a tick changes;
//! - the **wall times**, each as a multiple of the run's own **floor**: the
//!   median time of a fixed workload (`floor_workload`: an array, a hash
//!   map, a sort) measured between the cases, so a slower or busier machine
//!   moves the floor and the cases together;
//! - the **scaling exponent** of the load and of the tick from 10,000 to
//!   40,000 elements, `log(t40 / t10) / log 4`, which does not depend on
//!   the machine at all: 1 is linear, 2 quadratic.
//!
//! Against a baseline (`--check <file>`), it fails when
//!
//! - a count grows by more than 5% (or shrinks by more than 5%: a change
//!   that removes work updates the baseline, so the next regression is
//!   measured from there);
//! - a load takes more than 1.3 times its baseline, or a tick more than
//!   1.5 times, both relative to the floor;
//! - a tick's scaling exponent is above 1.15, or a load's above both 1.15
//!   and its baseline exponent plus 0.2. Loads are superlinear today
//!   (Doenet/DoenetML#3021, about n^1.2 to n^1.4 between 10,000 and 40,000),
//!   so the load's limit holds them where they are until that is fixed.
//!
//! A time under twice the timer's resolution is not compared; nor is a
//! tick under 20 µs, whose median moves by more than the limit between
//! runs on a shared machine.
//!
//!   cargo run --release -p cells-bench --example perf_gate -- --out=now.json
//!   cargo run --release -p cells-bench --example perf_gate -- --check=perf-gate-baseline.json
//!
//! `--out` writes the measurement, the next baseline when one is wanted.
//! `--rounds=N` (default 3) runs every case N times, interleaved, and keeps
//! each measure's median over the rounds.

use std::collections::{BTreeMap, HashMap};
use std::hint::black_box;
use std::time::Instant;

use cells_bench::shapes::{cell, load, shape};
use cells_core::Request;
use serde_json::{Value, json};

/// The cases: a shape at a size. Every shape at 40,000 is also at 10,000,
/// for its scaling exponent.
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
];
/// Loads per case and round; the median is kept.
const LOADS: usize = 5;
/// Timed ticks per case and round, after 3 warm-up ticks.
const TICKS: usize = 41;

const COUNT_LIMIT: f64 = 1.05;
const LOAD_LIMIT: f64 = 1.3;
const TICK_LIMIT: f64 = 1.5;
const EXPONENT_LIMIT: f64 = 1.15;
const LOAD_EXPONENT_SLACK: f64 = 0.2;
/// A tick shorter than this is too noisy to gate on time.
const MIN_TICK_MS: f64 = 0.02;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// The floor: a fixed workload of the kinds a load does (allocate, hash,
/// sort), about 10 ms on a current machine. Its median of 7.
fn floor_ms() -> f64 {
    median(
        (0..7)
            .map(|_| {
                let t = Instant::now();
                floor_workload();
                t.elapsed().as_secs_f64() * 1e3
            })
            .collect(),
    )
}

fn floor_workload() {
    let n = 200_000u64;
    let mut v: Vec<u64> = (0..n)
        .map(|i| i.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 20)
        .collect();
    let mut m: HashMap<u64, u64> = HashMap::with_capacity(16);
    for (i, &x) in v.iter().enumerate() {
        *m.entry(x % 50_021).or_default() += i as u64;
    }
    v.sort_unstable();
    let s: Vec<String> = v.iter().step_by(16).map(|x| x.to_string()).collect();
    black_box((m.len(), s.len(), v[v.len() / 2]));
}

/// One case, once: counts and times in ms.
fn measure(name: &str, n: usize) -> BTreeMap<&'static str, f64> {
    let s = shape(name, n).unwrap_or_else(|| panic!("no shape {name}"));
    let mut loads = Vec::new();
    let mut doc = None;
    for _ in 0..LOADS {
        let e = s.elements.clone();
        let t = Instant::now();
        let d = load(e);
        loads.push(t.elapsed().as_secs_f64() * 1e3);
        if let Some(old) = doc.replace(d) {
            drop(old);
        }
    }
    let mut doc = doc.unwrap();
    let drag = cell(&doc, s.drag);
    // The shape computes what it says.
    let (check, values) = &s.check;
    doc.request(&[Request {
        cell: drag,
        value: *check,
    }]);
    for (path, v) in values {
        let got = doc.cells[cell(&doc, path).index()];
        assert_eq!(got, *v, "{name}-{n}: {path}");
    }
    let mut ticks = Vec::new();
    let mut changed = 0;
    let mut x = 2.0;
    for k in 0..TICKS + 3 {
        let req = [Request {
            cell: drag,
            value: x,
        }];
        let t = Instant::now();
        let tick = doc.request(&req);
        let dt = t.elapsed().as_secs_f64() * 1e3;
        assert!(!tick.changed.is_empty() && !tick.rebuilt);
        changed = tick.changed.len();
        if k >= 3 {
            ticks.push(dt);
        }
        x = if x == 2.0 { 3.0 } else { 2.0 };
    }
    BTreeMap::from([
        ("cells", doc.cells.len() as f64),
        ("instructions", doc.program.len() as f64),
        ("changed", changed as f64),
        ("load_ms", median(loads)),
        ("tick_ms", median(ticks)),
    ])
}

fn arg(name: &str) -> Option<String> {
    std::env::args()
        .skip(1)
        .find_map(|a| a.strip_prefix(&format!("--{name}=")).map(String::from))
}

fn key(name: &str, n: usize) -> String {
    format!("{name}-{n}")
}

/// The run: every case `rounds` times, interleaved, with the floor
/// measured before each case; each measure's median over the rounds.
fn run(rounds: usize) -> Value {
    let mut floors = Vec::new();
    let mut per: BTreeMap<String, Vec<BTreeMap<&str, f64>>> = BTreeMap::new();
    for round in 0..rounds {
        for &(name, n) in CASES {
            floors.push(floor_ms());
            let m = measure(name, n);
            eprintln!(
                "round {}: {:<16} load {:>9.2} ms  tick {:>9.4} ms",
                round + 1,
                key(name, n),
                m["load_ms"],
                m["tick_ms"]
            );
            per.entry(key(name, n)).or_default().push(m);
        }
    }
    let floor = median(floors);
    let mut cases = serde_json::Map::new();
    for (k, ms) in &per {
        let get = |f: &str| median(ms.iter().map(|m| m[f]).collect());
        cases.insert(
            k.clone(),
            json!({
                "cells": get("cells"),
                "instructions": get("instructions"),
                "changed": get("changed"),
                "load_ms": get("load_ms"),
                "tick_ms": get("tick_ms"),
                "load": get("load_ms") / floor,
                "tick": get("tick_ms") / floor,
            }),
        );
    }
    let mut exponents = serde_json::Map::new();
    for &(name, n) in CASES.iter().filter(|c| c.1 == 40000) {
        let (a, b) = (&cases[&key(name, 10000)], &cases[&key(name, n)]);
        let e = |f: &str| (b[f].as_f64().unwrap() / a[f].as_f64().unwrap()).ln() / 4f64.ln();
        exponents.insert(
            name.to_string(),
            json!({ "load": e("load_ms"), "tick": e("tick_ms") }),
        );
    }
    json!({
        "floor_ms": floor,
        "rounds": rounds,
        "cases": cases,
        "exponents": exponents,
    })
}

/// The failures of `now` against `base`, and a table of every comparison.
fn compare(now: &Value, base: &Value) -> (Vec<String>, String) {
    let mut fails = Vec::new();
    let mut table = String::from(
        "| case | cells | instructions | changed | load ÷ floor (base → now) | ratio | tick ÷ floor (base → now) | ratio |\n|---|---:|---:|---:|---|---:|---|---:|\n",
    );
    let f = |v: &Value, k: &str| v[k].as_f64().unwrap_or(f64::NAN);
    for (k, c) in now["cases"].as_object().unwrap() {
        let b = &base["cases"][k];
        if b.is_null() {
            table += &format!("| {k} | new case, no baseline | | | | | | |\n");
            continue;
        }
        let mut counts = Vec::new();
        for count in ["cells", "instructions", "changed"] {
            let (x, y) = (f(c, count), f(b, count));
            let r = x / y;
            if !(1.0 / COUNT_LIMIT..=COUNT_LIMIT).contains(&r) {
                fails.push(format!(
                    "{k}: {count} {y} → {x} ({r:.3}×, limit ±{:.0}%)",
                    (COUNT_LIMIT - 1.0) * 100.0
                ));
            }
            counts.push(if x == y {
                format!("{x}")
            } else {
                format!("{y} → {x}")
            });
        }
        let lr = f(c, "load") / f(b, "load");
        if lr > LOAD_LIMIT {
            fails.push(format!(
                "{k}: load {lr:.2}× its baseline (limit {LOAD_LIMIT}×)"
            ));
        }
        let timed = f(c, "tick_ms") >= MIN_TICK_MS && f(b, "tick_ms") >= MIN_TICK_MS;
        let tr = f(c, "tick") / f(b, "tick");
        if timed && tr > TICK_LIMIT {
            fails.push(format!(
                "{k}: tick {tr:.2}× its baseline (limit {TICK_LIMIT}×)"
            ));
        }
        table += &format!(
            "| {k} | {} | {:.1} → {:.1} | {lr:.2} | {:.4} → {:.4} | {}{tr:.2} |\n",
            counts.join(" | "),
            f(b, "load"),
            f(c, "load"),
            f(b, "tick"),
            f(c, "tick"),
            if timed { "" } else { "(untimed) " },
        );
    }
    table += "\n| shape | load exponent (base → now) | limit | tick exponent (base → now) | limit |\n|---|---|---:|---|---:|\n";
    for (name, e) in now["exponents"].as_object().unwrap() {
        let be = &base["exponents"][name];
        let load_limit = EXPONENT_LIMIT.max(f(be, "load") + LOAD_EXPONENT_SLACK);
        let (le, te) = (f(e, "load"), f(e, "tick"));
        if le > load_limit {
            fails.push(format!(
                "{name}: load scales as n^{le:.2} from 10,000 to 40,000 (limit {load_limit:.2})"
            ));
        }
        if te > EXPONENT_LIMIT {
            fails.push(format!(
                "{name}: tick scales as n^{te:.2} from 10,000 to 40,000 (limit {EXPONENT_LIMIT})"
            ));
        }
        table += &format!(
            "| {name} | {:.2} → {le:.2} | {load_limit:.2} | {:.2} → {te:.2} | {EXPONENT_LIMIT} |\n",
            f(be, "load"),
            f(be, "tick"),
        );
    }
    (fails, table)
}

fn main() {
    let rounds = arg("rounds").map_or(3, |r| r.parse().unwrap());
    let now = run(rounds);
    if let Some(out) = arg("out") {
        std::fs::write(&out, serde_json::to_string_pretty(&now).unwrap() + "\n").unwrap();
    }
    eprintln!("floor: {:.2} ms", now["floor_ms"].as_f64().unwrap());
    let Some(base) = arg("check") else {
        println!("{}", serde_json::to_string_pretty(&now).unwrap());
        return;
    };
    let base: Value = serde_json::from_str(&std::fs::read_to_string(&base).unwrap()).unwrap();
    let (fails, table) = compare(&now, &base);
    println!("{table}");
    if let Ok(summary) = std::env::var("GITHUB_STEP_SUMMARY") {
        let mut s = std::fs::read_to_string(&summary).unwrap_or_default();
        s += &format!("## Cells core performance gate\n\n{table}\n");
        for f in &fails {
            s += &format!("- ❌ {f}\n");
        }
        std::fs::write(&summary, s).unwrap();
    }
    if fails.is_empty() {
        println!("Every count, time and exponent is within its limit.");
        return;
    }
    println!("Over the limit:");
    for f in &fails {
        println!("- {f}");
    }
    println!(
        "\nA deliberate change of cost updates the baseline: run with --out=<baseline> and commit it, saying why in the commit."
    );
    std::process::exit(1);
}
