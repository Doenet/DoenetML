//! A list an action writes as a whole, in a container that is copied or
//! extended (#5602, COPIES-1.1, INHERITANCE-2.4): the container loads, an
//! extend's list is the list it extends, a copy's a list of its own, each
//! with that list's settings, also for a list an `addChildren` adds.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::text;

fn act(doc: &mut Document, name: &str, action: &str) {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"));
    doc.act(c, action, &[]);
    assert_eq!(reference::check(doc), None);
}

fn quiet(doc: &Document, of: &str) {
    let mut ds = doc.diagnostics().iter();
    let found = ds.find(|d| !d.code.starts_with("doenet-a"));
    assert!(found.is_none(), "{of}: {found:?}");
}

#[test]
fn a_copied_button_adds_a_list_of_a_written_list() {
    for copy in ["copy", "extend", "copyWithState"] {
        for module in ["copy", "extend", "copyWithState"] {
            // An extend writes no `type` (LISTS-2.8).
            let ty = if copy == "extend" {
                ""
            } else {
                r#"type="number" "#
            };
            let src = format!(
                r#"<module name="m">
  <section name="g"><p>a</p></section>
  <list name="l" type="number">1 2</list>
  <updateValue name="u" target="$l" newValue="3 4"/>
  <callAction name="add" target="$g" actionName="addChildren">
    <label>add</label>
    <list name="s" {ty}{copy}="$l"/>
  </callAction>
</module>
<module name="m2" {module}="$m"/>"#
            );
            let of = format!("{copy} in {module}");
            let mut doc = load(&src).unwrap();
            quiet(&doc, &of);
            act(&mut doc, "m2.add", "trigger");
            assert_eq!(text(&doc, "m2.g"), "a1, 2", "{of}");
            act(&mut doc, "m2.u", "updateValue");
            act(&mut doc, "m2.add", "trigger");
            // A copy is what is written; an extend what the list holds now.
            let want = match copy {
                "copy" => "a1, 2, 1, 2",
                "extend" => "a3, 4, 3, 4",
                _ => "a1, 2, 3, 4",
            };
            assert_eq!(text(&doc, "m2.g"), want, "{of}");
            let original = if module == "extend" { want } else { "a" };
            assert_eq!(text(&doc, "m.g"), original, "{of}");
            let mut fresh = load(&src).unwrap();
            fresh.restore_state(&doc.save_state()).unwrap();
            assert_eq!(text(&fresh, "m2.g"), want, "{of}");
            assert_eq!(text(&fresh, "m.g"), original, "{of}");
        }
    }
}

#[test]
fn an_extended_section_holds_the_list_and_a_copied_one_its_own() {
    for (ty, items, set, shown, now) in [
        ("number", "1 2", "3 4 5", "1, 2", "3, 4, 5"),
        ("math", "x y", "a b c", "x, y", "a, b, c"),
        (
            "boolean",
            "true false",
            "false false true",
            "true, false",
            "false false true",
        ),
        ("text", "a b", "c d e", "a, b", "c d e"),
        (
            "point",
            "(1,2) (3,4)",
            "(5,6) (7,8) (9,1)",
            "(1, 2), (3, 4)",
            "(5, 6), (7, 8), (9, 1)",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<section name="s"><list name="l" type="{ty}">{items}</list><updateValue name="u" target="$l" newValue="{set}"/></section>
            <section name="t" extend="$s"/><section name="c" copy="$s"/>
            <p name="p">$s.l|$t.l|$c.l</p>"#
        ))
        .unwrap();
        quiet(&doc, ty);
        assert_eq!(text(&doc, "p"), format!("{shown}|{shown}|{shown}"), "{ty}");
        act(&mut doc, "t.u", "updateValue");
        let after = text(&doc, "p");
        let (first, rest) = after.split_once('|').unwrap();
        assert_eq!(rest, format!("{first}|{shown}"), "{ty}");
        assert_eq!(first.replace(',', ""), now.replace(',', ""), "{ty}");
        act(&mut doc, "c.u", "updateValue");
        assert_eq!(text(&doc, "p"), format!("{first}|{first}|{first}"), "{ty}");
    }
}

/// Each shows by the list's settings, and is hidden with it.
#[test]
fn the_list_of_a_copied_container_has_its_settings() {
    for (attr, want) in [
        (r#"displayDigits="2""#, "1.2, 2.3"),
        (r#"displayDecimals="1""#, "1.2, 2.3"),
        (r#"maxNumber="1""#, "1.23"),
        ("hide", ""),
    ] {
        let doc = load(&format!(
            r#"<section name="s"><list name="l" type="number" {attr}>1.2345 2.3456</list><updateValue target="$l" newValue="3"/></section>
            <section name="t" extend="$s"/><section name="c" copy="$s"/>
            <list name="k" extend="$s.l"/><list name="j" copy="$s.l"/>
            <p name="p">$s.l|$t.l|$c.l|$k|$j</p>"#
        ))
        .unwrap();
        quiet(&doc, attr);
        assert_eq!(text(&doc, "p"), [want; 5].join("|"), "{attr}");
    }
}
