//! A text beside words in a condition, with nothing that compares it, is a
//! type mix: false, with a warning at the reference to it, or at the tag
//! where the text is written there (VALUES-1.4, #3540).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_text_beside_words_is_false_with_a_warning() {
    for (content, tag) in [
        ("can't <text>update</text> <text>me</text>", true),
        ("can't $t", false),
        ("$t $t", false),
        ("$n $t", false),
    ] {
        let src = format!(
            r#"<setup><text name="t">me</text><number name="n">2</number></setup><p name="p"><boolean name="b1">{content}</boolean></p>"#
        );
        for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            assert_eq!(text(&doc, "p"), "false", "{content}");
            let said = doc.diagnostics();
            assert_eq!(said.len(), 1, "{content}: {said:?}");
            assert_eq!(said[0].code, "doenet-w0203");
            let b1 = doc.resolve_path("b1").unwrap();
            let at_tag = said[0].node == Some(doc.components.dast_node[b1.index()]);
            assert_eq!(at_tag, tag, "{content}");
        }
    }
}

#[test]
fn an_input_bound_to_one_snaps_back() {
    let mut doc = load(
        r#"<p name="p"><boolean name="b1">can't <text>update</text></boolean></p><booleanInput name="bi" bindValueTo="$b1"><label>b</label></booleanInput>"#,
    )
    .unwrap();
    let cell = doc.cell("bi", "value").unwrap();
    doc.request(&[cells_core::Request { cell, value: 1.0 }]);
    assert_eq!(doc.value("bi", "value"), Some(0.0));
    assert_eq!(text(&doc, "p"), "false");
}
