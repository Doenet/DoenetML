//! `<slider>` in numeric mode: which of its cells are state (ADR 0018), and
//! that a bound slider keeps none of its own. What it holds and where a
//! request lands is its spec, `src/components/inputs/slider.spec.rs`.

mod common;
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

/// A slider bound to an entry of a list of maths shows that entry, and a
/// drag writes it (INTERACTION-1.1, #4230): it read and wrote the entry's
/// expression handle, and a drag past the table stopped the core.
#[test]
fn a_slider_bound_to_an_entry_of_a_list_of_maths_shows_and_writes_it() {
    let mut doc =
        load(r#"<list name="l">1 2 3</list><slider name="s" bindValueTo="$l[2]"/><p name="p">$s</p><p name="q">$l</p>"#)
            .unwrap();
    let shows =
        |doc: &cells_core::Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shows(&doc, "p"), "2");
    common::set(&mut doc, "s", "value", 7.0);
    assert_eq!(shows(&doc, "p"), "7");
    assert_eq!(shows(&doc, "q"), "1, 7, 3");
}
