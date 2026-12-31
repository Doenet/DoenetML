//! A table's cell read where a text is is its text, as a spreadsheet's
//! place is, where it was a blank with a warning; a math still reads its
//! math (REFERENCES-2.2, #4034).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_cell_is_its_text_in_a_text_and_its_math_in_a_math() {
    let doc = load(
        r#"<tabular><row><cell name="c">7</cell><cell name="d">x</cell><cell name="e"><mathInput name="mi" prefill="2"/></cell></row></tabular>
<p name="p"><text>$c</text> <math>$c+1</math> <number>$c+1</number> <math>$d^2</math> | <text>$d</text> | <text>$e</text> | <text extend="$c"/></p>"#,
    )
    .unwrap();
    let warnings: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0203")
        .collect();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(shown(&doc, "p"), "7 7 + 1 8 x² | x | 2 | 7");
}

/// A cell holding notation is its text with the notation's, where no
/// reference names a `text`: it dropped the `<m>` (" and y").
#[test]
fn a_cell_of_notation_in_a_text_keeps_the_notation() {
    let doc = load(
        r#"<tabular><row><cell name="f"><m>x^2</m> and <em>y</em></cell></row></tabular>
<p name="p"><text>$f</text></p><p>$f</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "x² and y");
}
