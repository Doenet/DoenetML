//! While the index a component's `extend` reads picks nothing, the
//! component is missing, and so is the label written in it, wherever that
//! is read (REFERENCES-1.1, #4902).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_missing_points_label_is_missing() {
    let mut doc = load(
        r#"<mathInput name="i"/>
        <graph name="g"><rectangle name="r" width="4" height="6" center="(3,5)"/>
          <point name="P" extend="$r.vertices[$i]"><label><m>V_$i</m></label></point>
          <point name="Q" extend="$r.vertices[$i]"><label>a <math>x^2</math></label></point>
          <point name="B">($i,1)<label>L</label></point></graph>
        <p name="p">$P|<label extend="$P.label"/>|<label extend="$Q.label"/>|<text>$Q.label</text>|$B.label</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿|＿|＿|＿|L");
    set_unchecked(&mut doc, "i", "value", 2.0);
    assert_eq!(text(&doc, "p"), "(5, 2)|V_2|a x²|a x²|L");
    set_unchecked(&mut doc, "i", "value", 9.0);
    assert_eq!(text(&doc, "p"), "＿|＿|＿|＿|L");
}

/// A component an index picks from a repeat, and a change of its label.
#[test]
fn a_label_of_a_picked_component_still_takes_a_change() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="2"/><graph>
          <repeatForSequence name="r" length="2" valueName="v"><polyline name="g" vertices="(1,2) (3,$v)"/></repeatForSequence>
          <polyline name="pl" extend="$r[$i].g"><label>Z</label></polyline></graph>
        <updateValue name="u" target="$pl.label" newValue="new" type="text"/><p name="p">$pl.label</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "Z");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(text(&doc, "p"), "new");
    set_unchecked(&mut doc, "i", "value", 5.0);
    assert_eq!(text(&doc, "p"), "＿");
    set_unchecked(&mut doc, "i", "value", 1.0);
    assert_eq!(text(&doc, "p"), "new");
}
