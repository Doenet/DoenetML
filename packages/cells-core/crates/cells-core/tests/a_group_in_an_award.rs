//! A `<group>` in an `<award>` is looked through (PLACEMENT-1.2): a
//! reference in one, by a name or not, or in one in another, is compared as
//! one written in the award is. It earned nothing, with no word, and a named
//! group refused the whole answer.

mod common;

use cells_core::testing::test_utils::load;
use common::{set_unchecked, text, type_into};

fn submit(doc: &mut cells_core::Document) {
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
}

#[test]
fn what_it_references_is_compared() {
    let group = r#"<group name="g"><text>cat</text></group>"#;
    let list = r#"<list type="text" name="g">cat dog</list>"#;
    let one = r#"<text name="g">cat</text>"#;
    for (source, response) in [(group, "cat"), (list, "cat, dog"), (one, "cat")] {
        for award in [
            "$g",
            "<group>$g</group>",
            "<group> $g </group>",
            r#"<group name="h">$g</group>"#,
            "<group><group>$g</group></group>",
            r#"<group><group name="h">$g</group></group>"#,
        ] {
            let mut doc = load(&format!(
                r#"<setup>{source}</setup><answer name="a" type="text"><textInput name="i"><label>i</label></textInput><award>{award}</award></answer><p name="p">$a.creditAchieved</p>"#
            ))
            .unwrap();
            assert!(
                doc.diagnostics().is_empty(),
                "{award}: {:?}",
                doc.diagnostics()
            );
            for (typed, credit) in [("bird", "0"), (response, "1")] {
                let id = doc.typed_text(typed);
                set_unchecked(&mut doc, "i", "value", id);
                submit(&mut doc);
                assert_eq!(text(&doc, "p"), credit, "{source} {award} {typed}");
            }
        }
    }
}

#[test]
fn a_math_in_one_is_compared() {
    for award in [
        "<group>$m</group>",
        r#"<group name="h">$m</group>"#,
        "<group><group>$m</group></group>",
        "<group>$m+1</group>",
        "<group><math>x</math></group>",
        r#"<group name="h"><math>x</math></group>"#,
        "<group><math>x</math>+0</group>",
        "<group><when>$i = x</when></group>",
    ] {
        let mut doc = load(&format!(
            r#"<setup><math name="m">x</math></setup><answer name="a"><mathInput name="i"><label>i</label></mathInput><award>{award}</award></answer><p name="p">$a.creditAchieved</p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{award}: {:?}",
            doc.diagnostics()
        );
        let right = if award.contains("+1") { "x+1" } else { "x" };
        for (typed, credit) in [("y", "0"), (right, "1")] {
            type_into(&mut doc, "i", typed);
            submit(&mut doc);
            assert_eq!(text(&doc, "p"), credit, "{award} {typed}");
        }
    }
}
