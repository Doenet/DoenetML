//! The measurements behind ADR 0115: the compile's parser against the
//! engine's over a corpus of math text, and how deep the engine reads.
//! Ignored; run one with
//! `cargo test --release -p cells-core --lib expr_measure -- --ignored --nocapture`.
//!
//! The corpora are in `crates/cells-core/tests/math-corpus/`: `core-tests.txt`, every
//! distinct text this parser met in `cargo test --workspace` (each `$ref`
//! spelled as its leaf, `cellN<plan>`; texts over 3,000 characters, the
//! depth tests', left out), and `js-tests.txt`, the text of the `<math>`,
//! `<number>`, `<point>`, `<vector>` and `<coords>` elements of the
//! JavaScript worker's tests, each `$ref` a leaf.

use super::*;
use crate::sym::{Engine, Tree};
use std::time::Instant;

fn corpus(name: &str) -> Vec<String> {
    let path = format!(
        "{}/tests/math-corpus/{name}.txt",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

/// Tokens of spelled text, a leaf `cellN<i>` the reference it spells.
fn tokens(text: &str) -> Option<Vec<Token>> {
    let mut toks = Vec::new();
    tokenize(text, &mut toks).ok()?;
    Some(
        toks.into_iter()
            .map(|t| match &t {
                Token::Ident(s) if s.starts_with("cellN") => s[5..]
                    .parse()
                    .map(|i| Token::Cell(RefId::new(i)))
                    .unwrap_or(t),
                _ => t,
            })
            .collect(),
    )
}

/// The compile's reading: `None` when refused, else whether it is numeric.
fn compile_reads(text: &str) -> Option<bool> {
    let mut arena = Arena::default();
    let id = Parser::parse(&tokens(text)?, &mut arena).ok()?;
    Some(arena.is_numeric(id) && !arena.has_shape(id))
}

/// The engine's reading, as the compile would lower it.
fn engine_reads(engine: &mut Engine, text: &str) -> Option<bool> {
    fn numeric(t: &Tree<u32>) -> bool {
        match t {
            Tree::Num(_) | Tree::Cell { .. } => true,
            Tree::Sym(s) => s == "pi" || named_constant(s).is_some(),
            Tree::Add(xs) | Tree::Mul(xs) => xs.iter().all(numeric),
            Tree::Sub(a, b) | Tree::Div(a, b) | Tree::Pow(a, b) => numeric(a) && numeric(b),
            Tree::Neg(a) => numeric(a),
            Tree::Apply(f, a) => Func::named(f).is_some() && numeric(a),
            Tree::Call(f, xs) => Func::named(f).is_some() && xs.iter().all(numeric),
            Tree::Shape(..) | Tree::Written(_) => false,
        }
    }
    engine.parse_tree::<u32>(text).ok().map(|t| numeric(&t))
}

fn percentiles(name: &str, mut v: Vec<f64>) {
    v.sort_by(f64::total_cmp);
    let p = |q: f64| v[((v.len() - 1) as f64 * q) as usize];
    eprintln!(
        "  {name:8} p50 {:.2} µs, p90 {:.2} µs, p99 {:.2} µs, sum {:.2} ms",
        p(0.5),
        p(0.9),
        p(0.99),
        v.iter().sum::<f64>() / 1e3
    );
}

/// Each corpus text parsed 50 times by each parser, and the texts the two
/// read differently (refused by one, or numeric to one only).
#[test]
#[ignore]
fn expr_measure_corpora() {
    let reps = 50;
    for name in ["core-tests", "js-tests"] {
        let texts = corpus(name);
        let mut engine = Engine::new();
        let (mut compile, mut eng) = (Vec::new(), Vec::new());
        for text in &texts {
            let t0 = Instant::now();
            for _ in 0..reps {
                std::hint::black_box(compile_reads(text));
            }
            compile.push(t0.elapsed().as_secs_f64() * 1e6 / f64::from(reps));
            let t0 = Instant::now();
            for _ in 0..reps {
                std::hint::black_box(engine.parse_tree::<u32>(text).is_ok());
            }
            eng.push(t0.elapsed().as_secs_f64() * 1e6 / f64::from(reps));
        }
        eprintln!("{name}: {} texts", texts.len());
        percentiles("compile", compile);
        percentiles("engine", eng);
        let differ: Vec<String> = texts
            .iter()
            .filter_map(|text| {
                let (c, e) = (compile_reads(text), engine_reads(&mut engine, text));
                (c != e).then(|| format!("    compile {c:?}, engine {e:?}: {text}"))
            })
            .collect();
        eprintln!("  read differently: {}", differ.len());
        for d in differ {
            eprintln!("{d}");
        }
    }
}

/// The parser's cost apart from parsing: building one.
#[test]
#[ignore]
fn expr_measure_a_new_engine_parser() {
    let n = 2000;
    let t0 = Instant::now();
    for _ in 0..n {
        std::hint::black_box(math_expressions::TextToAst::new(
            crate::sym::engine::text_options(),
        ));
    }
    let us = t0.elapsed().as_secs_f64() * 1e6 / f64::from(n);
    eprintln!("TextToAst::new: {us:.2} µs");
}

/// How deep the engine reads on a 1 MB stack (wasm32's): `EXPR_KIND` one of
/// `sum`, `product`, `juxt` (terms joined), `nest` (brackets), `call`
/// (`sin(` nested), `EXPR_N` the count. A stack overflow aborts the
/// process, so run one case a process.
#[test]
#[ignore]
fn expr_measure_engine_depth() {
    let (Ok(kind), Ok(n)) = (std::env::var("EXPR_KIND"), std::env::var("EXPR_N")) else {
        return;
    };
    let n: usize = n.parse().unwrap();
    let text = match kind.as_str() {
        "sum" => vec!["x"; n].join(" + "),
        "product" => vec!["x"; n].join(" * "),
        "juxt" => vec!["x"; n].join(" "),
        "nest" => format!("{}x{}", "(".repeat(n), ")".repeat(n)),
        "call" => format!("{}x{}", "sin(".repeat(n), ")".repeat(n)),
        other => panic!("no kind {other}"),
    };
    let read = std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(move || Engine::new().parse_tree::<u32>(&text).map(|_| ()))
        .unwrap()
        .join()
        .unwrap();
    eprintln!("{kind} {n}: {read:?}");
}
