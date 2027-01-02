//! What an `<updateValue>` writes is the value its target can hold, as it
//! is: a simplified math exact, and nothing where a matrix input is given
//! no matrix (updateValue.simplify, ACTIONS-1.3).

mod common;

use cells_core::testing::test_utils::load;

fn press(doc: &mut cells_core::Document, name: &str) -> String {
    let button = doc.resolve_path(name).unwrap();
    doc.act(button, "trigger", &[]);
    common::text(doc, "p")
}

/// What a math takes simplified is exact (updateValue.simplify), never the
/// decimal of it.
#[test]
fn a_new_value_simplified_stays_exact() {
    let src = r#"<math name="x">1/2</math><math name="y">1/2</math><math name="z">1/2</math><text name="level">full</text>
        <updateValue name="a" target="$x" newValue="$x+1/3" simplify/>
        <updateValue target="$y" newValue="$y+1/3" simplify="numbers" triggerWith="$a"/>
        <updateValue target="$z" newValue="$z+1/3" simplify="$level" triggerWith="$a"/>
        <p name="p">$x $y $z</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(press(&mut doc, "a"), "5/6 5/6 5/6");
    assert_eq!(press(&mut doc, "a"), "7/6 7/6 7/6");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(common::text(&fresh, "p"), "7/6 7/6 7/6");
}

/// Text that is no math is nothing a matrix input can hold: its entries
/// and its size stay (ACTIONS-1.3).
#[test]
fn a_matrix_input_keeps_its_entries_where_the_new_value_is_no_math() {
    let src = r#"<matrixInput name="m" numRows="1" numColumns="2"/><matrix name="v"><row>5 6</row></matrix>
        <updateValue name="set" target="$m" newValue="$v"/><updateValue name="no" target="$m" newValue="(1 2)"/>
        <p name="p">$m $m.numColumns</p>"#;
    let mut doc = load(src).unwrap();
    let set = press(&mut doc, "set");
    assert!(set.contains('5') && set.contains('6'), "{set}");
    assert_eq!(press(&mut doc, "no"), set);
}
