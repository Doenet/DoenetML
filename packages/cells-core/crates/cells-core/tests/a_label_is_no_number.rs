//! A label's text is a text's where a text is read and nowhere else: in a
//! `<number>`, a `<math>` or an `<integer>` a label is a blank, with an error
//! at it, by reference or written there alone (REFERENCES-2.2, VALUES-1.4,
//! #4976); so too in an operator, a function's argument and an attribute that
//! takes a number.

mod common;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// What `q` shows, and the errors.
fn shown(content: &str) -> (String, usize) {
    let doc = load(&format!(
        r#"<label name="k">3</label><setup><group name="g"><label>4</label></group></setup>
           <graph><point name="P">(1,2)<label>5</label></point></graph><math name="m">x</math>
           <p name="q">{content}</p>"#
    ))
    .unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .inspect(|d| assert_eq!(d.code, "doenet-w0203", "{}", d.message))
        .count();
    (common::text(&doc, "q"), errors)
}

#[test]
fn a_label_in_a_number_or_a_math_is_a_blank_with_an_error() {
    for tag in ["number", "integer", "math"] {
        for content in ["$k", "<label>3</label>", "$g"] {
            let written = format!("<{tag}>{content}</{tag}>");
            assert_eq!(shown(&written), ("＿".into(), 1), "{written}");
        }
    }
    assert_eq!(shown("<math>1+$k</math>"), ("1 + ＿".into(), 1));
    assert_eq!(shown("<number>1+$k</number>"), ("＿".into(), 1));
}

#[test]
fn an_operator_and_a_function_read_no_label() {
    for (content, want) in [
        ("<abs>$k</abs>", "|＿|"),
        ("<round>$k</round>", "＿"),
        ("$$f($k)", "＿²"),
        ("<point>($k,1)</point>", "(＿, 1)"),
        // A boolean alone, as among others.
        ("<floor>$b</floor>", "floor(＿)"),
    ] {
        let written = format!(
            r#"{content}<setup><function name="f">x^2</function><boolean name="b">true</boolean></setup>"#
        );
        assert_eq!(shown(&written), (want.into(), 1), "{content}");
    }
}

