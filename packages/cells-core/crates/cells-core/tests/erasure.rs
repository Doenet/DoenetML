//! The erasure check for numeric lowering (`testing::erasure`, ADR 0105
//! §2): the comparison itself. Which documents diverge today is the
//! `erasure` example's report, not a test yet.

use cells_core::testing::erasure::{Divergence, RequestDiff, compare};
use cells_core::testing::test_utils::dast_json;

fn kinds(source: &str) -> Vec<&'static str> {
    let mut k: Vec<_> = compare(dast_json(source).as_bytes())
        .iter()
        .map(Divergence::kind)
        .collect();
    k.sort();
    k.dedup();
    k
}

#[test]
fn a_document_without_math_agrees() {
    assert!(
        kinds(r#"<numberInput name="n" value="1"/><number name="m">$n + 1</number>"#).is_empty()
    );
}

#[test]
fn a_math_over_numbers_is_written_differently_and_drops_requests_when_symbolic() {
    let found = compare(
        dast_json(r#"<numberInput name="n" value="1"/><math name="m">3$n + 2</math><slider name="s" from="-9" to="9" step="0.5" bindValueTo="$m"/>"#)
            .as_bytes(),
    );
    // Shown as 5 lowered, as `3 * 1 + 2` symbolic: the same value.
    assert!(
        found
            .iter()
            .any(|d| matches!(d, Divergence::Shown(l) if l.form_only)),
        "{found:#?}"
    );
    // A drag of the slider writes `n` lowered and is dropped symbolic.
    assert!(
        found.iter().any(|d| matches!(
            d,
            Divergence::Request {
                what: RequestDiff::Dropped(false, true),
                ..
            }
        )),
        "{found:#?}"
    );
}
