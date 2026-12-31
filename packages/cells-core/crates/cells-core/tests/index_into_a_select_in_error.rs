//! A reference with an index or a property after a `<select>` in error is
//! a blank and reports nothing more (DIAGNOSTICS-2.4, #5138).

use cells_core::testing::test_utils::load;

#[test]
fn an_index_after_a_select_made_from_another_tag_is_a_blank() {
    let doc = load(r#"<p name="q">x</p><select name="s" extend="$q"/><p name="r">[$s[1]] [$s[1].value] [$s]</p>"#)
        .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["cells-banned"]);
    assert_eq!(
        doc.rendered_text(doc.resolve_path("r").unwrap()),
        "[＿] [＿] [＿]"
    );
}
