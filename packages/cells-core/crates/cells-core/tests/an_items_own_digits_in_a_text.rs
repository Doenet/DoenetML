//! A text made of a repeat's item shows it as the item shows on the page: by
//! the display settings of what it is a value of (INHERITANCE-1.8, #3214).
//! And a container's setting may be a number the DoenetML writes.

use cells_core::testing::test_utils::load;

/// What repeat `r` of `source` shows.
fn shown(source: &str) -> String {
    let doc = load(source).unwrap();
    doc.rendered_text(doc.resolve_path("d").unwrap())
}

#[test]
fn an_item_over_values_shows_in_a_text_by_its_own_digits() {
    let over = |values: &str, f: &str| {
        shown(&format!(
            r#"<setup>{values}</setup><div name="d"><repeat for="{f}" valueName="v">$v <text>$v.</text>;</repeat></div>"#
        ))
    };
    let q = r#"<number name="q" displayDigits="2">1.2345</number>"#;
    assert_eq!(
        over(&format!(r#"{q}<number name="w">1.2345</number>"#), "$q $w"),
        "1.2 1.2.;, 1.23 1.23.;"
    );
    assert_eq!(over(q, "$q 1.2345"), "1.2 1.2.;, 1.23 1.23.;");
    // A list's, and where an item of it writes its own, that.
    assert_eq!(
        over(
            r#"<list name="l" displayDigits="2">1.2345 2.3456</list>"#,
            "$l"
        ),
        "1.2 1.2.;, 2.3 2.3.;"
    );
    assert_eq!(
        over(
            r#"<list name="l" displayDigits="2"><number>1.2345</number><number displayDigits="4">1.2345</number></list>"#,
            "$l"
        ),
        "1.2 1.2.;, 1.235 1.235.;"
    );
}

#[test]
fn an_item_of_a_counting_repeat_shows_by_digits_a_value_gives() {
    for k in [
        r#"<number name="k">2</number>"#,
        r#"<mathInput name="k" prefill="2"/>"#,
    ] {
        let source = format!(
            r#"<setup>{k}</setup><div name="d"><repeatForSequence from="1.2345" to="3" displayDigits="$k" valueName="v">$v <text>$v.</text>;</repeatForSequence></div>"#
        );
        assert_eq!(shown(&source), "1.2 1.2.;, 2.2 2.2.;", "{k}");
    }
}

#[test]
fn a_containers_digits_may_be_a_number_the_document_writes() {
    let source = |k: &str| {
        format!(
            r#"{k}<p name="d" displayDigits="$k"><number>1.2345</number> <text><number>1.2345</number></text></p>"#
        )
    };
    let refused = |source: &str| {
        (load(source).unwrap().diagnostics().iter())
            .any(|d| d.code == "cells-unsupported-attribute")
    };
    let fixed = source(r#"<number name="k">2</number>"#);
    assert_eq!(shown(&fixed), "1.2 1.2");
    assert!(!refused(&fixed));
    // One something changes is refused.
    assert!(refused(&source(
        r#"<number name="k">2</number><updateValue target="$k" newValue="3"/>"#
    )));
    assert!(refused(&source(r#"<mathInput name="k" prefill="2"/>"#)));
}
