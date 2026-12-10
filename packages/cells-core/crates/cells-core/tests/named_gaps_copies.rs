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

/// `<repeat for="$g">` over a `<group>` iterates over its items (ADR
/// 0041, decision 1): its element children, a nested group's items and
/// a list's entries in their place.
#[test]
fn a_repeat_over_a_group_iterates_over_its_items() {
    let doc = load(
        r#"
<math name="a">3</math><math name="b">1</math>
<setup>
  <list name="l">1 2</list>
  <group name="g"><math>$a</math><group><math>$b</math></group>$l<sequence length="2" from="7"/></group>
  <group name="n"><number>-10</number><number>5</number></group>
</setup>
<p name="p1"><repeat for="$g" valueName="v" indexName="i"><math>($i, $v)</math></repeat></p>
<p name="p2"><repeat for="$n" valueName="v">$v</repeat></p>
"#,
    )
    .unwrap();
    assert_eq!(doc.warnings(), Vec::<String>::new());
    assert_eq!(
        text(&doc, "p1"),
        "(1, 3), (2, 1), (3, 1), (4, 2), (5, 7), (6, 8)"
    );
    assert_eq!(text(&doc, "p2"), "-10, 5");
}
