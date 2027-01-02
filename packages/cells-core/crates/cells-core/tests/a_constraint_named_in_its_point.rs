//! A setting of a point's constraint, named in its point, changed through
//! its property: the constraint uses the new value (ATTRIBUTES-2.1,
//! #5625), written or its default.

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

/// `constraint`, named `t`, in a point at `at`: the point and `t`'s
/// `prop`, before and after an input bound to that is set to `value`.
fn changes(at: &str, constraint: &str, prop: &str, value: f64) -> [String; 2] {
    let src = format!(
        r#"<graph><line name="l" through="(0,0) (1,0)"/><point name="A">{at}{constraint}</point></graph><mathInput name="i" bindValueTo="$t.{prop}"/><p name="p">$A $t.{prop}</p>"#
    );
    let mut doc = load(&src).unwrap();
    let before = text(&doc, "p");
    let out = set(&mut doc, "i", "value", value);
    assert!(out.dropped.is_empty(), "{constraint}: {:?}", out.dropped);
    [before, text(&doc, "p")]
}

#[test]
fn an_attractions_threshold() {
    for (constraint, was) in [
        (r#"<attractTo name="t" threshold="1">$l</attractTo>"#, "1"),
        (r#"<attractTo name="t">$l</attractTo>"#, "0.5"),
        (
            r#"<attractToConstraint name="t" threshold="1"><constrainTo>$l</constrainTo></attractToConstraint>"#,
            "1",
        ),
        (
            r#"<attractToConstraint name="t"><constrainTo>$l</constrainTo></attractToConstraint>"#,
            "0.5",
        ),
    ] {
        assert_eq!(
            changes("(1,2)", constraint, "threshold", 3.0),
            [format!("(1, 2) {was}"), "(1, 0) 3".into()],
            "{constraint}"
        );
    }
}

#[test]
fn a_grids_settings() {
    for (constraint, prop, value, want) in [
        (
            r#"<attractToGrid name="t" xThreshold="0.1"/>"#,
            "xThreshold",
            0.4,
            ["(1.3, 2) 0.1", "(1, 2) 0.4"],
        ),
        (
            r#"<attractToGrid name="t"/>"#,
            "xThreshold",
            0.4,
            ["(1.3, 2) 0.2", "(1, 2) 0.4"],
        ),
        (
            r#"<constrainToGrid name="t"/>"#,
            "dx",
            5.0,
            ["(1, 2) 1", "(0, 2) 5"],
        ),
        (
            r#"<constrainToGrid name="t" dx="0.5"/>"#,
            "xOffset",
            0.2,
            ["(1.5, 2) 0", "(1.2, 2) 0.2"],
        ),
    ] {
        assert_eq!(
            changes("(1.3,2)", constraint, prop, value),
            want.map(String::from),
            "{constraint} {prop}"
        );
    }
}

/// The third coordinate's settings, and a graph's buffer.
#[test]
fn a_third_coordinate_and_a_buffer() {
    assert_eq!(
        changes("(1,2,3.4)", r#"<constrainToGrid name="t"/>"#, "dz", 5.0),
        ["(1, 2, 3) 1", "(1, 2, 5) 5"]
    );
    assert_eq!(
        changes("(12,2)", r#"<constrainToGraph name="t"/>"#, "buffer", 0.1),
        ["(9.8, 2) 0.01", "(8, 2) 0.1"]
    );
}
