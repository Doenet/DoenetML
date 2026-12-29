//! An answer whose awards are all conditions (`<when>`) and which holds no
//! input adds none of its own, whatever its `type`: it records what its
//! conditions name (ANSWERS-2.1).

use cells_core::testing::test_utils::load;

/// How many components of a type whose tag ends in `Input` there are.
fn inputs(doc: &cells_core::Document) -> usize {
    (0..doc.n_components() as u32)
        .map(cells_core::CompIdx::new)
        .filter(|&c| doc.component_type(c).tag().ends_with("Input"))
        .count()
}

#[test]
fn a_text_answer_of_conditions_adds_no_input() {
    for answer in [
        r#"<answer name="a" type="text"><award><when>$u = yellow</when></award></answer>"#,
        r#"<answer name="a" type="text" caseInsensitiveMatch><award><when>$u = YELLOW</when></award></answer>"#,
        r#"<answer name="a" type="text"><award credit="0.5"><when>$u = red</when></award><award><when>$u = yellow</when></award></answer>"#,
        r#"<answer name="a" type="text"><when>$u = yellow</when></answer>"#,
    ] {
        let source = format!(
            r#"<textInput name="u"/>{answer}<p name="p">$a.submittedResponse</p><number name="n">$a.creditAchieved</number>"#
        );
        let mut doc = load(&source).unwrap();
        assert_eq!(inputs(&doc), 1, "{source}");
        let (u, a) = (
            doc.resolve_path("u").unwrap(),
            doc.resolve_path("a").unwrap(),
        );
        for (typed, credit) in [("blue", 0.0), ("yellow", 1.0)] {
            let typed = doc.typed_text(typed);
            doc.act(u, "updateImmediateValue", &[typed]);
            doc.act(u, "updateValue", &[]);
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(doc.value("n", "value"), Some(credit), "{source}");
        }
        // One `<when>` that is all its content records none.
        let records = answer.contains("<award");
        let p = doc.resolve_path("p").unwrap();
        let shown = if records { "yellow" } else { "＿" };
        assert_eq!(doc.rendered_text(p), shown, "{source}");
    }
}

#[test]
fn a_text_answer_with_content_to_compare_adds_one() {
    for answer in [
        r#"<answer type="text">yellow</answer>"#,
        r#"<answer type="text"><award>yellow</award></answer>"#,
        r#"<answer type="text"><award><when>$u = yellow</when></award><award>red</award></answer>"#,
        r#"<answer type="text" handGraded/>"#,
    ] {
        let doc = load(&format!(r#"<textInput name="u"/>{answer}"#)).unwrap();
        assert_eq!(inputs(&doc), 2, "{answer}");
    }
}

#[test]
fn a_boolean_answer_of_conditions_adds_no_input() {
    let source = r#"<booleanInput name="u"/><answer name="a" type="boolean"><award><when>$u</when></award></answer><number name="n">$a.creditAchieved</number>"#;
    let mut doc = load(source).unwrap();
    assert_eq!(inputs(&doc), 1);
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(doc.value("n", "value"), Some(0.0));
    cells_core::testing::request_prop(&mut doc, "u.value", 1.0);
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(doc.value("n", "value"), Some(1.0));
}

/// `$a` of an answer with no input is the one response it records, of the
/// type that response is (ANSWERS-2.1).
#[test]
fn a_bare_reference_reads_the_one_response() {
    for (what, condition, shown) in [
        (r#"<text name="u">yellow</text>"#, "$u = yellow", "yellow"),
        (r#"<boolean name="u">true</boolean>"#, "$u", "true"),
        (r#"<number name="u">3</number>"#, "$u = 3", "3"),
        (r#"<math name="u">x+1</math>"#, "$u = x+1", "x + 1"),
        (
            r#"<textInput name="u" prefill="yellow"/>"#,
            "$u = yellow",
            "yellow",
        ),
        (r#"<booleanInput name="u" prefill="true"/>"#, "$u", "true"),
        (r#"<mathInput name="u" prefill="3"/>"#, "$u = 3", "3"),
    ] {
        for ty in ["", r#" type="text""#, r#" type="boolean""#] {
            let source = format!(
                r#"{what}<answer name="a"{ty}><award><when>{condition}</when></award></answer><p name="p">$a</p>"#
            );
            let mut doc = load(&source).unwrap();
            let p = doc.resolve_path("p").unwrap();
            assert_eq!(doc.rendered_text(p), "＿", "{source}");
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(doc.rendered_text(p), shown, "{source}");
            assert_eq!(doc.answer_recorded(a).len(), 1, "{source}");
        }
    }
}

/// Nor does one whose input is in a conditional's case.
#[test]
fn an_answer_with_its_input_in_a_case_adds_none() {
    for ty in ["", r#" type="text""#] {
        let source = format!(
            r#"<answer name="a"{ty}><conditionalContent name="cc"><case condition="true"><textInput name="i" prefill="yellow"/></case><else><textInput name="i"/></else></conditionalContent><award><when>$cc.i = yellow</when></award></answer><p name="p">$a</p><number name="n">$a.creditAchieved</number>"#
        );
        let mut doc = load(&source).unwrap();
        // One in each case, and what `$cc.i` names.
        assert_eq!(inputs(&doc), 3, "{source}");
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(doc.value("n", "value"), Some(1.0), "{source}");
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "yellow", "{source}");
    }
}

/// An award made with `extend` is an error in its place, not one with a
/// condition: the answer has its input (ANSWERS-2.2).
#[test]
fn an_award_made_by_reference_is_no_condition() {
    for ty in ["", r#" type="text""#, r#" type="boolean""#] {
        for (what, name) in [
            (
                r#"<setup><award name="w"><when>$u = 1</when></award></setup>"#,
                "$w",
            ),
            (
                r#"<repeatForSequence name="r" length="2" valueName="v"><award name="w"><when>$u = $v</when></award></repeatForSequence>"#,
                "$r[1].w",
            ),
        ] {
            let source = format!(
                r#"<mathInput name="u"/>{what}<answer{ty}><award extend="{name}"/></answer>"#
            );
            let doc = load(&source).unwrap();
            let codes: Vec<_> = doc
                .diagnostics()
                .iter()
                .map(|d| d.code.to_string())
                .filter(|c| !c.starts_with("doenet-a"))
                .collect();
            assert_eq!(codes, ["doenet-e0078"], "{source}");
            assert_eq!(inputs(&doc), 2, "{source}");
        }
    }
}

/// Where the only condition reads the answer itself, the error is at the
/// reference alone: the answer has no input (#3682).
#[test]
fn an_answer_whose_only_condition_reads_it_is_an_error_at_the_reference() {
    for ty in ["", r#" type="text""#, r#" type="boolean""#] {
        let source = format!(
            r#"<answer name="a"{ty}><award><when>$a.submittedResponse = 5</when></award></answer>"#
        );
        let doc = load(&source).unwrap();
        let codes: Vec<_> = (doc.diagnostics().iter())
            .map(|d| d.code)
            .filter(|c| !c.starts_with("doenet-a"))
            .collect();
        assert_eq!(codes, ["cells-banned"], "{source}");
        assert_eq!(inputs(&doc), 0, "{source}");
    }
}
