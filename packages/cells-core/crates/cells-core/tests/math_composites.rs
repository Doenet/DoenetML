//! A `<group>` written in math text is its content there, read as part of
//! the expression, and a `<setup>` adds nothing (PLACEMENT-1.1).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// The codes of the document's errors and warnings.
fn diagnostics(doc: &Document) -> Vec<&str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

/// A group of text is that text in the expression.
#[test]
fn a_group_of_text_is_its_text() {
    let doc = load(r#"<math name="m" simplify>1 + <group>2 x</group></math>"#).unwrap();
    assert_eq!(diagnostics(&doc), Vec::<&str>::new());
    assert_eq!(shown(&doc, "m"), "2 x + 1");
}

/// A group of maths is their product, as written side by side.
#[test]
fn a_group_of_maths_is_their_product() {
    let doc =
        load(r#"<math name="m" simplify>(<group><math>2</math><math>3</math></group>)</math>"#)
            .unwrap();
    assert_eq!(diagnostics(&doc), Vec::<&str>::new());
    assert_eq!(shown(&doc, "m"), "6");
}

/// A named group in math keeps its name: its math is read elsewhere too.
#[test]
fn a_named_group_in_math_keeps_its_names() {
    let doc = load(
        r#"<math name="m">1 + <group name="g"><math name="a">x</math></group></math><p name="p">$g.a</p>"#,
    )
    .unwrap();
    assert_eq!(diagnostics(&doc), Vec::<&str>::new());
    assert_eq!(shown(&doc, "m"), "1 + x");
    assert_eq!(shown(&doc, "p"), "x");
}

/// A setup adds nothing to the math, and what it holds is named.
#[test]
fn a_setup_in_math_adds_nothing() {
    let doc = load(
        r#"<math name="m">1+<setup><number name="n">5</number></setup>2</math><p name="p">$n</p>"#,
    )
    .unwrap();
    assert_eq!(diagnostics(&doc), Vec::<&str>::new());
    assert_eq!(shown(&doc, "m"), "1 + 2");
    assert_eq!(shown(&doc, "p"), "5");
}
