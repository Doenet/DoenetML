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

#[test]
fn a_property_of_an_unordered_math_is_compared_in_order() {
    // A property is a new value (PROPERTIES-1.1, #4451).
    assert_eq!(
        shows(
            r#"<math name="m" unordered>(1,2)</math><p name="p"><boolean>$m = (2,1)</boolean> <boolean>$m.value = (2,1)</boolean> <boolean>$m.value = (1,2)</boolean></p>"#
        ),
        "true false true"
    );
}

#[test]
fn a_text_and_a_number_or_a_math_are_unequal() {
    // `!=` is the opposite of `=` (`boolean.compare-text`, #5153).
    let doc = load(
        r#"<setup><text name="t">hi</text><number name="n">3</number></setup><mathInput name="mi" prefill="x"><label>m</label></mathInput><p name="p"><boolean>$t = $n</boolean> <boolean>$t != $n</boolean> <boolean>$mi = $t</boolean> <boolean>$mi != $t</boolean></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(common::text(&doc, "p"), "false true false true");
}
