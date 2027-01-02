//! What a message about a tag that can't be made, or a property that can't
//! be read, says to write (DIAGNOSTICS-2.3).

use cells_core::testing::test_utils::load;

fn message(body: &str, code: &str) -> String {
    let doc = load(body).unwrap();
    (doc.diagnostics().iter())
        .find(|d| d.code == code)
        .unwrap_or_else(|| panic!("{body}: {:?}", doc.diagnostics()))
        .message
        .clone()
}

/// A value is no group, paragraph or section: one holds it.
#[test]
fn a_group_or_a_paragraph_of_a_value() {
    for (made, holds) in [
        ("group", "To put it in a group, write `<group>$m</group>`."),
        ("p", "To show it in one, write `<p>$m</p>`."),
        (
            "section",
            "To show it in one, write `<section>$m</section>`.",
        ),
    ] {
        let said = message(
            &format!(r#"<math name="m">1</math><{made} extend="$m"/>"#),
            "doenet-e0065",
        );
        assert!(said.contains(holds), "{said}");
        assert!(!said.contains("yet"), "{said}");
    }
    // A graph has no place in a paragraph.
    let said = message(
        r#"<graph name="g" decorative="true"/><p extend="$g"/>"#,
        "doenet-e0063",
    );
    assert!(!said.contains("<p>$g</p>"), "{said}");
}

/// The item of a repeat is no conditional of the author's.
#[test]
fn a_property_of_an_item_that_holds_several() {
    let said = message(
        r#"<group name="a"><math name="t">1</math><math name="t">2</math></group><p><repeat for="$a" valueName="v">$v.t</repeat></p>"#,
        "doenet-w0191",
    );
    assert!(said.contains("`v` is an item that holds several"), "{said}");
    assert!(said.contains("write `$v.P.t`"), "{said}");
    assert!(!said.contains("conditionalContent"), "{said}");
}
