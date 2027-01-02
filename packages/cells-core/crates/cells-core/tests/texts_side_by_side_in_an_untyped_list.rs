//! References to texts with nothing between them are one entry of a
//! `<list>` or an operator that writes no `type` too (LISTS-1.6, #4885):
//! each was an entry of its own.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn texts_side_by_side_are_one_entry() {
    let doc = load(
        r#"<text name="t">b</text><text name="u">a</text><p name="p"><list>$t$u</list>|<list>$t$u c</list>|<list>$t-$u, c d</list>|<list>$t $u</list>|<sort>$t$u $u</sort></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "ba|ba, c|b-a, c d|b, a|a, ba");
    let told: Vec<_> = (doc.diagnostics().iter()).map(|d| &d.message).collect();
    assert!(told.is_empty(), "{told:?}");
}

/// Maths are their product still.
#[test]
fn maths_are_their_product() {
    let doc = load(
        r#"<math name="x">3</math><math name="y">y</math><p name="p"><list>$x$y 2</list></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3 y, 2");
}
