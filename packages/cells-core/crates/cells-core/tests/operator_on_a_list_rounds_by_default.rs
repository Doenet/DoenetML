//! What an operator makes of a list's entries shows by its own settings, not
//! the list's, which is no one value; one value's settings go with it
//! (INHERITANCE-1.8, VALUES-2.1).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn an_operator_on_a_list_rounds_by_default() {
    let src = r#"<setup><list name="l" displayDigits="2">3.14159 2.71828</list><list name="j" type="number" displayDigits="2">3.14159 2.71828</list><sequence name="q" from="1.2345" to="2.2345" displayDigits="2"/><number name="n" displayDigits="2">3.14159</number></setup>
        <p name="p"><sum>$l</sum>|<sum>$j</sum>|<max>$j</max>|<mean>$q</mean>|<sum><list displayDigits="2">3.14159 2.71828</list></sum>|<sum displayDigits="4">$l</sum></p>
        <p name="one"><sum>$n</sum>|<abs>$n</abs>|<math>$n</math>|<sum>$l[1]</sum></p>
        <p name="lists">$l|<list>$l</list>|<list extend="$l"/></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "5.86|5.86|3.14|1.73|5.86|5.86");
        assert_eq!(text(&doc, "one"), "3.1|3.1|3.1|3.1");
        assert_eq!(text(&doc, "lists"), "3.1, 2.7|3.1, 2.7|3.1, 2.7");
    }
}

#[test]
fn a_draw_of_one_number_keeps_its_settings() {
    let doc = cells_core::testing::test_utils::load(
        r#"<setup><selectRandomNumbers name="a" type="discreteUniform" from="12.3456" to="12.3456" displayDigits="3"/><sampleRandomNumbers name="c" type="discreteUniform" from="12.3456" to="12.3456" displayDecimals="3"/></setup><p name="z"><number>$a</number>|<number>$c</number></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("z").unwrap()),
        "12.3|12.346"
    );
}
