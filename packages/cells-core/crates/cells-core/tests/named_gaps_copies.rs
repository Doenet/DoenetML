//! Sweep 6's copies, extends and collections gaps: what each one builds.

use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn cell(doc: &Document, name: &str, prop: &str) -> cells_core::CellIdx {
    let c = doc.resolve_path(name).unwrap();
    doc.prop_cells(c, prop).unwrap()[0]
}

/// A repeat's `hide` may be a reference a tick changes, as a
/// `<repeatForSequence>`'s may: hidden, it shows nothing.
#[test]
fn a_repeats_hide_follows_a_reference() {
    let mut doc = load(
        r#"
<booleanInput name="h" />
<setup><sequence name="s" length="2" /></setup>
<p name="p1">a: <repeat hide="$h" for="$s" valueName="v">x$v</repeat></p>
<p name="p2">b: <repeatForSequence hide="$h" length="2" valueName="v">y$v</repeatForSequence></p>
"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "a: x1, x2");
    assert_eq!(text(&doc, "p2"), "b: y1, y2");
    let h = cell(&doc, "h", "value");
    doc.request(&[Request {
        cell: h,
        value: 1.0,
    }]);
    assert_eq!(text(&doc, "p1"), "a: ");
    assert_eq!(text(&doc, "p2"), "b: ");
}
