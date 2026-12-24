//! A choice's text leaves out what is hidden in it, as a paragraph does:
//! an entry of a list, a component written hidden, and a reference to one
//! (LISTS-1.5, INHERITANCE-2.4, #4278).

mod common;

use cells_core::testing::test_utils::load;

const SETUP: &str = r#"<setup>
    <list name="tl" type="text" hide><text>q</text></list>
    <section name="s"><text>q</text></section>
    <group name="g" hide><text>q</text></group>
    <sequence name="seq" hide from="1" to="2"/>
    <repeatForSequence name="rs" hide from="1" to="2" valueName="v">$v</repeatForSequence>
    <text name="z" hide>q</text>
</setup><collect name="c" hide componentType="text" from="$s"/>"#;

/// The text of a choice holding `content` and ` r`.
fn choice_text(content: &str) -> String {
    let doc = load(&format!(
        r#"{SETUP}<choiceInput><choice name="h">{content} r</choice></choiceInput><p name="p">$h.text</p>"#
    ))
    .unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn what_is_hidden_in_a_choice_and_a_reference_to_it_are_left_out_of_its_text() {
    for hidden in [
        "<group hide><text>q</text></group>",
        "<group hide><sequence from=\"1\" to=\"2\"/></group>",
        "<list type=\"point\" hide>(1,2)</list>",
        "<list type=\"text\"><text hide>q</text></list>",
        "<collect hide componentType=\"text\" from=\"$s\"/>",
        "<sort hide>2 1</sort>",
        "<list extend=\"$tl\"/>",
        "<text extend=\"$z\"/>",
        "<list type=\"text\"><text extend=\"$z\"/></list>",
        "$tl",
        "$g",
        "$seq",
        "$rs",
        "$z",
        "$c",
    ] {
        assert_eq!(choice_text(hidden), " r", "{hidden}");
    }
}

#[test]
fn a_part_of_what_is_hidden_is_kept_in_a_choice_s_text() {
    for shown in [
        "$tl[1]",
        "$z.value",
        "<list extend=\"$tl\" hide=\"false\"/>",
    ] {
        assert_eq!(choice_text(shown), "q r", "{shown}");
    }
}

#[test]
fn an_entry_and_a_list_are_left_out_of_a_choice_s_text_as_their_hide_changes() {
    let mut doc = load(
        r#"<booleanInput name="h"/><list name="tl" type="text"><text hide="$h">a</text><text>b</text></list>
        <list name="wl" type="number" hide="$h">1 2</list>
        <choiceInput><choice name="c1">$tl</choice><choice name="c2">$wl r</choice><choice name="c3"><list type="number"><number>1</number><number hide="$h">2</number></list></choice></choiceInput>
        <p name="p">$c1.text|$c2.text|$c3.text</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "a, b|1, 2 r|1, 2");
    common::set(&mut doc, "h", "value", 1.0);
    assert_eq!(doc.rendered_text(p), "b| r|1");
    common::set(&mut doc, "h", "value", 0.0);
    assert_eq!(doc.rendered_text(p), "a, b|1, 2 r|1, 2");
}

/// A `<text>` of a list reads its value, which holds its hidden entries.
#[test]
fn a_text_of_a_list_keeps_its_hidden_entry() {
    let doc = load(
        r#"<list name="l"><number hide>1</number><number>2</number></list><p name="p"><text>$l</text>|<text>$l!</text></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "1, 2|1, 2!");
}

/// A sort's text leaves out what is hidden by the order it shows.
#[test]
fn a_reference_to_a_sort_in_a_choice_hides_by_its_own_order() {
    let doc = load(
        r#"<sort name="so"><number>5</number><number hide>2</number><number>3</number></sort><choiceInput><choice name="ch">$so</choice></choiceInput><p name="p">$ch.text</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "3, 5");
}
