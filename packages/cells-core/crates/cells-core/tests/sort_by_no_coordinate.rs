//! A `sortByComponent` that names no coordinate of the points sorted is
//! an error at the attribute, and the items keep the order written
//! (DIAGNOSTICS-2.8, #5823).

use cells_core::testing::test_utils::load;

const P: &str = "<point>(3,1)</point><point>(1,2)</point>";

fn run(src: &str) -> (String, Vec<(String, Option<String>)>) {
    let doc = load(src).unwrap();
    let shown = doc.rendered_text(doc.resolve_path("p").unwrap());
    let found = (doc.diagnostics().iter())
        .map(|d| (d.code.to_string(), d.attribute.clone()))
        .collect();
    (shown, found)
}

#[test]
fn three_or_zero_is_an_error_at_the_attribute() {
    for c in ["3", "0"] {
        let (shown, found) = run(&format!(
            r#"<p name="p"><sort sortByComponent="{c}">{P}</sort></p>"#
        ));
        assert_eq!(shown, "(3, 1), (1, 2)");
        assert_eq!(
            found,
            [(
                "cells-sort-by-no-coordinate".to_string(),
                Some("sortByComponent".to_string())
            )]
        );
    }
}

#[test]
fn one_or_two_is_none() {
    let (shown, found) = run(&format!(
        r#"<p name="p"><sort sortByComponent="2">{P}</sort> <sort sortByComponent="3">5 2</sort></p>"#
    ));
    assert_eq!(shown, "(3, 1), (1, 2) 2, 5");
    assert!(found.is_empty(), "{found:?}");
}
