//! An entry of a `<sort>` or a `<shuffle>` of components is the component
//! the run puts there: after an index, its `hide` is that component's own
//! and its `hidden` whether it is hidden, by what is around it or with
//! the list (#2982).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

fn shown(doenet: &str) -> String {
    let doc = load(doenet).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-")),
        "{doenet}: {:?}",
        doc.diagnostics()
    );
    text(&doc, "p")
}

#[test]
fn a_sorts_entry_has_its_components_hide_and_hidden() {
    assert_eq!(
        shown(
            r#"<p><sort name="m"><number hide>1</number><number>2</number></sort></p><p name="p">$m[1].hide $m[1].hidden $m[2].hide $m[2].hidden</p>"#
        ),
        "true true false false"
    );
    // A hidden group of one around it hides it; its own hide is false.
    assert_eq!(
        shown(
            r#"<p><sort name="m"><group hide><number>1</number></group><number>2</number></sort></p><p name="p">$m[1].hide $m[1].hidden</p>"#
        ),
        "false true"
    );
    // Hidden with the list.
    assert_eq!(
        shown(
            r#"<p><sort name="m" hide><number>2</number><number>1</number></sort></p><p name="p">$m[1].hide $m[1].hidden</p>"#
        ),
        "false true"
    );
}

#[test]
fn a_shuffles_entry_follows_the_order_it_draws() {
    let doc = load(
        r#"<p><shuffle name="m"><number hide>1</number><number>2</number></shuffle></p><p name="p">$m[1] $m[1].hide $m[1].hidden|$m[2] $m[2].hide $m[2].hidden</p>"#,
    )
    .unwrap();
    let p = text(&doc, "p");
    assert!(
        ["1 true true|2 false false", "2 false false|1 true true"].contains(&p.as_str()),
        "{p}"
    );
}
