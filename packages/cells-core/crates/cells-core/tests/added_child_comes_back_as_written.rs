//! A child an `addChildren` added, moved, removed by a `deleteChildren` and
//! added again comes back as the `<callAction>` writes it, not where it was
//! moved before (callAction.add-children, #5798).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn press(doc: &mut Document, name: &str) {
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "trigger", &[]);
}

fn at(doc: &Document) -> (f64, f64) {
    (common::v(doc, "P", "x"), common::v(doc, "P", "y"))
}

#[test]
fn it_is_added_again_where_it_is_written() {
    let mut doc = load(
        r#"<graph name="g"/>
<callAction name="add" target="$g" actionName="addChildren"><point name="P">(3,4)</point></callAction>
<callAction name="del" target="$g" actionName="deleteChildren" number="1"/>"#,
    )
    .unwrap();
    press(&mut doc, "add");
    common::move_point(&mut doc, "P", 0.0, 1.0);
    assert_eq!(at(&doc), (0.0, 1.0));
    press(&mut doc, "del");
    press(&mut doc, "add");
    assert_eq!(at(&doc), (3.0, 4.0));
}
