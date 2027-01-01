//! A `<text>` whose whole content is one list passes a change on to it,
//! each item its part, split at the commas outside brackets. The list is
//! set as a whole: another count, or a part an item can't take, changes
//! nothing (text.change, INTERACTION-1.3, #5598).

mod common;

use cells_core::testing::test_utils::load;
use common::set;

/// What the text holds after each of `typed` in an input bound to it, and
/// whether the input is told it can never change.
fn after(list: &str, typed: &[&str]) -> (Vec<String>, bool) {
    let mut doc = load(&format!(
        r#"{list}<text name="t">$l</text><textInput name="ti">$t</textInput>"#
    ))
    .unwrap();
    let never = (doc.diagnostics().iter()).any(|d| d.code == "cells-request-lands-nowhere");
    let shown = typed
        .iter()
        .map(|text| {
            let id = doc.typed_text(text);
            set(&mut doc, "ti", "value", id);
            doc.text_value(doc.cell("t", "value").unwrap()).to_string()
        })
        .collect();
    (shown, never)
}

#[test]
fn each_item_takes_its_part_or_none_does() {
    for (list, steps) in [
        (
            r#"<list name="l" type="text">a b</list>"#,
            &[("c, d", "c, d"), ("e", "c, d"), ("(f,g), h", "(f,g), h")][..],
        ),
        (
            r#"<list name="l" type="text">a</list>"#,
            &[("c", "c"), ("d, e", "c")],
        ),
        (
            r#"<list name="l" type="number">1 2</list>"#,
            &[
                ("5, 7", "5, 7"),
                ("a, 8", "5, 7"),
                ("8, a", "5, 7"),
                ("3, 1/2", "3, 0.5"),
                ("6,", "3, 0.5"),
                ("", "3, 0.5"),
            ],
        ),
        (
            r#"<list name="l">x (1,2)</list>"#,
            &[("y, (3,4)", "y, (3, 4)"), ("z", "y, (3, 4)")],
        ),
        // Through what the items are written from.
        (
            r#"<text name="x">a</text><list name="l" type="text">$x <text>b</text></list>"#,
            &[("d, e", "d, e")],
        ),
        // One that can't change, and then none does.
        (
            r#"<list name="l" type="number">1 <number fixed>2</number></list>"#,
            &[("5, 3", "1, 2")],
        ),
        (
            r#"<list name="l" type="text">a <text fixed>b</text></list>"#,
            &[("c, d", "a, b")],
        ),
    ] {
        let typed: Vec<&str> = steps.iter().map(|s| s.0).collect();
        let want: Vec<&str> = steps.iter().map(|s| s.1).collect();
        assert_eq!(
            after(list, &typed),
            (
                want.iter().map(|s| s.to_string()).collect(),
                // A text the DoenetML fixes among its items: no entry can
                // ever land (INTERACTION-1.1, #3178).
                list.contains("<text fixed>")
            ),
            "{list}"
        );
    }
}

/// Two items written from one value: the first takes it, as in a list of
/// maths.
#[test]
fn the_first_of_two_items_from_one_value_sets_it() {
    let list = r#"<number name="n">3</number><list name="l" type="number">$n 2$n</list>"#;
    assert_eq!(after(list, &["5, 6"]).0, ["5, 10"]);
}

#[test]
fn a_list_that_never_changes_is_told_at_the_input() {
    for list in [
        r#"<list name="l" type="text" fixed>a b</list>"#,
        r#"<sequence name="l" length="2"/>"#,
        r#"<sequence name="s" length="2"/><list name="l">$s</list>"#,
    ] {
        let (shown, never) = after(list, &["5, 6"]);
        assert!(never, "{list}");
        assert_ne!(shown, ["5, 6"], "{list}");
    }
}
