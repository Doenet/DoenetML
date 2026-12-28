//! An entry of a list of vectors over a value of its own (one of other
//! than two coordinates, written in it or of vector tags) is drawn from the
//! origin, and its head drags, writing the entry, each keeping its own
//! dimension (#4856, #2989).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};
use common::*;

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
