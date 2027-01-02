//! A math input's `minWidth` may be read from a value, which decides it as
//! it changes (ATTRIBUTES-1.2, #2995).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_least_width_from_a_value() {
    let doc = load(
        r#"<number name="w">120</number><mathInput name="a" minWidth="$w"/><mathInput name="b" extend="$a"/>
           <mathInput name="c" minWidth="80px"/><mathInput name="d"/>
           <p name="p">$a.minWidth $b.minWidth $c.minWidth $d.minWidth</p>"#,
    )
    .unwrap();
    let codes: Vec<String> = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    assert_eq!(codes, Vec::<String>::new());
    assert_eq!(common::text(&doc, "p"), "120px 120px 80px 50px");
}
