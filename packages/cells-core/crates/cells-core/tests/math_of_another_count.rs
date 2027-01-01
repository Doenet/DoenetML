//! A math written as a pair that an input or an update makes a tuple of
//! another number of entries: a point or a vector made from it has as
//! many coordinates
//! (INTERACTION-1.6, #3444).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

const POINT: &str = r#"<math name="m">(1,2)</math><point name="P" coords="$m"/><vector name="v" displacement="$m"/><text name="t">$P | $P.numDimensions | $v</text>"#;

#[test]
fn a_point_follows_it_where_an_update_changes_its_count() {
    let mut doc = load(&format!(
        r#"{POINT}<updateValue name="three" target="$m" newValue="(3,4,5)"/>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "t"), "(1, 2) | 2 | (1, 2)");
    let three = doc.resolve_path("three").unwrap();
    doc.act(three, "updateValue", &[]);
    assert_eq!(text(&doc, "t"), "(3, 4, 5) | 3 | (3, 4, 5)");
}

#[test]
fn one_nothing_writes_keeps_its_two() {
    let doc = load(POINT).unwrap();
    let bound = load(&format!("<mathInput>$m</mathInput>{POINT}")).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-position-from-input")
    );
    assert!(
        bound
            .diagnostics()
            .iter()
            .any(|d| d.code == "cells-position-from-input")
    );
}
