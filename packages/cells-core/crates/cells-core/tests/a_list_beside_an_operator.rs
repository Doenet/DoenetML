//! A list beside an operator in an entry of a list or an operand: an error
//! at it and a blank in its place, as in a `<math>` (LISTS-1.7, #5845).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_list_beside_an_operator_is_a_blank() {
    let doc = load(
        r#"<setup><list name="l">0 pi</list></setup>
        <graph><point name="F" x="0" y="3"><constrainToAngles>$l + 1, pi</constrainToAngles></point></graph>
        <p name="p">$F.x $F.y | <list>$l + 1, 3</list> | <max>$l + 1, 3</max> | <list>($l), ($l, 2)</list></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "-3 0 | ＿ + 1, 3 | ＿ | (0, π), (0, π, 2)");
    let codes: Vec<&str> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.contains("-a"))
        .collect();
    assert_eq!(codes, ["doenet-w0203"; 3]);
}
