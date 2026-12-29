//! The reflect action of a polygon, a triangle and a polyline
//! (polygon.reflect, polyline.reflect).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn vertices(doc: &Document, name: &str) -> Vec<f64> {
    common::cells(doc, name, "vertices")
        .into_iter()
        .map(|c| doc.cells[c.index()])
        .collect()
}

/// Press `name`, and the codes the press gives.
fn press(doc: &mut Document, name: &str) -> Vec<&'static str> {
    let c = doc.resolve_path(name).unwrap();
    let out = doc.trigger(c);
    out.warnings.iter().map(|d| d.code).collect()
}

const L: &str = r#"vertices="(0,0) (6,0) (6,2) (0,6)""#;
const AT: [f64; 8] = [0., 0., 6., 0., 6., 2., 0., 6.];
const FLIPPED: [f64; 8] = [6., 0., 0., 0., 0., 2., 6., 6.];

#[test]
fn a_shape_is_mirrored_rigid_or_not() {
    for (tag, how) in [
        ("polygon", ""),
        ("polygon", "rigid"),
        ("polygon", "preserveSimilarity"),
        (
            "polygon",
            r#"rigid allowTranslation="false" allowRotation="false""#,
        ),
        ("polyline", ""),
        ("polyline", "rigid"),
    ] {
        let action = if tag == "polygon" {
            "reflectPolygon"
        } else {
            "reflectPolyline"
        };
        let mut doc = load(&format!(
            r#"<graph><{tag} name="g" {how} {L}/><{tag} name="h" extend="$g" rigid/></graph>
<callAction name="b" target="$g" actionName="{action}"/><callAction name="c" target="$h" actionName="{action}"/>"#
        ))
        .unwrap();
        assert!(press(&mut doc, "b").is_empty());
        assert_eq!(vertices(&doc, "g"), FLIPPED, "{tag} {how}");
        assert_eq!(vertices(&doc, "h"), FLIPPED, "{tag} {how}: its extend");
        press(&mut doc, "c");
        assert_eq!(vertices(&doc, "g"), AT, "{tag} {how}: through its extend");
    }
    let mut doc = load(
        r#"<graph><triangle name="g" rigid vertices="(0,0) (3,0) (0,6)"/></graph>
<callAction name="b" target="$g" actionName="reflectPolygon"/>"#,
    )
    .unwrap();
    press(&mut doc, "b");
    assert_eq!(vertices(&doc, "g"), [2., 0., -1., 0., 2., 6.]);
}

#[test]
fn a_fixed_shape_is_not_mirrored() {
    for how in ["fixed", "fixed rigid"] {
        let mut doc = load(&format!(
            r#"<graph><polygon name="g" {how} {L}/></graph>
<callAction name="b" target="$g" actionName="reflectPolygon"/>"#
        ))
        .unwrap();
        press(&mut doc, "b");
        assert_eq!(vertices(&doc, "g"), AT, "{how}");
    }
}

#[test]
fn one_written_not_to_reflect_is_an_error_at_what_calls_it() {
    let doc = load(&format!(
        r#"<graph><polygon name="g" allowReflection="false" {L}/><polygon name="h" extend="$g"/>
<polygon name="k" extend="$g" allowReflection="true"/></graph>
<callAction name="a" target="$g" actionName="reflectPolygon"/>
<callAction name="b" target="$h" actionName="reflectPolygon"/>
<callAction name="c" target="$k" actionName="reflectPolygon"/>"#
    ))
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| c.starts_with("cells-"))
        .collect();
    assert_eq!(
        errors,
        ["cells-action-never-acts", "cells-action-never-acts"]
    );
}

#[test]
fn one_a_value_refuses_says_so_at_what_calls_it() {
    let mut doc = load(&format!(
        r#"<booleanInput name="i"/><graph><polygon name="g" rigid allowReflection="$i" {L}/></graph>
<callAction name="a" target="$g" actionName="reflectPolygon"/>
<callAction name="b" target="$g" actionName="reflectPolygon" triggerWith="$a"/>
<triggerSet name="s"><callAction target="$g" actionName="reflectPolygon"/></triggerSet>"#
    ))
    .unwrap();
    assert_eq!(press(&mut doc, "a"), ["cells-action-refused"; 2]);
    assert_eq!(press(&mut doc, "s"), ["cells-action-refused"]);
    assert_eq!(vertices(&doc, "g"), AT);
    common::set(&mut doc, "i", "value", 1.0);
    assert!(press(&mut doc, "s").is_empty());
    assert_eq!(vertices(&doc, "g"), FLIPPED);
}
