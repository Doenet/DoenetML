//! A container's `text` where it holds a group shown again (`$g`, an
//! extend or a copy of it): the group's content as it shows (#4178).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

/// The text of `p`, as `$p.text` reads it.
fn read(doc: &cells_core::Document) -> String {
    text(doc, "t")
}

#[test]
fn a_group_shown_again_is_its_content() {
    let l = r#"<list><math hide>q</math><math>r</math></list>"#;
    for (group, again, want) in [
        ("a", "$g", "[a]"),
        ("a<text hide>z</text><em>b</em>", "$g", "[ab]"),
        (l, "$g", "[r]"),
        ("$n", "$g", "[3]"),
        (
            "a<group><math>1</math><text hide>z</text></group>",
            "$g",
            "[a1]",
        ),
        ("a", r#"<group extend="$g"/>"#, "[a]"),
        ("a", r#"<group extend="$g"> more</group>"#, "[a more]"),
        ("a$n", r#"<group copy="$g"/>"#, "[a3]"),
    ] {
        let doc = load(&format!(
            r#"<number name="n">3</number><group name="g">{group}</group><p name="p">[{again}]</p><text name="t">$p.text</text>"#
        ))
        .unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"),
            "{group}"
        );
        assert_eq!(read(&doc), want, "{group} {again}");
    }
}

/// Hidden with its group, by a `hide` that follows an input too
/// (INHERITANCE-2.4), and by one in the group.
#[test]
fn a_hidden_group_shown_again_is_left_out() {
    let mut doc = load(
        r#"<booleanInput name="b"/><booleanInput name="c"/><group name="g" hide="$b">a<text hide="$c">z</text></group><p name="p">[$g]</p><text name="t">$p.text</text>"#,
    )
    .unwrap();
    assert_eq!(read(&doc), "[az]");
    set(&mut doc, "c", "value", 1.0);
    assert_eq!(read(&doc), "[a]");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(read(&doc), "[]");
}

/// In an iteration, a group from outside the repeat.
#[test]
fn a_group_from_outside_a_repeat_is_its_content() {
    let doc = load(
        r#"<group name="g">a<text>b</text></group><repeatForSequence name="r" from="1" to="2" valueName="k"><p name="p">$k$g</p><text name="t">$p.text</text></repeatForSequence>"#,
    )
    .unwrap();
    for k in 1..=2 {
        assert_eq!(text(&doc, &format!("r[{k}].t")), format!("{k}ab"));
    }
}

/// One that puts commas between its items has them there too.
#[test]
fn a_group_with_commas_is_joined_with_them() {
    for g in [
        r#"<group name="g" displayWithCommas><math>1</math><math>2</math></group>"#,
        r#"<group name="g"><group displayWithCommas><math>1</math><math>2</math></group></group>"#,
        r#"<group name="h" displayWithCommas><math>1</math><math>2</math></group><group name="g" extend="$h"/>"#,
    ] {
        let doc = load(&format!(
            r#"{g}<p name="p">$g</p><text name="t">$p.text</text>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(read(&doc), "1, 2", "{g}");
    }
}
