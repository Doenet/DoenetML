//! A line written in a paragraph is its equation in the paragraph's text,
//! as it is drawn there (REFERENCES-2.2, #5187).

use cells_core::testing::test_utils::load;

#[test]
fn a_paragraphs_text_has_a_lines_equation() {
    let doc = load(
        r#"<graph><line name="l" through="(0,0) (1,1)"><label>$r</label></line><equilibriumLine name="e">y=2</equilibriumLine></graph>
        <p name="r"><line extend="$l"/></p><p name="s">at <em><equilibriumLine extend="$e"/></em></p>
        <p name="t">$r.text|$s.text</p>"#,
    )
    .unwrap();
    let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    let unknown = (doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported");
    assert!(!unknown, "{:?}", doc.diagnostics());
    assert_eq!(text("t"), format!("{}|{}", text("r"), text("s")));
    assert!(text("r").contains("-x + y"), "{}", text("r"));
}
