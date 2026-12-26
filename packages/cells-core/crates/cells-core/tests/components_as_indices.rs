//! An index written as a component (`$l[<indexOf target="6">$k</indexOf>]`):
//! the number the component is, as a reference to it would read.

mod common;

use cells_core::testing::{reference, test_utils::load};
use common::*;

#[test]
fn a_component_that_is_a_number_is_an_index() {
    let mut doc = load(
        r#"<setup><list name="m">1 2 6.94</list><list name="s" type="text">H He Li</list><list name="at" type="point">(0,0) (1,0) (0,1)</list></setup><mathInput name="k" prefill="1"/><function name="f">x+1</function>
<group name="g"><p name="q">$m[<indexOf type="text" target="Li">$s</indexOf>]|$at[<number>1+1</number>].x|$m[<number>$k+1</number>]|$m[<sum>1 $m[<number>1</number>]</sum>]|$m[$$f($k)]</p></group>
<group name="h" copy="$g"/>
<repeat name="r" for="1 2" valueName="v" indexName="i"><p>$m[<number>$i+1</number>]</p></repeat><p name="p">$r[2]</p>"#,
    )
    .unwrap();
    for q in ["g.q", "h.q"] {
        assert_eq!(text(&doc, q), "6.94|1|2|2|2");
    }
    assert_eq!(text(&doc, "p"), "6.94");
    type_into(&mut doc, "k", "2");
    for q in ["g.q", "h.q"] {
        assert_eq!(text(&doc, q), "6.94|1|6.94|2|6.94");
    }
    assert_eq!(reference::check(&doc), None);
}

/// One with no number to read is refused where it is written.
#[test]
fn a_component_with_no_value_is_refused_as_an_index() {
    for index in [
        "<p>1</p>",
        r#"<conditionalContent><case condition="true"><number>1</number></case></conditionalContent>"#,
    ] {
        let doc = load(&format!(
            r#"<list name="m">1 2</list><p name="p">$m[{index}]</p><p name="q">$m[2]</p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-dynamic-index")
        );
        assert_eq!(text(&doc, "q"), "2");
    }
}
