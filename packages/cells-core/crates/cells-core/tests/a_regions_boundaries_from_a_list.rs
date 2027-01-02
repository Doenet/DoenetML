//! A region's `boundaryValues` may be a list whole: its two entries, as the
//! same numbers written are (#5822).

use cells_core::testing::test_utils::load;
mod common;
use common::{text, type_into};

#[test]
fn are_its_entries() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="3"/><list name="l">1 $i</list>
<graph><function name="f">x</function><function name="g">x^2</function>
<regionBetweenCurves name="r" boundaryValues="$l">$f $g</regionBetweenCurves>
<regionBetweenCurveXAxis name="s" boundaryValues="$l" function="$f"/></graph>
<p name="p">$r.boundaryValues|$s.boundaryValues</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-bad-attribute-value"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(text(&doc, "p"), "1, 3|1, 3");
    type_into(&mut doc, "i", "4");
    assert_eq!(text(&doc, "p"), "1, 4|1, 4");
}
