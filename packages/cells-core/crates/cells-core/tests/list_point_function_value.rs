//! A function's value in a coordinate of a list of points, `(1,$$f(1))`,
//! is that coordinate, as in a `<point>` (#5225).

use cells_core::testing::test_utils::load;

#[test]
fn a_function_value_in_a_list_of_points_is_a_coordinate() {
    let doc = load(
        r#"<function name="f">x^2</function>
        <list type="point" name="l">(1,$$f(1)) (3,$$f(3))</list>
        <number name="y">$l[2].y</number>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.value("y", "value"), Some(9.0));
}
