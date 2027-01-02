//! What is written on a copy of an angle replaces its source's
//! (COPIES-1.9, #5684): points its lines and lines its points, and three
//! points or two lines its measure, which fewer leave.

use cells_core::testing::test_utils::load;

const LINES: &str = r#"<line name="h" through="(0,0) (1,0)"/><line name="k" through="(0,0) (0,1)"/><line name="l" through="(0,0) (1,1)"/>"#;

/// The degrees of `<angle name="e">`, written `e`, a copy of `a`.
fn degrees(a: &str, e: &str) -> f64 {
    let doc = load(&format!(
        r#"<graph>{LINES}{a}<angle name="e" copy="$a" {e}/></graph>"#
    ))
    .unwrap();
    doc.value("e", "degrees").unwrap()
}

#[test]
fn enough_to_measure_replaces_the_measure() {
    for a in [
        r#"<angle name="a" degrees="90"/>"#,
        r#"<angle name="a">pi/2</angle>"#,
        r#"<angle name="a" betweenLines="$h $k"/>"#,
        r#"<angle name="a" through="(1,0) (0,0) (0,1)"/>"#,
    ] {
        for e in [r#"through="(1,0) (0,0) (1,1)""#, r#"betweenLines="$h $l""#] {
            let got = degrees(a, e);
            assert!((got - 45.0).abs() < 1e-9, "{a} {e}: {got}");
        }
    }
}

#[test]
fn less_only_places_it() {
    for a in [
        r#"<angle name="a" degrees="90"/>"#,
        r#"<angle name="a" degrees="90" betweenLines="$k"/>"#,
    ] {
        for e in [r#"through="(2,2) (1,1)""#, r#"betweenLines="$l""#] {
            assert_eq!(degrees(a, e), 90.0, "{a} {e}");
        }
    }
    let lines = r#"<angle name="a" betweenLines="$h $k"/>"#;
    assert!(degrees(lines, r#"through="(2,2) (1,1)""#).is_nan());
}
