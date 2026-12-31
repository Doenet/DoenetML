//! A `<text>` copied from what is no text: the text of its content again,
//! whose references stay live (COPIES-1.6), or, of literal content, a
//! property, an entry or an input, what it was when the copy was made
//! (COPIES-1.1, COPIES-1.5). Of a label, its math written as text
//! (INHERITANCE-1.9, #5790).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_copy_of_a_label_writes_its_math_as_text() {
    let doc = load(
        r#"<textInput name="ti"><label name="l">Area <m>x^2</m></label></textInput>
        <p name="p"><text name="t" copy="$l"/>|<text copy="$ti.label"/>|<text copyWithState="$l"/>|<text copy="$l.value"/></p><p name="q">$t.numCharacters $t.numWords</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "Area x²|Area x²|Area x²|Area x²");
    assert_eq!(common::text(&doc, "q"), "7 2");
}

#[test]
fn a_copy_of_a_label_follows_what_its_content_reads_and_one_of_a_property_does_not() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="x"/><textInput name="ti"><label name="l">Area <m>$mi/2</m></label></textInput>
        <p name="p"><text copy="$l"/>|<text copy="$ti.label"/>|<text>$l</text></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "Area x/2|Area x/2|Area x/2");
    common::type_into(&mut doc, "mi", "y");
    assert_eq!(common::text(&doc, "p"), "Area y/2|Area x/2|Area y/2");
}

#[test]
fn a_copy_of_literal_content_an_entry_a_property_or_an_input_holds_its_value() {
    let mut doc = load(
        r#"<math name="m">x</math><mathInput name="mi" bindValueTo="$m"/><math name="d">$m+1</math><list name="k" type="math">1 $m</list>
        <p name="p"><text copy="$m"/>|<text copy="$m.value"/>|<text copy="$k[2]"/>|<text copy="$mi"/>|<text copyWithState="$m"/>|<text copy="$d"/></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "x|x|x|x|x|x + 1");
    common::type_into(&mut doc, "mi", "y");
    assert_eq!(common::text(&doc, "p"), "x|x|x|x|x|y + 1");
}

#[test]
fn a_label_holding_an_m_with_a_value_has_a_value() {
    let doc = load(
        r#"<number name="n">3</number><graph><point name="P"><label name="l">Area <m>$n/2</m></label></point></graph><p name="p">$P.label|<text>$l</text></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "Area \\(3/2\\)|Area 3/2");
}
