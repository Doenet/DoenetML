//! A ray whose parts are symbols keeps their math and isn't drawn (#5440),
//! and a direction written from the ray's own endpoint or through point is
//! that part, no cycle (#5439).

mod common;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::{move_point, text};
use std::collections::HashMap;

fn codes(doc: &cells_core::Document) -> Vec<&str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn parts_that_are_symbols_keep_their_math() {
    let doc = load(
        r#"<graph><ray name="r" endpoint="B" through="A"/></graph>
        <p name="p">$r.endpoint, $r.through, $r.direction</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "B, A, A - B");
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    // Drawn by one coordinate each, no number, as the spec case reads it.
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    let r = view.id_of(doc.resolve_path("r").unwrap()).unwrap();
    let Element::Component { properties, .. } = &root.elements[&r] else {
        panic!("an error box");
    };
    for end in ["numericalEndpoint", "numericalThroughpoint"] {
        assert_eq!(properties[end], serde_json::json!([null]), "{end}");
    }
}

/// A number is still no point.
#[test]
fn a_number_is_an_error() {
    let doc = load(r#"<graph><ray endpoint="3"/></graph>"#).unwrap();
    assert_eq!(codes(&doc), ["cells-bad-math"]);
}

#[test]
fn a_direction_from_its_own_endpoint_or_through_point_is_that_part() {
    let mut doc = load(
        r#"<graph><point name="P">(3,4)</point>
        <ray name="a" direction="$a.through" through="$P"/><ray name="b" direction="$b.endpoint" endpoint="$P"/></graph>
        <p name="p">$a.endpoint $a.through | $b.endpoint $b.through</p>"#,
    )
    .unwrap();
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    assert_eq!(text(&doc, "p"), "(0, 0) (3, 4) | (3, 4) (6, 8)");
    move_point(&mut doc, "P", 1.0, 2.0);
    assert_eq!(text(&doc, "p"), "(0, 0) (1, 2) | (1, 2) (2, 4)");
}
