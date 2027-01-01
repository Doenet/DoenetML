//! A line's equation, a point's coordinates or a vector's displacement
//! fills an input, as it is read in a `<math>` (REFERENCES-2.2).

use cells_core::testing::test_utils::load;

#[test]
fn is_what_a_math_of_it_shows() {
    let doc = load(
        r#"<graph><line name="l" through="(0,0) (1,2)"/><point name="A">(2,0)</point><vector name="v">(3,4)</vector></graph>
<mathInput name="ml" prefill="$l"/><mathInput name="mA" prefill="$A"/><mathInput name="mv" prefill="$v"/>
<textInput name="tl" prefill="$l"/>
<p name="p">$ml|$mA|$mv|$tl</p><p name="q"><math>$l</math>|<math>$A</math>|<math>$v</math>|<text>$l</text></p>"#,
    )
    .unwrap();
    let shown = |name| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(shown("p"), shown("q"));
    assert!(shown("p").contains("(2, 0)|(3, 4)"), "{}", shown("p"));
}
