//! Changes over time, walked at random: a document whose counts, values,
//! cases and copies follow inputs (tests/live_walk/gives.txt), read in each
//! way a document reads them (tests/live_walk/reads.txt), then typed into,
//! submitted, saved and restored.
//!
//! After every act the document shows what one written with those values
//! shows when it loads, and one restored shows what was saved. A
//! difference, a panic, a restore refused and an act over four seconds are
//! failures.
//!
//! Not in the default run. To run it, with a seed and a time limit in seconds:
//!
//! ```sh
//! WALK_SEED=7 WALK_SECONDS=60 cargo test -p cells-core \
//!     --features testing --test live_walk -- --ignored --nocapture
//! ```
//!
//! `WALK_ONLY=seq/sort` walks one pair alone. The seed fixes the walks, and
//! the time how many are reached.

mod common;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, Instant};

use cells_core::Document;
use cells_core::testing::test_utils::load;

/// Counts, about the sizes at which a list is held or built another way.
const COUNTS: [&str; 24] = [
    "0", "1", "2", "5", "20", "31", "32", "33", "34", "40", "63", "64", "65", "100", "127", "128",
    "129", "200", "253", "254", "255", "300", "0/0", "10^9",
];
/// How many of [`COUNTS`], from the first, a document loads with.
const AT_LOAD: usize = 12;
const SMALL: [&str; 7] = ["0", "1", "2", "3", "7", "33", "-1"];
const WORDS: [&str; 4] = ["a", "", "a b", "3"];
/// Acts in one walk.
const ACTS: usize = 12;
const SLOW: Duration = Duration::from_secs(4);

fn pieces(file: &'static str) -> Vec<(&'static str, &'static str)> {
    file.lines()
        .map(|line| line.split_once('\t').expect("a name and a source"))
        .collect()
}

/// What the inputs hold.
#[derive(Clone, Debug)]
struct Inputs {
    n: String,
    m: String,
    b: bool,
    t: String,
}

fn source(gives: &str, reads: &str, i: &Inputs) -> String {
    format!(
        r#"<mathInput name="n" prefill="{}"/><mathInput name="m" prefill="{}"/>
           <booleanInput name="b" prefill="{}"/><textInput name="t" prefill="{}"/>
           <setup>{gives}</setup><p name="q">{reads}</p>"#,
        i.n, i.m, i.b, i.t
    )
}

fn shown(doc: &Document) -> String {
    common::text(doc, "q")
}

fn held(doc: &Document) -> Inputs {
    Inputs {
        n: common::text(doc, "n"),
        m: common::text(doc, "m"),
        b: common::v(doc, "b", "value") == 1.0,
        t: common::text(doc, "t"),
    }
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, k: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % k as u64) as usize
    }
}

/// Whether an error of the core's own, a limit or what it can't do, is told.
fn refuses(doc: &Document) -> bool {
    let core = |d: &&cells_core::Diagnostic| d.code.starts_with("cells-");
    doc.diagnostics().iter().any(|d| core(&d))
}

/// Where two texts part, with a little before it.
fn parting(live: &str, fresh: &str) -> String {
    let same = live.chars().zip(fresh.chars());
    let at = same.take_while(|(a, b)| a == b).count();
    let cut = |s: &str| -> String { s.chars().skip(at.saturating_sub(20)).take(60).collect() };
    format!("at {at}: «{}» not «{}»", cut(live), cut(fresh))
}

