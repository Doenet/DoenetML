//! A repeat whose iterations each show a conditional, read as a list of
//! values by an operator (`<sum>`, `<max>`), as written inside it or by
//! reference (#3822): each iteration's value is the case it shows, and
//! follows it. One whose cases are not each one value (cases of different
//! types, or text with no else or read by a reference) is refused with what
//! to write.

use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;

fn p(doc: &cells_core::Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// `reader` around a repeat over 1, 2, 3 whose iterations show `cases`,
/// as `p`'s text before and after `b` is checked.
fn shown(cases: &str, reader: &str) -> (String, String) {
    let repeat =
        format!(r#"<repeatForSequence from="1" to="3" valueName="i">{cases}</repeatForSequence>"#);
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/>{}"#,
        reader.replace("REPEAT", &repeat)
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported" && d.code != "cells-no-default-prop"),
        "{:?}",
        doc.diagnostics()
    );
    let before = p(&doc);
    request_prop(&mut doc, "b.value", 1.0);
    (before, p(&doc))
}

const TEXT: &str =
    r#"<conditionalContent><case condition="$b">$i</case><else>0</else></conditionalContent>"#;
const NUMBERS: &str = r#"<conditionalContent><case condition="$b"><number>$i</number></case><else><number>0</number></else></conditionalContent>"#;

#[test]
fn a_sum_of_a_repeat_of_conditionals_follows_each_case_shown() {
    for cases in [TEXT, NUMBERS] {
        assert_eq!(
            shown(cases, r#"<p name="p"><sum>REPEAT</sum></p>"#),
            ("0".into(), "6".into())
        );
    }
}

#[test]
fn a_repeat_of_conditionals_named_is_read_as_its_cases_show() {
    let reader = r#"<repeatForSequence name="r" from="1" to="3" valueName="i">CASES</repeatForSequence><p name="p"><sum>$r</sum> <max>$r</max></p>"#;
    {
        let cases = NUMBERS;
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/>{}"#,
            reader.replace("CASES", cases)
        ))
        .unwrap();
        assert_eq!(p(&doc), "0 0");
        request_prop(&mut doc, "b.value", 1.0);
        assert_eq!(p(&doc), "6 3");
    }
    // Text, as a math reads it only where a math reads it.
    let doc = load(&format!(
        r#"<booleanInput name="b"/>{}"#,
        reader.replace("CASES", TEXT)
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported" && d.message.contains("write each case's value")),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn a_condition_reading_the_iteration_is_its_own() {
    let cases = r#"<conditionalContent><case condition="$b and $i > 1">$i</case><else>0</else></conditionalContent>"#;
    assert_eq!(
        shown(cases, r#"<p name="p"><sum>REPEAT</sum></p>"#),
        ("0".into(), "5".into())
    );
}

#[test]
fn each_conditional_in_a_number_is_summed_as_its_case_shows() {
    assert_eq!(
        shown(
            &format!("<number>{TEXT}</number>"),
            r#"<p name="p"><sum>REPEAT</sum></p>"#
        ),
        ("0".into(), "6".into())
    );
}

#[test]
fn a_repeat_of_conditionals_that_may_show_none_is_refused_with_what_to_write() {
    for cases in [
        r#"<conditionalContent><case condition="$b">$i</case></conditionalContent>"#,
        r#"<conditionalContent><case condition="$b"><math>$i</math></case><else><number>0</number></else></conditionalContent>"#,
    ] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><p name="p"><sum><repeatForSequence from="1" to="3" valueName="i">{cases}</repeatForSequence></sum></p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"
                    && d.message.contains("write each case's value")),
            "{:?}",
            doc.diagnostics()
        );
    }
}
