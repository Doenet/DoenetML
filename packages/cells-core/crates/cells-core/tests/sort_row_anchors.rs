//! Where a reader drags a row a `<sort>` or a `<shuffle>` makes for an
//! entry (#4378): the sort keeps it, row by row, through a rebuild and a
//! reload, and `$s[k].anchor` reads it.

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};

fn drag(doc: &mut Document, row: &str, x: f64, y: f64) {
    let cells = [
        doc.cell(row, "anchorX").unwrap(),
        doc.cell(row, "anchorY").unwrap(),
    ];
    let outcome = doc.request_points(&[PointRequest {
        cells,
        values: [x, y],
    }]);
    assert!(outcome.dropped.is_empty(), "{row}: {:?}", outcome.dropped);
}

const COPIED: &str = r#"<number name="n">1</number><updateValue name="u" target="$n" newValue="4"><label>more</label></updateValue>
<repeatForSequence length="$n"><math>1</math><math>2</math></repeatForSequence>
<graph><sort name="s" type="number">3 1 2</sort></graph>
<graph><sort copyWithState="$s" type="text" name="c"/></graph>
<p name="p">$c[1].anchor $c[2].anchor $c[3].anchorY $c[1] $s[1].anchor</p>"#;

#[test]
fn a_dragged_row_keeps_its_anchor_through_a_rebuild_and_a_reload() {
    let mut doc = load(COPIED).unwrap();
    assert_eq!(common::text(&doc, "p"), "(0, 0) (0, 0) 0 1 (0, 0)");
    drag(&mut doc, "c[1]", 5.0, 7.0);
    assert_eq!(common::text(&doc, "p"), "(5, 7) (0, 0) 0 1 (0, 0)");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "(5, 7) (0, 0) 0 1 (0, 0)");
    let state = doc.save_state();
    let mut reloaded = load(COPIED).unwrap();
    reloaded.restore_state(&state).unwrap();
    assert_eq!(common::text(&reloaded, "p"), "(5, 7) (0, 0) 0 1 (0, 0)");
}

#[test]
fn a_shuffles_rows_are_dragged_alike() {
    let mut doc =
        load(r#"<graph><shuffle name="c">b a</shuffle></graph><p name="p">$c[2].anchor</p>"#)
            .unwrap();
    drag(&mut doc, "c[2]", -1.0, 3.0);
    assert_eq!(common::text(&doc, "p"), "(-1, 3)");
}

#[test]
fn a_rows_anchor_reads_where_the_document_reads_other_texts() {
    let doc = load(
        r#"<graph><sort name="c" type="text">b a</sort></graph><p name="p">$c[1].anchor</p><p>$c[2].text</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().all(|d| d.code == "doenet-a0001"));
    assert_eq!(common::text(&doc, "p"), "(0, 0)");
}

/// A row made from an operand that is an element keeps none of the
/// element's own anchor, so a property after its entry stays refused,
/// never a blank, whether the sort is read or a copy of it.
#[test]
fn an_entry_of_components_has_no_made_anchor_to_read() {
    for doc in [
        r#"<graph><sort name="c"><text anchor="(1,2)">b</text><text>a</text></sort></graph><p name="p">$c[2].anchor</p>"#,
        r#"<graph><sort name="s"><text anchor="(1,2)">b</text><text>a</text></sort></graph><graph><sort copyWithState="$s" name="c"/></graph><p name="p">$c[2].anchor</p>"#,
        r#"<text name="a">z</text><graph><sort name="c" type="text">b $a</sort></graph><p name="p">$c[1].anchor</p>"#,
    ] {
        let doc = load(doc).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-path-too-deep"),
            "{:?}",
            doc.diagnostics()
        );
    }
}

/// A dragged row's anchor follows its entry when the order changes, as the
/// current core moves a replacement with its state.
#[test]
fn a_dragged_anchor_follows_its_entry_when_the_order_changes() {
    let mut doc =
        load(r#"<mathInput name="mi" prefill="5"/><graph><sort name="s">1 $mi 9</sort></graph>"#)
            .unwrap();
    let at = |doc: &Document, row: &str| (doc.value(row, "anchorX"), doc.value(row, "anchorY"));
    drag(&mut doc, "s[2]", 4.0, 4.0);
    assert_eq!(at(&doc, "s[2]"), (Some(4.0), Some(4.0)));
    // 5 becomes 20: the entry dragged is now the third.
    let mi = doc.resolve_path("mi").unwrap();
    let h = doc.parse_math_latex_for(mi, "20").unwrap();
    doc.act(mi, "updateImmediateValue", &[h]);
    doc.act(mi, "updateValue", &[]);
    assert_eq!(at(&doc, "s[2]"), (Some(0.0), Some(0.0)));
    assert_eq!(at(&doc, "s[3]"), (Some(4.0), Some(4.0)));
}

/// A point of a sort of a repeat's moves where a reader drags it, in both
/// coordinates, whichever iteration it is; the sort sorts again when the
/// drag ends (LISTS-1.2, #5140).
#[test]
fn a_point_of_a_sorted_repeat_is_dragged() {
    for graph in [
        r#"<graph><sort name="so"><repeat for="3 1" valueName="v"><point>($v,5)</point></repeat></sort></graph>"#,
        r#"<graph><repeat name="r" for="3 1" valueName="v"><point>($v,5)</point></repeat></graph><graph><sort name="so">$r</sort></graph>"#,
        r#"<number name="a">3</number><number name="d">1</number><graph><sort name="so"><repeat for="$a $d" valueName="v"><point>($v,5)</point></repeat></sort></graph>"#,
    ] {
        let mut doc = load(&format!(r#"{graph}<p name="p">$so</p>"#)).unwrap();
        let twice =
            |d: &&cells_core::Diagnostic| d.code == "cells-request-reaches-its-source-twice";
        assert_eq!(doc.diagnostics().iter().filter(twice).count(), 0, "{graph}");
        assert_eq!(common::text(&doc, "p"), "(1, 5), (3, 5)", "{graph}");
        let cells = [
            doc.cell("so[1]", "x").unwrap(),
            doc.cell("so[1]", "y").unwrap(),
        ];
        let outcome = doc.request_points(&[PointRequest {
            cells,
            values: [7.0, 8.0],
        }]);
        assert!(outcome.dropped.is_empty(), "{graph}: {:?}", outcome.dropped);
        assert_eq!(common::text(&doc, "p"), "(3, 5), (7, 8)", "{graph}");
    }
}
