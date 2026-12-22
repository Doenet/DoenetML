//! Load time of each `tick_cost` shape and of `fixtures/sir.doenet`, as
//! JSON lines: the median of `REPS` loads (default 7). The sir source is
//! parsed once, outside the timing.
//!
//! - `CELLS_SHAPES`: which shapes (and `sir`) to run; default all.
//! - `CELLS_SIZES`: element counts; default `10000,100000`.
//! - `CELLS_SPANS=1`: each line also has `spans`, the median over the
//!   loads of each stage in `SPANS` (`docs/load-cost.md`'s "Where a load's
//!   time goes"), in ms.
use cells_bench::shapes::{SHAPES, load_timed, shape};
use std::time::Instant;

/// The stages `CELLS_SPANS` reports, as `LoadTimings::spans` names them:
/// the compile, and within it the plan and the check over the template
/// graph; the build passes, and within them the emit; the schedule.
const SPANS: &[(&str, u32)] = &[
    ("compile", 1),
    ("plan", 2),
    ("check", 2),
    ("build", 1),
    ("emit", 2),
    ("schedule", 1),
];

fn main() {
    let sizes: Vec<usize> = std::env::var("CELLS_SIZES")
        .unwrap_or("10000,100000".into())
        .split(',')
        .map(|s| s.parse().unwrap())
        .collect();
    let reps: usize = std::env::var("REPS").map_or(7, |r| r.parse().unwrap());
    let med = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let only: Option<Vec<String>> = std::env::var("CELLS_SHAPES")
        .ok()
        .map(|v| v.split(',').map(String::from).collect());
    let want = |s: &str| only.as_ref().is_none_or(|o| o.iter().any(|x| x == s));
    let with_spans = std::env::var_os("CELLS_SPANS").is_some();
    for &name in SHAPES.iter().filter(|s| want(s)) {
        for &n in &sizes {
            let s = shape(name, n).unwrap();
            let mut spans = vec![Vec::new(); SPANS.len()];
            let t: Vec<f64> = (0..reps)
                .map(|_| {
                    let e = s.elements.clone();
                    let t0 = Instant::now();
                    let (d, timings) = load_timed(e);
                    let ms = t0.elapsed().as_secs_f64() * 1e3;
                    drop(d);
                    for (k, &(span, depth)) in SPANS.iter().enumerate() {
                        let sum: f64 = timings
                            .spans
                            .iter()
                            .filter(|x| x.name == span && x.depth == depth)
                            .map(|x| x.duration.as_secs_f64() * 1e3)
                            .sum();
                        spans[k].push(sum);
                    }
                    ms
                })
                .collect();
            let spans = if with_spans {
                let fields: Vec<String> = SPANS
                    .iter()
                    .zip(spans)
                    .map(|(&(span, _), v)| format!("\"{span}\":{:.2}", med(v)))
                    .collect();
                format!(",\"spans\":{{{}}}", fields.join(","))
            } else {
                String::new()
            };
            println!(
                "{{\"shape\":\"{name}\",\"n\":{n},\"ms\":{}{spans}}}",
                med(t)
            );
        }
    }
    if !want("sir") {
        return;
    }
    let src = std::fs::read_to_string(std::env::var("SIR").unwrap()).unwrap();
    let json = cells_core::testing::test_utils::dast_json(&src);
    let t: Vec<f64> = (0..reps)
        .map(|_| {
            let t0 = Instant::now();
            let d = cells_core::Document::from_bytes(json.as_bytes()).unwrap();
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            drop(d);
            ms
        })
        .collect();
    println!("{{\"shape\":\"sir\",\"n\":0,\"ms\":{}}}", med(t));
}
