//! A copy of a choice input with a `<conditionalContent>` among its choices
//! has them too, those of the case shown, before its own (COPIES-1.1,
//! COPIES-1.10, #4447): it was refused.

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn it_has_the_choices_of_the_case_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><choiceInput name="c"><choice>x</choice><conditionalContent><case condition="$b"><choice>y</choice></case><else><choice>z</choice></else></conditionalContent></choiceInput>
        <choiceInput name="d" copy="$c"/><choiceInput name="e" copy="$c"><choice>w</choice></choiceInput>
        <p name="p">$d.choiceTexts|$e.choiceTexts|$d.selectedValue</p>"#,
    )
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-"))
    );
    assert_eq!(text(&doc, "p"), "x, z|x, z, w|＿");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "x, y|x, y, w|＿");
}

#[test]
fn its_choices_are_its_own() {
    let mut doc = load(
        r#"<booleanInput name="b"/><choiceInput name="c"><choice>x</choice><conditionalContent><case condition="$b"><choice>y</choice></case></conditionalContent></choiceInput>
        <choiceInput name="d" copy="$c"/><p name="p">$c.selectedValue|$d.selectedValue</p>"#,
    )
    .unwrap();
    set(&mut doc, "b", "value", 1.0);
    let d = doc.resolve_path("d").unwrap();
    doc.act(d, "updateSelectedIndices", &[2.0]);
    assert_eq!(text(&doc, "p"), "＿|y");
}
