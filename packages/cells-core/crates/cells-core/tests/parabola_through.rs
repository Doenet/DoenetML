//! A parabola's through points, as the current core's: `throughPoints`,
//! `throughPoint2`, `throughPointX3_2`, and a request on one through a
//! copy moving the parabola with it.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn a_parabolas_through_points_are_as_given() {
    for (src, want) in [
        (
            r#"<graph><parabola name="p" through="(1,2) (3,4) (5,1)"/></graph><p name="o">$p.throughPoints; $p.throughPoint2; $p.throughPointX3_2; $p.throughPoints[1][2]</p>"#,
            "(1, 2), (3, 4), (5, 1); (3, 4); 1; 2",
        ),
        (
            r#"<graph><parabola name="p"/></graph><p name="o">[$p.throughPoints]</p>"#,
            "[]",
        ),
        (
            r#"<graph><parabola name="p" vertex="(1,2)" through="(3,4)"/></graph><p name="o">$p.throughPoints</p>"#,
            "(3, 4)",
        ),
        // A coordinate that is no number, the current core's blank, is
        // left out: a list of points reads it as NaN here, as a curve's
        // and a polygon's do (reported).
    ] {
        let d = load(src).unwrap();
        assert_eq!(common::text(&d, "o"), want, "{src}");
    }
}

#[test]
fn a_through_point_moved_through_a_copy_moves_the_parabola() {
    for q in [
        r#"<point name="q" extend="$p.throughPoint2"/>"#,
        r#"<point name="q">$p.throughPoint2</point>"#,
    ] {
        let mut d = load(&format!(
            r#"<graph><parabola name="p" through="(1,2) (3,4)"/>{q}</graph><p name="o">$p.throughPoints $p.equation</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&d, "o"), "(1, 2), (3, 4) y = x² - 3 x + 4");
        common::move_point(&mut d, "q", -1.0, 7.0);
        assert_eq!(
            common::text(&d, "o"),
            "(1, 2), (-1, 7) y = x² - 2.5 x + 3.5",
            "{q}"
        );
    }
}
