//! A point-like element's props the current core's `Point` gives every
//! one (#2989): `xs`, `z` and `numDimensionsForConstraints`, the alias of
//! `numDimensions`; and a circle's curve parameter range, which it has
//! none of. Values as the current core's.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn an_equilibrium_points_and_an_endpoints_coordinates_read_as_a_points() {
    let d = load(
        r#"<graph><equilibriumPoint name="e">(1,2)</equilibriumPoint>
           <endpoint name="n">(5,6)</endpoint>
           <point name="P">(3,4)</point><point name="Q">(3,4,5)</point></graph>
           <p name="p">[$e.xs] [$e.z] [$e.numDimensionsForConstraints] [$e.xs[2]]</p>
           <p name="r">[$n.xs] [$n.z] [$n.numDimensionsForConstraints]</p>
           <p name="q">[$P.numDimensionsForConstraints] [$Q.numDimensionsForConstraints]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "[1, 2] [＿] [2] [2]");
    assert_eq!(common::text(&d, "r"), "[5, 6] [＿] [2]");
    assert_eq!(common::text(&d, "q"), "[2] [3]");
}

#[test]
fn a_circle_has_no_parameter_range() {
    let d = load(
        r#"<graph><circle name="c" radius="2" center="(1,1)"/></graph>
           <p name="p">[$c.parMin] [$c.parMax]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "[NaN] [NaN]");
}
