//! A literal `<number>` is a value an input or an action can reach: it is
//! essential when something a student does can write it, and a constant
//! otherwise. Where a request lands is in the number's spec.

mod common;
use common::{set, v};

use cells_core::testing::test_utils::{dast_json, load};
use cells_core::{Document, LoadOptions};

fn type_into(doc: &mut Document, name: &str, value: f64) -> usize {
    set(doc, name, "value", value).dropped.len()
}

/// Which literal numbers are essential is the walk's decision: one nothing
/// a student does can reach stays a constant.
#[test]
fn a_literal_number_nothing_reaches_is_a_fixed_cell() {
    let src = r#"<number name="a">1</number>
        <number name="b">2</number><mathInput name="mi" bindValueTo="$b"/>
        <p>$a $b</p>"#;
    let (doc, _) = Document::load(dast_json(src).as_bytes(), LoadOptions::default()).unwrap();
    assert!(doc.is_const(doc.cell("a", "value").unwrap()));
    assert!(doc.is_essential(doc.cell("b", "value").unwrap()));
}

/// A written number is a student's state: saved by its name, restored
/// into a fresh load, and left at the author's value when untouched.
#[test]
fn a_written_literal_number_is_saved_and_restored() {
    let src = r#"<number name="n">3</number><mathInput name="mi" bindValueTo="$n"/>"#;
    let mut doc = load(src).unwrap();
    assert!(
        doc.save_state().contains(r#""state":[]"#),
        "{}",
        doc.save_state()
    );
    type_into(&mut doc, "mi", 5.0);
    let saved = doc.save_state();
    assert!(saved.contains(r#""n","value""#), "{saved}");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(v(&fresh, "n", "value"), 5.0);
    assert_eq!(v(&fresh, "mi", "value"), 5.0);
}

/// `parseScientificNotation` reads `1E3` as one number; without it,
/// `1E3` is no number (VALUES-2.8).
#[test]
fn a_number_reads_scientific_notation_only_when_asked() {
    let doc = load(
        r#"<p name="p"><number parseScientificNotation>1E3</number> <number parseScientificNotation>2 + 1E-1</number> <number>1E3</number> <number parseScientificNotation="false">1E3</number></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1000 2.1 NaN NaN");
}

/// An extend written without `parseScientificNotation` takes the
/// referent's value, not its reading of text. (An extend with content of
/// its own is `doenet-e0057`, REFERENCES-1.9.)
#[test]
fn an_extend_takes_its_referents_value() {
    let doc = load(
        r#"<p name="p"><number name="m" parseScientificNotation>1E3</number> <number extend="$m"/></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1000 1000");
}

/// `1+exp(-560)` is 1, at once: the math crate's certified digits ground
/// for minutes and gigabytes telling it from 1 (#4213), so an `exp` far
/// below 1 takes the `f64` walk.
#[test]
fn one_plus_a_tiny_exp_is_one_at_once() {
    let now = std::time::Instant::now();
    let doc = cells_core::testing::test_utils::load(
        r#"<p name="p"><number>1+exp(-560)</number> <number>2 exp(-150) + 3</number></p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1 3");
    assert!(now.elapsed() < std::time::Duration::from_secs(10));
}
