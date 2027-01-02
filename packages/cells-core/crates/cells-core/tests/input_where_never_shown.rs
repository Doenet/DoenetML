//! An input written where it would never be shown is an error at the
//! input, `doenet-e0100`, quoting the tag it is in (REFERENCES-1.11,
//! #5340): a label, a title, a short description, a link's text, an
//! award, and a choice of an inline choice input, its own or one it is
//! copied from.

use cells_core::testing::test_utils::load;
use cells_core::{Diagnostic, DiagnosticKind};

fn errors(src: &str) -> Vec<Diagnostic> {
    let doc = load(src).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .cloned()
        .collect()
}

/// The tags each error quotes, in order: the input and what it is in.
fn quoted(src: &str) -> Vec<(String, &'static str)> {
    errors(src)
        .iter()
        .map(|d| {
            let tags: Vec<&str> = d.message.split('`').skip(1).step_by(2).collect();
            (format!("{} in {}", tags[0], tags[1]), d.code)
        })
        .collect()
}

#[test]
fn an_input_in_words_or_an_award_is_an_error_at_it() {
    for (src, want) in [
        (
            r#"<graph><point><label><group><mathInput/></group></label></point></graph><p name="ok"><mathInput><label>x</label></mathInput></p>"#,
            vec!["<mathInput> in <label>"],
        ),
        (
            r#"<section><title>Part <mathInput/></title></section><graph><shortDescription><slider/></shortDescription></graph>"#,
            vec!["<mathInput> in <title>", "<slider> in <shortDescription>"],
        ),
        (
            r#"<section name="s"><title>S</title><ref name="r0" to="$s">a</ref></section><p><ref to="$s"><em>go <slider/></em></ref><ref copy="$r0"><matrixInput/></ref></p>"#,
            vec!["<slider> in <ref>", "<matrixInput> in <ref>"],
        ),
        (
            r#"<answer name="a"><mathInput name="mi"/><award><mathInput/></award></answer><p name="after">after</p>"#,
            vec!["<mathInput> in <award>"],
        ),
    ] {
        let got = quoted(src);
        let got: Vec<&str> = got.iter().map(|(q, _)| q.as_str()).collect();
        assert_eq!(got, want, "{src}");
        assert!(
            errors(src).iter().all(|d| d.code == "doenet-e0100"),
            "{src}"
        );
    }
}

#[test]
fn an_input_in_a_choice_shown_as_text_is_an_error_at_it() {
    for src in [
        r#"<answer inline=" TRUE "><choice><slider/></choice><choice>b</choice></answer>"#,
        r#"<choiceInput name="c1" inline><choice>a</choice></choiceInput><choiceInput name="c3" extend="$c1"/><choiceInput copy="$c3"><choice><matrixInput/></choice></choiceInput>"#,
    ] {
        let got = quoted(src);
        assert_eq!(got.len(), 1, "{src}: {got:?}");
        assert!(got[0].0.ends_with(" in <choice>"), "{src}: {got:?}");
        assert_eq!(got[0].1, "doenet-e0100", "{src}");
    }
    // An extend that adds a choice is that error too, and the input's.
    let src = r#"<choiceInput name="c1" inline><choice>a</choice></choiceInput><choiceInput extend="$c1"><choice><mathInput prefill="5"/></choice></choiceInput>"#;
    let mut codes: Vec<_> = errors(src).iter().map(|d| d.code).collect();
    codes.sort();
    assert_eq!(codes, ["doenet-e0058", "doenet-e0100"]);
}

#[test]
fn an_inline_copy_of_a_source_with_an_input_in_a_choice_is_an_error_at_it() {
    let src = r#"<choiceInput name="ci"><choice>x</choice><choice><mathInput/></choice></choiceInput><answer name="a0"><choiceInput><choice credit="1">x</choice><choice><textInput/></choice></choiceInput></answer><p><choiceInput copy="$ci" inline/><answer inline><choiceInput name="c9" copy="$ci"/></answer><answer copy="$a0" inline/><choiceInput name="c2" copy="$ci"/><choiceInput copy="$c2" inline/></p>"#;
    let got = errors(src);
    assert_eq!(got.len(), 4, "{got:?}");
    assert!(got.iter().all(|d| d.code == "doenet-e0100"), "{got:?}");
}

#[test]
fn a_copy_of_an_answer_with_a_choice_input_that_writes_choices_is_refused() {
    // Once a core bug; refused loudly at the copy (#5386). One of an answer
    // of `<choice>`s has them: `a_copy_of_an_answer_that_adds_choices`.
    let src = r#"<answer name="a0" inline><choiceInput><choice credit="1">a</choice></choiceInput></answer><answer copy="$a0"><choice>b</choice></answer>"#;
    let codes: Vec<_> = errors(src).iter().map(|d| d.code).collect();
    assert_eq!(codes, ["cells-unsupported"]);
}

#[test]
fn an_input_where_its_value_is_read_is_the_one_error() {
    for (src, want) in [
        (
            r#"<p><tally><group><mathInput/></group></tally><math><select><option><textInput/></option></select></math></p>"#,
            vec!["<mathInput> in <tally>", "<textInput> in <math>"],
        ),
        (
            r#"<p><matrixInput><mathInput/></matrixInput><collect componentType="math"><slider/></collect></p>"#,
            vec!["<mathInput> in <matrixInput>", "<slider> in <collect>"],
        ),
        (
            r#"<math name="m">1</math><p><math extend="$m"><mathInput/></math><math><orbitalDiagramInput/></math></p>"#,
            vec!["<mathInput> in <math>", "<orbitalDiagramInput> in <math>"],
        ),
        // Shown where it is written.
        (
            r#"<p><group><mathInput/></group></p><setup><mathInput/></setup>"#,
            vec![],
        ),
    ] {
        let got = quoted(src);
        let got: Vec<&str> = got.iter().map(|(q, _)| q.as_str()).collect();
        assert_eq!(got, want, "{src}");
    }
}

#[test]
fn an_extend_with_an_input_and_more_suggests_the_value_without_it() {
    let found = errors(r#"<math name="m">1</math><p><math extend="$m"><slider/> + 1</math></p>"#);
    let codes: Vec<_> = found.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0100", "doenet-e0057"]);
    assert!(
        found[1].message.contains("`<math>$m + 1</math>`"),
        "{}",
        found[1].message
    );
}
