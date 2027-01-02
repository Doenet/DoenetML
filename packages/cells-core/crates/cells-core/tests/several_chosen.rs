//! A bare reference to a choice input that selects several is the list of
//! the values chosen (choiceInput.select-multiple, REFERENCES-1.3, #3691),
//! as `$ci.selectedValues` is, in a paragraph, a text, a list and an
//! operator over one.

mod common;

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

/// A text input holds the texts chosen (#3695, below); a boolean input
/// bound to it holds one value, so it is refused.
#[test]
fn a_boolean_input_bound_to_it_is_an_error() {
    let doc = load(&format!(
        r#"{CI}<booleanInput name="bi" bindValueTo="$ci"/>"#
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| format!("{d:?}").contains("Error")),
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

// An extend is the input again (REFERENCES-1.3), its source's choice of one
// or several with it: of the extend of an extend, and in a copied section.
#[test]
fn an_extend_of_it_is_that_list_too() {
    let src = format!(
        r#"<section name="s">{CI}<choiceInput extend="$ci" name="e"/><choiceInput extend="$e" name="f"/></section><section copy="$s" name="r"/><p name="p">$e|$f|$r.f</p>"#
    );
    let mut doc = load(&src).unwrap();
    for (name, want) in [
        ("f", "cat, monkey|cat, monkey|＿"),
        ("r.f", "cat, monkey|cat, monkey|cat, monkey"),
    ] {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "updateSelectedIndices", &[1.0, 3.0]);
        assert_eq!(common::text(&doc, "p"), want, "{name}");
    }
}

// A text written to it, by a text input bound to it or an action, chooses
// the choices its items name, letter case and spaces ignored, as shown; an
// item naming none is passed over, and a text naming none is refused
// (choiceInput.write, #3695).
#[test]
fn a_text_written_to_it_chooses_what_its_items_name() {
    let shuffled = CI.replace("selectMultiple", "selectMultiple shuffleOrder");
    let live = r#"<booleanInput name="b"/><choiceInput name="ci" selectMultiple><choice>cat</choice><conditionalContent condition="$b"><choice>rat</choice></conditionalContent><choice>dog</choice><choice>monkey</choice></choiceInput>"#;
    for ci in [CI, shuffled.as_str(), live] {
        let src = format!(
            r#"{ci}<textInput name="t" bindValueTo="$ci"/><textInput name="u">$ci.selectedValues</textInput><p name="p">$ci|$t|$u</p><p name="q">$ci.choiceTexts</p>"#
        );
        let mut doc = load(&src).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code.starts_with("cells-"))
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
        let order = common::text(&doc, "q");
        for (input, typed, chosen) in [
            ("t", "MONKEY , cat", &["cat", "monkey"][..]),
            ("t", "dog", &["dog"]),
            ("t", "cow", &["dog"]),
            ("t", "", &["dog"]),
            ("u", "cow, cat, dog, cat", &["cat", "dog"]),
        ] {
            let text = doc.typed_text(typed);
            let r = common::req(&doc, input, "value", text);
            doc.request(&[r]);
            let want = (order.split(", "))
                .filter(|t| chosen.contains(t))
                .collect::<Vec<_>>()
                .join(", ");
            let shown = common::text(&doc, "p");
            assert_eq!(shown, format!("{want}|{want}|{want}"), "{typed:?} in {ci}");
        }
    }
}

#[test]
fn an_action_chooses_what_its_items_name() {
    let src = format!(
        r#"{CI}<updateValue name="u" target="$ci" newValue="monkey, cat"/><updateValue name="v" target="$ci.selectedValues" newValue="dog, cow"/><p name="p">$ci</p>"#
    );
    let mut doc = load(&src).unwrap();
    for (button, want) in [("u", "cat, monkey"), ("v", "dog")] {
        let id = doc.resolve_path(button).unwrap();
        doc.act(id, "updateValue", &[]);
        assert_eq!(common::text(&doc, "p"), want, "{button}");
    }
    // One whose every item names none never acts: an error at load.
    for target in ["$ci", "$ci.selectedValues"] {
        let src = format!(r#"{CI}<updateValue target="{target}" newValue="cow, hen"/>"#);
        let doc = load(&src).unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.code == "cells-action-never-acts"),
            "{target}: {:?}",
            doc.diagnostics()
        );
    }
}

// Bound to its places, a math input of a list is empty with none chosen,
// as one bound to its values is, and still chooses (#3695).
#[test]
fn a_list_math_input_of_its_places_is_empty_with_none_chosen() {
    let src = format!(
        r#"{CI}<mathInput list name="m">$ci.selectedIndices</mathInput><p name="p">$m|$ci</p>"#
    );
    let mut doc = load(&src).unwrap();
    assert_eq!(common::text(&doc, "p"), "|＿");
    let m = doc.resolve_path("m").unwrap();
    let h = doc.parse_math_for(m, "2").unwrap();
    let r = common::req(&doc, "m", "expr", h);
    doc.request(&[r]);
    assert_eq!(common::text(&doc, "p"), "2|dog");
}

/// A choice input bound to the choices of another shows and chooses them,
/// either selecting one or several, and a shuffled one writes them in the
/// order it shows them (choiceInput.bind, INTERACTION-1.6, #2995).
#[test]
fn a_choice_input_bound_to_it_chooses_what_it_does() {
    const C: &str =
        "<label>pet</label><choice>cat</choice><choice>dog</choice><choice>monkey</choice>";
    for (from, to, bound) in [
        (" selectMultiple", " selectMultiple", "$a.values"),
        (" selectMultiple", " selectMultiple shuffleOrder", "$a"),
        (" selectMultiple", "", "$a.values"),
        ("", " selectMultiple", "$a.values"),
        ("", "", "$a.values"),
    ] {
        let source = format!(
            r#"<choiceInput name="a"{from}>{C}</choiceInput><choiceInput name="b"{to} bindValueTo="{bound}">{C}</choiceInput><p name="p">$a / $b / $a.valueChanged $b.valueChanged</p>"#
        );
        let mut doc = load(&source).unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{source}: {:?}",
            doc.diagnostics()
        );
        let [a, b, p] = ["a", "b", "p"].map(|n| doc.resolve_path(n).unwrap());
        doc.act(a, "updateSelectedIndices", &[2.0]);
        assert_eq!(doc.rendered_text(p), "dog / dog / true false", "{source}");
        if to.contains("shuffleOrder") {
            doc.act(b, "updateSelectedIndices", &[1.0, 2.0, 3.0]);
            let p = doc.rendered_text(p);
            assert!(p.starts_with("cat, dog, monkey / "), "{source}: {p}");
        } else {
            doc.act(b, "updateSelectedIndices", &[3.0]);
            assert_eq!(
                doc.rendered_text(p),
                "monkey / monkey / true true",
                "{source}"
            );
        }
    }
}
