//! A copyWithState of a list whose entries a repeat makes pastes a repeat
//! of its own, starting from the repeat's values: never a copy that
//! writes through to its source (COPIES-1.9, #3015, #5896).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_copy_with_state_of_a_list_of_a_repeat_is_its_own() {
    for of in ["$e", "$r"] {
        let mut doc = load(&format!(
            r#"<setup><repeat name="r" for="1 2" valueName="v"><math>2$v</math></repeat></setup><p name="pe"><list name="e" extend="$r"/></p><p name="pc"><list name="c" copyWithState="{of}"/></p><mathInput name="ic" bindValueTo="$c[1]"/>"#
        ))
        .unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        assert!(errors.is_empty(), "{of}: {errors:?}");
        type_into(&mut doc, "ic", "50");
        assert_eq!(text(&doc, "pe"), "2 * 1, 2 * 2", "{of}");
        assert_eq!(text(&doc, "pc"), "2 * 25, 2 * 2", "{of}");
    }
}