#[test]
fn a_label_among_a_list_of_numbers_is_a_blank_entry() {
    for (content, want) in [
        (r#"<point xs="$k 1"/>"#, "(＿, 1)"),
        (r#"<vector xs="$k 1"/>"#, "(＿, 1)"),
        (r#"<tally categories="$k 1">1 3</tally>"#, "0, 1"),
        (r#"<isBetween limits="$k 5">4</isBetween>"#, "false"),
        (r#"<indexOf target="$k">1 3</indexOf>"#, "0"),
        (
            r#"<substitute match="x" replacement="$k">x+1</substitute>"#,
            "＿ + 1",
        ),
        // One left out leaves nothing out.
        (r#"<sequence to="3" exclude="$k"/>"#, "1, 2, 3"),
    ] {
        assert_eq!(shown(content), (want.into(), 1), "{content}");
    }
    // Counted or looked for as text, it is its text.
    for (content, want) in [
        (
            r#"<tally type="text" categories="$k 1">1 3</tally>"#,
            "1, 1",
        ),
        (r#"<indexOf type="text" target="$k">1 3</indexOf>"#, "2"),
    ] {
        assert_eq!(shown(content), (want.into(), 0), "{content}");
    }
}

/// Nothing is drawn, and the error at the reference is the only one.
#[test]
fn a_selection_whose_parameter_is_a_label_or_a_boolean_says_so_once() {
    for attrs in [
        r#"to="$k""#,
        r#"from="$k" to="5""#,
        r#"length="$k""#,
        r#"step="$k" to="5""#,
        r#"to="5" exclude="$k""#,
        r#"to="$b""#,
    ] {
        let written = format!(
            r#"<selectFromSequence {attrs}/><setup><boolean name="b">true</boolean></setup>"#
        );
        assert_eq!(shown(&written), (String::new(), 1), "{written}");
    }
}

/// The attribute written is the one named, not the one worked out from it.
#[test]
fn a_length_the_load_cannot_analyse_is_named() {
    let doc =
        load(r#"<setup><math name="m">x</math></setup><p><selectFromSequence length="$m"/></p>"#)
            .unwrap();
    let [d] = doc.diagnostics() else {
        panic!("{:?}", doc.diagnostics())
    };
    assert_eq!(
        (d.code, d.attribute.as_deref()),
        ("doenet-e0074", Some("length"))
    );
    let says = "`length` of `<selectFromSequence>` reads `$m`";
    assert!(d.message.starts_with(says), "{}", d.message);
}

#[test]
fn an_attribute_given_a_label_is_as_if_not_written() {
    for (content, want) in [
        (r#"<sequence to="$k"/>"#, "1, 2, 3, 4, 5, 6, 7, 8, 9, 10"),
        (r#"<sequence from="$k" to="2"/>"#, "1, 2"),
        (r#"<number displayDigits="$k">1.23456</number>"#, "1.23"),
        (r#"<round numDecimals="$k">1.2345</round>"#, "1"),
        (r#"<point x="$k" y="1"/>"#, "(0, 1)"),
    ] {
        assert_eq!(shown(content), (want.into(), 1), "{content}");
    }
    // A label's property is a text, which these read.
    assert_eq!(
        shown(r#"<sequence to="$k.value"/> <sum>$P.label 1</sum>"#),
        ("1, 2, 3 6".into(), 0)
    );
}

#[test]
fn a_label_as_text_a_property_or_a_label_is_none() {
    assert_eq!(
        shown("<text>$k</text> <text><label>3</label></text>"),
        ("3 3".into(), 0)
    );
    // A property is a text, which a number reads.
    assert_eq!(
        shown("<number>$P.label</number> <math>$k.value</math>"),
        ("5 3".into(), 0)
    );
    // Beside other content, it labels the value.
    assert_eq!(shown("<number><label>N</label>4</number>"), ("4".into(), 0));
}

/// A point is no number either, by its name or by a property of one
/// (NAMES-1.7, VALUES-1.4, #3311).
#[test]
fn a_point_in_a_number_is_a_blank_with_an_error() {
    for tag in ["number", "integer"] {
        for point in ["$P", "$P.coords"] {
            let written = format!("<{tag}>{point}</{tag}>");
            assert_eq!(shown(&written), ("＿".into(), 1), "{written}");
        }
    }
    assert_eq!(shown("<number>$P.x</number>"), ("1".into(), 0));
}

/// A boolean gives a point no coordinates: the error is at the reference.
#[test]
fn a_boolean_for_coordinates_is_an_error_at_it() {
    let doc = load(
        r#"<setup><boolean name="b">true</boolean></setup><graph><point name="Q" coords="$b"/></graph><p name="q">end</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| (d.code, d.message.starts_with("`$b`")))
        .collect();
    assert_eq!(errors, [("doenet-w0203", true)], "{:?}", doc.diagnostics());
    assert_eq!(common::text(&doc, "q"), "end");
}

/// The label a conditional's case shows compares as its text (#4513).
#[test]
fn a_label_a_case_shows_compares_as_a_text() {
    let cc = r#"<setup><conditionalContent name="cc"><case condition="true"><label>true</label></case></conditionalContent></setup>"#;
    assert_eq!(
        shown(&format!("<boolean>$cc = true</boolean>{cc}")),
        ("true".into(), 0)
    );
    assert_eq!(
        shown(&format!("<boolean>$cc</boolean>{cc}")),
        ("false".into(), 1)
    );
}

/// As a list of numbers is the error (LISTS-2.8): it shows nothing.
#[test]
fn a_label_among_the_items_of_an_operator_or_a_row_is_an_error_at_it() {
    for content in [
        "<sum>$k 1</sum>",
        "<sum>$g 1</sum>",
        "<mean>$k 1</mean>",
        "<max>$k 1</max>",
        "<matrix><row>$k 1</row></matrix>",
        "<matrix><column>$k 1</column></matrix>",
    ] {
        let doc = load(&format!(
            r#"<label name="k">3</label><setup><group name="g"><label>4</label></group></setup><p name="q">{content}</p>"#
        ))
        .unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| d.code.to_string())
            .collect();
        assert_eq!(errors, ["doenet-e0076"], "{content}");
        assert_eq!(common::text(&doc, "q"), "", "{content}");
    }
}
