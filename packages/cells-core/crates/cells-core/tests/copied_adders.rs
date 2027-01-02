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

/// Each addition is told from the others however many there are: what one
/// adder added stays, with the values it was made with, when another adds
/// (#6021).
#[test]
fn many_additions_of_two_adders_keep_their_values() {
    let src = r#"<number name="a">0</number><p name="n"></p>
        <updateValue name="c" target="$a" newValue="$a+1"/>
        <callAction actionName="addChildren" target="$n" triggerWith="$c"> <number copyWithState="$a"/></callAction>
        <updateValue name="d" target="$a" newValue="$a+1"/>
        <callAction actionName="addChildren" target="$n" triggerWith="$d"> <number copyWithState="$a"/>d</callAction>
        <callAction name="del" actionName="deleteChildren" target="$n" number="58"/>"#;
    let mut doc = load(src).unwrap();
    let shows = |doc: &Document| counts(doc).split_whitespace().collect::<String>();
    let mut made = Vec::new();
    for k in 1..=60 {
        let second = k > 40 && k % 3 == 0;
        press(&mut doc, if second { "d" } else { "c" });
        made.push(format!("{k}{}", if second { "d" } else { "" }));
    }
    assert_eq!(shows(&doc), made.join(","));
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(shows(&fresh), made.join(","));
    press(&mut fresh, "del");
    press(&mut fresh, "d");
    assert_eq!(shows(&fresh), "1,2,61d");
}

/// A button copied without its target adds to it what the copy holds, in
/// the order of the presses, and a copy of the copy its own; an extend of
/// the target shows each (COPIES-1.4, #6016).
#[test]
fn a_button_copied_without_its_target_adds_the_copys_values() {
    let src = r#"<p name="n">a</p>
        <module name="s"><moduleAttributes><number name="m">1</number></moduleAttributes>
        <number name="k">3</number><updateValue name="u" target="$k" newValue="$k+1"/>
        <callAction name="add" actionName="addChildren" target="$n" triggerWith="$u">;<number copyWithState="$k"/>:$m</callAction></module>
        <module name="c" copy="$s" m="7"/><module name="d" copy="$c"/><module name="e" extend="$s"/>
        <p name="x" extend="$n"/>"#;
    let mut doc = load(src).unwrap();
    let steps = [
        ("s.u", "a;4:1"),
        ("c.u", "a;4:1, ;4:7"),
        ("c.u", "a;4:1, ;4:7, ;5:7"),
        ("d.u", "a;4:1, ;4:7, ;5:7, ;4:7"),
        ("e.u", "a;4:1, ;4:7, ;5:7, ;4:7, ;5:1"),
    ];
    for (name, shows) in steps {
        press(&mut doc, name);
        assert_eq!(counts(&doc), shows, "{name}");
        assert_eq!(common::text(&doc, "x"), shows, "{name}, in the extend");
    }
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(counts(&fresh), "a;4:1, ;4:7, ;5:7, ;4:7, ;5:1");
    press(&mut fresh, "c.u");
    assert_eq!(counts(&fresh), "a;4:1, ;4:7, ;5:7, ;4:7, ;5:1, ;6:7");
}

/// The same in a copy of what holds the target and a copied button.
#[test]
fn a_copied_button_in_a_copied_container_adds_to_its_target() {
    let mut doc = load(
        r#"<group name="o"><p name="q">a</p>
        <section name="s"><number name="k">3</number><callAction name="add" actionName="addChildren" target="$q">;<number copy="$k"/></callAction><updateValue name="u" target="$k" newValue="$k+1"/></section>
        <section name="c" copy="$s"/></group><group name="o2" copy="$o"/><p name="n">$o.q|$o2.q</p>"#,
    )
    .unwrap();
    press(&mut doc, "o.c.add");
    press(&mut doc, "o2.c.add");
    press(&mut doc, "o2.s.add");
    assert_eq!(counts(&doc), "a;3|a;3, ;3");
}

/// What is added reads the names of where the button is, not of where its
/// target is.
#[test]
fn what_is_added_reads_the_names_around_its_button() {
    let mut doc = load(
        r#"<section name="t"><number name="k">100</number><p name="n">a</p></section>
        <section name="s"><number name="k">3</number><callAction name="add" actionName="addChildren" target="$t.n">;$k</callAction></section>"#,
    )
    .unwrap();
    press(&mut doc, "s.add");
    assert_eq!(common::text(&doc, "t.n"), "a;3");
}

/// A `hide` written on a copy of what a copied container holds hides it, in
/// what the page is sent too (INHERITANCE-1.12, #6004).
#[test]
fn a_hidden_child_added_in_a_copied_container_is_not_drawn() {
    use cells_core::api::Element;
    use cells_core::view::{DisplayFlags, View};
    for copy in [
        "copy",
        "copyWithState",
        "extend",
        "copyWithState hide=\"false\" copy",
    ] {
        let (copy, drawn) = match copy.split_once(" hide=\"false\"") {
            Some((copy, _)) => (format!("{copy}=\"$k\" hide=\"false\""), 1),
            None => (format!("{copy}=\"$k\" hide"), 0),
        };
        let src = format!(
            r#"<module name="m"><setup><number name="k">3</number></setup><graph name="g"/>
            <callAction name="add" actionName="addChildren" target="$g"><number {copy}/><point>(1,2)</point></callAction></module>
            <module name="c" copy="$m"/>"#
        );
        let mut doc = load(&src).unwrap();
        press(&mut doc, "c.add");
        let root = View::new(&doc, DisplayFlags::default(), Default::default()).tree(&doc);
        let count = |tag: &str| {
            (root.elements.values())
                .filter(|e| matches!(e, Element::Component { component_type, .. } if component_type == tag))
                .count()
        };
        assert_eq!((count("number"), count("point")), (drawn, 1), "{src}");
    }
}