/// One walk: what failed, if anything, its acts pushed on `log`.
fn walk(gives: &str, reads: &str, rng: &mut Rng, log: &mut Vec<String>) -> Result<(), String> {
    let first = Inputs {
        n: COUNTS[rng.below(AT_LOAD)].into(),
        m: "3".into(),
        b: rng.below(2) == 0,
        t: "a".into(),
    };
    log.push(format!("load n={} b={}", first.n, first.b));
    let written = source(gives, reads, &first);
    let mut doc = load(&written).map_err(|e| format!("refused at load: {e}"))?;
    // An element refused for its size at load stays refused, and says so.
    if refuses(&doc) {
        return Ok(());
    }
    for _ in 0..ACTS {
        let start = Instant::now();
        match rng.below(12) {
            0..=5 => {
                let v = COUNTS[rng.below(COUNTS.len())];
                log.push(format!("n={v}"));
                common::type_into(&mut doc, "n", v);
            }
            6 => {
                let v = SMALL[rng.below(SMALL.len())];
                log.push(format!("m={v}"));
                common::type_into(&mut doc, "m", v);
            }
            7 | 8 => {
                let v = common::v(&doc, "b", "value") != 1.0;
                log.push(format!("b={v}"));
                common::set(&mut doc, "b", "value", f64::from(v));
            }
            9 => {
                let v = WORDS[rng.below(WORDS.len())];
                log.push(format!("t={v:?}"));
                let value = doc.typed_text(v);
                common::set(&mut doc, "t", "value", value);
            }
            10 => {
                log.push("restore".into());
                let state = doc.save_state();
                doc.restore_state(&state)
                    .map_err(|e| format!("restore refused: {e}"))?;
            }
            _ => {
                log.push("reload".into());
                let (state, was) = (doc.save_state(), shown(&doc));
                let mut again = load(&written).expect("it loaded before");
                again
                    .restore_state(&state)
                    .map_err(|e| format!("restore refused: {e}"))?;
                if shown(&again) != was {
                    return Err(format!(
                        "restored otherwise {}",
                        parting(&shown(&again), &was)
                    ));
                }
                doc = again;
            }
        }
        if start.elapsed() > SLOW {
            return Err(format!("{} ms", start.elapsed().as_millis()));
        }
        // One whose text is one an attribute can't say is not written.
        let now = held(&doc);
        let Ok(fresh) = load(&source(gives, reads, &now)) else {
            continue;
        };
        if !refuses(&fresh) && shown(&doc) != shown(&fresh) {
            let at = parting(&shown(&doc), &shown(&fresh));
            return Err(format!("not what {now:?} loads as, {at}"));
        }
    }
    Ok(())
}

#[test]
#[ignore = "a search, run by hand and by the nightly fuzz job"]
fn a_document_changed_shows_what_one_written_so_shows() {
    let number = |name: &str, default: u64| {
        std::env::var(name).map_or(default, |s| s.parse().expect("a whole number"))
    };
    let seed = number("WALK_SEED", 1);
    let end = Instant::now() + Duration::from_secs(number("WALK_SECONDS", 60));
    let only = std::env::var("WALK_ONLY").ok();
    let gives = pieces(include_str!("live_walk/gives.txt"));
    let reads = pieces(include_str!("live_walk/reads.txt"));
    let mut pairs = Vec::new();
    for &(gn, g) in &gives {
        for &(rn, r) in &reads {
            let name = format!("{gn}/{rn}");
            if only.as_ref().is_none_or(|o| *o == name) {
                pairs.push((name, g, r));
            }
        }
    }
    let (mut acts, mut rounds) = (0, 0);
    let mut failed: Vec<(String, String)> = Vec::new();
    while Instant::now() < end {
        let found = cells_core::testing::par_map(&pairs, |(name, g, r)| {
            if Instant::now() >= end || failed.iter().any(|(n, _)| n == name) {
                return (0, None);
            }
            let mixed = name.bytes().fold(seed * 1_000_003 + rounds, |h, b| {
                (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
            });
            let mut log = Vec::new();
            let result = catch_unwind(AssertUnwindSafe(|| {
                walk(g, r, &mut Rng(mixed | 1), &mut log)
            }));
            let error = match result {
                Ok(Ok(())) => None,
                Ok(Err(e)) => Some(e),
                Err(_) => Some("panicked".into()),
            };
            let n = log.len();
            (
                n,
                error.map(|e| (name.clone(), format!("{e}\n    after {}", log.join(", ")))),
            )
        });
        for (n, error) in found {
            acts += n;
            failed.extend(error);
        }
        rounds += 1;
    }
    println!(
        "{acts} acts in {rounds} rounds of {} documents",
        pairs.len()
    );
    for (name, error) in &failed {
        println!("{name}: {error}");
    }
    assert!(failed.is_empty(), "{} documents failed", failed.len());
}
