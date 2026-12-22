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
