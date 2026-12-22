//! Operators over math (ADR 0043) in the input signature (ADR 0017). What
//! each operator gives over math, numeric or symbolic by its operands or
//! as `forceSymbolic` and `forceNumeric` say, is in its spec
//! (`src/components/operators/`, the `<sum>` family's in `fold.spec.rs`,
//! the running ones' in `scan.spec.rs`).

/// The input signature (ADR 0017) is made over operators over math, whose
/// templates' leaves are their texts' (a variance's operands twice over),
/// and an edit to what reads the inputs harms none.
#[test]
fn the_input_signature_reads_an_operator_over_math() {
    use cells_core::dast::Dast;
    use cells_core::testing::test_utils::dast_json;
    use cells_core::{compare_signatures, input_signature};
    let signature = |op: &str| {
        let src = format!(
            r#"<mathInput name="a" prefill="x"><label>a</label></mathInput>
               <mathInput name="b" prefill="y"><label>b</label></mathInput>
               {op}"#
        );
        input_signature(&Dast::from_json(&dast_json(&src)).unwrap()).unwrap()
    };
    let one = signature(
        r#"<variance>$a $b</variance><abs>$a</abs><angle radians="$b"/>
           <mod>$a $b 3</mod><max>$a $b 3</max>"#,
    );
    let other = signature(r#"<standardDeviation population>$a $b</standardDeviation>"#);
    assert!(compare_signatures(&one, &one).safe());
    assert!(compare_signatures(&one, &other).safe());
}
