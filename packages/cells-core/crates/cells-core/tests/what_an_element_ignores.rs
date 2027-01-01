//! What is written on or in an element and ignored is told where it is
//! written (DIAGNOSTICS-2.1), and ignoring it changes nothing else.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// The codes `xml` loads with and their kinds, accessibility's left out.
fn told(xml: &str) -> Vec<String> {
    let doc = load(xml).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| {
            let at = d.attribute.as_deref().unwrap_or_default();
            format!("{:?} {} {at}", d.kind, d.code).trim().to_string()
        })
        .collect()
}

const NONE: [&str; 0] = [];

/// A label is no measure, so a copy with one keeps its source's (COPIES-1.9).
#[test]
fn a_copy_of_an_angle_with_a_label_has_its_sources_measure() {
    let doc = load(
        r#"<setup><angle name="a" radians="2"/></setup><p name="p"><angle copy="$a"><label>x</label></angle> <angle copy="$a">1</angle> <angle copy="$a" radians="3"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2 1 3");
}

/// slopeField.not-its-function (#5466).
#[test]
fn a_fields_function_before_its_last() {
    for (field, functions) in [
        (
            "slopeField",
            "<function>x</function><function>2x</function>",
        ),
        (
            "vectorField",
            "<function>(x,y)</function><function>(1,y)</function>",
        ),
    ] {
        let xml = format!("<graph><{field}>{functions}</{field}></graph>");
        assert_eq!(told(&xml), ["Info cells-replaced-by-a-later-one"]);
    }
}

/// tabular.columns (#4024).
#[test]
fn a_columns_cells_a_reader_can_have() {
    let column = |inner: &str| {
        told(&format!(
            r#"<booleanInput name="b"><label>b</label></booleanInput><boolean name="t">true</boolean><tabular><column>{inner}</column><row><cell>A</cell></row></tabular>"#
        ))
    };
    for inner in [
        r#"<conditionalContent condition="$b"><cell>X</cell></conditionalContent>"#,
        r#"<conditionalContent><case condition="$b"><cell>X</cell></case></conditionalContent>"#,
    ] {
        assert_eq!(column(inner), ["Info doenet-w0266"], "{inner}");
    }
    assert_eq!(column(""), NONE);
    assert_eq!(column("<cell>X</cell>"), ["Warning doenet-w0266"]);
}
