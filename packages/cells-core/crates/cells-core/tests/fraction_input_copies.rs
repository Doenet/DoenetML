//! A copy of a fraction input is a new one with its value, with boxes of
//! its own; an extend, whose boxes would be its source's, is refused, not
//! drawn with none (#4905).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_copy_is_a_new_input_and_an_extend_is_refused() {
    let mut doc = load(
        r#"<fractionInput name="fr" prefillNumerator="2" prefillDenominator="3"/>
<updateValue name="u" target="$fr.numerator" newValue="4"/>
<fractionInput name="c" copy="$fr"/><fractionInput name="w" copyWithState="$fr"/>
<p name="p">$fr|$c.value|$w.value|$c.numerator</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "2/3|2/3|2/3|2");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "4/3|2/3|2/3|2");

    let doc = load(r#"<fractionInput name="fr"/><fractionInput name="e" extend="$fr"/>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"
                && d.message.contains("extend of a <fractionInput>")),
        "{:?}",
        doc.diagnostics()
    );
}
