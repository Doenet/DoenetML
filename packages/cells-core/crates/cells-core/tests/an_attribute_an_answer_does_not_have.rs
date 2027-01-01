//! An attribute an answer or an award doesn't have is an error at it, and
//! the answer grades without it (DIAGNOSTICS-2.1). `functionSymbols` and
//! `format` were read for what the response is compared with and not for the
//! response, so the right one earned nothing, with no error; the older names
//! `nSignErrorsMatched` and `nPeriodicSetMatchesRequired` lost the answer.

use cells_core::testing::test_utils::load;

#[test]
fn it_grades_without_it() {
    for (answer, typed) in [
        (
            r#"<answer name="a" functionSymbols="h">h(x)</answer>"#,
            "h(x)",
        ),
        (
            r#"<answer name="a"><award functionSymbols="h">h(x)</award></answer>"#,
            "h(x)",
        ),
        (r#"<answer name="a" format="latex">x+1</answer>"#, "x+1"),
        (
            r#"<answer name="a" nSignErrorsMatched="2">x+1</answer>"#,
            "x+1",
        ),
        (
            r#"<answer name="a"><award nPeriodicSetMatchesRequired="2">x+1</award></answer>"#,
            "x+1",
        ),
    ] {
        let mut doc = load(answer).unwrap();
        let codes: Vec<_> = (doc.diagnostics().iter())
            .map(|d| d.code.to_string())
            .collect();
        assert!(
            codes.iter().any(|c| c == "doenet-e0004"),
            "{answer}: {codes:?}"
        );
        let a = doc.resolve_path("a").unwrap();
        let input = doc.answer_inputs(a)[0];
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        let value = doc.parse_math_for(input, typed).unwrap();
        doc.request(&[cells_core::Request { cell, value }]);
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(1.0), "{answer}");
    }
}
