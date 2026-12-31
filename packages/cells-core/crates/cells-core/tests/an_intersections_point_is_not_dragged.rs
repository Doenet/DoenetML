//! A point of an intersection is where its objects meet: it is drawn as
//! one a reader can't drag, by its index, whole or extended
//! (intersection.not-draggable, #5459). A list of points an author writes
//! keeps its own.

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// Whether each point drawn at (1,1) can be dragged.
fn movable(src: &str) -> Vec<bool> {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = view.tree(&doc);
    (tree.elements.values())
        .filter_map(|e| match e {
            Element::Component {
                component_type,
                properties,
                ..
            } if component_type == "point" && properties.contains_key("x") => {
                Some(properties.get("movable") != Some(&Value::Bool(false)))
            }
            _ => None,
        })
        .collect()
}

const MEET: &str = r#"<graph><line name="l" through="(0,0) (1,1)"/><line name="m" through="(0,2) (2,0)"/><intersection name="i">$l $m</intersection></graph>"#;

#[test]
fn drawn_by_its_index_whole_or_extended() {
    assert_eq!(movable(MEET), [false]);
    for more in [
        "$i",
        "$i[1]",
        r#"<point extend="$i[1]"/>"#,
        r#"<intersection extend="$i"/>"#,
    ] {
        assert_eq!(
            movable(&format!("{MEET}<graph>{more}</graph>")),
            [false; 2],
            "{more}"
        );
    }
}

#[test]
fn a_point_an_author_writes_or_a_list_holds_is_still_dragged() {
    for written in [
        "<point>(1,1)</point>",
        r#"<list type="point" name="k">(1,1)</list>"#,
        r#"<point name="A">(1,1)</point><graph><point extend="$A"/></graph>"#,
    ] {
        let drawn = movable(&format!("<graph>{written}</graph>"));
        assert!(!drawn.is_empty() && drawn.iter().all(|&m| m), "{written}");
    }
}
