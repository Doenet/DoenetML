//! A text, a math or a number written outside a graph and drawn in one by
//! a reference is drawn at its anchor: a reference shares its source's
//! attributes (INHERITANCE-2.4, graph.anchor, #5828).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};

/// The anchors sent for the components of type `ty`, in the tree's order.
fn anchors(src: &str, ty: &str) -> Vec<Value> {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = view.tree(&doc);
    let mut ids: Vec<_> = tree.elements.keys().copied().collect();
    ids.sort();
    ids.into_iter()
        .filter_map(|id| match &tree.elements[&id] {
            Element::Component {
                component_type,
                properties,
                ..
            } if component_type == ty => properties.get("numericalAnchor").cloned(),
            _ => None,
        })
        .collect()
}

#[test]
fn a_text_from_a_setup_drawn_by_a_reference_is_at_its_anchor() {
    for src in [
        r#"<setup><text name="t" anchor="(1,2)">a</text></setup><graph>$t</graph>"#,
        r#"<setup><text name="t" anchor="(1,2)">a</text></setup><graph><text extend="$t"/></graph>"#,
        r#"<p><text name="t" anchor="(1,2)">a</text></p><graph>$t</graph>"#,
    ] {
        assert_eq!(anchors(src, "text"), [json!([1.0, 2.0])], "{src}");
    }
}

#[test]
fn a_math_and_a_number_from_a_setup_drawn_by_a_reference_are_at_their_anchors() {
    let src = r#"<setup><math name="m" anchor="(3,4)">x</math><number name="n" anchor="(5,6)">7</number></setup><graph>$m $n</graph>"#;
    assert_eq!(anchors(src, "math"), [json!([3.0, 4.0])]);
    assert_eq!(anchors(src, "number"), [json!([5.0, 6.0])]);
}

#[test]
fn a_text_in_a_container_copied_into_a_graph_is_at_its_anchor() {
    let src = r#"<setup>
        <group name="g"><text name="a" anchor="(1,2)">a</text></group>
        <repeat name="r" for="1 2" valueName="v"><text name="b" anchor="($v,3)">b</text></repeat>
        <conditionalContent name="c"><case condition="true"><text name="d" anchor="(4,5)">d</text></case></conditionalContent>
    </setup>
    <graph><group extend="$g"/><repeat extend="$r"/><conditionalContent extend="$c"/></graph>"#;
    assert_eq!(
        anchors(src, "text"),
        [
            json!([1.0, 2.0]),
            json!([1.0, 3.0]),
            json!([2.0, 3.0]),
            json!([4.0, 5.0])
        ]
    );
}

/// What a collect in a graph finds is drawn at its anchor. (A sort's
/// entries are its own, at the origin: #5799.)
#[test]
fn values_a_collect_draws_in_a_graph_are_at_their_anchors() {
    let x = r#"<setup><section name="x"><math anchor="(4,4)">2</math><math name="k" anchor="(5,5)">1</math><text anchor="(1,3)">a</text></section></setup>"#;
    assert_eq!(
        anchors(
            &format!(r#"{x}<graph><collect componentType="text" from="$x"/></graph>"#),
            "text"
        ),
        [json!([1.0, 3.0])]
    );
}

/// An entry of a list a graph draws is at the anchor of what it names,
/// written outside every graph too, the origin for one with none (#5799).
#[test]
fn an_entry_names_a_value_written_outside_the_graph() {
    let m = r#"<math name="m" anchor="(1,2)">z</math><math name="o">y</math>"#;
    let (at, origin) = (json!([1.0, 2.0]), json!([0.0, 0.0]));
    for (list, want) in [
        (r#"<graph><list type="math">$m</list></graph>"#, vec![&at]),
        (
            r#"<graph><list type="math">x $o $m</list></graph>"#,
            vec![&origin, &origin, &at],
        ),
        (r#"<graph><sort>$m 3</sort></graph>"#, vec![&origin, &at]),
        (
            r#"<list name="l" type="math">$m x</list><graph>$l</graph>"#,
            vec![&at, &origin],
        ),
        (
            r#"<list name="l" type="math">$m x</list><graph><list extend="$l"/></graph>"#,
            vec![&at, &origin],
        ),
    ] {
        let found = anchors(&format!("{m}{list}"), "math");
        assert_eq!(found.iter().collect::<Vec<_>>(), want, "{list}");
    }
    let number = r#"<number name="n" anchor="(5,6)">4</number><graph><list>$n 2</list></graph>"#;
    assert_eq!(
        anchors(number, "number"),
        [json!([5.0, 6.0]), json!([0.0, 0.0])]
    );
}

/// The pieces of a text a graph draws are at the origin, as a value with no
/// anchor is (graph.anchor, #5799).
#[test]
fn the_pieces_of_a_text_are_at_the_origin() {
    for src in [
        r#"<graph><split>ab</split></graph>"#,
        r#"<split name="s">ab</split><graph>$s</graph>"#,
        r#"<split name="s">ab</split><graph><split extend="$s"/></graph>"#,
        r#"<graph><text name="t">ab</text></graph><graph>$t.characters</graph>"#,
    ] {
        let found = anchors(src, "text");
        assert!(found.len() >= 2, "{src}: {found:?}");
        assert!(
            found.iter().all(|a| *a == json!([0.0, 0.0])),
            "{src}: {found:?}"
        );
    }
}
