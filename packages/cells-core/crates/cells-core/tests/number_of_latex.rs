//! A number made from a `<latex>` is what its LaTeX writes, and missing,
//! with an info at it, for one that writes no number (VALUES-2.7, #4516).

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::{set, text};

fn type_text(doc: &mut Document, name: &str, s: &str) {
    let id = doc.typed_text(s);
    let t = set(doc, name, "value", id);
    assert!(t.dropped.is_empty(), "dropped {:?}", t.dropped);
}

#[test]
fn a_number_of_latex_that_writes_none_is_missing() {
    let src = r#"<setup><latex name="a">2^{3}</latex><latex name="b">hello</latex><latex name="c">\frac{x}{2}</latex></setup><p name="z"><number extend="$a"/>|<number extend="$b"/>|<number extend="$c"/>|<number>$a</number></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "z"), "8|＿|＿|8");
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-i0053", "doenet-i0053"]);
    }
}

#[test]
fn a_number_of_live_latex_is_missing_while_it_writes_none() {
    let src = r#"<textInput name="i" prefill="\frac{1}{4}"/><p name="z"><latex name="l">$i</latex>|<number extend="$l"/>|<number extend="$l" valueOnBlank="7"/>|<number copy="$l"/></p><p name="y"><integer extend="$l"/></p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "z"), "\\frac{1}{4}|0.25|0.25|0.25");
        type_text(&mut doc, "i", "hello");
        assert_eq!(text(&doc, "z"), "hello|＿|7|0.25");
        assert_eq!(text(&doc, "y"), "＿");
        type_text(&mut doc, "i", "2^{3}");
        assert_eq!(text(&doc, "z"), "2^{3}|8|8|0.25");
        assert_eq!(text(&doc, "y"), "8");
    }
}
