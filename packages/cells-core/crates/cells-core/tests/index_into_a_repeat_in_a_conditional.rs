//! An index into a repeat a conditional's cases name, with names after it
//! (`$cc.r[2].t`), reads what those names give in each case, though each
//! iteration holds several components (CHOICES-1.5, ADR 0143 decision 3,
//! #5616).

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

#[test]
fn reads_a_component_of_an_iteration_of_several() {
    let mut doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><text name="t" hide="false">$v</text><p name="g"/></repeat>
<booleanInput name="b" bindValueTo="$r[1].t.hide"/><booleanInput name="show"/>
<conditionalContent condition="$show" name="cc"><repeat copyWithState="$r" name="rc"/></conditionalContent>
<p name="out">$cc.rc[2].t|$cc.rc[1].t.hide|$rc[2].t</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| format!("{} {}", d.code, d.message))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    set(&mut doc, "b", "value", 1.0);
    set(&mut doc, "show", "value", 1.0);
    assert_eq!(text(&doc, "out"), "2|true|2");
}
