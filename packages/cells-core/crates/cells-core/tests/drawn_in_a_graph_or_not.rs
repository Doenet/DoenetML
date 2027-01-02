//! What a graph draws of what is written in it: a point's coordinates as a
//! math, and no DoenetML shown as text (graph.children, #5979); and an
//! answer that can never be graded shows what it holds, with no button.

mod common;

use std::collections::HashMap;

use cells_core::api::{Child, Element};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::{move_point, text};

/// The tags drawn from the root, in order.
fn drawn(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    let tree = View::new(&doc, DisplayFlags::default(), HashMap::new()).tree(&doc);
    let mut out = Vec::new();
    let mut stack = vec![tree.root];
    while let Some(id) = stack.pop() {
        let (tag, children) = match &tree.elements[&id] {
            Element::Component {
                component_type,
                children,
                ..
            } => (component_type.clone(), children),
            Element::Error { children, .. } => ("error".into(), children),
        };
        out.push(tag);
        for c in children.iter().rev() {
            if let Child::Element(e) = c {
                stack.push(*e);
            }
        }
    }
    out.remove(0);
    out
}

#[test]
fn a_points_coordinates_are_a_math() {
    for (source, tags) in [
        ("$P.coords", vec!["graph", "math"]),
        ("<group>$P.coords</group>", vec!["graph", "math"]),
        // What is a point is drawn as one.
        ("$P", vec!["graph", "point"]),
        ("$c.center", vec!["graph", "point"]),
        ("$v.head", vec!["graph", "point"]),
        ("$v.displacement", vec!["graph", "math"]),
    ] {
        let doc = format!(
            r#"<setup><point name="P">(1,2)</point><circle name="c"/><vector name="v" head="(3,4)"/></setup><graph>{source}</graph>"#
        );
        assert_eq!(drawn(&doc), tags, "{source}");
    }
}

/// A number gathered beside a math is drawn as the number it is
/// (VALUES-1.8), a coordinate as its math; an entry of a list of maths is
/// a math (LISTS-1.4).
#[test]
fn a_gathered_number_is_a_number() {
    let held = r#"<graph name="s"><math>2</math><number anchor="(1,1)">3</number><integer>4</integer></graph>"#;
    for (source, tags) in [
        (
            r#"<collect componentType="number" from="$s"/>"#,
            vec!["graph", "math", "number", "number"],
        ),
        (
            r#"<collect componentType="math" from="$s"/>"#,
            vec!["graph", "math", "number", "number"],
        ),
        ("$c", vec!["graph", "math", "number", "number"]),
        ("$c[2]", vec!["graph", "number"]),
        (
            r#"<list type="math"><number>5</number></list>"#,
            vec!["graph", "math"],
        ),
    ] {
        let all = drawn(&format!(
            r#"<setup>{held}<collect name="c" componentType="number" from="$s"/></setup><graph>{source}</graph>"#
        ));
        assert_eq!(all, tags, "{source}");
    }
}

#[test]
fn the_math_of_the_coordinates_follows_the_point() {
    let mut doc = load(
        r#"<graph><point name="P">(1,2)</point></graph><graph name="g">$P.coords</graph><p name="p"><collect componentType="math" from="$g" name="c"/>|$c[1].anchor</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1, 2)|(0, 0)");
    move_point(&mut doc, "P", 3.0, 4.0);
    assert_eq!(text(&doc, "p"), "(3, 4)|(0, 0)");
}

#[test]
fn doenetml_shown_as_text_is_not_drawn_in_a_graph() {
    let source = "<graph decorative><displayDoenetML><p>hi</p></displayDoenetML></graph>";
    assert_eq!(drawn(source), ["graph"]);
    let doc = load(source).unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0107"]);
}

#[test]
fn an_answer_of_unknown_tags_has_no_button() {
    for (source, tags) in [
        (
            "<answer><Award>x</Award></answer>",
            vec!["mathInput", "error"],
        ),
        // A teacher can grade one.
        (
            "<answer handGraded><Award>x</Award></answer>",
            vec!["answer", "mathInput", "error"],
        ),
        (
            "<answer><Award>x</Award><award>y</award></answer>",
            vec!["answer", "mathInput", "error"],
        ),
    ] {
        assert_eq!(drawn(source), tags, "{source}");
    }
}
