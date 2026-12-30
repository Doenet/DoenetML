//! A fraction input bound to a `<math>` that is a number (`<math>5</math>`,
//! lowered to numbers) writes a box's change as a fraction: a numerator
//! changed to 6 makes it `6/1` (fractionInput.bound, #5246).

mod common;

use cells_core::testing::test_utils::load;

fn after_click(source: &str) -> (String, String) {
    let mut doc = load(source).unwrap();
    let before = common::text(&doc, "p");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    (before, common::text(&doc, "p"))
}

#[test]
fn a_numerator_change_makes_it_a_fraction() {
    let (before, after) = after_click(
        r#"<math name="five">5</math><fractionInput name="g">$five</fractionInput>
<updateValue name="u" target="$g.numerator" newValue="6"/><p name="p">$five $g.numerator $g.denominator</p>"#,
    );
    assert_eq!(before, "5 5 1");
    assert_eq!(after, "6/1 6 1");
}

#[test]
fn a_denominator_change_and_a_symbol() {
    let (_, after) = after_click(
        r#"<math name="five">5</math><fractionInput name="g" bindValueTo="$five"/>
<updateValue name="u" target="$g.denominator" newValue="6"/><p name="p">$five $g</p>"#,
    );
    assert_eq!(after, "5/6 5/6");
    let (before, after) = after_click(
        r#"<math name="five">-5</math><fractionInput name="g">$five</fractionInput>
<updateValue name="u" target="$g.numerator" newValue="x"/><p name="p">$five $g</p>"#,
    );
    assert_eq!(before, "-5 -5/1");
    assert_eq!(after, "x/1 x/1");
}
