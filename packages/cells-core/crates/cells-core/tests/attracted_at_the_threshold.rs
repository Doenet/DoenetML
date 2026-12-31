//! What is exactly at a threshold of attraction is attracted, whatever
//! floating-point arithmetic makes of the distance; what is outside, or
//! near a blank threshold, isn't (INTERACTION-2.5, #5603, #5604).

mod common;

use cells_core::testing::test_utils::load;
use common::{move_point, text};

fn used(at: &str, attraction: &str) -> bool {
    let src = format!(
        r#"<mathInput name="blank"/><graph><line name="h" through="(0,3) (1,3)"/><point name="P">{at}{attraction}</point></graph><p name="p">$P.constraintUsed</p>"#
    );
    match text(&load(&src).unwrap(), "p").as_str() {
        "true" => true,
        "false" => false,
        other => panic!("{other}"),
    }
}

#[test]
fn a_point_at_the_threshold_is_attracted_and_one_outside_is_not() {
    let to_line = r#"<attractTo threshold="0.2">$h</attractTo>"#;
    let to_constraint = r#"<attractToConstraint threshold="0.2"><constrainTo>$h</constrainTo></attractToConstraint>"#;
    for attraction in [to_line, to_constraint] {
        assert!(used("(1,3.2)", attraction), "{attraction}");
        assert!(used("(1,2.8)", attraction), "{attraction}");
        assert!(!used("(1,3.200001)", attraction), "{attraction}");
    }
    // The size of the coordinates is that of their rounding errors.
    let far = r#"<attractTo threshold="0.2"><point>(0,-1000003)</point></attractTo>"#;
    assert!(used("(0,-1000003.2)", far));
    assert!(!used("(0,-1000003.2001)", far));
    assert!(used("(3.2,-3.2)", "<attractToGrid/>"));
    assert!(!used("(3.2001,-3.2)", "<attractToGrid/>"));
    let angle = r#"<attractToAngles threshold="0">pi/2</attractToAngles>"#;
    assert!(used("(0,3)", angle));
    assert!(!used("(0.0001,3)", angle));
}

#[test]
fn a_blank_threshold_attracts_nothing() {
    for attraction in [
        r#"<attractTo threshold="$blank">$h</attractTo>"#,
        r#"<attractToConstraint threshold="$blank"><constrainTo>$h</constrainTo></attractToConstraint>"#,
        r#"<attractToGrid xThreshold="$blank"/>"#,
        r#"<attractToAngles threshold="$blank">pi/2</attractToAngles>"#,
    ] {
        assert!(!used("(0,3)", attraction), "{attraction}");
    }
}

#[test]
fn a_sticky_group_attracts_at_its_threshold() {
    let mut doc = load(
        r#"<graph><stickyGroup threshold="0.2"><point name="A">(3,0)</point><point name="B">(-5,-5)</point></stickyGroup></graph><p name="p">$B</p>"#,
    )
    .unwrap();
    for (x, shown) in [(3.2, "(3,0)"), (3.21, "(3.21,0)"), (2.8, "(3,0)")] {
        move_point(&mut doc, "B", x, 0.0);
        assert_eq!(text(&doc, "p").replace(' ', ""), shown);
    }
}

/// Not written it is its default, 0.5 or a fiftieth of the graph (#5606);
/// blank, it attracts nothing (#5694).
#[test]
fn a_sticky_groups_threshold_is_its_default_unless_blank() {
    let group = |attrs: &str| {
        format!(
            r#"<mathInput name="n"/><booleanInput name="b"/><graph xMin="-10" xMax="10" yMin="-10" yMax="10"><stickyGroup name="g" {attrs}><point name="A">(3,0)</point><point name="B">(-5,-5)</point></stickyGroup></graph><p name="p">$g.threshold</p><p name="q">$B</p>"#
        )
    };
    for (attrs, threshold, shown) in [
        ("", "0.5", "(3,0)"),
        ("relativeToGraphScales", "0.02", "(3,0)"),
        (r#"relativeToGraphScales="$b""#, "0.5", "(3,0)"),
        (r#"threshold="$n""#, "＿", "(3.3,0)"),
    ] {
        let mut doc = load(&group(attrs)).unwrap();
        assert_eq!(text(&doc, "p"), threshold, "{attrs}");
        move_point(&mut doc, "B", 3.3, 0.0);
        assert_eq!(text(&doc, "q").replace(' ', ""), shown, "{attrs}");
    }
    let mut doc = load(&group(r#"relativeToGraphScales="$b""#)).unwrap();
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "0.02");
}
