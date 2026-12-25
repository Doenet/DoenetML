//! A `<list>` whose one item is a math, or a tag that makes several values
//! (LISTS-1.7, LISTS-2.5, count.items).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

fn shows(src: &str, want: &str) {
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), want, "{src}");
    }
}

/// A math whose value is a list is one entry, alone too (#4441).
#[test]
fn a_math_whose_value_is_a_list_counts_once() {
    shows(
        r#"<setup><convertSetToList name="lm">{1, 2, 3}</convertSetToList><list name="a" type="math">$lm</list><list name="b" type="math">$lm 5</list></setup><p name="p"><count>$a</count>|<count>$b</count>|<count><list type="math">$lm</list></count></p>"#,
        "1|2|1",
    );
}

/// A sequence, a sort, a shuffle or a chooser written alone in a list is
/// its items, as beside others and as by a reference.
#[test]
fn a_tag_of_several_values_alone_is_its_items() {
    for (item, want) in [
        (r#"<sequence to="4"/>"#, "4|4|2|1, 2, 3, 4"),
        (
            r#"<sequence type="letters" from="a" to="c"/>"#,
            "3|3|b|a, b, c",
        ),
        (
            r#"<sequence type="math" from="x" step="x" length="3"/>"#,
            "3|3|2 x|x, 2 x, 3 x",
        ),
        ("<split>x+1</split>", "3|3|+|x, +, 1"),
        ("<sort>3 1 2</sort>", "3|3|2|1, 2, 3"),
        ("<sort>b a</sort>", "2|2|b|a, b"),
        (r#"<shuffle type="text">a a</shuffle>"#, "2|2|a|a, a"),
        (
            r#"<repeat for="1 2 3" valueName="v"><number>$v</number></repeat>"#,
            "3|3|2|1, 2, 3",
        ),
    ] {
        shows(
            &format!(
                r#"<setup><list name="d">{item}</list></setup><p name="p"><count>$d</count>|$d.numItems|$d[2]|$d</p>"#
            ),
            want,
        );
    }
}

/// One whose length a value gives follows it, and a shuffle of points is
/// counted.
#[test]
fn the_count_follows() {
    let src = r#"<setup><mathInput name="n" prefill="3"/><list name="d"><sequence to="$n"/></list><list name="s"><shuffle><point>(1,2)</point><point>(1,2)</point></shuffle></list></setup><p name="p"><count>$d</count>|<sum>$d</sum>|<count>$s</count>|$s.numItems</p>"#;
    shows(src, "3|6|2|2");
}
