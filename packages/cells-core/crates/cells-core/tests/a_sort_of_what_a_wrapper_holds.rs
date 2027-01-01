//! A `<group>` or a `<conditionalContent>` that always holds one component
//! is that component among those a `<sort>` orders by a property
//! (LISTS-2.5, #5316).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
mod common;
use common::{set, text};

fn errors(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

#[test]
fn it_is_sorted_by_what_it_holds() {
    for wrapped in [
        r#"<group><atom symbol="C"/></group>"#,
        r#"<conditionalContent condition="true"><atom symbol="C"/></conditionalContent>"#,
    ] {
        let doc = load(&format!(
            r#"<p name="p"><sort sortByProp="atomicNumber"><atom symbol="N"/>{wrapped}<atom symbol="H"/></sort></p>"#
        ))
        .unwrap();
        assert_eq!(errors(&doc), [""; 0], "{wrapped}");
        assert_eq!(
            text(&doc, "p"),
            r"\text{H}, \text{C}, \text{N}",
            "{wrapped}"
        );
    }
}

/// The order follows the case shown, in the document and in what a reader
/// is sent.
#[test]
fn it_is_sorted_again_as_the_case_changes() {
    let mut doc = load(
        r#"<booleanInput name="b"/><p name="p"><sort sortByProp="atomicNumber"><atom symbol="Be"/><conditionalContent><case condition="$b"><atom symbol="C"/></case><else><atom symbol="He"/></else></conditionalContent></sort></p>"#,
    )
    .unwrap();
    let sent = |doc: &cells_core::Document| {
        let mut view = View::new(doc, DisplayFlags::default(), Default::default());
        let tree = format!("{:?}", view.tree(doc));
        ["He", "Be", "C"].map(|s| tree.contains(&format!("text{{{s}}}")))
    };
    assert_eq!(errors(&doc), [""; 0]);
    assert_eq!(text(&doc, "p"), r"\text{He}, \text{Be}");
    assert_eq!(sent(&doc), [true, true, false]);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), r"\text{Be}, \text{C}");
    assert_eq!(sent(&doc), [false, true, true]);
}

/// One that may hold none, several, or a list is no one component: an error.
#[test]
fn one_that_may_hold_another_number_is_an_error() {
    for wrapped in [
        r#"<conditionalContent condition="$b"><atom symbol="C"/></conditionalContent>"#,
        r#"<group><atom symbol="C"/><atom symbol="H"/></group>"#,
        r#"<group><list><atom symbol="C"/><atom symbol="H"/></list></group>"#,
    ] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><p><sort sortByProp="atomicNumber"><atom symbol="N"/>{wrapped}</sort></p>"#
        ))
        .unwrap();
        assert_eq!(errors(&doc).len(), 1, "{wrapped}");
    }
}
