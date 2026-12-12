//! What the compile cache saves (Doenet/DoenetML#3027): each document
//! given as a path, loaded from its wire-format bytes as the worker sends
//! them, with the cache emptied before every load (a first load) and
//! then with its compile cached (a second load of the same source); the
//! median of `CELLS_ROUNDS` (default 9) of each, in ms, as a Markdown
//! table.
//!
//!   cargo run --release -p cells-bench --example compile_cache_cost -- fixtures/sir.doenet

use std::time::Instant;

use cells_core::testing::test_utils::dast_binary;
use cells_core::{Document, LoadOptions, clear_compile_cache};

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn main() {
    let rounds: usize = std::env::var("CELLS_ROUNDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(9);
    println!("| document | bytes | first load (ms) | second load (ms) | first / second |");
    println!("|---|---:|---:|---:|---:|");
    for path in std::env::args().skip(1) {
        let bytes = dast_binary(&std::fs::read_to_string(&path).unwrap());
        let time = |clear: bool| {
            if clear {
                clear_compile_cache();
            }
            let t = Instant::now();
            let doc = Document::load_owned(bytes.clone(), LoadOptions::default()).unwrap();
            let ms = t.elapsed().as_secs_f64() * 1e3;
            drop(doc);
            ms
        };
        let first = median((0..rounds).map(|_| time(true)).collect());
        time(true);
        let second = median((0..rounds).map(|_| time(false)).collect());
        let name = path.rsplit('/').next().unwrap();
        println!(
            "| {name} | {} | {first:.2} | {second:.2} | {:.1} |",
            bytes.len(),
            first / second
        );
    }
}
