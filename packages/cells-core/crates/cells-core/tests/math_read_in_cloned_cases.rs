//! A point made from a math a setup's group holds, which reads an input,
//! in two conditionals: the group is cloned into each case, and the math's
//! reference has a plan in each. What the point starts as is read through
//! the plan of the math's own template, not another case's, which named
//! past this one's rows (a panic, #5300).

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::text;

#[test]
fn a_point_from_a_setup_math_in_two_conditionals_loads() {
    let source = r#"<booleanInput name="show" prefill="true"/><mathInput name="mi" prefill="x"/><setup><group name="g"><math>$mi</math></group></setup>
    <conditionalContent><case condition="$show"><p name="a">[<point name="P" extend="$g"/>]</p></case></conditionalContent>
    <conditionalContent><case condition="$show"><p name="b">a</p></case><else><p>{<point name="Q" extend="$g"/>}</p></else></conditionalContent>"#;
    for load in [load, load_unpruned] {
        let doc = load(source).unwrap();
        assert_eq!(text(&doc, "a"), "[＿]");
        assert_eq!(text(&doc, "b"), "a");
    }
}

#[test]
fn a_math_copied_from_an_entry_of_a_setup_math_loads() {
    let source = r#"<mathInput name="b" prefill="(1,2)"/><setup><math name="n">$b</math></setup><p name="p">[<math copy="$n[2]"/>]</p>"#;
    for load in [load, load_unpruned] {
        let mut doc = load(source).unwrap();
        assert_eq!(text(&doc, "p"), "[2]");
        let c = doc.resolve_path("b").unwrap();
        let h = doc.parse_math_latex_for(c, "3").unwrap();
        let id = doc.typed_text("3");
        doc.act(c, "updateImmediateValue", &[h, id]);
        doc.act(c, "updateValue", &[]);
        assert_eq!(text(&doc, "p"), "[2]");
        let saved = doc.save_state();
        let mut fresh = load(source).unwrap();
        fresh.restore_state(&saved).unwrap();
        assert_eq!(text(&fresh, "p"), "[2]");
    }
}
