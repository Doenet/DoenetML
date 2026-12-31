//! A `<controlVectors>`'s direction is its curve's at the point it names:
//! a change to it, on the tag or on an extend of it, changes the curve's
//! controls, and a reload keeps it (ATTRIBUTES-2.1, #5266).

use cells_core::Document;
use cells_core::testing::test_utils::load;

const SRC: &str = r#"<graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors pointNumber="2" name="v">(-1,5)</controlVectors></bezierControls></curve><curve through="(0,0) (3,4) (-5,6)"><bezierControls><controlVectors extend="$v" name="w"/></bezierControls></curve></graph>
    <p name="p">$v.direction $w.direction $c.controlVectors[2][1] $c.controlVectors[2][2]</p>
    <updateValue name="b" target="$w.direction" newValue="both" type="text"/><updateValue name="n" target="$v.direction" newValue="none" type="text"/>"#;

fn p(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

fn click(doc: &mut Document, name: &str) {
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateValue", &[]);
}

#[test]
fn a_direction_a_button_changes_is_the_curves_and_kept_through_a_reload() {
    let mut doc = load(SRC).unwrap();
    assert_eq!(p(&doc), "symmetric symmetric (-1, 5) (1, -5)");
    click(&mut doc, "b");
    assert_eq!(p(&doc), "both both (-1, 5) (1, 1)");
    click(&mut doc, "n");
    assert_eq!(p(&doc), "none none (0.163, -0.59) (-0.163, 0.59)");
    let saved = doc.save_state();
    let mut doc = load(SRC).unwrap();
    doc.restore_state(&saved).unwrap();
    assert_eq!(p(&doc), "none none (0.163, -0.59) (-0.163, 0.59)");
}
