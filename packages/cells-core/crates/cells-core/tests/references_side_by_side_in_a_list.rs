//! In a list of numbers or maths split by spaces, two references with no
//! space between them are one entry, their product, as a reference beside
//! text is part of its entry (LISTS-1.6, #4885); with a space they are
//! two. In an operator each is an operand of its own, and in a list of
//! other values each is an entry of its own.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn two_references_with_no_space_are_one_entry_of_a_list_of_numbers() {
    let src = r#"<number name="a">10</number> <number name="b">3</number>
    <numberList name="l">$a$b 7</numberList><list name="m" type="number">$a$b 7</list>
    <p name="p">$l|$m|$l.numItems $l[2]</p>
    <p name="q"><list type="number">$a $b</list>|<list type="number">2$a $a</list>|<sum>$a$b</sum>|<list>$a$b</list></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "p"), "30, 7|30, 7|2 7");
    assert_eq!(common::text(&doc, "q"), "10, 3|20, 10|13|30");
}

#[test]
fn in_a_list_of_other_values_each_reference_is_its_own_entry() {
    let src = r#"<text name="s">hi</text><point name="P">(1,2)</point><point name="Q">(3,4)</point>
    <boolean name="b">true</boolean>
    <p name="p"><list type="text">$s$s c</list>|<list type="point">$P$Q</list>|<list type="boolean">$b$b</list></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "hi, hi, c|(1, 2), (3, 4)|true, true"
    );
}
