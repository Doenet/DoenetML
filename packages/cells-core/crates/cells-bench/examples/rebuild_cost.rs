//! What a rebuild costs (ADR 0004, ADR 0028): a `<repeatForSequence>`
//! whose length a dragged point sets, rebuilt from `n` to `n + 1`
//! iterations and back, for each body below; the median of `CELLS_TICKS`
//! (default 21) rebuilds after 3 warm-up ones, in ms, as a Markdown
//! table. The bodies are ADR 0028's: a point at `x="$v"`, a held point, a
//! `<text>`, two `<number>`s and a symbolic `<math>`, which is a constant
//! expression, a simplified one, or a simplified one over `$v` (every
//! iteration's own expression, which only a memo carried across builds
//! saves).
//!
//! - `CELLS_SIZES=1000,5000`: iteration counts (default 1,000 and 5,000).
//!
//!   cargo run --release -p cells-bench --example rebuild_cost

use std::time::Instant;

use cells_core::Request;
use cells_core::testing::test_utils::load;

const BODIES: &[(&str, &str)] = &[
    ("the point", ""),
    ("and the rest", "<math>x^2 + 2x + 1</math>"),
    (
        "and the rest, simplify on the math",
        "<math simplify>x^2 + 2x + 1 + x</math>",
    ),
    (
        "and the rest, simplify over $v",
        "<math simplify>$v x^2 + 2x + x</math>",
    ),
];

fn source(n: usize, math: Option<&str>) -> String {
    let rest = match math {
        None => String::new(),
        Some(m) => format!(
            r#"<point x="1" y="2" /><text>hello</text><number>$v * 2 + 3</number><number>2 * 3 + 4</number>{m}"#
        ),
    };
    format!(
        r#"<graph><point name="p" x="0" y="0" /></graph>
<number name="len">$p.x + {n}</number>
<repeatForSequence name="r" length="$len" valueName="v"><point x="$v" y="0" />{rest}</repeatForSequence>"#
    )
}

fn main() {
    let sizes: Vec<usize> = std::env::var("CELLS_SIZES")
        .unwrap_or("1000,5000".into())
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    let ticks: usize = std::env::var("CELLS_TICKS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(21);
    println!("| body | n | cells | instructions | rebuild (ms) |");
    println!("|---|---:|---:|---:|---:|");
    for &n in &sizes {
        for (k, &(name, math)) in BODIES.iter().enumerate() {
            let math = (k > 0).then_some(math);
            let mut doc = load(&source(n, math)).unwrap();
            let mut times = Vec::new();
            for t in 0..ticks + 3 {
                let p = doc.resolve_path("p").unwrap();
                let x = doc.prop_cells(p, "x").unwrap()[0];
                let value = if t % 2 == 0 { 1.0 } else { 0.0 };
                let start = Instant::now();
                let tick = doc.request(&[Request { cell: x, value }]);
                let ms = start.elapsed().as_secs_f64() * 1e3;
                assert!(tick.rebuilt, "{name}, {n}: no rebuild");
                if t >= 3 {
                    times.push(ms);
                }
            }
            times.sort_by(f64::total_cmp);
            println!(
                "| {name} | {n} | {} | {} | {:.1} |",
                doc.cells.len(),
                doc.program.len(),
                times[times.len() / 2]
            );
        }
    }
}
