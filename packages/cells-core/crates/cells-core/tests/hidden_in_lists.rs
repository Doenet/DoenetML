//! What is hidden inside a list, a `<sort>` or a `<shuffle>` is not drawn
//! there, whatever holds it: a group, a repeat, a collect, or a conditional
//! of one case or several (LISTS-1.5, INHERITANCE-2.4).

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

fn shows(items: &str, shown: &str) {
    for list in [r#"list type="number""#, "sort", "shuffle"] {
        let tag = list.split(' ').next().unwrap();
        let src = format!(
            r#"<setup><group name="g"><number>1</number></group></setup><p name="p"><{list}>{items} <number>3</number></{tag}></p>"#
        );
        let doc = load(&src).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{src}");
        // The view reads only what the pruned load keeps.
        cells_core::testing::views_agree(&load_unpruned(&src).unwrap(), &doc).unwrap();
    }
}

#[test]
fn a_hidden_thing_among_items_is_not_drawn() {
    for hidden in [
        "<number hide>1</number>",
        "<group hide><number>1</number></group>",
        r#"<repeat hide for="1 2" valueName="v"><number>$v</number></repeat>"#,
        r#"<collect hide componentType="number" from="$g"/>"#,
        r#"<conditionalContent hide condition="true"><number>1</number></conditionalContent>"#,
        r#"<conditionalContent hide><case condition="true"><number>1</number></case><else><number>2</number></else></conditionalContent>"#,
        r#"<conditionalContent><case condition="true"><number hide>1</number></case></conditionalContent>"#,
        r#"<conditionalContent><case condition="true"><number hide>1</number></case><else><number>2</number></else></conditionalContent>"#,
        r#"<conditionalContent><case condition="true"><group hide><number>1</number></group></case></conditionalContent>"#,
    ] {
        shows(hidden, "3");
    }
}

/// The hide of the case shown, not of another.
#[test]
fn a_hide_in_a_case_counts_while_the_case_is_shown() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="1"/><p name="p"><list type="number"><conditionalContent><case condition="$k = 1"><number hide>1</number></case><else><number>2</number></else></conditionalContent> <number>3</number></list></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3");
    type_into(&mut doc, "k", "2");
    assert_eq!(text(&doc, "p"), "2, 3");
    type_into(&mut doc, "k", "1");
    assert_eq!(text(&doc, "p"), "3");
}

/// A list holding a repeat before other items reads each entry as itself in
/// a text, where each showed as the item at its place.
#[test]
fn a_text_of_a_list_with_a_repeat_in_it_has_each_entry() {
    let doc = load(
        r#"<p><list name="l" type="number"><repeat for="1 2 7" valueName="v"><number>$v</number></repeat><number>3</number> 4</list></p><p name="p"><text>$l</text></p><choiceInput><choice name="k"><list type="number"><repeat for="1 2" valueName="v"><number>$v</number></repeat><number>3</number></list></choice></choiceInput><p name="q">$k.text</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 2, 7, 3, 4");
    assert_eq!(text(&doc, "q"), "1, 2, 3");
}

/// A choice's text is what the choice shows: what a repeat hides, with it or
/// by an item's own, is not in it (LISTS-1.5, #4502).
#[test]
fn a_choices_text_leaves_out_what_a_repeat_hides() {
    for (list, items, shown) in [
        (
            "list",
            r#"<repeat hide for="1 2" valueName="v"><number>$v</number></repeat><number>3</number>"#,
            "3",
        ),
        (
            "sort",
            r#"<repeat hide for="1 2" valueName="v"><number>$v</number></repeat><number>3</number>"#,
            "3",
        ),
        (
            "list",
            r#"<repeat for="1 2" valueName="v"><number hide="$v=1">$v</number></repeat><number>3</number>"#,
            "2, 3",
        ),
        (
            "sort",
            r#"<repeat for="1 2" valueName="v"><number hide="$v=1">$v</number></repeat><number>3</number>"#,
            "2, 3",
        ),
        (
            "list",
            r#"<number hide>1</number><repeat for="1 2" valueName="v"><number>$v</number></repeat>"#,
            "1, 2",
        ),
        (
            "sort",
            r#"<repeat for="1 2" valueName="v"><number>$v</number></repeat><number>3</number>"#,
            "1, 2, 3",
        ),
    ] {
        let of = if list == "list" {
            r#" type="number""#
        } else {
            ""
        };
        let doc = load(&format!(
            r#"<choiceInput><choice name="k"><{list}{of}>{items}</{list}></choice></choiceInput><p name="p">$k.text</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shown, "{list} {items}");
    }
}

/// A reference to an entry of a hidden list shows it (INHERITANCE-2.4), in
/// a sort too.
#[test]
fn a_reference_to_an_entry_of_a_hidden_list_is_drawn_in_a_sort() {
    let doc = load(
        r#"<setup><shuffle name="sh"><mathList hide>1</mathList><number>7</number></shuffle></setup><p name="p"><sort>$sh[1] $sh[2]</sort></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1, 7");
}

/// A reference to an entry shows it though what holds it in the list is
/// hidden (INHERITANCE-2.4), whatever else reads the list; and a text of a
/// list is its value, the hidden entries included (LISTS-1.5).
#[test]
fn an_entry_named_and_a_text_of_the_list_keep_what_is_hidden() {
    for item in [
        r#"<conditionalContent hide condition="true"><number>1</number></conditionalContent>"#,
        "<group hide><number>1</number></group>",
    ] {
        for (list, tag) in [(r#"list type="number""#, "list"), ("sort", "sort")] {
            let src = format!(
                r#"<p><{list} name="l">{item} <number>3</number></{tag}></p><p name="p">$l|<text>$l</text>|$l[1]|$l[2]</p>"#
            );
            assert_eq!(text(&load(&src).unwrap(), "p"), "3|1, 3|1|3", "{src}");
        }
    }
    let doc = load(
        r#"<p><sort name="s"><number hide>1</number><repeat hide for="2" valueName="v"><number>$v</number></repeat><number>3</number></sort></p><p name="p">$s|<text>$s</text></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3|1, 2, 3");
}
