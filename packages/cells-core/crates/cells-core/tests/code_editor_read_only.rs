//! A read-only code editor takes nothing the reader enters, whatever it is
//! bound to; a button, or a change to what it is bound to, still changes
//! it (codeEditor.read-only, #5237).

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;

fn enter(doc: &mut Document, name: &str, s: &str) {
    let c = doc.resolve_path(name).unwrap();
    let to = doc.intern(s);
    doc.act(c, "updateImmediateValue", &[to]);
    doc.act(c, "updateValue", &[]);
}

#[test]
fn a_read_only_code_editor_refuses_what_is_entered() {
    let mut doc = load(
        r#"<codeEditor name="ce" readOnly prefill="a"/><updateValue name="u" target="$ce" newValue="b" type="text"/>
        <textInput name="ti" prefill="c"/><codeEditor name="cb" readOnly bindValueTo="$ti"/>
        <codeEditor name="free" prefill="d"/><codeEditor name="off" readOnly="false" prefill="g"/>
        <p name="p">$ce $cb $free $off</p>"#,
    )
    .unwrap();
    for (name, s) in [("ce", "x"), ("cb", "y"), ("free", "z"), ("off", "h")] {
        enter(&mut doc, name, s);
    }
    assert_eq!(common::text(&doc, "p"), "a c z h");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    enter(&mut doc, "ti", "e");
    assert_eq!(common::text(&doc, "p"), "b e z h");
}
