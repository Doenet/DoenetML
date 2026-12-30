//! A copy of a fraction input is a new one with its value, with boxes of
//! its own; an extend is the input again, bound to its source; one that
//! holds a value of its own is refused, not drawn with no boxes (#4905).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_copy_is_a_new_input_and_an_extend_with_content_is_refused() {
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

    let doc = load(
        r#"<fractionInput name="fr"/><math name="h">1/2</math><fractionInput name="e" extend="$fr">$h</fractionInput>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics().iter().any(|d| d.code == "doenet-e0057"
            || d.code == "cells-unsupported" && d.message.contains("extend of a <fractionInput>")),
        "{:?}",
        doc.diagnostics()
    );
}

// An extend is the input again (REFERENCES-1.3, #4905): bound to its
// source, its boxes and the source's are one value, which a change in
// either writes; a copy keeps its own.
#[test]
fn an_extend_shares_the_value() {
    let src = r#"<fractionInput name="fr" prefillNumerator="2" prefillDenominator="3"/>
<updateValue name="u" target="$fr.numerator" newValue="4"/>
<updateValue name="x" target="$e.denominator" newValue="7"/>
<fractionInput name="e" extend="$fr"><label>Again</label></fractionInput><fractionInput name="c" copy="$fr"/>
<p name="p">$fr|$e.value|$c.value|$e.label</p>"#;
    let mut doc = load(src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "2/3|2/3|2/3|Again");
    for (b, want) in [("u", "4/3|4/3|2/3|Again"), ("x", "4/7|4/7|2/3|Again")] {
        let id = doc.resolve_path(b).unwrap();
        doc.act(id, "updateValue", &[]);
        assert_eq!(common::text(&doc, "p"), want, "after {b}");
    }
}
