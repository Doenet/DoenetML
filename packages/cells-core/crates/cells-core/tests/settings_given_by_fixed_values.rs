//! Settings the core reads as their text, given by a reference: one to what
//! never changes is what that holds (ATTRIBUTES-1.2), and any other is an
//! error at the attribute, the component made without it (DIAGNOSTICS-2.8).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// The codes of the errors of `source`, and the text of its `<p name="p">`.
fn errors_and_text(source: &str) -> (Vec<String>, String) {
    let doc = load(source).unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| format!("{:?}", d.kind) == "Error")
        .map(|d| d.code.to_string())
        .collect();
    (errors, text(&doc, "p"))
}

/// Each was an error, and most took the component away.
#[test]
fn a_reference_to_what_never_changes_gives_the_setting() {
    for (held, attr, tag, content, shows) in [
        (
            "<boolean name=\"v\">true</boolean>",
            "createVectors",
            "mean",
            "1 2",
            "true",
        ),
        (
            "<boolean name=\"v\">2 > 1</boolean>",
            "forceNumeric",
            "sum",
            "1 2",
            "true",
        ),
        (
            "<text name=\"v\">display</text>",
            "renderMode",
            "sum",
            "1 2",
            "display",
        ),
        (
            "<number name=\"v\">1+1</number>",
            "displayDigitsForCreditAchieved",
            "section",
            "<p/>",
            "2",
        ),
    ] {
        let (errors, shown) = errors_and_text(&format!(
            "<setup>{held}</setup><{tag} name=\"x\" {attr}=\"$v\">{content}</{tag}>
            <p name=\"p\">$x.{attr}</p>"
        ));
        assert_eq!((errors, shown.as_str()), (vec![], shows), "{attr}");
    }
}

/// A `<matrix>` was refused for its rows, and a slider for its width.
#[test]
fn a_setting_a_planner_reads_itself_is_given_too() {
    for source in [
        "<matrix numRows=\"$n\" numColumns=\"$n\">1 2 3 4</matrix>",
        "<slider width=\"$n\"/>",
        "<answer name=\"a\" disableAfterCorrect=\"$b\" handGraded=\"$b\" type=\"text\"/>",
        "<spreadsheet height=\"$n\"/>",
    ] {
        let (errors, _) = errors_and_text(&format!(
            "<boolean name=\"b\">true</boolean><number name=\"n\">2</number>{source}<p name=\"p\"/>"
        ));
        assert_eq!(errors, Vec::<String>::new(), "{source}");
    }
}

/// What a reader or an action can change is no fixed value, by whatever
/// path; nor is one of several of the name, or one a select may not show.
#[test]
fn a_reference_to_what_can_change_is_an_error_at_the_setting_alone() {
    for held in [
        "<booleanInput name=\"b\" prefill=\"true\"/>",
        "<boolean name=\"b\">true</boolean><updateValue target=\"$b\" newValue=\"false\" type=\"boolean\"/>",
        "<boolean name=\"b\">true</boolean><booleanInput bindValueTo=\"$b\"/>",
        "<boolean name=\"b\">true</boolean><boolean name=\"c\" extend=\"$b\"/><booleanInput bindValueTo=\"$c\"/>",
        "<section name=\"s\"><boolean name=\"b\">true</boolean></section>
            <section name=\"t\" extend=\"$s\"/><booleanInput bindValueTo=\"$t.b\"/>",
        "<select><option><boolean name=\"b\">true</boolean></option></select>",
    ] {
        let (errors, shown) = errors_and_text(&format!(
            "{held}<p name=\"p\"><mean createVectors=\"$b\">1 2</mean></p>"
        ));
        assert_eq!(
            (errors, shown.as_str()),
            (vec!["doenet-e0090".to_string()], "1.5"),
            "{held}"
        );
    }
}

/// A value of another kind is none of the setting's (VALUES-1.4), and a type
/// is written literally whatever the reference names (TYPES-2.5).
#[test]
fn a_value_of_another_kind_and_a_type_are_still_errors() {
    for (source, code) in [
        (
            "<text name=\"v\">true</text><p name=\"p\"><mean createVectors=\"$v\">1 2</mean></p>",
            "doenet-w0203",
        ),
        (
            "<text name=\"v\">number</text><p name=\"p\"><mean>1 2</mean><select type=\"$v\">1</select></p>",
            "doenet-e0090",
        ),
    ] {
        let (errors, shown) = errors_and_text(source);
        assert_eq!(errors, [code], "{source}");
        assert!(shown.starts_with("1.5"), "{source}: {shown}");
    }
}
