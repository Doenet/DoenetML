//! An extend of a math input is the same input (REFERENCES-1.9): what is
//! typed into it is read as its source reads an entry (#4680).

mod common;

use cells_core::testing::test_utils::load;
use common::{req, text};

fn type_latex(doc: &mut cells_core::Document, name: &str, latex: &str) {
    let input = doc.resolve_path(name).unwrap();
    let h = doc.parse_math_latex_for(input, latex).unwrap();
    doc.request(&[req(doc, name, "expr", h)]);
}

#[test]
fn an_extend_of_a_list_input_takes_a_list() {
    let mut doc = load(
        r#"<mathInput list name="mi" prefill="1, 2"/><mathInput name="e" extend="$mi"/><mathInput name="e2" extend="$e"/>
           <list name="l">$e2 7</list><p name="p">$mi|$e2|$e2.numItems|$l|$l.numItems|$l[3]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 2|1, 2|2|1, 2, 7|3|7");
    type_latex(&mut doc, "e2", "x, y, z");
    assert_eq!(text(&doc, "p"), "x, y, z|x, y, z|3|x, y, z, 7|4|z");
}

#[test]
fn an_extend_reads_an_entry_with_its_sources_settings() {
    for (attrs, latex, want) in [
        (r#"splitSymbols="false""#, "xyz", "xyz|xyz"),
        (r#"removeStrings="z""#, "xyz", "x y|x y"),
        (r#"functionSymbols="q""#, "q(3)", "q(3)|q(3)"),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="m" {attrs}/><mathInput name="e" extend="$m"/><p name="p">$m|$e</p>"#
        ))
        .unwrap();
        type_latex(&mut doc, "e", latex);
        assert_eq!(text(&doc, "p"), want, "{attrs}");
    }
}

/// A math input bound to a text holds the math it writes, and an entry is
/// written to it as text (REFERENCES-2.2, INTERACTION-1.1).
#[test]
fn a_math_input_bound_to_a_text_writes_it() {
    let mut doc = load(
        r#"<text name="t">x</text><mathInput name="i">$t</mathInput><mathInput name="j" bindValueTo="$t"/>
           <p name="p">$t|$i|$j</p>"#,
    )
    .unwrap();
    let refused = (doc.diagnostics().iter()).find(|d| d.code.starts_with("cells-"));
    assert!(refused.is_none(), "{refused:?}");
    assert_eq!(text(&doc, "p"), "x|x|x");
    type_latex(&mut doc, "i", "y+1");
    assert_eq!(text(&doc, "p"), "y + 1|y + 1|y + 1");
    type_latex(&mut doc, "j", "z");
    assert_eq!(text(&doc, "p"), "z|z|z");
}
