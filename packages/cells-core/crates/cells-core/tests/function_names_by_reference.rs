//! A setting a reference may not give (a `<mathInput>`'s function names,
//! TYPES-2.5) is an error at the attribute, and the component is made as if
//! it weren't written: its editor is not given the referenced names either
//! (#5408, DIAGNOSTICS-2.8).

use cells_core::testing::test_utils::load;

const NAMES: [&str; 3] = [
    "additionalFunctionNames",
    "removedFunctionNames",
    "resetFunctionNames",
];

#[test]
fn a_reference_is_an_error_and_is_not_read() {
    for setup in [
        r#"<text name="t">erf</text>"#,
        r#"<list type="text" name="t">erf abc</list>"#,
        r#"<textInput name="t" prefill="erf"/>"#,
    ] {
        for name in NAMES {
            for source in [
                format!(r#"<setup>{setup}</setup><mathInput name="m" {name}="$t"/>"#),
                format!(r#"<setup>{setup}</setup><mathInput name="m" {name}="abc $t"/>"#),
                format!(
                    r#"<setup>{setup}</setup><mathInput name="a" {name}="$t"/><mathInput name="m" extend="$a"/>"#
                ),
                format!(
                    r#"<setup>{setup}</setup><conditionalContent><case condition="true"><mathInput name="m" {name}="$t"/></case></conditionalContent>"#
                ),
            ] {
                let doc = load(&source).unwrap();
                let errors: Vec<_> = (doc.diagnostics().iter())
                    .filter(|d| d.code != "doenet-a0003")
                    .map(|d| (d.code, d.attribute.as_deref()))
                    .collect();
                assert_eq!(errors, [("doenet-e0090", Some(name))], "{source}");
                let m = doc.resolve_path("m").unwrap();
                assert_eq!(doc.attr_through(m, name), None, "{source}");
            }
        }
    }
}
