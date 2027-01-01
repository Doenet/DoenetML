//! What a copy of an answer holds is added to what its source holds
//! (COPIES-1.10), also where either writes what it compares with no award
//! around it (`<answer>2</answer>`): that is an award of its own beside the
//! other's. The source's was left out, and its right answer earned nothing.

use cells_core::testing::test_utils::load;

mod common;
use common::v;

fn earns(source: &str, credits: &[(&str, f64)]) {
    for &(typed, credit) in credits {
        let mut doc = load(source).unwrap();
        let a = doc.resolve_path("a").unwrap();
        let input = doc.answer_inputs(a)[0];
        if let Some(expr) = doc.prop_cells(input, "expr").map(|c| c[0]) {
            let value = doc.parse_math_for(input, typed).unwrap();
            doc.request(&[cells_core::Request { cell: expr, value }]);
        } else {
            let id = doc.typed_text(typed);
            doc.act(input, "updateImmediateValue", &[id]);
            doc.act(input, "updateValue", &[]);
        }
        doc.submit(a);
        assert_eq!(
            v(&doc, "a", "creditAchieved"),
            credit,
            "{source} {typed}: {:?}",
            doc.diagnostics()
        );
    }
}

#[test]
fn the_sources_content_is_an_award_beside_its_own() {
    let half = r#"<award credit="0.5">3</award>"#;
    for content in ["2", "<math>2</math>", "$n"] {
        for (path, before, after) in [
            ("b", "", ""),
            ("s.b", r#"<section name="s">"#, "</section>"),
        ] {
            earns(
                &format!(
                    r#"<number name="n">2</number>{before}<answer name="b">{content}</answer>{after}<answer name="a" copy="${path}">{half}</answer>"#
                ),
                &[("2", 1.0), ("3", 0.5), ("4", 0.0)],
            );
        }
    }
    earns(
        &format!(r#"<answer name="b">{half}</answer><answer name="a" copy="$b">2</answer>"#),
        &[("2", 1.0), ("3", 0.5), ("4", 0.0)],
    );
    earns(
        r#"<answer name="b"><math>2</math></answer><answer name="a" copy="$b"><math>3</math></answer>"#,
        &[("2", 1.0), ("3", 1.0), ("6", 0.0)],
    );
    earns(
        r#"<answer name="b" type="text">cat</answer><answer name="a" copy="$b"><award credit="0.5">dog</award></answer>"#,
        &[("cat", 1.0), ("dog", 0.5), ("catdog", 0.0)],
    );
}

/// Where the source can't be written again, the copy is refused, and no
/// answer is graded without it.
#[test]
fn one_by_an_index_is_refused() {
    let doc = load(
        r#"<repeat name="r" for="2 3" valueName="v"><answer name="b">$v</answer></repeat><answer name="a" copy="$r[1].b"><award credit="0.5">7</award></answer>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
}
