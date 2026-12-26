//! A prop that reads what holds no value of its type (an item of an empty
//! list, a whole pick, a cell's prefill): it loads, and what is refused is
//! an error in the document, never a stop of the core.

use cells_core::testing::test_utils::load;

#[test]
fn a_prop_reading_no_typed_value_is_no_crash() {
    for (doc, codes) in [
        (
            r#"<tabular><row><cell name="c" prefill="7"/></row></tabular><p name="p">$c.prefill</p>"#,
            vec![],
        ),
        (
            r#"<list name="tl" type="text"/><p name="p">[<repeat for="$tl" valueName="v"><text>$v</text></repeat>]</p>"#,
            vec![],
        ),
        (
            r#"<booleanInput name="b"><label>b</label></booleanInput><list name="tl" type="text">p <conditionalContent><case condition="$b">c</case><else>c</else></conditionalContent> d</list><textInput name="tt" bindValueTo="$tl[2]"><label>t</label></textInput>"#,
            vec!["cells-no-default-prop"],
        ),
        (
            r#"<group name="g"><atom symbol="H"/><atom symbol="O"/></group><atom name="k" extend="$g"/>"#,
            vec!["doenet-e0065"],
        ),
        (
            r#"<select name="s"><option>x</option><option><math>4</math></option></select><text extend="$s"/>"#,
            vec!["cells-unsupported"],
        ),
    ] {
        let doc = load(doc).unwrap();
        let found: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(found, codes);
    }
}
