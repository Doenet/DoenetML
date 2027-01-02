//! Small documents that took the page down, each loaded with what it says
//! now.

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

/// An error at a reference in an expression or a case's condition is its
/// own, and the rest of the page stands (DIAGNOSTICS-2.7).
#[test]
fn a_reference_in_error_in_an_expression_loads() {
    for (written, says) in [
        (
            r#"<sampleRandomNumbers name="b" numSamples="2"/><boolean>$b[3] = 1</boolean>"#,
            "can never give anything",
        ),
        (
            r#"<conditionalContent><case condition="$x"><math name="x">1</math></case><else>2</else></conditionalContent>"#,
            "has no `x`",
        ),
    ] {
        let doc = load(&format!(r#"{written}<p name="p">here</p>"#)).unwrap();
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "here");
        let found = |d: &&cells_core::Diagnostic| d.message.contains(says);
        assert_eq!(
            doc.diagnostics().iter().filter(found).count(),
            1,
            "{written}"
        );
    }
}

/// Two answers that extend each other are a cycle, whose responses have no
/// end to look for.
#[test]
fn answers_that_extend_each_other_load() {
    for prop in ["currentResponses.mi", "submittedResponse"] {
        let doc = load(&format!(
            r#"<answer name="a" extend="$b"/><answer name="b" extend="$a"/><p>$a.{prop}</p><p name="p">here</p>"#
        ))
        .unwrap();
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "here");
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.message.contains("Circular dependency"))
        );
    }
}

/// A list of vectors whose entry is one of its own, written to.
#[test]
fn a_list_of_an_entry_of_its_own_that_is_written_to_loads() {
    let doc = load(
        r#"<list name="l" type="vector">$l[1] (3,4)</list>
        <updateValue target="$l" newValue="(1,2,3) (5,6)"/><p name="p">here</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "here");
}

/// A text that extends itself, with a setting of its own.
#[test]
fn a_text_that_extends_itself_with_an_attribute_loads() {
    let doc = load(r#"<text extend="$r" name="r" hide="true"/><p name="p">here</p>"#).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "here");
}
