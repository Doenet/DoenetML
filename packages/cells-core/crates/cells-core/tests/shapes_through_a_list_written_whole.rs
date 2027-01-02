//! A list of maths written as pairs that an action writes as a whole, so that
//! its count follows, as the points of a shape: a point for each entry, as
//! many as there are. The shape was made of no points, and said nothing.

mod common;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::text;

fn source(shape: &str, shown: &str) -> String {
    format!(
        r#"<graph>{shape}</graph><list name="l" type="math">(0,0) (1,0) (0,1)</list>
        <updateValue name="u" target="$l" newValue="(0,0) (2,0) (2,2) (0,2)"/><p name="p">{shown}</p>"#
    )
}

#[test]
fn a_shape_has_a_point_for_each_entry_as_they_change() {
    for (shape, shown, before, after) in [
        (
            r#"<polygon name="g" vertices="$l"/>"#,
            "$g.vertices",
            "(0, 0), (1, 0), (0, 1)",
            "(0, 0), (2, 0), (2, 2), (0, 2)",
        ),
        (
            r#"<polyline name="g" vertices="$l"/>"#,
            "$g.vertices",
            "(0, 0), (1, 0), (0, 1)",
            "(0, 0), (2, 0), (2, 2), (0, 2)",
        ),
        (
            r#"<curve name="g" through="$l"/>"#,
            "$g.throughPoints",
            "(0, 0), (1, 0), (0, 1)",
            "(0, 0), (2, 0), (2, 2), (0, 2)",
        ),
        (
            r#"<lineSegment name="g" endpoints="$l"/>"#,
            "$g.endpoints",
            "(0, 0), (1, 0)",
            "(0, 0), (2, 0)",
        ),
    ] {
        let src = source(shape, shown);
        for mut doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), before, "{shape}");
            let u = doc.resolve_path("u").unwrap();
            let _ = doc.trigger(u);
            assert_eq!(text(&doc, "p"), after, "{shape}");
            assert_eq!(reference::check(&doc), None, "{shape}");
        }
    }
}

/// Beside other points it is refused, not left out.
#[test]
fn it_is_not_left_out_silently() {
    for shape in [
        r#"<polygon vertices="$l (5,5)"/>"#,
        r#"<polygon vertices="(5,5) (1,2) $l"/>"#,
    ] {
        let doc = load(&source(shape, "")).unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"),
            "{shape}"
        );
    }
}
