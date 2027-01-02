//! A copyWithState starts from what its source holds as it was written
//! (COPIES-1.2): a coordinate written `pi` is π in the copy, not its
//! decimal, and a math has the setting a value gives it applied in the copy
//! by the copy's own value.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

fn shown(d: &Document, name: &str) -> String {
    d.rendered_text(d.resolve_path(name).unwrap())
}

fn reloaded(d: &Document, src: &str) -> Document {
    let mut again = load(src).unwrap();
    again.restore_state(&d.save_state()).unwrap();
    again
}

#[test]
fn a_coordinate_written_exactly_is_so_in_the_copy() {
    let src = r#"<point name="P">(pi,a)</point><point name="Q" copyWithState="$P"/>
        <point name="R" copyWithState="$Q"/><p name="p">$Q $R</p>"#;
    assert_eq!(shown(&load(src).unwrap(), "p"), "(π, a) (π, a)");
}

/// One made when it is shown takes what the source is then.
#[test]
fn a_copy_shown_later_is_written_as_its_source_then_is() {
    let src = r#"<group name="g"><point name="P">(pi,1)</point><point name="Q">(pi,1)</point></group>
        <booleanInput name="b"/><conditionalContent name="c" condition="$b"><group name="k" copyWithState="$g"/></conditionalContent>"#;
    let mut d = load(src).unwrap();
    move_point(&mut d, "g.P", 2.0, 2.0);
    set(&mut d, "b", "value", 1.0);
    for d in [&reloaded(&d, src), &d] {
        assert_eq!(shown(d, "c.k.P"), "(2, 2)");
        assert_eq!(shown(d, "c.k.Q"), "(π, 1)");
    }
}

#[test]
fn a_math_is_set_by_the_copy_s_own_value() {
    let src = r#"<group name="g"><booleanInput name="e"/><math name="m" expand="$e">(x+1)^2</math>
        <mathInput name="i" bindValueTo="$m"/></group><group name="k" copyWithState="$g"/>"#;
    let mut d = load(src).unwrap();
    set(&mut d, "k.e", "value", 1.0);
    assert_eq!(shown(&d, "g.m"), "(x + 1)²");
    assert_eq!(shown(&d, "k.m"), "x² + 2 x + 1");
    set(&mut d, "k.e", "value", 0.0);
    type_into(&mut d, "k.i", "(z+1)^2");
    set(&mut d, "k.e", "value", 1.0);
    for d in [&reloaded(&d, src), &d] {
        assert_eq!(shown(d, "g.m"), "(x + 1)²");
        assert_eq!(shown(d, "k.m"), "z² + 2 z + 1");
    }
}
