//! A copy or an extend of what an `addChildren` adds to, and of the button
//! that adds (callAction.add-children, ADR 0138, COPIES-1.10).

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

fn press(doc: &mut Document, name: &str) {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"));
    doc.act(c, "trigger", &[]);
    assert_eq!(reference::check(doc), None);
}

fn counts(doc: &Document) -> String {
    common::text(doc, "n")
}

#[test]
fn an_extend_of_the_target_shows_what_is_added_and_a_copy_does_not() {
    let src = r#"<section name="s"><p>a</p></section><section name="e" extend="$s"/><section name="c" copy="$s"/>
        <callAction name="add" target="$s" actionName="addChildren"><label>add</label><p>b</p></callAction>
        <p name="n"><collect componentType="p" from="$s"/>|<collect componentType="p" from="$e"/>|<collect componentType="p" from="$c"/></p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(counts(&doc), "a|a|a");
    press(&mut doc, "add");
    assert_eq!(counts(&doc), "ab|ab|a");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(counts(&fresh), "ab|ab|a");
}

/// A container holding both the target and the button: a copy's button adds
/// to the copy, an extend's to the one target both show, and what is added
/// reads the names of where it is.
#[test]
fn a_copied_button_adds_to_its_own_target() {
    let mut doc = load(
        r#"<group name="g"><mathInput name="mi" prefill="b"/><section name="s"><p>a</p></section>
        <callAction name="add" target="$s" actionName="addChildren"><label>add</label><p>$mi</p></callAction>
        <callAction name="del" target="$s" actionName="deleteChildren"><label>del</label></callAction></group>
        <group name="c" copy="$g"/><group name="e" extend="$g"/>
        <p name="n"><collect componentType="p" from="$g.s"/>|<collect componentType="p" from="$c.s"/>|<collect componentType="p" from="$e.s"/></p>"#,
    )
    .unwrap();
    common::type_into(&mut doc, "c.mi", "z");
    press(&mut doc, "c.add");
    assert_eq!(counts(&doc), "a|az|a");
    press(&mut doc, "e.add");
    assert_eq!(counts(&doc), "ab|az|ab");
    press(&mut doc, "g.add");
    assert_eq!(counts(&doc), "abb|az|abb");
    press(&mut doc, "e.del");
    press(&mut doc, "c.del");
    assert_eq!(counts(&doc), "ab|a|ab");
}

/// A copy or an extend of a button acts on its source's target, unless it
/// writes its own.
#[test]
fn a_copy_of_a_button_acts_as_it_does() {
    let mut doc = load(
        r#"<section name="s"><p>a</p></section><section name="q"><p>a</p></section>
        <callAction name="add" target="$s" actionName="addChildren"><label>add</label><p>b</p></callAction>
        <callAction name="del" target="$s" actionName="deleteChildren"><label>del</label></callAction>
        <callAction name="a2" copy="$add"/><callAction name="a3" extend="$add"/><callAction name="a4" copy="$add" target="$q"/>
        <callAction name="d2" copy="$del"/><callAction name="d3" extend="$d2"/><callAction name="d4" copy="$del" target="$q"/>
        <p name="n"><collect componentType="p" from="$s"/></p>"#,
    )
    .unwrap();
    for (name, shows) in [
        ("add", "ab"),
        ("a2", "abb"),
        ("a3", "abbb"),
        ("a4", "abbb"),
        ("d4", "abbb"),
        ("d2", "abb"),
        ("d3", "ab"),
        ("del", "a"),
    ] {
        press(&mut doc, name);
        assert_eq!(counts(&doc), shows, "{name}");
    }
}

/// Two adders of one target: their children keep the order of the presses,
/// a delete takes the last added whichever added it, and a reload and a
/// copy of the container keep the order (#5416, ADR 0138).
#[test]
fn two_adders_children_keep_the_order_of_the_presses() {
    let src = r#"<group name="g"><section name="s"><p>a</p></section>
        <callAction name="add" target="$s" actionName="addChildren"><label>add</label><p>b</p></callAction>
        <callAction name="add2" target="$s" actionName="addChildren"><label>add2</label><p>c</p></callAction>
        <callAction name="del" target="$s" actionName="deleteChildren"><label>del</label></callAction></group>
        <group name="e" extend="$g"/>
        <p name="n"><collect componentType="p" from="$g.s"/>|<collect componentType="p" from="$e.s"/></p>"#;
    let mut doc = load(src).unwrap();
    press(&mut doc, "add");
    press(&mut doc, "add2");
    press(&mut doc, "add");
    assert_eq!(counts(&doc), "abcb|abcb");
    press(&mut doc, "del");
    assert_eq!(counts(&doc), "abc|abc");
    press(&mut doc, "add2");
    press(&mut doc, "e.add2");
    assert_eq!(counts(&doc), "abccc|abccc");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(counts(&fresh), "abccc|abccc");
    press(&mut fresh, "del");
    press(&mut fresh, "del");
    press(&mut fresh, "del");
    assert_eq!(counts(&fresh), "ab|ab");
    press(&mut fresh, "add2");
    assert_eq!(counts(&fresh), "abc|abc");
}
