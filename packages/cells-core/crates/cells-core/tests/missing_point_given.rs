//! A function or a line of best fit through a point that is missing is a
//! blank (VALUES-2.3, #4470), not one through the others.

mod common;

use cells_core::Request;
use cells_core::testing::test_utils::load;

const GIVEN: &str = r#"<setup><list name="l" type="point">(1,2) (3,4)</list><math name="k">3</math><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point name="P">(3,4)</point></case></conditionalContent><collect name="c" from="$l" componentType="point"/></setup>"#;

fn document(points: &str) -> String {
    format!(
        r#"{GIVEN}<setup><function name="f" through="{points}"/><function name="g" minima="{points}"/><bestFitLine name="h" data="{points}"/></setup><p name="p">$$f(1)|$$g(1)|$h.slope|$h.equation</p>"#
    )
}

#[test]
fn a_missing_point_makes_it_a_blank() {
    for points in [
        "(1,1) $l[$k] (5,1)",
        "(1,1) $cc.P (5,1)",
        "(1,1) (3,$cc.P.x) (5,1)",
    ] {
        let doc = load(&document(points)).unwrap();
        assert_eq!(common::text(&doc, "p"), "＿|＿|＿|＿", "{points}");
    }
}

#[test]
fn it_has_a_value_once_the_point_is_there() {
    let mut doc = load(&document("(1,1) $cc.P (5,1)")).unwrap();
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[Request { cell, value: 1.0 }]);
    assert_eq!(common::text(&doc, "p"), "1|1|0|y = 2");
}

/// The points of a collect were read as one that is missing, so the
/// function was 0 everywhere.
#[test]
fn a_function_through_a_collect_is_refused() {
    let doc = load(&document("$c")).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("through the points of a <collect>")),
        "{:?}",
        doc.diagnostics()
    );
}
