//! An iteration's index or value takes a drag only where `fixed="false"`
//! is written on the repeat or around it (INHERITANCE-2.3, #4847).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn drag(d: &str) -> (usize, String) {
    let mut doc = load(d).unwrap();
    let t = doc.request(&[req(&doc, "r[2].P", "x", 7.0), req(&doc, "r[2].P", "y", 8.0)]);
    (t.dropped.len(), text(&doc, "p"))
}

const P: &str = r#"<p name="p">$r[1].P $r[2].P $r[3].P</p>"#;

#[test]
fn an_index_takes_no_drag_by_default() {
    let d = format!(
        r#"<graph><repeatForSequence name="r" from="1" to="3" indexName="i"><point name="P">($i,1)</point></repeatForSequence></graph>{P}"#
    );
    assert_eq!(drag(&d), (1, "(1, 1) (2, 8) (3, 1)".into()));
}

#[test]
fn an_index_or_value_takes_a_drag_where_the_repeat_is_not_fixed() {
    for body in [
        r#"<repeatForSequence name="r" from="1" to="3" indexName="i" fixed="false"><point name="P">($i,1)</point></repeatForSequence>"#,
        r#"<repeatForSequence name="r" from="1" to="3" valueName="v" fixed="false"><point name="P">($v,1)</point></repeatForSequence>"#,
        r#"<repeat name="r" for="1 2 3" indexName="i" fixed="false"><point name="P">($i,1)</point></repeat>"#,
    ] {
        let d = format!("<graph>{body}</graph>{P}");
        assert_eq!(drag(&d), (0, "(1, 1) (7, 8) (3, 1)".into()), "{body}");
    }
}

#[test]
fn fixed_around_the_repeat_is_handed_down_to_its_index() {
    let free = format!(
        r#"<graph><group fixed="false"><repeatForSequence name="r" from="1" to="3" valueName="v"><point name="P">($v,1)</point></repeatForSequence></group></graph>{P}"#
    );
    assert_eq!(drag(&free), (0, "(1, 1) (7, 8) (3, 1)".into()));

    let own = format!(
        r#"<graph><group fixed="true"><repeat name="r" for="1 2 3" indexName="i" fixed="false"><point name="P">($i,1)</point></repeat></group></graph>{P}"#
    );
    assert_eq!(drag(&own), (0, "(1, 1) (7, 8) (3, 1)".into()));

    let held = format!(
        r#"<graph><group fixed><repeat name="r" for="1 2 3" indexName="i"><point name="P">($i,1)</point></repeat></group></graph>{P}"#
    );
    assert_eq!(drag(&held), (2, "(1, 1) (2, 1) (3, 1)".into()));
}

/// With `fixed="false"` on a repeat, its index takes a drag and its value,
/// an entry of a fixed sequence, stays the entry at the iteration's place
/// (INHERITANCE-2.3, #4847).
#[test]
fn a_dragged_index_leaves_the_value_at_its_place() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<setup><sequence name="q" from="1" to="3"/></setup>
<graph><repeat name="a" for="$q" valueName="v" indexName="i" fixed="false"><point name="P">($i,$v)</point></repeat></graph>
<p name="p">$q; $a[2].P</p>"#,
    )
    .unwrap();
    let cells = [
        doc.cell("a[2].P", "x").unwrap(),
        doc.cell("a[2].P", "y").unwrap(),
    ];
    doc.request_points(&[cells_core::PointRequest {
        cells,
        values: [7.0, 8.0],
    }]);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "1, 2, 3; (7, 2)"
    );
}

/// An extend of a repeatForSequence's value is fixed, as an extend of a
/// sequence's entry is; a copy of it isn't (INHERITANCE-2.3, #4999).
#[test]
fn an_extend_of_a_repeat_for_sequences_value_is_fixed() {
    let doc = load(
        r#"<p><repeatForSequence name="r" length="1" valueName="i"><number extend="$i" name="ei"/> <number copy="$i" name="ci"/></repeatForSequence></p>
<p name="t">$r[1].ei.fixed $r[1].ci.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "true false");
}
