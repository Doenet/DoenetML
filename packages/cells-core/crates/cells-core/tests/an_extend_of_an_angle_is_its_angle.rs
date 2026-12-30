//! An extend of an angle has its source's measure, however the source is
//! made, and what it writes itself only places it: one or two points, or
//! one line, with a warning at a third point, a second line or
//! `chooseReflexAngle` (angle.extend, #5659).

use cells_core::testing::test_utils::load;

const SOURCES: &str = r#"<setup><math name="d">pi/2</math></setup><graph>
    <line name="l" through="(0,0) (1,1)"/><line name="m" through="(0,0) (1,-2)"/>
    <line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/>
    <angle name="a" through="(1,0) (0,0) (0,1)"/><angle name="b" betweenLines="$h $k"/>
    <angle name="c" degrees="90"/><angle name="r" through="(1,0) (0,0) (0,1)" chooseReflexAngle="always"/>"#;

fn load_with(extends: &str) -> cells_core::Document {
    load(&format!("{SOURCES}{extends}</graph>")).unwrap()
}

fn ignored(doc: &cells_core::Document) -> Vec<String> {
    let mut at: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-attribute-ignored")
        .map(|d| d.attribute.clone().unwrap_or_default())
        .collect();
    at.sort();
    at
}

#[test]
fn placed_by_its_own_points_or_line_with_its_sources_measure() {
    for place in [
        r#"through="(2,2) (1,1)""#,
        r#"through="(1,1)""#,
        r#"betweenLines="$l""#,
        r#"through="""#,
        r#"betweenLines="""#,
        "",
    ] {
        let doc = load_with(&format!(
            r#"<angle name="ae" extend="$a" {place}/><angle name="be" extend="$b" {place}/><angle name="ce" extend="$c" {place}/><angle name="de" extend="$d" {place}/>"#
        ));
        for e in ["ae", "be", "ce", "de"] {
            assert_eq!(doc.value(e, "degrees"), Some(90.0), "{e} {place}");
        }
        assert!(ignored(&doc).is_empty(), "{place}: {:?}", ignored(&doc));
    }
}

#[test]
fn what_it_does_not_use_is_a_warning() {
    let doc = load_with(
        r#"<angle name="ae" extend="$a" through="(1,1) (0,0) (1,0)"/><angle name="be" extend="$b" betweenLines="$l $m"/>
        <angle name="de" extend="$d" through="(1,1) (0,0) (4,0)"/><angle name="re" extend="$r" chooseReflexAngle="never"/>
        <angle name="ce" extend="$c" chooseReflexAngle="always"/>"#,
    );
    assert_eq!(
        ignored(&doc),
        [
            "betweenLines",
            "chooseReflexAngle",
            "chooseReflexAngle",
            "through",
            "through"
        ]
    );
    assert_eq!(doc.value("ae", "degrees"), Some(90.0));
    assert_eq!(doc.value("be", "degrees"), Some(90.0));
    assert_eq!(doc.value("re", "degrees"), Some(270.0));
    assert_eq!(doc.value("ce", "degrees"), Some(90.0));
}

#[test]
fn a_copy_chooses_its_own() {
    let doc = load_with(r#"<angle name="rc" copy="$r" chooseReflexAngle="never"/>"#);
    assert_eq!(doc.value("rc", "degrees"), Some(90.0));
    assert!(ignored(&doc).is_empty());
}

#[test]
fn an_angle_warns_at_what_it_does_not_use() {
    let doc = load(
        r#"<graph><line name="l1" through="(0,0) (1,0)"/><line name="l2" through="(0,0) (0,1)"/>
        <angle name="a" radians="pi/2" degrees="45"/>
        <angle name="b" through="(0,1) (0,0) (-1,0)" degrees="60"/>
        <angle name="c" betweenLines="$l1 $l2" through="(1,1) (5,5) (0,1)"/>
        <angle name="d" betweenLines="$l1 $l2" degrees="60"/>
        <angle name="e" through="(1,0) (0,0) (0,1) (3,3)"/>
        <angle name="f" through="(1,0) (0,0)" degrees="60"/><angle name="g" betweenLines="$l1" radians="1"/>
        <angle name="h" through="(1,0) (0,0) (0,1)" degrees=""/></graph>"#,
    )
    .unwrap();
    let mut at: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-attribute-ignored")
        .map(|d| d.attribute.clone().unwrap_or_default())
        .collect();
    at.sort();
    assert_eq!(
        at,
        ["betweenLines", "degrees", "through", "through", "through"]
    );
    for (n, deg) in [
        ("a", 90.0),
        ("b", 60.0),
        ("c", 90.0),
        ("d", 60.0),
        ("e", 90.0),
    ] {
        assert_eq!(doc.value(n, "degrees"), Some(deg), "{n}");
    }
}
