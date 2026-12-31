//! An entry of a list of points that comes from a `<vector>`, by a
//! reference or written in the list, is drawn in the vector's style, as
//! one from a `<point>` is: an entry stands for the component it came from
//! (LISTS-1.4, #5803).

use std::collections::HashMap;

use cells_core::api::{Child, Element};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The marker colors of the points the one graph draws, in order.
fn point_colors(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let tree = view.tree(&doc);
    let mut stack = vec![tree.root];
    let mut out = Vec::new();
    while let Some(id) = stack.pop() {
        let Element::Component {
            component_type,
            children,
            properties,
            ..
        } = &tree.elements[&id]
        else {
            continue;
        };
        if component_type == "point" {
            out.push(
                properties["selectedStyle"]["markerColor"]
                    .as_str()
                    .unwrap()
                    .to_string(),
            );
        }
        for c in children.iter().rev() {
            if let Child::Element(e) = c {
                stack.push(*e);
            }
        }
    }
    out
}

const STYLE_1: &str = "#1f5dff";
const STYLE_2: &str = "#D4042D";
const STYLE_3: &str = "#a6510c";

#[test]
fn a_vector_named_or_written_in_the_list_gives_its_style() {
    let src = r#"<graph><vector name="v" head="(1,2)" styleNumber="2"/><list type="point">$v <vector head="(3,4)" styleNumber="3"/> <point styleNumber="2">(5,6)</point> (7,8)</list></graph>"#;
    assert_eq!(point_colors(src), [STYLE_2, STYLE_3, STYLE_2, STYLE_1]);
}

#[test]
fn a_style_number_from_an_input_is_followed() {
    let src = r#"<number name="n">3</number><graph><vector name="v" head="(1,2)" styleNumber="$n"/><list type="point">$v</list></graph>"#;
    assert_eq!(point_colors(src), [STYLE_3]);
}
