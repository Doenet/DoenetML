//! Arithmetic on coordinates that are no numbers, and how a number of one
//! shows (ADR 0139, #3441): as the current core computes and shows them.

use cells_core::testing::test_utils::load;

fn shows(doc: &str) -> String {
    let doc = load(doc).unwrap();
    doc.rendered_text(doc.resolve_path("t").unwrap())
}

#[test]
fn a_vector_from_ends_that_are_no_numbers_has_their_difference_as_math() {
    assert_eq!(
        shows(
            r#"<graph><vector name="w" tail="(1,b)" head="(a,2)"/>
            <ray name="r" endpoint="(1,b)" through="(a,2)"/></graph>
            <p name="t">$w | $w.displacement | $r.direction | <math>$w.x</math></p>"#
        ),
        "(a - 1, -b + 2) | (a - 1, -b + 2) | (a - 1, -b + 2) | a - 1"
    );
}

#[test]
fn a_number_written_with_a_coordinate_that_is_no_number_is_nan() {
    // A reference to the coordinate is its math; a `<number>` of it, and
    // a reference to that, evaluate it to a number: NaN.
    assert_eq!(
        shows(
            r#"<graph><point name="P">(a,2)</point></graph>
            <p name="t">$P.x|<number name="n">$P.x</number>|$n|<number>$P.x+1</number>|<math>$P.x</math></p>"#
        ),
        "a|NaN|NaN|NaN|a"
    );
}

#[test]
fn a_segment_with_an_end_that_is_no_number_has_its_midpoint_and_length_as_math() {
    // Its slope stays the blank (lineSegment.slope); a polygon's center
    // is math too.
    assert_eq!(
        shows(
            r#"<graph><lineSegment name="s" endpoints="(a,2) (3,4)"/>
            <polygon name="g" vertices="(b,0) (2,0) (2,2) (0,2)"/></graph>
            <p name="t">$s.midpoint | $s.length | $s.slope | <math>$s.midpoint.x</math> | <math>$s.length</math> | $g.center</p>"#
        ),
        "((a + 3)/2, 3) | sqrt(4 + (-a + 3)²) | ＿ | (a + 3)/2 | sqrt(4 + (-a + 3)²) | ((b + 4)/4, 1)"
    );
}
