//! An input whose content is only a `<conditionalContent>` holds what the
//! conditional shows: nothing while no case is shown, never what a case
//! holds back (CHOICES-1.8, #5217).

use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;

fn shows_while_b(src: &str, shown: &str, hidden: &str) {
    let mut doc = load(src).unwrap();
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), hidden, "at the load");
    request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(p(&doc), shown, "once b is checked");
    request_prop(&mut doc, "b.value", 0.0);
    assert_eq!(p(&doc), hidden, "once b is unchecked");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a"))
    );
}

#[test]
fn a_math_input_holding_a_false_conditional_is_blank() {
    shows_while_b(
        r#"<number name="r">6</number><booleanInput name="b"/>
        <p name="p"><mathInput name="m" disabled><conditionalContent condition="$b">$r</conditionalContent></mathInput> value: $m</p>"#,
        "6 value: 6",
        "＿ value: ＿",
    );
    shows_while_b(
        r#"<number name="r">6</number><booleanInput name="b"/>
        <p name="p"><mathInput name="m" disabled><conditionalContent><case condition="$b">$r</case><else/></conditionalContent></mathInput> value: $m</p>"#,
        "6 value: 6",
        "＿ value: ＿",
    );
}

#[test]
fn a_text_input_holding_a_false_conditional_is_empty() {
    shows_while_b(
        r#"<text name="w">hey</text><booleanInput name="b"/>
        <p name="p"><textInput name="t" disabled><conditionalContent condition="$b">$w</conditionalContent></textInput> value: $t</p>"#,
        "hey value: hey",
        " value: ",
    );
}
