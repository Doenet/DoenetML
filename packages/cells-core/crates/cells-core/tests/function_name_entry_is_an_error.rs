//! An entry of `additionalFunctionNames` or `resetFunctionNames` that is
//! no function name is left out, with an error at the attribute that
//! quotes it (mathInput.function-names, ATTRIBUTES-1.1, #5115); an
//! attribute that isn't used gives none.

use cells_core::testing::test_utils::load;

#[test]
fn a_bad_entry_is_an_error_at_its_attribute() {
    let doc = load(
        r#"<mathInput additionalFunctionNames="erf e f1"><label>a</label></mathInput><mathInput resetFunctionNames="abc a x1" additionalFunctionNames="b"><label>b</label></mathInput><mathInput additionalFunctionNames="erf"><label>c</label></mathInput>"#,
    )
    .unwrap();
    let got: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| {
            (
                format!("{:?}", d.kind),
                d.attribute.clone(),
                d.message.clone(),
            )
        })
        .collect();
    assert_eq!(got.len(), 2, "{got:?}");
    for ((kind, attr, message), (want, quoted)) in got.iter().zip([
        ("additionalFunctionNames", ["'e'", "'f1'"]),
        ("resetFunctionNames", ["'a'", "'x1'"]),
    ]) {
        assert_eq!(kind, "Error");
        assert_eq!(attr.as_deref(), Some(want));
        assert!(quoted.iter().all(|q| message.contains(q)), "{message}");
    }
}
