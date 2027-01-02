//! Text beside a point, a vector or a boolean in a sort is read as their
//! type (LISTS-2.5, #5763), and a `sortByProp` written empty as not written
//! (DIAGNOSTICS-2.8, #5768).

mod common;

use cells_core::testing::test_utils::load;

/// What `p` shows, and each diagnostic's code.
fn shown(body: &str) -> (String, Vec<&'static str>) {
    let doc = load(&format!(r#"<p name="p">{body}</p>"#)).unwrap();
    let codes = doc.diagnostics().iter().map(|d| d.code).collect();
    (common::text(&doc, "p"), codes)
}

#[test]
fn one_value_beside_points_is_a_point_of_one_coordinate() {
    for (body, text) in [
        ("<sort><point>(4,2)</point> 3</sort>", "3, (4, 2)"),
        ("<sort><vector>(4,2)</vector> 3 5</sort>", "3, (4, 2), 5"),
        (
            "<sort><point>(4,2)</point> 1/2 (3,1)</sort>",
            "1/2, (3, 1), (4, 2)",
        ),
        ("<sortIndices><point>(4,2)</point> 3</sortIndices>", "2, 1"),
    ] {
        assert_eq!(shown(body), (text.to_string(), vec![]), "{body}");
    }
}

#[test]
fn a_number_among_booleans_is_an_error_and_false() {
    for body in [
        "<sort><boolean>true</boolean> 3</sort>",
        "<sort type=\"boolean\">true 3</sort>",
        "<sort><boolean>true</boolean> x</sort>",
    ] {
        assert_eq!(
            shown(body),
            ("false, true".to_string(), vec!["doenet-w0203"]),
            "{body}"
        );
    }
    // In a list too (VALUES-1.4).
    assert_eq!(
        shown("<list><boolean>true</boolean> 3</list>"),
        ("true, false".to_string(), vec!["doenet-w0203"])
    );
}

#[test]
fn an_empty_sort_by_prop_is_not_written() {
    let (_, codes) = shown(r#"<sort sortByProp=""><atom symbol="O"/><atom symbol="C"/></sort>"#);
    assert_eq!(codes, ["cells-unsupported", "cells-attribute-ignored"]);
    for (body, text) in [
        (r#"<sort sortByProp="">3 1</sort>"#, "1, 3"),
        (r#"<sortIndices sortByProp=" ">3 1</sortIndices>"#, "2, 1"),
    ] {
        assert_eq!(
            shown(body),
            (text.to_string(), vec!["cells-attribute-ignored"]),
            "{body}"
        );
    }
}
