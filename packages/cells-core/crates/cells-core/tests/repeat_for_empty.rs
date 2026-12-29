//! A `<repeat>` whose `for` is written empty, or with no value, names
//! nothing to repeat over: an error, `doenet-e0072`, at the tag
//! (DIAGNOSTICS-2.8), as the current core's.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

#[test]
fn a_repeat_for_written_empty_is_an_error() {
    for attr in [r#"for="""#, "for", r#"for=" ""#] {
        let src = format!(r#"<p name="p">a<repeat {attr} valueName="v">$v</repeat>b</p>"#);
        let doc = load(&src).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        assert_eq!(errors, ["doenet-e0072"], "{src}");
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "ab");
    }
}
