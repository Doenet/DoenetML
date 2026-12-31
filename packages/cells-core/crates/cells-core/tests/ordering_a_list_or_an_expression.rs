//! What an ordered comparison reads a side as: a list of one item is that
//! item, however its length is given (#5720), and an expression that
//! simplifies to a number is that number, written there or named (#3698).

mod common;

use cells_core::testing::test_utils::load;

fn shows(source: &str) -> String {
    common::text(&load(source).unwrap(), "p")
}

#[test]
fn a_list_of_one_item_is_that_item() {
    assert_eq!(
        shows(
            r#"<mathInput name="i" prefill="0"/><mathInput name="n" prefill="1"/><setup><sequence name="s" length="1"/><sequence name="t" length="$n"/></setup><p name="p"><boolean>$i &lt; $s</boolean> <boolean>$i &lt; $t</boolean> <boolean>$t &gt; $i</boolean> <boolean>$t &lt; $i</boolean></p>"#
        ),
        "true true true false"
    );
}

#[test]
fn an_expression_that_simplifies_to_a_number_is_that_number() {
    assert_eq!(
        shows(
            r#"<math name="m">5xy-5xy+9</math><p name="p"><boolean>5xy-5xy+9 &gt; 5</boolean> <boolean>5 &gt;= 5xy-5xy+9</boolean> <boolean>$m &gt; 5</boolean> <boolean>x &gt; 5</boolean></p>"#
        ),
        "true false true false"
    );
}
