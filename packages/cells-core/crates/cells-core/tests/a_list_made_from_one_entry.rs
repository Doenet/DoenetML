//! `<list extend="$a[2]"/>` of a list of objects or content is the list of
//! that item, with its tag's type (LISTS-2.5, TYPES-2.1, #5320).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn an_extend_of_an_entry_has_its_tag_s_type() {
    let doc = load(
        r#"<list name="a"><atom symbol="H"/><atom symbol="C"/></list><list name="c"><p>one</p><p>two</p></list>
        <p name="p"><list name="x" extend="$a[2]"/> $x.numItems $x[1].name</p>
        <list name="y" extend="$c[2]"/><p name="q">$y.numItems $y[1].text</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), r"\text{C} 1 Carbon");
    assert_eq!(text(&doc, "q"), "1 two");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// What it extends comes before what is written in it (REFERENCES-1.9).
#[test]
fn what_is_written_follows_what_it_extends() {
    let doc = load(
        r#"<list name="a"><atom symbol="H"/><atom symbol="C"/></list>
        <p name="p"><list name="x" extend="$a[2]"><atom symbol="O"/></list> $x[1].name $x[2].name</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), r"\text{C}, \text{O} Carbon Oxygen");
}

/// A name the cases of a conditional declare has its own list in each
/// (#3840).
#[test]
fn a_name_in_cases_is_no_one_component() {
    let doc = load(
        r#"<booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><repeat name="x" for="1 2" valueName="v"><p>para $v</p></repeat></case><else><repeat name="x" for="3" valueName="v"><p>para $v</p></repeat></else></conditionalContent>
        <list name="l" extend="$cc.x"/><p name="p">$l[2].text, $l.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "para 2, 2");
}
