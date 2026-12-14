//! Reclaiming what a session no longer reads (#3023): what a reclaim
//! frees is what nothing holds, so every value a document shows, saves or
//! is handed stays what it was. Each test reclaims after every tick
//! (`reclaim_for_test`), more often than a session does, so a value a
//! reclaim wrongly frees shows at once. The sizes a long session keeps are
//! `cells-bench/tests/long_session.rs`'s.
//!
//! The whole suite also runs with a reclaim after every tick:
//! `CELLS_RECLAIM_EVERY_TICK=1 cargo test --workspace`.

mod common;
use common::set;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn text(doc: &Document, name: &str) -> String {
    doc.text_value(doc.cell(name, "value").unwrap())
}

fn math(doc: &Document, name: &str) -> String {
    doc.math_text(doc.cell(name, "value").unwrap())
}

/// Typing, deleting and typing again, a reclaim after each keystroke: the
/// input and what echoes it hold what was typed, and saved state restores
/// it. A string's id is never reused: each new text gets a new one.
#[test]
fn typed_text_stays_through_reclaims() {
    let src = r#"<textInput name="ti" /><text name="t">$ti</text>"#;
    let mut doc = load(src).unwrap();
    let mut typed = String::new();
    let mut last_new_id = -1.0;
    let keys = "hello world"
        .chars()
        .chain("\u{8}\u{8}\u{8}".chars())
        .chain("ld!".chars());
    for c in keys {
        if c == '\u{8}' {
            typed.pop();
        } else {
            typed.push(c);
        }
        let n = doc.strings.len();
        let id = doc.intern(&typed);
        if id >= n as f64 {
            assert!(id > last_new_id, "a new string reused id {id}");
            last_new_id = id;
        }
        set(&mut doc, "ti", "value", id);
        doc.reclaim_for_test();
        assert_eq!(text(&doc, "ti"), typed);
        assert_eq!(text(&doc, "t"), typed);
    }
    let saved = doc.save_state();
    let (mut again, _) = Document::load_owned(
        cells_core::testing::test_utils::dast_json(src).into_bytes(),
        Default::default(),
    )
    .unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(text(&again, "t"), typed);
}

/// A point dragged back and forth among a few places, a reclaim after
/// each drag: the symbolic `<math>` of its coordinate is, at each place,
/// what it was the first time, though the expressions between were freed
/// and their slots stored into again.
#[test]
fn math_values_stay_right_through_reclaims() {
    let mut doc = load(
        r#"<graph><point name="p">(1, 2)</point></graph>
        <math name="m" simplify>$p.x x^2 + 1</math>"#,
    )
    .unwrap();
    let mut first: std::collections::HashMap<u64, String> = Default::default();
    for k in 0..200 {
        let x = [2.0, 3.5, -1.0, 2.0, 7.25, 3.5][k % 6] + (k / 60) as f64;
        set(&mut doc, "p", "x", x);
        doc.reclaim_for_test();
        let now = math(&doc, "m");
        let was = first.entry(x.to_bits()).or_insert_with(|| now.clone());
        assert_eq!(&now, was, "m at x = {x}");
    }
    // Live expressions stay few, whatever the number of drags.
    assert!(
        doc.math.engine.live_len() < 32,
        "{}",
        doc.math.engine.live_len()
    );
}

/// What the caller is handed between two ticks, a parsed math or an
/// interned text, stays through the next tick, reclaimed or not: a
/// renderer requests it then. Text the table had, handed out again, is
/// held as new text is.
#[test]
fn a_value_handed_out_stays_through_the_next_tick() {
    let mut doc =
        load(r#"<mathInput name="mi" /><textInput name="ti" /><numberInput name="k" />"#).unwrap();
    // Slots freed and stored into again: the handle handed out below is a
    // large index, which no number in the document holds by chance (a
    // reclaim reads every value as a possible handle).
    for i in 0..300 {
        doc.parse_math(&format!("y + {i}")).unwrap();
    }
    for k in [0.5, 1.5] {
        set(&mut doc, "k", "value", k);
        doc.reclaim_for_test();
    }
    // "again" in the input, then replaced: nothing holds it, and it is not
    // yet old enough to be freed.
    let again = doc.intern("again");
    set(&mut doc, "ti", "value", again);
    let other = doc.intern("other");
    set(&mut doc, "ti", "value", other);
    // Handed out between two ticks: a new math, and the text again.
    let h = doc.parse_math("x + 7").unwrap();
    assert!(h > 100.0, "{h}");
    let again = doc.intern("again");
    // A tick on something else, and a reclaim after it.
    set(&mut doc, "k", "value", 2.5);
    doc.reclaim_for_test();
    // Both requested in the next tick, as a renderer would.
    doc.request(&[
        cells_core::Request {
            cell: doc.cell("mi", "value").unwrap(),
            value: h,
        },
        cells_core::Request {
            cell: doc.cell("ti", "value").unwrap(),
            value: again,
        },
    ]);
    doc.reclaim_for_test();
    assert_eq!(math(&doc, "mi"), "x + 7");
    assert_eq!(text(&doc, "ti"), "again");
}

/// A repeat of text inputs whose count changes, a rebuild each time, while
/// one is typed into: what was typed stays, in the iteration that shrinks
/// away and comes back too.
#[test]
fn typed_text_stays_through_rebuilds_and_reclaims() {
    let mut doc = load(
        r#"<numberInput name="n" value="2" />
        <repeatForSequence name="r" length="$n">
          <textInput name="ti" />
        </repeatForSequence>"#,
    )
    .unwrap();
    let second = |doc: &Document| doc.cell("r[2].ti", "value").unwrap();
    for typed in ["a", "ab", "abc"] {
        let id = doc.intern(typed);
        doc.request(&[cells_core::Request {
            cell: second(&doc),
            value: id,
        }]);
        doc.reclaim_for_test();
    }
    set(&mut doc, "n", "value", 1.0);
    doc.reclaim_for_test();
    for _ in 0..3 {
        let id = doc.intern("elsewhere");
        doc.request(&[cells_core::Request {
            cell: doc.cell("r[1].ti", "value").unwrap(),
            value: id,
        }]);
        doc.reclaim_for_test();
    }
    set(&mut doc, "n", "value", 2.0);
    doc.reclaim_for_test();
    assert_eq!(doc.text_value(second(&doc)), "abc");
}
