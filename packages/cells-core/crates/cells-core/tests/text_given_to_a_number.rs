//! A text given whole to an attribute that takes a number reads the number
//! the text writes, as a `<number>` reads a text in its content
//! (REFERENCES-2.2, ADR 0064 §3): `<point x="$ti"/>`, `<repeatForSequence
//! to="$ti">`. Before, the text's string id was read as the number, and a
//! debug build panicked in the seal's type check. A text that is no
//! number is the missing value. A binding (`bindValueTo`) is two-way,
//! which a conversion does not give, so it is still refused.

mod common;

use cells_core::testing::test_utils::load;
use common::{set, v};

fn codes(doc: &cells_core::Document) -> Vec<&'static str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

/// A point's coordinate given a text input: the number typed.
#[test]
fn a_coordinate_given_a_text_reads_its_number() {
    let mut doc =
        load(r#"<textInput name="ti" prefill="3"/><graph><point name="P" x="$ti" y="1"/></graph>"#)
            .unwrap();
    assert!(
        !codes(&doc).contains(&"cells-value-does-not-fit"),
        "{:?}",
        codes(&doc)
    );
    assert_eq!(v(&doc, "P", "x"), 3.0);
    let typed = doc.intern("-2.5");
    set(&mut doc, "ti", "value", typed);
    assert_eq!(v(&doc, "P", "x"), -2.5);
    let typed = doc.intern("abc");
    set(&mut doc, "ti", "value", typed);
    assert!(
        v(&doc, "P", "x").is_nan(),
        "a text that is no number is missing"
    );
}

/// A sequence's bound given a text: as many iterations as it writes.
#[test]
fn a_sequence_bound_given_a_text_reads_its_number() {
    let doc = load(
        r#"<text name="t">3</text><repeatForSequence name="r" to="$t" valueName="i"><text>$i</text></repeatForSequence><p name="p">$r</p>"#,
    )
    .unwrap();
    assert!(
        !codes(&doc).contains(&"cells-value-does-not-fit"),
        "{:?}",
        codes(&doc)
    );
}

/// A math input bound to a text input is still refused: a binding is
/// two-way, and the conversion is one way.
#[test]
fn a_binding_to_a_text_is_still_refused() {
    let doc = load(r#"<textInput name="g"/><mathInput bindValueTo="$g"/>"#).unwrap();
    assert!(
        codes(&doc).contains(&"cells-value-does-not-fit"),
        "{:?}",
        codes(&doc)
    );
}
