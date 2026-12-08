//! `<slider>` in numeric mode: which of its cells are state (ADR 0018), and
//! that a bound slider keeps none of its own. What it holds and where a
//! request lands is its spec, `src/components/inputs/slider.spec.rs`.

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

#[test]
fn a_sliders_only_state_is_its_stored_value() {
    let doc = load(r#"<slider name="s" from="0" to="10" step="1" initialValue="3"/>"#).unwrap();
    // The stored value: `from`, `to` and `step` are the author's, which no
    // student can change, so they are constants (ADR 0018).
    assert_eq!(doc.n_essential, 1);
    let stored = doc.cell("s", "preliminaryValue").unwrap();
    assert!(doc.is_essential(stored));
    assert!(doc.is_const(doc.cell("s", "step").unwrap()));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_bound_slider_stores_its_value_in_what_it_is_bound_to() {
    let doc = load(r#"<numberInput name="n" value="2"/><slider name="s" from="0" to="20" step="1" bindValueTo="$n"/>"#).unwrap();
    // The bound value is the slider's storage: no essential cell of its own.
    assert_eq!(doc.cell("s", "preliminaryValue"), doc.cell("n", "value"));
}
