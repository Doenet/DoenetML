//! A `credit` that is a reference whose value nothing can change and that
//! is no credit is a warning at it, at load (DIAGNOSTICS-2.2, #5410).

use cells_core::testing::test_utils::load;

/// The codes of the diagnostics of an answer with `credit` on its award,
/// and on a choice, beside `setup`.
fn codes(setup: &str, credit: &str) -> [Vec<&'static str>; 2] {
    let of = |answer: String| {
        let doc = load(&format!("<setup>{setup}</setup>{answer}")).unwrap();
        let found = doc.diagnostics().iter();
        found
            .map(|d| d.code)
            .filter(|c| ["doenet-e0111", "doenet-w0271"].contains(c))
            .collect()
    };
    [
        of(format!(
            r#"<answer><award credit="{credit}"><when>true</when></award></answer>"#
        )),
        of(format!(
            r#"<answer><choiceInput><choice credit="{credit}">x</choice></choiceInput></answer>"#
        )),
    ]
}

#[test]
fn one_that_is_no_credit_is_a_warning() {
    for (setup, code) in [
        (r#"<number name="n" fixed>2</number>"#, "doenet-e0111"),
        (r#"<number name="n">-1</number>"#, "doenet-e0111"),
        (r#"<math name="n">3-1</math>"#, "doenet-e0111"),
        (r#"<text name="n">2</text>"#, "doenet-e0111"),
        (r#"<math name="n" fixed>y</math>"#, "doenet-w0271"),
        (r#"<math name="n">()</math>"#, "doenet-w0271"),
        (r#"<text name="n">hi</text>"#, "doenet-w0271"),
    ] {
        assert_eq!(codes(setup, "$n"), [[code], [code]], "{setup}");
    }
}

#[test]
fn one_that_is_a_credit_or_that_can_change_is_none() {
    for setup in [
        r#"<number name="n" fixed>0.5</number>"#,
        r#"<math name="n">1/2</math>"#,
        r#"<text name="n">sin(1)</text>"#,
        r#"<number name="n">2</number></setup><updateValue target="$n" newValue="1"/><setup>"#,
        r#"</setup><mathInput name="n" prefill="3"/><setup>"#,
    ] {
        let none: [Vec<&str>; 2] = Default::default();
        assert_eq!(codes(setup, "$n"), none, "{setup}");
    }
}
