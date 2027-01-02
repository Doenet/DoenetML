//! What a product makes of no items, the digits an operator over a list of
//! one shows by, a boolean among booleans, and the items of a repeat whose
//! iterations may show nothing, in a text.

use cells_core::testing::test_utils::load;
mod common;
use common::{text, type_into};

#[test]
fn a_product_of_no_items_is_one() {
    // product.md, sum.md.
    let doc = load(
        r#"<booleanInput name="b"/><mathInput name="n" prefill="0"/><setup><conditionalContent name="cc"><case condition="$b"><number>2</number></case></conditionalContent><repeatForSequence name="r" length="$n"><number>3</number></repeatForSequence><list name="l" maxNumber="$n">3 4</list></setup><p name="p"><product>$cc</product>|<sum>$cc</sum>|<product>$cc 3</product>|<max>$cc</max>|<product>$r</product>|<product>$l</product></p>"#,
    );
    assert_eq!(text(&doc.unwrap(), "p"), "1|0|3|＿|1|1");
}

#[test]
fn an_operator_over_a_list_of_one_item_shows_by_its_digits() {
    // The one value of its content (VALUES-2.1, #4378), while it has one.
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><mathInput name="d" prefill="1"/><setup><list name="f" displayDigits="1">1.23456</list><list name="l" displayDigits="1" maxNumber="$n">1.23456 2.34567</list><cumulativeSum name="c" displayDigits="1"><sequence length="$n" from="1.23456" step="1.23456"/></cumulativeSum><sequence name="s" displayDigits="1" length="$n" from="1.23456" step="1.23456"/></setup>
        <p name="p"><sum>$f</sum>|<max>$f</max>|<sum><list displayDecimals="1">1.23456</list></sum>|<sum displayDigits="4">$f</sum>|<sum>$f $f</sum></p>
        <p name="q"><sum>$l</sum>|<sum>$c</sum>|<sum>$s</sum>|<sum><repeat for="$c" valueName="ev">$ev.number</repeat></sum></p>
        <setup><cumulativeSum name="k" displayDigits="$d"><sequence length="$n" from="1.23456"/></cumulativeSum></setup><p name="r"><sum>$k</sum>|<sum><repeat for="$k" valueName="ev">$ev.number</repeat></sum></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1|1|1.2|1.235|2.47");
    assert_eq!(text(&doc, "q"), "1|1|1|1");
    type_into(&mut doc, "n", "2");
    assert_eq!(text(&doc, "q"), "3.58|4.94|3.7|4.94");
    type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "q"), "1|1|1|1");
    assert_eq!(text(&doc, "r"), "1|1");
    type_into(&mut doc, "d", "2");
    assert_eq!(text(&doc, "r"), "1.2|1.2");
}

#[test]
fn a_boolean_is_an_element_of_a_list_of_booleans() {
    let doc = load(
        r#"<booleanInput name="i"/><setup><boolean name="b">true</boolean><booleanList name="l">true false</booleanList><booleanList name="f">false $i</booleanList></setup><p name="p"><boolean>$b elementof $l</boolean>|<boolean>$b elementof $f</boolean>|<boolean>$b notelementof $f</boolean>|<boolean>true elementof $l</boolean>|<boolean>$b elementof $l and $b</boolean></p>"#,
    );
    assert_eq!(text(&doc.unwrap(), "p"), "true|false|true|true|true");
}

#[test]
fn a_text_of_a_repeat_leaves_out_an_iteration_that_shows_nothing() {
    // No item (VALUES-1.7).
    let mut doc = load(
        r#"<mathInput name="n" prefill="3"/><setup><repeatForSequence name="r" length="3" valueName="v"><conditionalContent><case condition="$v>1"><text>a$v</text></case></conditionalContent></repeatForSequence><repeatForSequence name="m" length="$n" valueName="v"><conditionalContent><case condition="$v>1"><math>$v x</math></case></conditionalContent></repeatForSequence></setup><p name="p"><text>$r</text>|<text>x $r</text>|<text>$m</text></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "a2, a3|x a2, a3|2 x, 3 x");
    type_into(&mut doc, "n", "2");
    assert_eq!(text(&doc, "p"), "a2, a3|x a2, a3|2 x");
}

#[test]
fn past_the_end_of_an_operators_results_nothing_is_hidden_or_not() {
    // #4378.
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><setup><cumulativeSum name="c"><sequence length="$n"/></cumulativeSum></setup><p name="p">$c[1].hidden|$c[2].hidden</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false|false");
    type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "p"), "false|＿");
}
