//! An attribute that gives a module's attribute its content is read where
//! it is written, from the module's parent: an expression's references and
//! an evaluation's function too, not what the module holds under those
//! names (ADR 0117, NAMES-1.6, #5761).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn an_expression_and_an_evaluation_read_names_beside_the_module() {
    let doc = load(
        r#"<setup><module name="g"><moduleAttributes><number name="xmin">-10</number><number name="xmax">10</number></moduleAttributes><setup><number name="w">100</number><number name="i">1</number><function name="f">x+100</function></setup><p name="p">$xmin, $xmax</p></module></setup>
        <section name="A"><setup><math name="xmax">4</math><number name="w">-5</number></setup><module name="m" copy="$g" xmin="$w" xmax="$xmax"/><module name="m2" copy="$g" xmin="-$xmax" xmax="$w+20"/></section>
        <section name="B"><setup><list type="number" name="xmin">7 8 9</list><number name="i">3</number><function name="f">x^2</function></setup><module name="m" copy="$g" xmin="$xmin[$i]" xmax="$$f(3)"/></section>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "A.m.p"), "-5, 4");
    assert_eq!(text(&doc, "A.m2.p"), "-4, 15");
    assert_eq!(text(&doc, "B.m.p"), "9, 9");
}
