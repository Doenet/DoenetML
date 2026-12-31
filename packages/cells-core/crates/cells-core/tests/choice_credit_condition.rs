//! A choice's `credit` written as a comparison with `<=` or `>=` is read
//! as a condition, with no warning (#5223).

use cells_core::testing::test_utils::load;

#[test]
fn a_credit_with_less_or_equal_gets_no_warning() {
    let doc = load(
        r#"<number name="d">0.2</number>
        <answer name="a"><label>a</label><choice credit="$d <= 0.25">near</choice><choice credit="$d >= 0.25">far</choice></answer>"#,
    )
    .unwrap();
    let found: Vec<_> = (doc.diagnostics().iter())
        .map(|d| (d.code, d.message.clone()))
        .collect();
    assert!(found.is_empty(), "{found:?}");
}
