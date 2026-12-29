//! Math notation read as text: it holds the LaTeX of each math in it,
//! though the document names no `latex` (#4266).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn notations_text_holds_the_maths_in_it() {
    for (source, want) in [
        (r#"<m name="q">2$z</m><p name="o">$q.text</p>"#, "2 x + 1"),
        (r#"<m name="q">2$z</m><p name="o">$q.math</p>"#, "2 x + 1"),
        (
            r#"<me name="q">2$z</me><p name="o"><text>$q</text></p>"#,
            "2 x + 1",
        ),
        (
            r#"<md name="q"><mrow>2$z</mrow></md><p name="o">$q.text</p>"#,
            "2 x + 1",
        ),
        (
            r#"<p name="q">a <m>2$z</m></p><p name="o">$q.text</p>"#,
            "a 2 x + 1",
        ),
        (r#"<p name="o"><text>a <m>2$z</m></text></p>"#, "a 2 x + 1"),
        (
            r#"<section name="s"><title>a <m>2$z</m></title></section><p name="o">$s.title</p>"#,
            "a 2 x + 1",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup><math name="z">x+1</math></setup>{source}"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "o"), want, "{source}");
    }
}
