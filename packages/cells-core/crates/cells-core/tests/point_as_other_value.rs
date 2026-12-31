//! A point's coordinates as another value, and one value as a point
//! (REFERENCES-2.2): a math or a vector copied from a point holds its
//! coordinates (#5001), and a point made from a coordinate, one number,
//! is missing, with an info (REFERENCES-1.1, #3444, #4480).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn said(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_math_copied_from_a_point_holds_its_coordinates() {
    let doc = load(
        r#"<setup><point name="P">(3,4)</point></setup>
        <p name="p"><math name="a" copy="$P"/>|$a.numDimensions</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(3, 4)|2");
    assert!(said(&doc).is_empty(), "{:?}", said(&doc));
}

#[test]
fn a_vector_copied_from_a_point_is_its_displacement_with_its_fixed() {
    let doc = load(
        r#"<setup><point name="P" fixed>(3,4)</point></setup>
        <p name="p"><vector name="a" copy="$P"/>|$a.fixed|$a.tail|$a.head</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(3, 4)|true|(0, 0)|(3, 4)");
    assert!(said(&doc).is_empty(), "{:?}", said(&doc));
}

/// Content written on the copy replaces the value it copies (COPIES-1.5).
#[test]
fn content_on_a_vector_copied_from_a_displacement_replaces_it() {
    let doc = load(
        r#"<setup><vector name="V">(1,2)</vector></setup>
        <p name="p"><vector name="C" copy="$V.displacement">(7,8)</vector>|<vector name="D" copy="$V.displacement"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(7, 8)|(1, 2)");
    assert!(said(&doc).is_empty(), "{:?}", said(&doc));
}

#[test]
fn a_point_from_a_coordinate_is_missing_with_an_info() {
    let doc = load(
        r#"<setup><point name="P">(3,4)</point></setup>
        <p name="p"><point extend="$P.x"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿");
    let told: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (format!("{:?}", d.kind), d.code))
        .collect();
    assert_eq!(told, [("Info".to_string(), "doenet-i0053")]);
}

/// A list copied from a property that is a list of points, or from a list
/// made from one, holds each point as it is when the copy is made
/// (COPIES-1.5, #4439).
#[test]
fn a_copy_of_a_list_of_points_from_a_property_holds_them() {
    for copy in [
        r#"<list copy="$poly.vertices" name="c"/>"#,
        r#"<list copy="$ev" name="c"/>"#,
        r#"<list copyWithState="$ev" name="c"/>"#,
    ] {
        let mut doc = load(&format!(
            r#"<graph><polygon name="poly" vertices="(0,0) (3,0) (0,4)"/></graph>
            <list name="ev" extend="$poly.vertices"/>
            <p name="p">{copy}</p><p name="q">$ev</p>
            <updateValue name="u" target="$poly.vertices[1]" newValue="(9,9)"/>"#
        ))
        .unwrap();
        assert!(said(&doc).is_empty(), "{copy}: {:?}", said(&doc));
        assert_eq!(text(&doc, "p"), "(0, 0), (3, 0), (0, 4)", "{copy}");
        let u = doc.resolve_path("u").unwrap();
        let _ = doc.trigger(u);
        assert_eq!(text(&doc, "q"), "(9, 9), (3, 0), (0, 4)", "{copy}");
        assert_eq!(text(&doc, "p"), "(0, 0), (3, 0), (0, 4)", "{copy}");
    }
}

/// A copy or an extend of a point or a vector whose content is no
/// coordinates doesn't say so again: its source does (#4855).
#[test]
fn a_copy_reports_nothing_again_of_its_sources_content() {
    for tag in ["point", "vector"] {
        let doc = load(&format!(
            r#"<graph><{tag} name="A">[5,6]</{tag}><{tag} copy="$A" name="A2"/><{tag} extend="$A" name="A3"/></graph>
            <p name="p">$A2 | $A3</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "＿ | ＿", "{tag}");
        assert_eq!(said(&doc), ["doenet-i0053"], "{tag}");
    }
}

/// A math copied from a choice input holds the choice it was made with,
/// and an extend follows the input (REFERENCES-1.1, #3694).
#[test]
fn a_math_copied_from_a_choice_input_holds_its_choice() {
    let mut doc = load(
        r#"<choiceInput name="ci" preselectChoice="1"><choice><math>(1,1)</math></choice><choice><math>(2,1)</math></choice></choiceInput>
        <p name="p"><math copy="$ci"/>|<math extend="$ci"/></p>"#,
    )
    .unwrap();
    assert!(said(&doc).is_empty(), "{:?}", said(&doc));
    assert_eq!(text(&doc, "p"), "(1, 1)|(1, 1)");
    common::set(&mut doc, "ci", "selectedIndex", 2.0);
    assert_eq!(text(&doc, "p"), "(1, 1)|(2, 1)");
}
