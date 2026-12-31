//! The diagnostics of a `weight` (#4813): written below 0, an error; a
//! reference to a fixed number below 0, a warning; read from what a reader
//! enters, an info at load (DIAGNOSTICS-2.8, DIAGNOSTICS-2.9).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

const ANSWER: &str = r#"<award><when>$m = 3</when></award></answer>"#;

fn weight_diagnostics(doc: &str) -> Vec<(&'static str, DiagnosticKind)> {
    let doc = load(&format!(r#"<mathInput name="m"/>{doc}"#)).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.attribute.as_deref() == Some("weight"))
        .map(|d| (d.code, d.kind))
        .collect()
}

#[test]
fn a_weight_written_below_zero_is_an_error() {
    let found = weight_diagnostics(&format!(
        r#"<answer weight="-1">{ANSWER}<problem weight="-2"><answer>{ANSWER}</problem>"#
    ));
    assert_eq!(found, vec![("doenet-e0114", DiagnosticKind::Error); 2]);
}

#[test]
fn a_weight_from_a_fixed_number_below_zero_is_a_warning() {
    let found = weight_diagnostics(&format!(
        r#"<number name="w">-1</number><answer weight="$w">{ANSWER}"#
    ));
    assert_eq!(found, vec![("doenet-w0278", DiagnosticKind::Warning)]);
}

#[test]
fn a_weight_a_reader_decides_is_an_info_unless_it_stays_at_zero_or_more() {
    let info = ("cells-setting-default", DiagnosticKind::Info);
    let found = weight_diagnostics(&format!(
        r#"<mathInput name="n"/><answer weight="$n">{ANSWER}"#
    ));
    assert_eq!(found, vec![info]);
    let found = weight_diagnostics(&format!(
        r#"<slider name="s" from="-2" to="2"/><answer weight="$s">{ANSWER}"#
    ));
    assert_eq!(found, vec![info]);
    let found = weight_diagnostics(&format!(
        r#"<slider name="s" from="0" to="2"/><answer weight="$s">{ANSWER}"#
    ));
    assert_eq!(found, vec![]);
}
