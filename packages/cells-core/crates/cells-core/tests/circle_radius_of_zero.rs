//! A radius written to a circle through points: a negative one is 0, and a
//! circle of radius 0 can grow again.

use cells_core::testing::test_utils::load;

mod common;
use common::{set, text};

fn radii(through: &str) -> cells_core::Document {
    load(&format!(
        r#"<graph><point name="A">(1,2)</point><point name="B">(5,2)</point><point name="C">(3,4)</point>
           <circle name="c" through="{through}"/></graph>
           <mathInput name="r" bindValueTo="$c.radius"/><p name="p">$c.radius $c.center</p>"#
    ))
    .unwrap()
}

#[test]
fn a_circle_of_radius_zero_grows_again() {
    for through in ["$A $B", "$A $B $C"] {
        let mut doc = radii(through);
        assert_eq!(text(&doc, "p"), "2 (3, 2)");
        for (r, shown) in [
            (-1.0, "0 (3, 2)"),
            (3.0, "3 (3, 2)"),
            (0.0, "0 (3, 2)"),
            (1.0, "1 (3, 2)"),
        ] {
            set(&mut doc, "r", "value", r);
            assert_eq!(text(&doc, "p"), shown, "{through} at {r}");
        }
    }
}
