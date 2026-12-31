//! A `<conditionalContent>` in a math, a number, an answer or an award is
//! the case shown, whatever a case holds: an expression with an evaluation,
//! elements among its text, or another conditional (CHOICES-1.8, #5626).

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{CompIdx, Document};

const DEFS: &str = r#"<number name="n">5</number><function name="f">x^2</function>"#;

fn no_diagnostic(doc: &Document) {
    let said: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert!(said.is_empty(), "{said:?}");
}

/// What `body` shows, with no diagnostic.
fn shows(body: &str) -> String {
    let doc = load(&format!(r#"{DEFS}<p name="p">{body}</p>"#)).unwrap();
    no_diagnostic(&doc);
    common::text(&doc, "p")
}

const NESTED: &str = r#"<conditionalContent><case condition="$n > 1"><conditionalContent><case condition="$n = 5">20</case><else>10</else></conditionalContent></case><else>30</else></conditionalContent>"#;
const EVALUATED: &str = r#"<conditionalContent><case condition="$n = 3">0</case><else>$$f($n) - 1</else></conditionalContent>"#;

#[test]
fn in_a_math_and_a_number() {
    assert_eq!(shows(&format!("<math>{EVALUATED}</math>")), "25 - 1");
    assert_eq!(
        shows(&format!("<math>1 + {EVALUATED}</math>")),
        "1 + 25 - 1"
    );
    assert_eq!(shows(&format!("<number>{EVALUATED}</number>")), "24");
    assert_eq!(shows(&format!("<math>{NESTED}</math>")), "20");
    assert_eq!(shows(&format!("<math>2 + {NESTED}</math>")), "2 + 20");
    assert_eq!(shows(&format!("<number>{NESTED}</number>")), "20");
    // With no else, a blank while no case is shown, not what one holds back.
    for (n, shown) in [("5", "25 - 1"), ("3", "＿")] {
        let body = format!(
            r#"<math><conditionalContent condition="$n = {n}">$$f($n) - 1</conditionalContent></math>"#
        );
        assert_eq!(shows(&body), shown);
    }
    // Elements among a case's text, and a name one gives.
    assert_eq!(
        shows(
            r#"<math><conditionalContent><case condition="$n = 3">0</case><else><math name="z">7</math> + $z x</else></conditionalContent></math>"#
        ),
        "7 + 7 x"
    );
    assert_eq!(
        shows(
            r#"<math><conditionalContent><case condition="$n = 3">0</case><else><group>2 $$f(3)</group></else></conditionalContent></math>"#
        ),
        "2 * 9"
    );
}

/// The credit of each of `typed`, submitted to answer `a` of `doc`.
fn credits(doc: &mut Document, typed: &[&str]) -> Vec<String> {
    let a = doc.resolve_path("a").unwrap();
    let input = (0..doc.n_components() as u32)
        .map(CompIdx::new)
        .find(|&c| doc.parent(c) == Some(a) && doc.component_type(c).tag() == "mathInput")
        .expect("the answer's input");
    (typed.iter())
        .map(|latex| {
            let h = doc.parse_math_latex_for(input, latex).unwrap();
            doc.act(input, "updateImmediateValue", &[h]);
            doc.act(input, "updateValue", &[]);
            doc.act(a, "submitAnswer", &[]);
            common::text(doc, "c")
        })
        .collect()
}

#[test]
fn an_answer_takes_the_case_shown() {
    const PLAIN: &str = r#"<conditionalContent><case condition="$n = 3">0</case><else>24</else></conditionalContent>"#;
    for (choice, right, wrong) in [
        (PLAIN, "24", "0"),
        (EVALUATED, "24", "0"),
        (NESTED, "20", "30"),
    ] {
        for answer in [
            format!(r#"<answer name="a">{choice}</answer>"#),
            format!(r#"<answer name="a"><math>{choice}</math></answer>"#),
            format!(r#"<answer name="a"><award>{choice}</award></answer>"#),
            format!(r#"<answer name="a"><award><math>{choice}</math></award></answer>"#),
            format!(r#"<math name="k">{choice}</math><answer name="a">$k</answer>"#),
        ] {
            let mut doc = load(&format!(
                r#"{DEFS}{answer}<p name="c">$a.creditAchieved</p>"#
            ))
            .unwrap();
            no_diagnostic(&doc);
            assert_eq!(credits(&mut doc, &[wrong, right]), ["0", "1"], "{answer}");
        }
    }
}

#[test]
fn a_case_holding_no_value_is_an_error_at_what_it_holds() {
    // A blank, the number still shown (REFERENCES-1.8).
    let doc = load(
        r#"<boolean name="b" hide>true</boolean><p name="p"><number><conditionalContent><case condition="$b"><line through="(0,0) (1,3)"/></case></conditionalContent></number></p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0203"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "＿");
}
