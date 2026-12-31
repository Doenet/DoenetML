//! A `format` says how the source is read, before references are: one given
//! by a reference is an error at it, and no info says it is followed
//! (#3010, DIAGNOSTICS-2.3).

use cells_core::testing::test_utils::load;

#[test]
fn a_format_by_reference_is_an_error_and_no_info() {
    for tag in ["math", "mathInput"] {
        let doc = load(&format!(
            r#"<textInput name="t" prefill="text"><label>t</label></textInput><{tag} format="$t"/>"#
        ))
        .unwrap();
        let at_format: Vec<&str> = (doc.diagnostics().iter())
            .filter(|d| d.message.contains("`format`"))
            .map(|d| d.code)
            .collect();
        assert_eq!(at_format, ["doenet-e0090"], "{tag}");
    }
}
