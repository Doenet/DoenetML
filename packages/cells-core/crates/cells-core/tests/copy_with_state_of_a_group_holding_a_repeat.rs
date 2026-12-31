//! A copyWithState of a container holding a repeat: each iteration is
//! its own, starting from the state and draws of its counterpart in the
//! source when the copy is first shown, and kept through a reload
//! (COPIES-1.3, #4433).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

fn doc(body: &str) -> String {
    format!(
        r#"<group name="g"><p name="pg"><repeat name="r" for="1 2" valueName="i">{body}</repeat></p></group><booleanInput name="show"/><conditionalContent condition="$show"><group name="cg" copyWithState="$g"/></conditionalContent>"#
    )
}

#[test]
fn what_was_typed_when_it_was_made_is_kept() {
    let s = doc(r#"<mathInput name="x" prefill="$i"/>"#);
    let mut d = load(&s).unwrap();
    type_into(&mut d, "g.r[1].x", "5");
    set(&mut d, "show", "value", 1.0);
    assert_eq!(text(&d, "cg"), "5, 2");
    type_into(&mut d, "g.r[1].x", "7");
    assert_eq!(
        (text(&d, "pg"), text(&d, "cg")),
        ("7, 2".into(), "5, 2".into())
    );
    let saved = d.save_state();
    let mut again = load(&s).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(
        (text(&again, "pg"), text(&again, "cg")),
        ("7, 2".into(), "5, 2".into())
    );
}

#[test]
fn what_each_iteration_draws_is_kept() {
    let s = doc(
        r#"<select numToSelect="2">a b c d e f g</select><selectFromSequence to="1000" numToSelect="2"/><sampleRandomNumbers numSamples="2"/>"#,
    );
    let mut d = load(&s).unwrap();
    assert!(
        d.diagnostics().iter().all(|x| x.code == "doenet-a0003"),
        "{:?}",
        d.diagnostics()
    );
    set(&mut d, "show", "value", 1.0);
    assert_eq!(text(&d, "pg"), text(&d, "cg"));
}
