//! A bare reference to a choice input that selects several is the list of
//! the values chosen (choiceInput.select-multiple, REFERENCES-1.3, #3691),
//! as `$ci.selectedValues` is, in a paragraph, a text, a list and an
//! operator over one.

use cells_core::testing::test_utils::load;

const CI: &str = r#"<choiceInput name="ci" selectMultiple><choice>cat</choice><choice>dog</choice><choice>monkey</choice></choiceInput>"#;
const MATHS: &str = r#"<choiceInput name="ci" selectMultiple><choice><math>x</math></choice><choice><math>2y</math></choice><choice><math>z</math></choice></choiceInput>"#;

/// What `<p>{content}</p>` shows with none chosen, then the first and the
/// third, of the choice input `ci`; the diagnostics' messages on failure.
fn shows(ci: &str, content: &str) -> (String, String) {
    let mut doc = load(&format!(r#"{ci}<p name="p">{content}</p>"#)).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| !format!("{d:?}").contains("Error")),
        "{content}: {:?}",
        doc.diagnostics()
    );
    let p = doc.resolve_path("p").unwrap();
    let before = doc.rendered_text(p);
    let c = doc.resolve_path("ci").unwrap();
    doc.act(c, "updateSelectedIndices", &[1.0, 3.0]);
    (before, doc.rendered_text(p))
}

fn check(ci: &str, cases: &[(&str, &str, &str)]) {
    let mut wrong = Vec::new();
    for &(content, before, after) in cases {
        let got = std::panic::catch_unwind(|| shows(ci, content));
        match got {
            Ok(got) if got == (before.to_string(), after.to_string()) => {}
            got => wrong.push(format!("{content}: {got:?}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn bare_it_is_the_list_of_what_is_chosen() {
    check(
        CI,
        &[
            ("a $ci b", "a ＿ b", "a cat, monkey b"),
            ("a $ci.selectedValues b", "a  b", "a cat, monkey b"),
            // Spaces that meet in a text are one (VALUES-2.10).
            ("<text>a $ci b</text>", "a b", "a cat, monkey b"),
            ("<text>$ci</text>", "", "cat, monkey"),
            (
                "<text>a $ci.selectedValues b</text>",
                "a b",
                "a cat, monkey b",
            ),
            ("<text>$ci.selectedValues</text>", "", "cat, monkey"),
            ("<label>$ci</label>", "＿", "cat, monkey"),
            (r#"<list type="text">$ci</list>"#, "", "cat, monkey"),
            ("<list>$ci</list>", "", "cat, monkey"),
            ("<list>$ci.selectedValues</list>", "", "cat, monkey"),
            (r#"<list type="text">z $ci</list>"#, "z", "z, cat, monkey"),
            (r#"<list type="text">$ci z</list>"#, "z", "cat, monkey, z"),
            ("<count>$ci</count>", "0", "2"),
            ("<count>$ci.selectedValues</count>", "0", "2"),
            (r#"<sort type="text">$ci</sort>"#, "", "cat, monkey"),
            ("<sum>$ci.selectedIndices</sum>", "0", "4"),
            ("<sum>$ci.selectedIndices 10</sum>", "10", "14"),
            ("<math>($ci.selectedIndices)</math>", "＿", "(1, 3)"),
            ("<list>$ci.selectedIndices</list>", "", "1, 3"),
            ("$ci.selectedValue", "＿", "cat"),
        ],
    );
}

#[test]
fn of_math_choices_it_lists_their_maths() {
    check(
        MATHS,
        &[
            ("a $ci b", "a ＿ b", "a x, z b"),
            ("<text>$ci</text>", "", "x, z"),
            ("<list>$ci</list>", "", "x, z"),
            ("<math>$ci</math>", "＿", "x, z"),
            ("<sum>$ci</sum>", "0", "x + z"),
            ("<sum>$ci y</sum>", "y", "x + z + y"),
            (r#"<list type="math">$ci</list>"#, "", "x, z"),
            ("<count>$ci</count>", "0", "2"),
        ],
    );
}

/// What read the first choice alone and cannot take the list yet is refused, not wrong.
#[test]
fn what_cannot_take_the_list_is_an_error() {
    for content in [
        "<math>$ci</math>",
        r#"<repeat for="$ci" valueName="v">$v</repeat>"#,
    ] {
        let doc = load(&format!(r#"{CI}<p name="p">{content}</p>"#)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code.starts_with("cells-")),
            "{content}: {:?}",
            doc.diagnostics()
        );
    }
}

/// The mean and the greatest of the numbers of the choices chosen, a blank
/// where none is.
#[test]
fn an_operator_takes_the_numbers_of_the_choices_chosen() {
    check(
        CI,
        &[
            ("<mean>$ci.selectedIndices</mean>", "＿", "2"),
            ("<max>$ci.selectedIndices</max>", "＿", "3"),
            ("<variance>$ci.selectedIndices</variance>", "＿", "2"),
        ],
    );
}

/// An input bound to it holds one value, so it is refused (its first
/// choice alone was wrong).
#[test]
fn an_input_bound_to_it_is_an_error() {
    let doc = load(&format!(r#"{CI}<textInput name="ti" bindValueTo="$ci"/>"#)).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
}

/// A list, not one value, in a math outside brackets: a blank, with an
/// error at the reference, whatever its count (LISTS-1.7, #3311).
#[test]
fn bare_in_a_math_it_is_a_blank_with_an_error() {
    let mut doc = load(&format!(
        r#"{CI}<p name="p"><math>$ci.selectedIndices</math></p>"#
    ))
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    assert_eq!(errors, ["doenet-w0203"], "{:?}", doc.diagnostics());
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "＿");
    let c = doc.resolve_path("ci").unwrap();
    doc.act(c, "updateSelectedIndices", &[1.0, 3.0]);
    assert_eq!(doc.rendered_text(p), "＿");
}
