//! Everyday documents, put together at random: what authors write (an answer
//! of each kind, an input, a graph, a list, a table; tests/everyday/insides.txt)
//! inside what they write it in (a repeat, a conditionalContent, a select, a
//! copy, a section; tests/everyday/around.txt), in twos and threes.
//!
//! Each is loaded and its view is made, as a viewer does. A panic, a document
//! refused whole and a `cells-internal` diagnostic are failures; the least
//! document of each kind of failure is reduced and printed. What the documents
//! show is not checked here: the spec cases say what is right.
//!
//! Not in the default run. To run it, with a seed and a time limit in seconds:
//!
//! ```sh
//! EVERYDAY_SEED=7 EVERYDAY_SECONDS=120 cargo test -p cells-core \
//!     --features testing --test everyday -- --ignored --nocapture
//! ```
//!
//! The seed fixes the order of the documents, and the time how many of them
//! are reached. Reducing the failures comes after the limit, for as long again
//! at most.

use std::any::Any;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// A tag and what it holds, `{R}` the value in scope and `{i}` a number that
/// makes its names its own.
struct Inside {
    name: &'static str,
    source: &'static str,
}

/// What is written around it, `{X}`, and the value it puts in scope.
struct Around {
    name: &'static str,
    value: &'static str,
    source: &'static str,
}

fn insides() -> Vec<Inside> {
    include_str!("everyday/insides.txt")
        .lines()
        .map(|line| {
            let (name, source) = line.split_once('\t').expect("a name and a source");
            Inside { name, source }
        })
        .collect()
}

fn arounds() -> Vec<Around> {
    include_str!("everyday/around.txt")
        .lines()
        .map(|line| {
            let mut parts = line.splitn(3, '\t');
            let mut part = || parts.next().expect("a name, a value and a source");
            Around {
                name: part(),
                value: part(),
                source: part(),
            }
        })
        .collect()
}

impl Inside {
    fn write(&self, value: &str, number: usize) -> String {
        self.source
            .replace("{R}", value)
            .replace("{i}", &number.to_string())
    }
}

impl Around {
    fn value(&self, number: usize) -> String {
        self.value.replace("{j}", &number.to_string())
    }
    fn write(&self, inside: &str, number: usize) -> String {
        self.source
            .replace("{j}", &number.to_string())
            .replace("{X}", inside)
    }
}

/// The `k`-th document of a seed: first each inside in each around, in the
/// files' order, then the random ones.
fn document(insides: &[Inside], arounds: &[Around], seed: u64, k: usize) -> (String, String) {
    if k < insides.len() * arounds.len() {
        let (inside, around) = (&insides[k % insides.len()], &arounds[k / insides.len()]);
        let name = format!("{}({})", around.name, inside.name);
        return (name, around.write(&inside.write(&around.value(1), 1), 1));
    }
    // splitmix64, started from the seed and the document's number, so that a
    // document does not depend on how the threads share them.
    let mut state = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((k as u64).wrapping_mul(0xD1B5_4A32_D192_ED03));
    let mut below = |n: usize| {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % n as u64) as usize
    };
    let (a, b) = (
        &insides[below(insides.len())],
        &insides[below(insides.len())],
    );
    let (u, w, x) = (
        &arounds[below(arounds.len())],
        &arounds[below(arounds.len())],
        &arounds[below(arounds.len())],
    );
    match below(3) {
        0 => {
            let both = a.write(&u.value(1), 1) + &b.write(&u.value(1), 2);
            (
                format!("{}({},{})", u.name, a.name, b.name),
                u.write(&both, 1),
            )
        }
        1 => {
            // The value of the outer one, or of the inner.
            let value = [u.value(1), w.value(2)][below(2)].clone();
            let inner = w.write(&a.write(&value, 1), 2);
            (
                format!("{}({}({}))", u.name, w.name, a.name),
                u.write(&inner, 1),
            )
        }
        _ => {
            let inner = x.write(&a.write(&x.value(3), 1), 3) + &b.write(&u.value(1), 2);
            (
                format!("{}({}({}({}),{}))", u.name, w.name, x.name, a.name, b.name),
                u.write(&w.write(&inner, 2), 1),
            )
        }
    }
}

fn message(panic: &(dyn Any + Send)) -> String {
    match (panic.downcast_ref::<String>(), panic.downcast_ref::<&str>()) {
        (Some(said), _) => said.clone(),
        (_, Some(said)) => said.to_string(),
        _ => String::new(),
    }
}

/// What goes wrong when a document is loaded and shown, without the numbers in
/// it, which are other nodes in each document.
fn failure(source: &str) -> Option<String> {
    let tried = catch_unwind(AssertUnwindSafe(|| match load(source) {
        Ok(document) => {
            let mut view = View::new(&document, DisplayFlags::default(), Default::default());
            view.flat_dast(&document);
            document
                .diagnostics()
                .iter()
                .find(|said| said.code == "cells-internal")
                .map(|said| format!("cells-internal: {}", said.message))
        }
        Err(refused) => Some(format!("refused whole: {refused}")),
    }));
    let said = tried.unwrap_or_else(|panic| Some(format!("panic: {}", message(&*panic))))?;
    let said = said.lines().collect::<Vec<_>>().join(" ");
    Some(
        said.chars()
            .filter(|c| !c.is_ascii_digit())
            .take(160)
            .collect(),
    )
}

