//! The text of a paragraph, a list item or a choice takes in what a
//! `<select>` in it picks, as it shows (CHOICES-1.3): its picks with the
//! commas between them, markup and nested picks included, and what is hidden
//! left out.

mod common;

use cells_core::testing::test_utils::load;

/// The codes of `doc`'s diagnostics, those about an input with no label
/// left out.
fn codes(doc: &cells_core::Document) -> Vec<String> {
    (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| c != "doenet-a0003")
        .collect()
}

/// What `$v.text` shows, `v` holding `x `, `content` and ` z`, and the codes
/// of the diagnostics.
fn text_of(content: &str) -> (String, Vec<String>) {
    let doc = load(&format!(
        r#"<booleanInput name="b"/><p name="v">x {content} z</p><p name="p">$v.text</p>"#
    ))
    .unwrap();
    let text = doc.rendered_text(doc.resolve_path("p").unwrap());
    (text, codes(&doc))
}

#[test]
fn a_paragraphs_text_holds_what_a_select_in_it_picks() {
    for (content, want) in [
        ("<select><option>a</option></select>", "x a z"),
        ("<select><option><text>a</text></option></select>", "x a z"),
        (
            "<select><option>a <em>b</em> <math>x^2</math></option></select>",
            "x a b x² z",
        ),
        ("<em>e<select><option>a</option></select></em>", "x ea z"),
        (
            r#"<select numToSelect="2"><option>a</option><option>a</option></select>"#,
            "x a, a z",
        ),
        (
            "<select><option>a <select><option>c</option></select></option></select>",
            "x a c z",
        ),
        (
            "<select><option>a<text hide>q</text></option></select>",
            "x a z",
        ),
        ("<select hide><option>a</option></select>", "x  z"),
        // A case that holds markup, as one of words alone.
        (
            r#"<conditionalContent><case condition="$b">c</case><else>a <em>b</em></else></conditionalContent>"#,
            "x a b z",
        ),
    ] {
        let (text, codes) = text_of(content);
        assert_eq!(text, want, "{content}");
        assert_eq!(codes, [""; 0], "{content}");
    }
}

#[test]
fn a_choices_text_holds_what_a_select_in_it_picks() {
    let doc = load(
        r#"<choiceInput name="c">
             <choice>the <select><option><math>x</math></option></select> <select><option>big <em>b</em></option></select></choice>
           </choiceInput><p name="p">$c.choiceTexts[1]</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "the x big b");
    assert_eq!(codes(&doc), [""; 0]);
}

#[test]
fn a_text_only_the_build_knows_is_missing_with_a_warning() {
    let nested = r#"<select><option><repeatForSequence length="2" valueName="v"><repeatForSequence length="2" valueName="w">$v$w.</repeatForSequence></repeatForSequence></option></select>"#;
    assert_eq!(text_of(nested).1, ["cells-unsupported"]);
}
