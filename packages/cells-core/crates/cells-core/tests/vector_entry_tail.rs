//! The tail of an entry of a list of vectors that is a `<vector>` is that
//! vector's tail: it shows it and a write of it sets it, and its head
//! follows; an entry of its own keeps a tail of its own (#4850).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

#[test]
fn the_tail_of_an_entry_that_is_a_vector_is_that_vectors_tail() {
    let mut doc = load(
        r#"<vector name="V">(1,2)</vector>
        <setup><list name="vl" type="vector">$V (3,4,5) (6,7)</list></setup>
        <updateValue name="u1" target="$vl[1].tail" newValue="(1,2)"/>
        <updateValue name="u2" target="$vl[2].tail" newValue="(1,1,1)"/>
        <mathInput name="i">$vl[1].tail</mathInput>
        <p name="p">$V.tail | $vl[1].tail $vl[2].tail $vl[3].tail | $V.head $vl[1].head</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(0, 0) | (0, 0) (0, 0, 0) (0, 0) | (1, 2) (1, 2)"
    );
    for u in ["u1", "u2"] {
        let c = doc.resolve_path(u).unwrap();
        doc.act(c, "updateValue", &[]);
    }
    assert_eq!(
        text(&doc, "p"),
        "(1, 2) | (1, 2) (1, 1, 1) (0, 0) | (2, 4) (2, 4)"
    );
    common::type_into(&mut doc, "i", "(5,5,5)");
    assert_eq!(
        text(&doc, "p"),
        "(1, 2) | (1, 2) (1, 1, 1) (0, 0) | (2, 4) (2, 4)"
    );
    common::type_into(&mut doc, "i", "(5,5)");
    assert_eq!(
        text(&doc, "p"),
        "(5, 5) | (5, 5) (1, 1, 1) (0, 0) | (6, 7) (6, 7)"
    );
}
