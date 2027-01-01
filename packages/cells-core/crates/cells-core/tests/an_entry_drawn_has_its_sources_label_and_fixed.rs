//! An entry of a list, a `<sort>` or a `<shuffle>` that a reference puts
//! there is drawn with the label and the `fixed` of the component it came
//! from (INHERITANCE-1.9, INHERITANCE-1.1, LISTS-1.4, #5800): where a graph
//! draws the whole list, a copy of it, or one entry by its index.

use std::collections::HashMap;

use cells_core::api::{Child, Element};
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// Each point the graphs draw, in order: its label and whether it moves.
fn points(src: &str) -> Vec<(String, bool)> {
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
        if component_type == "point" && properties.contains_key("x") {
            let label = properties
                .get("labelForGraph")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let movable = properties.get("movable") != Some(&Value::Bool(false));
            out.push((label.to_string(), movable));
        }
        for c in children.iter().rev() {
            if let Child::Element(e) = c {
                stack.push(*e);
            }
        }
    }
    out
}

const POINTS: &str = r#"<graph><point name="A" labelIsName>(3,1)</point><point name="B" fixed>(1,2)</point></graph>"#;

fn a() -> (String, bool) {
    ("A".into(), true)
}

fn b() -> (String, bool) {
    (String::new(), false)
}

#[test]
fn a_sort_a_shuffle_and_a_list_drawn_whole() {
    let src = format!(
        r#"{POINTS}<sort name="s" sortByComponent="1">$A $B</sort><shuffle name="h">$A</shuffle><list name="l" type="point">$A $B</list>
<graph>$s</graph><graph>$h</graph><graph>$l</graph><graph><list extend="$l"/></graph>"#
    );
    assert_eq!(points(&src), [a(), b(), b(), a(), a(), a(), b(), a(), b()]);
}

#[test]
fn an_entry_read_by_its_index() {
    let src = format!(
        r#"{POINTS}<sort name="s" sortByComponent="1">$A $B</sort><shuffle name="h">$A</shuffle><list name="l" type="point">$A $B</list>
<graph>$h[1] $s[2] $s[1] $l[1] $l[2]</graph>"#
    );
    assert_eq!(points(&src), [a(), b(), a(), a(), b(), a(), b()]);
}

#[test]
fn a_shuffles_entry_and_its_extend_have_its_latex_label() {
    let src = r#"<shuffle name="sh"><point fixed>(1,2)<label><m>x^2</m></label></point></shuffle><graph>$sh[1] <point extend="$sh[1]"/></graph>"#;
    let x2 = (r"\(x^2\)".to_string(), false);
    assert_eq!(points(src), [x2.clone(), x2]);
}

/// A reference a fixed graph holds has its source's cells, which nothing
/// holds, so its drag is refused as one (INHERITANCE-1.6, #5802). What is
/// fixed itself has cells the hold refuses, which says it is fixed: no
/// drag flag refuses it.
#[test]
fn a_drag_of_what_is_fixed_is_refused_by_its_hold_where_that_holds_its_cells() {
    let doc = load(
        r#"<graph><point name="A">(1,2)</point></graph><graph name="g" fixed>$A</graph><graph><point name="p" fixed>(1,2)</point><equilibriumPoint name="e" switchable fixed>(1,2)</equilibriumPoint></graph><mathInput name="i" fixed/>"#,
    )
    .unwrap();
    let at = |name: &str| doc.resolve_path(name).unwrap();
    let held = |name: &str, prop: &str| {
        let cells = doc.prop_cells(at(name), prop).unwrap();
        cells.iter().all(|&c| doc.is_held(c))
    };
    for (name, prop) in [
        ("p", "x"),
        ("p", "coords"),
        ("e", "coords"),
        ("e", "stable"),
        ("i", "value"),
    ] {
        assert!(
            !doc.is_drag_refused(at(name), prop, false, true),
            "{name}.{prop}"
        );
        assert!(held(name, prop), "{name}.{prop}");
    }
    assert!(!held("A", "coords"));
    assert!(!doc.is_drag_refused(at("A"), "coords", false, true));
    let placed = at("g[1]");
    assert!(doc.is_drag_refused(placed, "coords", false, true));
}
