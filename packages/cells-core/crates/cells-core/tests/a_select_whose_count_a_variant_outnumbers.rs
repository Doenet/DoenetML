//! A select whose options name variants is an error where another selection
//! may have it pick fewer than the options of one (#5394).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// The codes of the errors of a select of `options`, its `numToSelect` one
/// number from `from` to `to`.
fn errors(from: u32, to: u32, options: &str) -> Vec<String> {
    let doc = load(&format!(
        r#"<variantControl numVariants="2" variantNames="a b" uniqueVariants="false"/>
        <setup><selectFromSequence name="n" from="{from}" to="{to}"/></setup>
        <p><select numToSelect="$n">{options}</select></p>"#
    ))
    .unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn fewer_picks_than_options_is_an_error() {
    let both =
        r#"<option selectForVariants="a b">u</option><option selectForVariants="a b">v</option>"#;
    let each =
        r#"<option selectForVariants="a">x</option><option selectForVariants="b">y</option>"#;
    assert_eq!(errors(1, 2, both), ["doenet-e0073"]);
    assert_eq!(errors(0, 1, each), ["doenet-e0073"]);
    assert!(errors(2, 2, both).is_empty());
    assert!(errors(1, 1, each).is_empty());
    assert!(errors(1, 2, "<option>x</option><option>y</option>").is_empty());
}
