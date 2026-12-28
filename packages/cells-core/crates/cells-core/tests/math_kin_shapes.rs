//! A point's `<coords>` and an equation's `<rightHandSide>` read their
//! shape as a `<math>` does (#2866): their entries as a list and how
//! many, as a matrix, its rows, columns and size.

use cells_core::testing::test_utils::load;

#[test]
fn coords_and_a_right_hand_side_read_their_shape_as_a_math() {
    let doc = load(
        r#"<point name="P" coords="(1,2)"/><coords name="c">(3, 4)</coords>
        <math name="e">y = <rightHandSide name="r">(5,6)</rightHandSide></math>
        <p name="a">$c.list; $c.numListItems; $c.matrix; $c.rows[1]; $c.columns[1]; $c.matrixSize; $c.numRows; $c.numColumns</p>
        <p name="b">$r.list; $r.numListItems; $r.matrix; $r.rows[2]; $r.columns[1]; $r.matrixSize; $r.numRows; $r.numColumns</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    // `numListItems` counts in a math's words for `numDimensions` (#3585).
    assert_eq!(codes, ["cells-renamed-prop"; 2]);
    let shown = |n| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(
        shown("a"),
        "3, 4; 2; [[3], [4]]; [[3]]; [[3], [4]]; 2, 1; 2; 1"
    );
    assert_eq!(
        shown("b"),
        "5, 6; 2; [[5], [6]]; [[6]]; [[5], [6]]; 2, 1; 2; 1"
    );
}
