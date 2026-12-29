//! An attribute a reader decides, read from an input by any chain of
//! references, is an info at load, there for good (DIAGNOSTICS-2.9,
//! #5180): a function's `domain`, a `<round>`'s `numDecimals`, an
//! `<extractMath>`'s `operandNumber` and `argumentNumber`, a
//! `<functionIterates>`' `numIterates`, and its `function` where its
//! function or initial value is from an input.

mod common;

use cells_core::testing::test_utils::load;

/// The attributes the infos of `src` are at, in order.
fn infos_at(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| format!("{:?}", d.kind) == "Info" && !d.code.starts_with("doenet-a"))
        .filter_map(|d| d.attribute.clone())
        .collect()
}

#[test]
fn an_attribute_from_an_input_is_an_info_at_load() {
    let cases: [(&str, &[&str]); 7] = [
        (
            r#"<mathInput name="b" prefill="1"/><setup><function name="f" domain="[0,$b]">x^2</function></setup><p>$$f(2)</p>"#,
            &["domain"],
        ),
        (
            r#"<mathInput name="d" prefill="[0,1]"/><setup><interval name="i">$d</interval><function name="f" domain="$i">x^2</function></setup><p>$$f(5)</p>"#,
            &["domain"],
        ),
        (
            r#"<mathInput name="n" prefill="2"/><p><round numDecimals="$n">3.14159</round></p>"#,
            &["numDecimals"],
        ),
        (
            r#"<math name="e">f(x)+g(y)</math><mathInput name="k" prefill="1"/><p><extractMath type="operand" operandNumber="$k">$e</extractMath><extractMath type="functionArgument" argumentNumber="$k">f(x,y)</extractMath></p>"#,
            &["operandNumber", "argumentNumber"],
        ),
        (
            r#"<mathInput name="n" prefill="2"/><setup><function name="f">2x</function><functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/></setup><p>$fi.iterates</p>"#,
            &["numIterates"],
        ),
        (
            r#"<mathInput name="u" prefill="(1,1)"/><setup><function name="f" variables="u v">(v, u+v)</function><functionIterates name="fi" function="$f" initialValue="$u" numIterates="2"/></setup><p>$fi.iterates</p>"#,
            &["function"],
        ),
        // A function's formula a reader changes leaves its sizes as they
        // load: only the count is the reader's (saving.md).
        (
            r#"<mathInput name="a" prefill="1"/><mathInput name="n" prefill="2"/><setup><function name="f">$a x</function><functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/></setup><p>$fi.iterates</p>"#,
            &["numIterates"],
        ),
    ];
    for (src, want) in cases {
        assert_eq!(infos_at(src), want, "{src}");
    }
    // Written, or from what no reader changes: none.
    assert!(infos_at(r#"<math name="n">1</math><p><round numDecimals="$n">3.14159</round><round numDecimals="2">3.14159</round></p>"#).is_empty());
}
