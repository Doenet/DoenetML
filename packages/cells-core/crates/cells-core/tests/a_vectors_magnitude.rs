//! A vector's magnitude is the length of its displacement, of however many
//! coordinates, an entry's of a list of vectors too, and a change of it
//! moves the head along the vector, the tail kept (vector.change,
//! LISTS-1.4, #5313).

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

/// `vectors`, and `$name.magnitude`, `$name.tail` and `$name.head`, at the
/// load and after its magnitude is set to `to`.
fn changed(vectors: &str, name: &str, to: f64) -> [String; 2] {
    let mut doc = load(&format!(
        r#"{vectors}<mathInput name="i" bindValueTo="${name}.magnitude"/><p name="p">${name}.magnitude ${name}.tail ${name}.head</p>"#
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-request-reaches-its-source-twice"),
        "{vectors}: {:?}",
        doc.diagnostics()
    );
    let before = text(&doc, "p");
    set(&mut doc, "i", "value", to);
    [before, text(&doc, "p")]
}

#[test]
fn a_change_scales_the_displacement() {
    for (vectors, name, to, want) in [
        (
            r#"<vector name="v" tail="(1,1,1)" head="(2,3,3)"/>"#,
            "v",
            6.0,
            ["3 (1, 1, 1) (2, 3, 3)", "6 (1, 1, 1) (3, 5, 5)"],
        ),
        (
            r#"<vector name="v" displacement="(0,0,0)"/>"#,
            "v",
            2.0,
            ["0 (0, 0, 0) (0, 0, 0)", "2 (0, 0, 0) (0, 2, 0)"],
        ),
        // As many coordinates as an input gives.
        (
            r#"<mathInput name="n" prefill="(1,2,2)"/><vector name="v" displacement="$n"/>"#,
            "v",
            6.0,
            ["3 (0, 0, 0) (1, 2, 2)", "6 (0, 0, 0) (2, 4, 4)"],
        ),
        (
            r#"<graph><polygon name="g" vertices="(1,2,2) (3,4,5) (1,0,0)"/><vector name="v" displacement="$g.vertices[1]"/></graph>"#,
            "v",
            6.0,
            ["3 (0, 0, 0) (1, 2, 2)", "6 (0, 0, 0) (2, 4, 4)"],
        ),
        // A negative one is refused.
        (
            r#"<vector name="v" displacement="(1,2,2)"/>"#,
            "v",
            -6.0,
            ["3 (0, 0, 0) (1, 2, 2)", "3 (0, 0, 0) (1, 2, 2)"],
        ),
    ] {
        assert_eq!(changed(vectors, name, to), want, "{vectors}");
    }
}

#[test]
fn of_an_entry_of_a_list() {
    for (list, name, want) in [
        (
            r#"<list name="l" type="vector">(3,4) (1,1)</list>"#,
            "l[1]",
            ["5 (0, 0) (3, 4)", "10 (0, 0) (6, 8)"],
        ),
        (
            r#"<list name="l" type="vector">(3,4) <vector tail="(1,1)" head="(4,5)"/></list>"#,
            "l[2]",
            ["5 (1, 1) (4, 5)", "10 (1, 1) (7, 9)"],
        ),
        // A list over a value, its entries of several counts.
        (
            r#"<list name="l" type="vector">(3,0,4) (1,1)</list>"#,
            "l[1]",
            ["5 (0, 0, 0) (3, 0, 4)", "10 (0, 0, 0) (6, 0, 8)"],
        ),
    ] {
        assert_eq!(changed(list, name, 10.0), want, "{list}");
    }
}
