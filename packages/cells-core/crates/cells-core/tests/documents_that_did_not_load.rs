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

/// Loads `written` with a paragraph after it that shows, and one error, or
/// warning, that says `says`.
fn stands(written: &str, says: &str) {
    let doc = load(&format!(r#"{written}<p name="stands">here</p>"#))
        .unwrap_or_else(|e| panic!("{written}: {e}"));
    let p = doc.resolve_path("stands").unwrap();
    assert_eq!(doc.rendered_text(p), "here", "{written}");
    let told: Vec<_> = doc.diagnostics().iter().map(|d| &d.message).collect();
    let n = told.iter().filter(|m| m.contains(says)).count();
    assert_eq!(n, 1, "{written}: {told:?}");
}

/// A case's condition that reads what the cases hold, which has no one
/// value, is an error at the reference.
#[test]
fn a_condition_of_what_its_own_cases_hold_is_an_error_at_it() {
    for (open, close) in [
        (r#"<group name="x">"#, "</group>"),
        (
            r#"<repeatForSequence name="x" length="2">"#,
            "</repeatForSequence>",
        ),
        (r#"<select name="x"><option>"#, "</option></select>"),
    ] {
        stands(
            &format!(
                r#"<conditionalContent><case condition="$x">{open}<p>a</p><p>b</p>{close}</case>
                <else>{open}<p>a</p><p>c</p>{close}</else></conditionalContent>"#
            ),
            "in a branch interface ('x')",
        );
    }
}

/// An index that is no one number is an error, or a warning, at it.
#[test]
fn an_index_of_several_values_is_an_error_at_it() {
    let point = r#"<point name="P">(1,2)</point><list name="l">3 4</list>"#;
    stands(
        &format!("{point}<math>$P.xs[$P]</math>"),
        "$P is a point, not a number.",
    );
    stands(
        &format!("{point}<p>$l[$P+1]</p>"),
        "$P is a point, not a number.",
    );
    stands(
        r#"<polygon name="P" vertices="(1,2) (2,3)"/><list name="l">3 4</list><p>$l[$P.vertices]</p>"#,
        "`$P.vertices` is a list, not one value",
    );
    stands(
        r#"<group name="P"><point>(1,2)</point></group><list name="l">3 4</list><p>$l[$P]</p>"#,
        "names several values where an index",
    );
    stands(
        r#"<repeatForSequence name="r" length="2"><p>a</p></repeatForSequence><p extend="$r[$r]"/>"#,
        "'r' has no default prop",
    );
}

/// The cells a spreadsheet makes of its own range are a cycle, which no one
/// wrote a tag for: an error at the spreadsheet.
#[test]
fn a_range_of_a_spreadsheet_in_itself_is_an_error_at_it() {
    stands(
        r#"<spreadsheet name="t">$t.rangeE1F2</spreadsheet>"#,
        "Circular dependency",
    );
}

/// A paragraph that holds a list has no value, however the list grows.
#[test]
fn a_condition_of_a_paragraph_that_holds_a_growing_list_is_an_error_at_it() {
    stands(
        r#"<graph name="g"><point>(1,2)</point></graph>
        <callAction actionName="addChildren" target="$g"><point>(0,0)</point></callAction>
        <collect name="c" componentType="point" from="$g"/><list type="point" name="l">$c</list>
        <boolean>$p = $l</boolean><p name="p">$l</p>"#,
        "$p is a <p>, which has no value",
    );
}

/// What shows a pick there isn't, of a select of none, loads.
#[test]
fn a_pick_of_a_select_of_none_shown_again_loads() {
    let doc = load(
        r#"<select name="o" numToSelect="0"><option><select name="s" numToSelect="2" type="text">a e</select></option></select>
        <group extend="$o[2]" name="g"/><p name="p">here</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "here");
}

/// A collect of numbers reads a math that extends what another collect
/// gathers, wherever that one is written.
#[test]
fn a_collect_of_numbers_through_an_extend_of_another_collects_item_loads() {
    let from = r#"<section name="s"><math>1</math><math>x</math></section>"#;
    let numbers = r#"<p name="p"><collect componentType="number" from="$h"/></p>"#;
    let maths = r#"<p><collect name="c" componentType="math" from="$s"/></p>"#;
    let held = r#"<p name="h"><math extend="$c[1]"/><math extend="$c[2]"/></p>"#;
    for written in [
        [from, numbers, maths, held],
        [from, maths, numbers, held],
        [from, maths, held, numbers],
    ] {
        let doc = load(&written.concat()).unwrap();
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1");
    }
}

/// A component of itself is a cycle at the reference.
#[test]
fn a_component_made_of_itself_is_a_cycle_at_it() {
    for written in [
        r#"<latex name="l">$l</latex>"#,
        r#"<textInput name="t" copyWithState="$t"/>"#,
        r#"<textInput name="t" extend="$t" width="150%"/>"#,
    ] {
        stands(written, "Circular dependency");
    }
}
