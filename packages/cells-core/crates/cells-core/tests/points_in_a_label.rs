//! A list of points, a sort or a collect of them, in a label is its
//! points, each typeset as one alone is, with commas between them
//! (LISTS-1.1, INHERITANCE-1.9, #5512).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

fn label(doc: &Document, name: &str) -> String {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(doc);
    let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
    match &root.elements[&id] {
        Element::Component { properties, .. } => {
            (properties["labelForGraph"].as_str().unwrap()).to_string()
        }
        Element::Error { .. } => panic!("{name} is in error"),
    }
}

fn typeset(points: &[(i32, i32)]) -> String {
    let points: Vec<String> = (points.iter())
        .map(|(x, y)| format!("\\(\\left( {x}, {y} \\right)\\)"))
        .collect();
    points.join(", ")
}

#[test]
fn points_listed_in_a_label_are_typeset() {
    let doc = load(
        r#"<graph name="g"><point name="q">(5,6)</point><point name="h" hide>(9,9)</point></graph>
        <setup><list name="l"><point>(3,4)</point><point>(1,2)</point></list><sort name="s" sortByProp="x">$l</sort>
        <collect name="c" from="$g" componentType="point"/></setup>
        <graph><point name="a">(0,0)<label>$l</label></point><point name="b">(0,0)<label>at $s</label></point>
        <point name="d">(0,0)<label>$c</label></point><point name="e">(0,0)<label>$q</label></point></graph>
        <p name="t"><text>$c</text></p>"#,
    )
    .unwrap();
    assert_eq!(label(&doc, "a"), typeset(&[(3, 4), (1, 2)]));
    assert_eq!(
        label(&doc, "b"),
        format!("at {}", typeset(&[(1, 2), (3, 4)]))
    );
    assert_eq!(label(&doc, "d"), typeset(&[(5, 6)]));
    assert_eq!(label(&doc, "e"), typeset(&[(5, 6)]));
    let mixes: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code != "doenet-a0001")
        .map(|d| (d.code, &d.message))
        .collect();
    assert!(mixes.is_empty(), "{mixes:?}");
    let t = doc.resolve_path("t").unwrap();
    assert_eq!(doc.rendered_text(t), "(5, 6)");
}
