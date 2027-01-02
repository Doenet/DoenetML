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

/// With no `pointNumber`, it is for the point after the one before it, in
/// an extend and a copy of the curve too; one for a point the curve doesn't
/// have keeps its own direction.
#[test]
fn one_that_names_no_point_is_for_the_next() {
    let mut doc = load(
        r#"<graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors name="v">(-1,5)</controlVectors> <controlVectors name="w">(-1,5)</controlVectors></bezierControls></curve>
        <curve name="d" extend="$c"/><curve name="f" copy="$c"/>
        <curve name="g" through="(1,2) (3,4)"><bezierControls><controlVectors pointNumber="2">(-1,5)</controlVectors><controlVectors name="z" direction="next">(-1,5)</controlVectors></bezierControls></curve></graph>
        <p name="p">$c.controlVectors[1][2] $v.direction $w.direction $f.v.direction $z.direction</p>
        <updateValue name="b" target="$d.v.direction" newValue="both" type="text"/><updateValue name="n" target="$f.v.direction" newValue="next" type="text"/>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "(1, -5) symmetric symmetric symmetric next");
    click(&mut doc, "b");
    assert_eq!(p(&doc), "(1, 1) both symmetric symmetric next");
    click(&mut doc, "n");
    assert_eq!(p(&doc), "(1, 1) both symmetric next next");
}
