//! What is written in a tag that takes no content (an `<hr>`, a `<br>`, a
//! character) is checked all the same: a tag no type has is an error at
//! it, a reference that names nothing an error at it, and neither adds
//! text (DIAGNOSTICS-2.1, #5758).

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap();
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn an_unknown_tag_in_a_rule_or_a_break_is_an_error() {
    assert_eq!(
        codes(r#"<hr><foo/></hr><p>a<br><foo/></br></p>"#),
        ["doenet-e0002", "doenet-e0002"]
    );
}

#[test]
fn a_reference_that_names_nothing_in_a_rule_is_an_error() {
    assert_eq!(codes(r#"<hr>$nope</hr>"#), ["doenet-e0104"]);
}

#[test]
fn a_reference_written_there_adds_no_text() {
    let src =
        r#"<number name="n">2</number><p name="p">a<br>$n</br>b<hr>$n</hr>c<mdash>$n</mdash></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "a bc—");
    // The rule in the paragraph, and what is written in it, are misplaced
    // (hr.md).
    assert_eq!(codes(src), ["doenet-w0107", "doenet-w0107"]);
}
