//! A fraction or a matrix input read whole, and a matrix input's prefill
//! that names a value.

mod common;

use cells_core::testing::test_utils::load;
use common::{req, text, type_into};

/// A bare reference to an input is its value (REFERENCES-1.3).
#[test]
fn a_reference_to_a_fraction_input_is_its_value() {
    let doc = load(
        r#"<fractionInput name="f" prefillNumerator="1" prefillDenominator="4"/><fractionInput name="g"/>
           <p name="p">$f|<math>$f+1</math>|<number>$f</number>|$g</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1/4|1/4 + 1|0.25|＿");
}

#[test]
fn a_matrix_input_starts_as_the_matrix_its_prefill_names() {
    let doc = load(
        r#"<matrix name="A"><row>1 2 3</row><row>4 5 6</row></matrix>
           <matrixInput name="B" prefill="$A"/><matrixInput name="C" prefill="$A" numRows="3" defaultEntry="q"/>
           <p name="p">$B|$B.numRows|$B.numColumns|$C</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "[[1, 2, 3], [4, 5, 6]]|2|3|[[1, 2, 3], [4, 5, 6], [q, q, q]]"
    );
}

/// Its boxes and its size follow the prefill, each until it is changed
/// (INTERACTION-1.2).
#[test]
fn a_matrix_input_follows_its_prefill_until_it_is_changed() {
    let mut doc = load(
        r#"<mathInput name="x" prefill="7"/><matrixInput name="B" prefill="($x, 2)"/><p name="p">$B</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "[[7], [2]]");
    type_into(&mut doc, "x", "8");
    assert_eq!(text(&doc, "p"), "[[8], [2]]");
    let columns = req(&doc, "B", "numColumns", 2.0);
    doc.request(&[columns]);
    type_into(&mut doc, "x", "9");
    assert_eq!(text(&doc, "p"), "[[9, ＿], [2, ＿]]");
    // An entry in a box is its own: the box follows no longer.
    type_into(&mut doc, "B[1][1][1]", "z");
    type_into(&mut doc, "x", "5");
    assert_eq!(text(&doc, "p"), "[[z, ＿], [2, ＿]]");
}

/// A `prefillLatex` that names a text is read as an entry is, and followed
/// until the reader enters one (INTERACTION-1.2).
#[test]
fn a_prefill_latex_follows_the_text_it_names() {
    let mut doc = load(
        r#"<textInput name="t" prefill="\$10,000"/><mathInput name="m" prefillLatex="$t" removeStrings="$ ,"/>
           <p name="p">$m|$m.rawRendererValue</p>"#,
    )
    .unwrap();
    let write = |doc: &mut cells_core::Document, words: &str| {
        let id = doc.intern(words);
        let r = req(doc, "t", "value", id);
        doc.request(&[r]);
    };
    assert_eq!(text(&doc, "p"), r"10000|\$10,000");
    write(&mut doc, "y-3");
    assert_eq!(text(&doc, "p"), "y - 3|y-3");
    type_into(&mut doc, "m", "8");
    write(&mut doc, "w");
    assert_eq!(text(&doc, "p"), "8|8");
}

/// One that names a math is that math, followed too.
#[test]
fn a_prefill_latex_follows_the_math_it_names() {
    let mut doc = load(
        r#"<mathInput name="x" prefill="z"/><math name="k">$x/2</math>
           <mathInput name="a" prefillLatex="$x"/><mathInput name="b" prefillLatex="$k"/><p name="p">$a|$b</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "z|z/2");
    type_into(&mut doc, "x", "y");
    assert_eq!(text(&doc, "p"), "y|y/2");
}

/// A property a matrixInput hasn't is one it hasn't: it is no collection.
#[test]
fn a_matrix_input_without_the_property_is_no_collection() {
    let doc = load(r#"<matrixInput name="x"/><p>$x.foo</p>"#).unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"doenet-e0106"), "{codes:?}");
    assert!(!codes.contains(&"doenet-w0200"), "{codes:?}");
}
