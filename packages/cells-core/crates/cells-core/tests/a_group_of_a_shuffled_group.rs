//! A `<group>` that extends an item of a shuffle by its place, where the
//! items are groups given by reference, and one that writes components of
//! its own (LISTS-2.5, REFERENCES-1.10, #3894).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;
mod common;
use common::{text, type_into};

#[test]
fn it_holds_what_the_item_holds_and_what_it_writes() {
    let groups =
        r#"<group name="g1"><p>A</p><p>B</p></group><group name="g2"><p>C</p><p>D</p></group>"#;
    let by_reference = r#"<shuffle name="sh">$g1 $g2</shuffle>"#;
    let written = r#"<shuffle name="sh"><group><p>A</p><p>B</p></group><group><p>C</p><p>D</p></group></shuffle>"#;
    let extends = r#"<section name="a"><group extend="$sh[1]"/></section><section name="b"><group extend="$sh[2]"><p>!</p></group></section>"#;
    for shuffle in [by_reference, written] {
        for doc in [
            format!("{groups}{shuffle}{extends}"),
            format!("{groups}{extends}{shuffle}"),
        ] {
            let d = load(&doc).unwrap();
            assert!(
                !d.diagnostics()
                    .iter()
                    .any(|d| d.kind == DiagnosticKind::Error),
                "{doc}: {:?}",
                d.diagnostics()
            );
            let (a, b) = (text(&d, "a"), text(&d, "b"));
            assert!(
                matches!((a.as_str(), b.as_str()), ("AB", "CD!") | ("CD", "AB!")),
                "{doc}: {a} {b}"
            );
        }
    }
}

/// So does one of an iteration a value names, whose own content can be named.
#[test]
fn one_of_an_iteration_a_value_names_writes_components_too() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><repeat name="r" for="1 2" valueName="v"><p>$v</p></repeat><section name="a"><group name="h" extend="$r[$n]"><p name="x">!</p></group></section><p name="q">$h.x.text</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "2!");
    assert_eq!(text(&doc, "q"), "!");
    type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "a"), "1!");
}
