//! A copy of a list that is itself a copy of a list of another type holds
//! that list's entries as they are when it is made (COPIES-1.5), beside
//! entries of its own.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_change_to_the_copied_list_does_not_reach_it() {
    let mut doc = load(
        r#"<point name="P">(1,2)</point><list name="e" extend="$P.xs"/>
           <list type="number" name="c" copy="$e"/><list type="number" name="d" copy="$c">7</list>
           <mathInput name="i" bindValueTo="$c[1]"/><p name="p">$P; $e; $c; $d</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "(1, 2); 1, 2; 1, 2; 1, 2, 7");
    common::set(&mut doc, "i", "value", 9.0);
    assert_eq!(common::text(&doc, "p"), "(1, 2); 1, 2; 9, 2; 1, 2, 7");
}