/// Each element of a source: where its open tag starts and ends, where its
/// close tag starts and ends. The longest first.
fn elements(source: &str) -> Vec<[usize; 4]> {
    let bytes = source.as_bytes();
    let (mut found, mut open, mut at) = (vec![], vec![], 0);
    while at < bytes.len() {
        let next = bytes.get(at + 1).copied().unwrap_or(b' ');
        if bytes[at] != b'<' || !(next == b'/' || next.is_ascii_alphabetic()) {
            at += 1;
            continue;
        }
        let (mut end, mut quoted) = (at, false);
        while end < bytes.len() && (quoted || bytes[end] != b'>') {
            quoted ^= bytes[end] == b'"';
            end += 1;
        }
        if next == b'/' {
            if let Some((start, inside)) = open.pop() {
                found.push([start, inside, at, end + 1]);
            }
        } else if bytes[end - 1] == b'/' {
            found.push([at, end + 1, end + 1, end + 1]);
        } else {
            open.push((at, end + 1));
        }
        at = end + 1;
    }
    found.sort_by_key(|[start, _, _, end]| std::cmp::Reverse(end - start));
    found
}

/// A source without one thing it has: an element, an element's tags, a text,
/// an attribute.
fn smaller(source: &str) -> Vec<String> {
    let mut all = vec![];
    for [start, inside, close, end] in elements(source) {
        all.push(format!("{}{}", &source[..start], &source[end..]));
        if inside < end {
            let held = &source[inside..close];
            all.push(format!("{}{held}{}", &source[..start], &source[end..]));
            if !held.is_empty() && !held.contains('<') {
                all.push(format!("{}{}", &source[..inside], &source[close..]));
            }
        }
        // A part with one quote or with the tag's end is not a whole attribute.
        let parts: Vec<_> = source[start..inside].split(' ').collect();
        for (k, part) in parts.iter().enumerate().skip(1) {
            if part.matches('"').count() % 2 == 0 && !part.contains('>') {
                let mut left = parts.clone();
                left.remove(k);
                all.push(format!(
                    "{}{}{}",
                    &source[..start],
                    left.join(" "),
                    &source[inside..]
                ));
            }
        }
    }
    all
}

/// The least source found that fails in the same way.
fn reduced(source: &str, said: &str, until: Instant) -> String {
    let mut least = source.to_string();
    while let Some(less) = smaller(&least)
        .into_iter()
        .take_while(|_| Instant::now() < until)
        .find(|less| failure(less).as_deref() == Some(said))
    {
        least = less;
    }
    least
}

fn setting(name: &str, otherwise: u64) -> u64 {
    std::env::var(name).map_or(otherwise, |set| {
        set.parse()
            .unwrap_or_else(|_| panic!("{name} is a whole number, not {set:?}"))
    })
}

#[test]
#[ignore = "a sweep, run by hand with a seed and a time limit"]
fn everyday_documents_load() {
    let (seed, seconds) = (
        setting("EVERYDAY_SEED", 1),
        setting("EVERYDAY_SECONDS", 120),
    );
    let (insides, arounds) = (insides(), arounds());
    let limit = Duration::from_secs(seconds);
    let started = Instant::now();
    let (next, tried) = (AtomicUsize::new(0), AtomicUsize::new(0));
    // By what was said: how many, and the shortest document.
    let failures = Mutex::new(BTreeMap::<String, (usize, String, String)>::new());
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(scope, || {
                    while started.elapsed() < limit {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        let (name, source) = document(&insides, &arounds, seed, k);
                        let said = failure(&source);
                        tried.fetch_add(1, Ordering::Relaxed);
                        let Some(said) = said else { continue };
                        let mut failures = failures.lock().unwrap();
                        let entry = failures
                            .entry(said)
                            .or_insert_with(|| (0, name.clone(), source.clone()));
                        entry.0 += 1;
                        if (source.len(), &source) < (entry.2.len(), &entry.2) {
                            (entry.1, entry.2) = (name, source);
                        }
                    }
                })
                .expect("a thread starts");
        }
    });
    let failures = failures.into_inner().unwrap();
    let until = Instant::now() + limit;
    let mut report = String::new();
    for (said, (count, name, source)) in &failures {
        let least = reduced(source, said, until);
        report += &format!("{count} x {said}\n    {least}\n    from {name}: {source}\n");
    }
    let _ = std::panic::take_hook();
    let tried = tried.into_inner();
    println!(
        "{tried} documents of seed {seed} in {seconds} s, {} kinds of failure",
        failures.len()
    );
    // Fewer than each inside in each around says nothing of the random ones.
    assert!(
        tried >= insides.len() * arounds.len(),
        "the time limit is too short: {tried} documents"
    );
    assert!(failures.is_empty(), "\n{report}");
}
