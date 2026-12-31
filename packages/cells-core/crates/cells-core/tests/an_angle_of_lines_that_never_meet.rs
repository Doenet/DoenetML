//! angle.between-lines (#5472): two lines that make no angle at load, as
//! the DoenetML fixes them, have a warning at `betweenLines`, or an info
//! where a reader can turn one.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// The kinds of the diagnostics an `<angle>` between lines `l` and `m` has.
fn kinds(lines: &str) -> Vec<DiagnosticKind> {
    let src = format!(
        r#"<graph><point name="A">(3,3)</point><point name="F" fixed>(3,3)</point>{lines}
           <angle betweenLines="$l $m"/></graph>"#
    );
    (load(&src).unwrap().diagnostics().iter())
        .filter(|d| d.code == "cells-angle-lines-never-meet")
        .map(|d| d.kind)
        .collect()
}

#[test]
fn lines_given_by_equations_slopes_and_points() {
    let warning = [DiagnosticKind::Warning];
    for lines in [
        r#"<line name="l">y=x</line><line name="m">y=x+1</line>"#,
        r#"<line name="l" equation="2x+2y=2"/><line name="m">x+y=1</line>"#,
        r#"<line name="l" slope="2" through="(1,0)"/><line name="m" through="(0,0) (1,2)"/>"#,
        r#"<line name="l" through="(0,0) $F"/><line name="m">y=x</line>"#,
        r#"<line name="l" through="(1,1) (1,1)"/><line name="m">y=0</line>"#,
    ] {
        assert_eq!(kinds(lines), warning, "{lines}");
    }
    assert_eq!(
        kinds(r#"<line name="l" through="(0,0) $A"/><line name="m">y=x</line>"#),
        [DiagnosticKind::Info]
    );
}

#[test]
fn lines_that_meet_or_whose_places_are_unknown_have_none() {
    for lines in [
        r#"<line name="l">y=x</line><line name="m">y=-x</line>"#,
        r#"<line name="l" through="(0,0) $A"/><line name="m">y=0</line>"#,
        r#"<number name="k">1</number><line name="l">y=$k x</line><line name="m">y=x</line>"#,
    ] {
        assert!(kinds(lines).is_empty(), "{lines}");
    }
}
