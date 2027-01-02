//! A property named is read as what it is: the count of a list of texts a
//! number (LISTS-2.3), and a math's `value` the math, in a coordinate as
//! well (LISTS-1.2).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

#[test]
fn the_count_of_a_list_of_texts_is_a_number() {
    let doc = load(
        r#"<setup><list type="text" name="x">red blue</list><list type="text" name="y">a b</list></setup><p name="p"><boolean>$x.numItems = 2</boolean> <boolean>$x.numItems != 2</boolean> <boolean>$x.numItems > 1</boolean> <boolean>$x.numItems + 1 = 3</boolean> <boolean>$x.numItems = $y.numItems</boolean> <boolean>$x = $y</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "true false true true true false");
}

#[test]
fn the_value_of_a_math_is_a_coordinate() {
    let doc = load(
        r#"<setup><math name="m">a+1</math><math name="n">2</math><mathInput name="i" prefill="b"/></setup><graph><point name="A" x="$m.value" y="$n.value"/><point name="B">($i.value, 1)</point></graph><p name="p">$A.x, $A.y, $B.x</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "a + 1, 2, b");
}
