//! A `<conditionalContent>` as an answer's or an award's content is the
//! content of the case shown (CHOICES-1.8, #5218).

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{CompIdx, Document};

const CASES: &str =
    r#"<conditionalContent><case condition="$b">2x</case><else>7</else></conditionalContent>"#;

/// The credit after `b` is set to `b` and `latex` is submitted, for each
/// step.
fn credits(doc: &mut Document, input: CompIdx, steps: &[(f64, &str)]) -> Vec<String> {
    let a = doc.resolve_path("a").unwrap();
    steps
        .iter()
        .map(|&(b, latex)| {
            common::set(doc, "b", "value", b);
            let h = doc.parse_math_latex_for(input, latex).unwrap();
            doc.act(input, "updateImmediateValue", &[h]);
            doc.act(input, "updateValue", &[]);
            doc.act(a, "submitAnswer", &[]);
            common::text(doc, "p")
        })
        .collect()
}

const STEPS: [(f64, &str); 3] = [(0.0, "7"), (1.0, "7"), (1.0, "2x")];

#[test]
fn an_awards_conditional_is_the_case_shown() {
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><answer name="a"><mathInput name="mi"/><award>{CASES}</award></answer><p name="p">$a.creditAchieved</p>"#
    ))
    .unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    assert_eq!(credits(&mut doc, mi, &STEPS), ["1", "0", "1"]);
}

#[test]
fn an_answers_conditional_is_the_case_shown() {
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><answer name="a">{CASES}</answer><p name="p">$a.creditAchieved</p>"#
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    let a = doc.resolve_path("a").unwrap();
    let mi = (0..doc.n_components() as u32)
        .map(CompIdx::new)
        .find(|&c| doc.parent(c) == Some(a) && doc.component_type(c).tag() == "mathInput")
        .expect("the answer's input");
    assert_eq!(credits(&mut doc, mi, &STEPS), ["1", "0", "1"]);
}
