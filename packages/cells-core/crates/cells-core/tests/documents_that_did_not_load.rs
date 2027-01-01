//! Two small documents the fuzzer found that took the page down, each loaded
//! with what it says now.

use cells_core::testing::test_utils::load;

/// An answer made from a conditional with an empty case is refused at it,
/// and the rest of the page stands.
#[test]
fn an_answer_made_from_a_conditional_with_an_empty_case_is_refused() {
    for how in ["extend", "copy"] {
        let doc = load(&format!(
            r#"<conditionalContent name="cc"><case condition="false"></case>
            <case><answer>3</answer></case></conditionalContent>
            <answer {how}="$cc"/><p name="p">here</p>"#
        ))
        .unwrap();
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "here");
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.message.contains("holds no answer")),
            "{how}"
        );
    }
}

/// Counting the items of a list that an entry of it compares with ended in
/// no end of counting.
#[test]
fn a_list_compared_in_an_entry_of_its_own_loads() {
    let doc = load(
        r#"<mathInput name="i"/>
        <list name="one">4 <math><boolean>$i = $one</boolean></math></list>
        <p name="p"><boolean>$i = $one</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "false");
}
