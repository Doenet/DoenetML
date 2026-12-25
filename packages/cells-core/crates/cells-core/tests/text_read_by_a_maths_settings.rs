//! A math's `splitSymbols` and `functionSymbols` apply to a text it reads,
//! as if it were written there (VALUES-2.7, INHERITANCE-1.8, #4049).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::*;

#[test]
fn a_text_is_read_by_the_settings_of_what_reads_it() {
    let texts = r#"<setup><text name="t">abc</text><text name="h">h(x)</text><text name="e">1E3</text></setup>"#;
    for (content, shows) in [
        (r#"<math splitSymbols="false">$t</math>"#, "abc"),
        (
            r#"<math splitSymbols="false"><math>$t</math></math>"#,
            "abc",
        ),
        (r#"<math functionSymbols="h">2$h</math>"#, "2 h(x)"),
        (
            r#"<math functionSymbols="h"><math>$h</math></math>"#,
            "h(x)",
        ),
        ("<math parseScientificNotation simplify>$e+1</math>", "1001"),
        (r#"<sum splitSymbols="false">$t x</sum>"#, "abc + x"),
        (
            r#"<math name="m" splitSymbols="false">$t</math>|<math simplify>$m/a</math>"#,
            "abc|abc/a",
        ),
        // Two that read one text apart stay apart.
        (
            r#"<math splitSymbols="false">$t</math>|<math>$t</math>"#,
            "abc|a b c",
        ),
        (
            r#"<list type="math" splitSymbols="false">$t x</list>|<list type="math">$t x</list>"#,
            "abc, x|a b c, x",
        ),
        (
            r#"<list type="math">$h</list>|<list type="math" functionSymbols="h">$h</list>"#,
            "h x|h(x)",
        ),
    ] {
        let src = format!(r#"{texts}<p name="p">{content}</p>"#);
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), shows, "{content}");
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        }
    }
}

/// Read again as the text changes.
#[test]
fn a_text_that_changes_is_read_by_them_again() {
    let mut doc = load(
        r#"<textInput name="i" prefill="abc"><label>T</label></textInput>
           <p name="p"><math splitSymbols="false">$i + 1</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "abc + 1");
    let id = doc.intern("xyz");
    let r = req(&doc, "i", "value", id);
    doc.request(&[r]);
    assert_eq!(text(&doc, "p"), "xyz + 1");
}
