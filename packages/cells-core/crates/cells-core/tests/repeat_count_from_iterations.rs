//! DIAGNOSTICS-2.1 (#4875): a repeat whose count reads inside another
//! repeat's iterations has no diagnostic: the build passes it takes are
//! the core's own work, nothing an author can change.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

#[test]
fn a_count_read_from_iterations_has_no_warning() {
    let doc = load(
        r#"<setup>
  <repeatForSequence name="r" from="1" to="3" valueName="i"><point name="P">($i,1)</point></repeatForSequence>
  <list type="number" name="v"><repeatForSequence from="1" to="3" valueName="j">$r[$j].P.x</repeatForSequence></list>
  <tally name="t">$v</tally>
</setup>
<p name="p"><repeat for="$t" valueName="c" indexName="i">$t.categories[$i]:$c </repeat></p>"#,
    )
    .unwrap();
    let found: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind != DiagnosticKind::Accessibility)
        .map(|d| d.code)
        .collect();
    assert_eq!(found, Vec::<&str>::new());
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p).trim(), "1:1, 2:1, 3:1");
}
