//! A repeat over values written in its `for`, a reference among them: a
//! change to an iteration's value lands on what the reference names, though
//! nothing else in the document changes it.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::{text, type_into};

#[test]
fn a_change_to_a_value_named_beside_others_lands_on_it() {
    for (given, of) in [
        ("<number name=\"n\">3</number>", "1 $n"),
        ("<number name=\"n\">3</number>", "x $n"),
        ("<math name=\"n\">3</math>", "1 $n"),
        ("<math name=\"n\">3</math>", "x $n"),
    ] {
        for bound in [
            r#"<mathInput name="i" bindValueTo="$v"/>"#,
            r#"<updateValue name="i" target="$v" newValue="7"/>"#,
        ] {
            for load in [load, load_unpruned] {
                let mut doc = load(&format!(
                    r#"<setup>{given}</setup><repeat name="r" for="{of}" valueName="v">{bound}</repeat><p name="p">$n</p>"#
                ))
                .unwrap();
                // No word that the target takes no write.
                let refused = |d: &cells_core::Diagnostic| {
                    d.kind == cells_core::DiagnosticKind::Error || d.code == "doenet-w0223"
                };
                assert!(!doc.diagnostics().iter().any(refused), "{given} {of}");
                if bound.starts_with("<mathInput") {
                    type_into(&mut doc, "r[2].i", "7");
                } else {
                    let act = doc.resolve_path("r[2].i").unwrap();
                    doc.act(act, "updateValue", &[]);
                }
                assert_eq!(text(&doc, "p"), "7", "{given} {of} {bound}");
            }
        }
    }
}
