//! An entry of a list of vectors over a value of its own (one of other
//! than two coordinates, written in it or of vector tags) is drawn from the
//! origin, and its head drags, writing the entry, each keeping its own
//! dimension (#4856, #2989).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};
use common::*;

fn click(doc: &mut Document, name: &str) {
    let uv = doc.resolve_path(name).unwrap();
    let _ = doc.trigger(uv);
}

fn drag_head(doc: &mut Document, name: &str, to: [f64; 2]) -> usize {
    let cells = [cells(doc, name, "headX")[0], cells(doc, name, "headY")[0]];
    doc.request_points(&[PointRequest { cells, values: to }])
        .dropped
        .len()
}

#[test]
fn the_head_of_an_entry_drags_keeping_its_dimension() {
    let mut doc = load(
        r#"<graph>
          <list type="vector" name="l3">(7,8,9) (1,1) (2)</list>
          <list name="l4"><vector>(7,8,9)</vector><vector>(1,1)</vector><vector>2</vector></list>
        </graph>
        <p name="p">$l3 | $l4</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(7, 8, 9), (1, 1), 2 | (7, 8, 9), (1, 1), 2"
    );
    assert_eq!(drag_head(&mut doc, "l3[2]", [4.0, 5.0]), 0);
    assert_eq!(
        text(&doc, "p"),
        "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (1, 1), 2"
    );
    assert_eq!(drag_head(&mut doc, "l4[2]", [4.0, 5.0]), 0);
    assert_eq!(
        text(&doc, "p"),
        "(7, 8, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 2"
    );
    // A third coordinate is kept; one of one coordinate takes only its x.
    assert_eq!(drag_head(&mut doc, "l3[1]", [4.0, 5.0]), 0);
    assert_eq!(drag_head(&mut doc, "l4[3]", [4.0, 5.0]), 1);
    assert_eq!(
        text(&doc, "p"),
        "(4, 5, 9), (4, 5), 2 | (7, 8, 9), (4, 5), 4"
    );
}

/// The tail of an entry is its own, at the origin: it takes a change from
/// an action or an input, once the list is set as a whole too, and the
/// entry, its displacement, keeps its value (#4850).
#[test]
fn the_tail_of_an_entry_takes_a_change() {
    let mut doc = load(
        r#"<p name="p"><list name="l" type="vector">(1,2) (3,4)</list> | $l[1].tail</p>
        <mathInput name="mi">$l[1].tail</mathInput>
        <updateValue name="t" target="$l[1].tail" newValue="(1,1)"/>
        <updateValue name="u" target="$l" newValue="(5,6) (7,8)"/>"#,
    )
    .unwrap();
    let told: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect();
    assert!(told.is_empty(), "{told:?}");
    assert_eq!(text(&doc, "p"), "(1, 2), (3, 4) | (0, 0)");
    click(&mut doc, "u");
    assert_eq!(text(&doc, "p"), "(5, 6), (7, 8) | (0, 0)");
    click(&mut doc, "t");
    assert_eq!(text(&doc, "p"), "(5, 6), (7, 8) | (1, 1)");
    type_into(&mut doc, "mi", "(2,2)");
    assert_eq!(text(&doc, "p"), "(5, 6), (7, 8) | (2, 2)");
}
