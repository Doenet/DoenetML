//! A gaussian's standard deviation another selection gives, every value
//! of which the load knows: one that can be below 0 is an error at the
//! attribute, boxing nothing, and the pick a blank, as a literal's is
//! (DIAGNOSTICS-2.6, #5296). One the load can't bound (a section's
//! number) is no error.

mod common;

use cells_core::testing::test_utils::load;

fn errors(src: &str) -> (Vec<String>, String) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0126")
        .map(|d| d.attribute.clone().unwrap_or_default())
        .collect();
    (codes, common::text(&doc, "p"))
}

#[test]
fn a_deviation_a_selection_makes_below_zero_is_an_error_at_it() {
    let (at, shown) = errors(
        r#"<setup><selectFromSequence name="sd" from="-1" to="-1"/></setup><p name="p"><selectRandomNumbers type="gaussian" standardDeviation="$sd"/></p>"#,
    );
    assert_eq!(at, ["standardDeviation"]);
    assert_eq!(shown, "＿");
    let (at, _) = errors(
        r#"<setup><selectFromSequence name="sd" from="1" to="3"/></setup><p name="p"><selectRandomNumbers type="gaussian" standardDeviation="$sd"/></p>"#,
    );
    assert!(at.is_empty());
}
