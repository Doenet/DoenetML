//! What is written in a `<text>` and is no part of one: a block, a link, an
//! answer and the like are left out with a warning at each (DIAGNOSTICS-2.1,
//! text.content), and an input among its text is an error at it
//! (REFERENCES-1.11).

mod common;

use cells_core::testing::test_utils::load;

/// What `<text>a {content} c</text>` holds, and the codes of its warnings
/// and errors.
fn read(content: &str) -> (String, Vec<String>) {
    let doc = load(&format!(
        r#"<text name="t">a {content} c</text><p name="p">$t</p>"#
    ))
    .unwrap();
    let codes = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    (common::text(&doc, "p"), codes)
}

#[test]
fn a_block_is_left_out_with_a_warning() {
    for content in [
        "<p>no</p>",
        "<section>no</section>",
        "<ul><li>no</li></ul>",
        "<feedback>no</feedback>",
        "<solution>no</solution>",
        "<hint>no</hint>",
        "<answer>no</answer>",
        "<br/>",
    ] {
        let (text, codes) = read(content);
        assert_eq!(text, "a c", "{content}");
        assert_eq!(codes, ["doenet-w0107"], "{content}");
    }
}

#[test]
fn a_value_and_inline_markup_are_in_it() {
    for (content, want) in [
        ("<em>yes</em>", "a yes c"),
        ("<math>x^2</math>", "a x² c"),
        ("<group>yes</group>", "a yes c"),
        ("<list>1 2</list>", "a 1, 2 c"),
    ] {
        assert_eq!(read(content), (want.to_string(), vec![]), "{content}");
    }
}

#[test]
fn an_input_among_its_text_is_an_error() {
    for input in [
        r#"<mathInput prefill="3"/>"#,
        "<choiceInput><choice>z</choice></choiceInput>",
    ] {
        let (text, codes) = read(input);
        assert_eq!(text, "a c", "{input}");
        assert_eq!(codes, ["doenet-e0100"], "{input}");
    }
}

/// A choice holds inline content, and its text is that content's
/// (choiceInput.choice-content): a block in it is drawn, and is no part of
/// its text, its input's value or the response submitted.
#[test]
fn a_block_in_a_choice_is_no_part_of_its_text() {
    for (content, want) in [
        ("<feedback>no</feedback>", "a"),
        ("<hint>no</hint>", "a"),
        ("<solution>no</solution>", "a"),
        ("<section>no</section>", "a"),
        ("<ul><li>no</li></ul>", "a"),
        ("<p>yes</p>", "ayes"),
        // A note on the text, no part of it (footnote.marker, #5973).
        ("<footnote>no</footnote>", "a"),
        ("<em>yes</em>", "ayes"),
    ] {
        let mut doc = load(&format!(
            r#"<answer name="w"><choiceInput name="i"><choice credit="1">a{content}</choice><choice>b</choice></choiceInput></answer><p name="p">$i|$w.submittedResponse</p>"#
        ))
        .unwrap();
        let [i, w] = ["i", "w"].map(|n| doc.resolve_path(n).unwrap());
        doc.act(i, "updateSelectedIndices", &[1.0]);
        doc.act(w, "submitAnswer", &[]);
        assert_eq!(
            common::text(&doc, "p"),
            format!("{want}|{want}"),
            "{content}"
        );
    }
}
