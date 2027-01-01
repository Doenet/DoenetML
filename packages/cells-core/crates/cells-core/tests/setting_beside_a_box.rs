//! A setting written as a reference to a point is a type mix, an error at
//! the reference (VALUES-1.4, #3311), also where another attribute's reference in error boxes the
//! tag (DIAGNOSTICS-2.8, #3072).

use cells_core::testing::test_utils::load;

#[test]
fn a_grid_of_a_point_is_reported_beside_the_error_that_boxes_the_graph() {
    let doc = load(
        r#"<select name="cc"><option><text name="x">a</text></option><option><math name="x">3</math></option></select><point name="P"/><graph grid="$P" xMin="$cc.x"/>"#,
    )
    .unwrap();
    let mut codes: Vec<&str> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    codes.sort();
    assert_eq!(codes, ["doenet-e0094", "doenet-w0203"]);
}
