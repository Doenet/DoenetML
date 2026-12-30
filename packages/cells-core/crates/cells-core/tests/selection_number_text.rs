//! A `<selectFromSequence>` that picks one number stands for it: its
//! `text`, `latex` and `math` are the number's (CHOICES-1.8, #5224); one
//! that picks one letter has the letter as its text. One that picks
//! several has none: an error, not the first pick's.

use cells_core::testing::test_utils::load;

#[test]
fn a_selection_of_one_number_has_its_text_latex_and_math() {
    let doc = load(
        r#"<selectFromSequence name="s" from="4" to="4"/>
        <selectFromSequence name="d" from="1.23456" to="1.23456" displayDecimals="2"/>
        <selectFromSequence name="e" extend="$s"/>
        <text name="t">$s.text</text><text name="l">$s.latex</text><math name="m">$s.math + 1</math>
        <text name="dt">$d.text</text><text name="et">$e.text</text>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for (name, want) in [("t", "4"), ("l", "4"), ("dt", "1.23"), ("et", "4")] {
        let value = doc.value(name, "value").unwrap_or_else(|| panic!("{name}"));
        assert_eq!(doc.text_of(value), Some(want), "{name}");
    }
}

#[test]
fn several_picks_have_no_text_and_one_letter_is_its_text() {
    let doc = load(
        r#"<selectFromSequence name="two" from="1" to="2" numToSelect="2"/>
        <selectFromSequence name="l" type="letters" from="c" to="c"/>
        <selectFromSequence name="el" extend="$l"/>
        <p>$two.text</p><text name="lt">$l.text</text><text name="et">$el.text</text>
        <text name="ev">$el.value</text><text name="e">$el</text>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-e0106")
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    // An extend of a selection of letters reads letters, its source's
    // `type`, not the index numbers it draws.
    for name in ["lt", "et", "ev", "e"] {
        let value = doc.value(name, "value").unwrap_or_else(|| panic!("{name}"));
        assert_eq!(doc.text_of(value), Some("c"), "{name}");
    }
}
