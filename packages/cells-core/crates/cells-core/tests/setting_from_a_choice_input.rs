//! A setting read from a choice input with nothing chosen yet is its
//! default meanwhile: an info at the attribute, at load, there for good
//! (DIAGNOSTICS-2.9, #4210). One whose choice input always holds one of
//! its settings has none.

use cells_core::testing::test_utils::load;

fn infos(src: &str) -> Vec<Option<String>> {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-setting-default")
        .map(|d| d.attribute.clone())
        .collect()
}

#[test]
fn a_label_position_from_a_choice_input() {
    assert_eq!(
        infos(
            r#"<choiceInput name="ci" inline><choice>left</choice><choice>right</choice></choiceInput><graph><line through="(0,0) (1,1)" labelPosition="$ci"><label>L</label></line></graph>"#
        ),
        [Some("labelPosition".to_string())]
    );
    assert!(
        infos(
            r#"<choiceInput name="ci" inline preselectChoice="1"><choice>left</choice><choice>right</choice></choiceInput><graph><line through="(0,0) (1,1)" labelPosition="$ci"><label>L</label></line></graph>"#
        )
        .is_empty()
    );
    // Its label offers no choice (docs answer.mdx's example).
    assert!(
        infos(
            r#"<choiceInput name="s" inline preselectChoice="1"><label>Pick</label><choice>none</choice><choice>numbersPreserveOrder</choice><choice>full</choice></choiceInput><answer symbolicEquality simplifyOnCompare="$s">x^2</answer>"#
        )
        .is_empty()
    );
}
