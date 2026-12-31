//! An extend or a copy of an `<indexOf>` or a `<searchSorted>` of several
//! targets is that list of positions again (REFERENCES-1.9, COPIES-1.1,
//! #5358).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn an_extend_follows_and_a_copy_reads_its_own_target_again() {
    for tag in ["indexOf", "searchSorted"] {
        let mut doc = load(&format!(
            r#"<mathInput name="mi" prefill="1"/><list name="l" type="number">3 $mi</list>
            <p name="p"><{tag} name="k" copy="$j"/>|<{tag} name="j" extend="$i"/>|<{tag} name="i" target="$l">1 2 3</{tag}>|$j[2]|$k[2]|$j.numItems</p>"#
        ))
        .unwrap();
        assert!(!doc.diagnostics().iter().any(|d| d.code == "doenet-e0064"));
        assert_eq!(text(&doc, "p"), "3, 1|3, 1|3, 1|1|1|2", "{tag}");
        type_into(&mut doc, "mi", "2");
        assert_eq!(text(&doc, "p"), "3, 2|3, 2|3, 2|2|2|2", "{tag}");
    }
}

/// One of the other tag's is no list of its own to make again.
#[test]
fn a_position_of_the_other_tag_is_still_refused() {
    let doc = load(
        r#"<list name="l">3 1</list><indexOf name="i" target="$l">1 2 3</indexOf><p><searchSorted extend="$i"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0064"));
}
