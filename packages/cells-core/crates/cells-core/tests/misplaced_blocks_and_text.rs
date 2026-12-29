//! A paragraph or a figure in a paragraph, and text in a tag that takes
//! none, are a warning at that tag (DIAGNOSTICS-2.1, #5290).

use cells_core::testing::test_utils::load;

#[test]
fn a_block_in_a_paragraph_and_text_where_none_is_taken_are_warnings() {
    let doc = load(
        r#"<p>q<p>r</p><figure/></p>
        <selectFromSequence from="2" to="2">s</selectFromSequence>
        <sequence length="2">s</sequence>"#,
    )
    .unwrap();
    let n = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0107")
        .count();
    assert_eq!(n, 4, "{:?}", doc.diagnostics());
}
