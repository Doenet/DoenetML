//! `<functionIterates>` of a function whose variables references give
//! (#4404), and of tuples written in angle brackets (#4401).

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn the_variables_come_from_inputs() {
    let src = r#"<setup><mathInput name="x" prefill="x"/><mathInput name="y" prefill="y"/><function name="f" variables="$x $y">(3$x-2$y, $x+4$y)</function><functionIterates name="fi" function="$f" initialValue="(2,1)" numIterates="2"/><function name="h" variables="$x y">($x+y, y)</function><functionIterates name="hi" function="$h" initialValue="(1,1)" numIterates="2"/></setup><p name="p">$fi.iterates|$hi.iterates</p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "(4, 6), (0, 28)|(2, 1), (3, 1)");
        common::type_into(&mut doc, "x", "q");
        assert_eq!(text(&doc, "p"), "(4, 6), (0, 28)|(2, 1), (3, 1)");
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_vector_in_angle_brackets_is_a_tuple() {
    let src = r#"<setup><mathInput name="u" prefill="⟨2,1⟩"/><function name="f" variables="x y">⟨3x-2y, x+4y⟩</function><functionIterates name="fi" function="$f" initialValue="$u" numIterates="2"/><function name="g" variables="x y">(y, x+y)</function><functionIterates name="gi" function="$g" initialValue="⟨1,1⟩" numIterates="2"/></setup><p name="p">$fi.iterates|$gi.allIteratesWithInitial</p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "(4, 6), (0, 28)|⟨1, 1⟩, (1, 2), (2, 3)");
        assert_eq!(reference::check(&doc), None);
    }
}

/// A list gives as many variables as it has, written or typed (#4404).
#[test]
fn a_list_gives_the_variables() {
    for vars in [
        r#"<list type="math" name="vars">x y</list>"#,
        r#"<mathInput list name="vars" prefill="x,y"/>"#,
    ] {
        let doc = load(&format!(
            r#"<setup>{vars}<function name="f" variables="$vars">(xy, x+y)</function><functionIterates name="fi" function="$f" initialValue="(2,1)" numIterates="2"/></setup><p name="p">$fi.iterates</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "(2, 3), (6, 5)", "{vars}");
    }
}
