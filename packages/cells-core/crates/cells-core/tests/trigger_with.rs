//! `triggerWith` naming an input (ADR 0042): the input's commit presses
//! what waits on it, and a commit that changes nothing does not
//! (CORE-REQUESTS row 145).

use cells_core::testing::test_utils::load;

/// An Enter presses what waits on the input once; the blur after it, and
/// the same value entered again, change nothing and press nothing.
#[test]
fn a_commit_that_changes_nothing_does_not_trigger() {
    for input in [r#"<textInput name="ti"/>"#, r#"<mathInput name="ti"/>"#] {
        let src = format!(
            r#"{input}<number name="n">0</number><updateValue triggerWith="$ti" target="$n" newValue="$n+1" type="number"/>"#
        );
        let mut doc = load(&src).unwrap();
        let ti = doc.resolve_path("ti").unwrap();
        let n = doc.resolve_path("n").unwrap();
        let enter = |doc: &mut cells_core::Document, typed: &str| {
            let value = if input.contains("math") {
                doc.parse_math(typed).unwrap()
            } else {
                doc.typed_text(typed)
            };
            doc.act(ti, "updateImmediateValue", &[value]);
            doc.act(ti, "updateValue", &[]);
        };
        enter(&mut doc, "x+1");
        assert_eq!(doc.rendered_text(n), "1", "{input}: an Enter");
        // The blur after the Enter.
        doc.act(ti, "updateValue", &[]);
        assert_eq!(doc.rendered_text(n), "1", "{input}: the blur after it");
        enter(&mut doc, "x+1");
        assert_eq!(doc.rendered_text(n), "1", "{input}: the same entered again");
        enter(&mut doc, "y");
        assert_eq!(doc.rendered_text(n), "2", "{input}: another value");
    }
}
