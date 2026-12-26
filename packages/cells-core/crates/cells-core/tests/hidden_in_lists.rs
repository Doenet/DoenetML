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
