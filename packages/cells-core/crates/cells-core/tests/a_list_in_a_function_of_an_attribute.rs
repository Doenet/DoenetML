//! A list in a function's parentheses is its items there (LISTS-2.9), in a
//! number an attribute writes and in a condition as in a `<number>`.

use cells_core::testing::test_utils::load;

mod common;
use common::{text, type_into};

const LISTS: [&str; 4] = [
    r#"<numberList name="l">3 1 2</numberList>"#,
    r#"<sort name="l">3 1 2</sort>"#,
    r#"<repeat name="l" for="1 2 3" valueName="v"><number>$v</number></repeat>"#,
    r#"<group name="g"><number>1</number><number>3</number><number>2</number></group><collect name="l" componentType="number" from="$g"/>"#,
];

#[test]
fn a_list_in_a_function_of_a_number_an_attribute_writes() {
    for list in LISTS {
        for (reads, shown) in [
            (r#"<sequence from="1" to="max($l)"/>"#, "1, 2, 3"),
            (r#"<graph name="G" xMax="sum($l)+1"/>$G.xMax"#, "7"),
            (r#"<list type="number">max($l) sum($l)</list>"#, "3, 6"),
            (r#"<boolean>max($l) = 3</boolean>"#, "true"),
            (r#"<boolean>max($l) < 3</boolean>"#, "false"),
            (
                r#"<conditionalContent condition="max($l)=3">a</conditionalContent>"#,
                "a",
            ),
        ] {
            let source = format!(r#"<setup>{list}</setup><p name="p">{reads}</p>"#);
            let doc = load(&source).unwrap();
            assert_eq!(text(&doc, "p").trim(), shown, "{source}");
        }
    }
}

/// It follows what a reader enters.
#[test]
fn a_collect_of_inputs_in_an_attribute_is_live() {
    let mut doc = load(
        r#"<group name="g"><mathInput prefill="2"/><mathInput name="m" prefill="1"/></group><collect name="c" componentType="mathInput" from="$g"/>
        <p name="p"><sequence to="max($c)"/> <boolean>max($c) = 3</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 2 false");
    type_into(&mut doc, "m", "3");
    assert_eq!(text(&doc, "p"), "1, 2, 3 true");
}

/// An award's credit.
#[test]
fn a_list_in_an_awards_credit() {
    let mut doc = load(
        r#"<setup><numberList name="l">3 1 2</numberList></setup><mathInput name="m"/><answer name="a"><award credit="max($l)/6"><when>$m = 3</when></award></answer><p name="p">$a.creditAchieved</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "m", "3");
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(text(&doc, "p"), "0.5");
}
