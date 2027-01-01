//! An index into a collect of containers is the container gathered, and a
//! reference by it shows that one again (REFERENCES-1.3, #5547).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_reference_an_extend_and_a_copy_by_index_show_the_one_gathered() {
    let mut doc = load(
        r#"<section name="w"><p>a <mathInput name="mi" prefill="1"/></p><p>b</p><div>d</div></section>
        <setup><collect name="c" from="$w" componentType="p"/><collect name="d" from="$w" componentType="div"/></setup>
        <div name="r">$c[1]</div><div name="s">$d[1]</div><p name="e" extend="$c[1]"/><p name="k" copy="$c[2]"/>"#,
    )
    .unwrap();
    for (name, shown) in [("r", "a 1"), ("s", "d"), ("e", "a 1"), ("k", "b")] {
        assert_eq!(text(&doc, name), shown, "{name}");
    }
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-"))
    );
    type_into(&mut doc, "mi", "2");
    assert_eq!(text(&doc, "r"), "a 2");
    assert_eq!(text(&doc, "e"), "a 2");
}

/// One an iteration of a repeat of a written count makes, as the one a path
/// into the repeat names (#5547). It could not be copied.
#[test]
fn one_from_a_repeat() {
    let doc = load(
        r#"<section name="w"><p>y</p><repeatForSequence from="1" to="2" valueName="v"><p>a$v</p></repeatForSequence>
        <repeat for="u v" valueName="x"><repeatForSequence from="1" to="2" valueName="k"><p>$x$k</p></repeatForSequence></repeat><p>z</p></section>
        <collect name="c" from="$w" componentType="p"/>
        <div name="d">$c[1]|$c[3]|$c[5]|$c[6]|$c[8]</div><p name="q" extend="$c[2]"/>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "d"), "y|a2|u2|v1|z");
    assert_eq!(common::text(&doc, "q"), "a1");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-uncopyable-type")
    );
}
