//! A reference to a conditional whose cases hold words alone reads the case
//! shown: a text, or in a math, a number or a comparison with one, the math
//! it writes (CHOICES-1.8, #5628).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::set;

const TWENTY: &str = r#"<booleanInput name="b"/><conditionalContent name="g" hide><case condition="$b">20</case><else>30</else></conditionalContent>"#;

fn shows(doc: &Document) -> String {
    common::text(doc, "p")
}

fn quiet(doc: &Document) {
    let told: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert!(told.is_empty(), "{told:?}");
}

/// What `content`, in a paragraph beside the conditional, shows while `b`
/// is unchecked, and then checked.
fn both(content: &str, unchecked: &str, checked: &str) {
    let mut doc = load(&format!(r#"{TWENTY}<p name="p">{content}</p>"#)).unwrap();
    quiet(&doc);
    assert_eq!(shows(&doc), unchecked, "{content}");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(shows(&doc), checked, "{content}");
}

#[test]
fn a_math_a_number_and_a_text_read_the_case_shown() {
    both("<math>$g + 1</math>", "30 + 1", "20 + 1");
    both(
        "<number>$g</number> <number>$g + 1</number>",
        "30 31",
        "20 21",
    );
    both("<text>$g</text>", "30", "20");
}

#[test]
fn a_condition_compares_it_as_what_it_stands_beside() {
    both(
        r#"<math name="m" hide>20</math><boolean>$m = $g</boolean>"#,
        "false",
        "true",
    );
    both(
        r#"<text name="t" hide>20</text><boolean>$t = $g</boolean>"#,
        "false",
        "true",
    );
    both("<boolean>$g > 25</boolean>", "true", "false");
    both("<boolean>$g + 1 = 21</boolean>", "false", "true");
}

#[test]
fn words_are_compared_as_written() {
    let doc = load(
        r#"<conditionalContent name="g" condition="true">it's fine</conditionalContent>
        <p name="p"><boolean>$g = it's fine</boolean></p>"#,
    )
    .unwrap();
    quiet(&doc);
    assert_eq!(shows(&doc), "true");
}

#[test]
fn cases_that_write_true_and_false_are_a_boolean() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="g" hide><case condition="$b">true</case><else>false</else></conditionalContent>
        <p name="p"><boolean>$g</boolean><text hide="$g"> shown</text></p>"#,
    )
    .unwrap();
    quiet(&doc);
    assert_eq!(shows(&doc), "false shown");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(shows(&doc), "true");
}
