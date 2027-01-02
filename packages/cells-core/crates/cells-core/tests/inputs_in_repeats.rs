//! A repeat of inputs, or of several components, as an item of what reads
//! values (REFERENCES-1.11, LISTS-2.5).

mod common;
use cells_core::components::ComponentType;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};
use common::{text, type_into};

/// What the paragraph `p` of `body` shows, and the codes of its errors.
fn shown(body: &str) -> (String, Vec<String>) {
    let doc = load(&format!(
        r#"<mathInput name="n" prefill="2"/><p name="p">{body}</p>"#
    ))
    .unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        // The info at a count a reader enters is DIAGNOSTICS-2.9's.
        .filter(|d| d.code != "doenet-a0003" && d.code != "cells-parameter-may-empty")
        .map(|d| d.code.to_string())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
}

const INPUTS: &str = r#"<repeat for="1 2"><mathInput prefill="3"/></repeat>"#;

fn check(body: &str, shows: &str, codes: &[&str]) {
    let (text, found) = shown(body);
    assert_eq!(text, shows, "{body}");
    assert_eq!(found, codes, "{body}");
}

/// One error at the input, and a blank for each iteration.
#[test]
fn a_repeat_of_inputs_is_a_blank_for_each_and_one_error() {
    let e = &["doenet-e0100"][..];
    for tag in ["list", "sort", "shuffle"] {
        check(&format!("<{tag}>{INPUTS}</{tag}>"), "＿, ＿", e);
    }
    check(&format!("<list>{INPUTS} 1</list>"), "＿, ＿, 1", e);
    check(&format!("<sort>{INPUTS} 1</sort>"), "1, ＿, ＿", e);
    // A blank is an operand with no value, so the sum is an expression of
    // them (DIAGNOSTICS-2.4, #4234).
    check(&format!("<sum>{INPUTS}</sum>"), "＿ + ＿", e);
    check(
        r#"<list type="text"><repeat for="1 2"><group><textInput/></group></repeat> a</list>"#,
        "＿, ＿, a",
        e,
    );
    // As many as only the run knows: one blank.
    check(
        r#"<sort><repeatForSequence length="$n"><mathInput/></repeatForSequence></sort>"#,
        "＿",
        e,
    );
}

/// The blank of an input is of no type among a sort's items.
#[test]
fn an_input_in_a_sort_mixes_with_no_type() {
    let e = &["doenet-e0100"][..];
    check("<sort><textInput/><text>q</text> r</sort>", "q, r, ＿", e);
    check(
        "<sort><booleanInput/><boolean>true</boolean></sort>",
        "true, ＿",
        e,
    );
}

/// A reference to the repeat is its inputs' values.
#[test]
fn a_reference_to_a_repeat_of_inputs_is_their_values() {
    let doc = load(&format!(
        r#"{}<p name="p"><sort>$r</sort> <sum>$r</sum></p>"#,
        INPUTS.replace("<repeat", r#"<repeat name="r""#)
    ))
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "3, 3 6");
}

/// Items of several components are not read as the first of them alone.
#[test]
fn items_of_several_components_are_refused() {
    let several = r#"<repeat for="1 2"><group><number>4</number> t</group></repeat>"#;
    check(&format!("<sort>{several}</sort>"), "", &["doenet-e0077"]);
    // A group of one beside text is an item whole, as one written in the
    // shuffle is (#3163).
    check(&format!("<shuffle>{several}</shuffle>"), "4 t, 4 t", &[]);
    let (text, codes) = shown(
        r#"<shuffle><repeat for="1 2" valueName="v"><group><number>$v</number> t</group></repeat></shuffle>"#,
    );
    assert!(text == "1 t, 2 t" || text == "2 t, 1 t", "{text}");
    assert!(codes.is_empty(), "{codes:?}");
    check(
        "<shuffle><group>a <number>1</number></group><number>1</number></shuffle>",
        "",
        &["cells-unsupported"],
    );
    for tag in ["sort", "shuffle"] {
        check(
            &format!(r#"<{tag}><repeat for="1 2"><number>4</number> t</repeat></{tag}>"#),
            "",
            &["cells-unsupported"],
        );
    }
}

/// Types `s` in the text input `name`.
fn type_text(doc: &mut Document, name: &str, s: &str) {
    let input = doc.resolve_path(name).unwrap();
    let id = doc.typed_text(s);
    doc.act(input, "updateImmediateValue", &[id]);
    doc.act(input, "updateValue", &[]);
}

/// A repeat over a text input's words or the values a choice input has
/// chosen, as many as there are now; an input in an iteration keeps what
/// was entered in it while the iteration is gone, and through a reload
/// (REPEATS-2.1).
#[test]
fn a_repeat_over_what_an_input_counts_holds_inputs() {
    let src = r#"<textInput name="ti" prefill="one two"/><choiceInput name="ci" selectMultiple><choice>x</choice><choice>y</choice></choiceInput>
        <repeat name="r" for="$ti.words" valueName="v" indexName="i"><textInput name="x" prefill="$v"/></repeat>
        <p name="p"><repeat for="$ti.words" valueName="v" indexName="i">$i $v;</repeat>|$r[2].x|<repeat for="$ci.selectedValues" valueName="v">$v;</repeat>|<repeat for="$ti.words" type="number" valueName="v"><number>$v+1</number>;</repeat></p>"#;
    let mut doc = load(src).unwrap();
    let codes: Vec<_> = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| !["doenet-a0003", "doenet-i0054"].contains(&&**c))
        .collect();
    assert_eq!(codes, Vec::<String>::new());
    assert_eq!(common::text(&doc, "p"), "1 one;, 2 two;|two||＿;, ＿;");
    type_text(&mut doc, "r[2].x", "TWO");
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0, 2.0]);
    type_text(&mut doc, "ti", "7");
    assert_eq!(common::text(&doc, "p"), "1 7;|＿|x;, y;|8;");
    let mut again = load(src).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    assert_eq!(common::text(&again, "p"), "1 7;|＿|x;, y;|8;");
    type_text(&mut again, "ti", "q w");
    assert_eq!(common::text(&again, "p"), "1 q;, 2 w;|TWO|x;, y;|＿;, ＿;");
}

/// A repeat over the parts of one component goes over each, a matrix's
/// `matrixSize` too.
#[test]
fn a_repeat_over_a_matrixs_size_goes_over_both() {
    check(
        r#"<matrix name="A" numRows="2" numColumns="3" hide/><repeat for="$A.matrixSize" valueName="v">$v;</repeat><count>$A.matrixSize</count>"#,
        "2;, 3;2",
        &[],
    );
}

/// Each iteration of a repeat marked `isResponse` in a `<when>` is a
/// response, and the tuple of them is still of one value per iteration
/// (#3715).
#[test]
fn a_repeat_marked_as_responses_is_compared_as_its_values() {
    for (repeat, holds) in [
        (
            r#"<repeatForSequence length="2" valueName="v" isResponse><math>$mi + $v</math></repeatForSequence>"#,
            "(4, 5)",
        ),
        (
            r#"<repeat for="1 2" valueName="v" isResponse><math>$mi + $v</math></repeat>"#,
            "(4, 5)",
        ),
        (
            r#"<repeatForSequence length="2" valueName="v" isResponse><math>$mi</math></repeatForSequence>"#,
            "(3, 3)",
        ),
    ] {
        for (right, credit) in [(holds, "1 2"), ("(4, 6)", "0 2")] {
            let mut doc = load(&format!(
                r#"<mathInput name="mi"/><answer name="a"><award><when>({repeat}) = {right}</when></award></answer><p name="p">$a.creditAchieved $a.numSubmittedResponses</p>"#
            ))
            .unwrap();
            common::type_into(&mut doc, "mi", "3");
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(common::text(&doc, "p"), credit, "{repeat} = {right}");
        }
    }
}

/// An element marked `isResponse` in a repeat's body is a response per
/// iteration too, itself or inside another (#3715).
#[test]
fn an_element_marked_in_a_repeats_body_is_a_response_each_time() {
    for (body, credit) in [
        ("<math isResponse>$v+$mi</math>", "1 2"),
        ("<math>$v+<math isResponse>$mi</math></math>", "1 2"),
        (r#"<math isResponse="false">$v+$mi</math>"#, "1 0"),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="mi" prefill="3"/><answer name="a"><award><when>(<repeat for="1 2" valueName="v">{body}</repeat>) = (4, 5)</when></award></answer><p name="p">$a.creditAchieved $a.numSubmittedResponses</p>"#
        ))
        .unwrap();
        assert!(
            !(doc.diagnostics().iter()).any(|d| d.code.starts_with("cells")),
            "{body}: {:?}",
            doc.diagnostics()
        );
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), credit, "{body}");
    }
}

/// A setup in a repeat's body is none of what an iteration holds
/// (LISTS-2.4): in math the repeat is still its values, not their
/// products.
#[test]
fn a_setup_in_a_repeats_body_is_no_factor() {
    check(
        r#"<repeatForSequence length="2" valueName="v" name="r"><setup><math name="s">9</math></setup><math>7+$v</math></repeatForSequence>|<math>($r)</math>"#,
        "7 + 1, 7 + 2|(8, 9)",
        &[],
    );
}

/// A conditional or a select in a `<when>` is the one it shows, a math, a
/// text or a boolean, and one response where each branch marks its one
/// component; a conditional that marks some is refused, not miscounted
/// (#3715).
#[test]
fn a_choice_in_a_when_is_what_it_shows() {
    let cases = |x: &str, y: &str| {
        format!(
            "<conditionalContent><case condition=\"$b\">{x}</case><else>{y}</else></conditionalContent>"
        )
    };
    let text = r#"<select><option><text isResponse>x</text></option><option><text isResponse>x</text></option></select> = x"#;
    // The input a case's condition reads is a response (ANSWERS-2.1).
    for (when, first, then) in [
        (
            cases("<math>x</math>", "<math>y</math>") + " = x",
            "0 1",
            "1 1",
        ),
        (
            cases("<math isResponse>x</math>", "<math isResponse>y</math>") + " = x",
            "0 1",
            "1 1",
        ),
        (
            cases("<text>x</text>", "<text>y</text>") + " = x",
            "0 1",
            "1 1",
        ),
        (
            cases("<text isResponse>x</text>", "<text isResponse>y</text>") + " = x",
            "0 1",
            "1 1",
        ),
        (
            cases("<boolean>true</boolean>", "<boolean>false</boolean>"),
            "0 1",
            "1 1",
        ),
        // A reference is a response (ANSWERS-2.1), a conditional's too.
        ("$cc = x".to_string(), "0 1", "1 1"),
        (text.to_string(), "1 1", "1 1"),
    ] {
        let named = r#"<conditionalContent name="cc"><case condition="$b"><text>x</text></case><else><text>y</text></else></conditionalContent>"#;
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/>{named}<answer name="a"><award><when>{when}</when></award></answer><p name="p">$a.creditAchieved $a.numSubmittedResponses</p>"#
        ))
        .unwrap();
        let a = doc
            .resolve_path("a")
            .unwrap_or_else(|| panic!("{when}: {:?}", doc.diagnostics()));
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), first, "{when}");
        common::set(&mut doc, "b", "value", 1.0);
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), then, "{when}");
    }
    let some = cases("<math isResponse>x</math>", "<math>y</math>");
    let doc = load(&format!(
        r#"<booleanInput name="b"/><answer name="a"><award><when>{some} = x</when></award></answer>"#
    ))
    .unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"));
}

/// Responses of two types whose places a select or a repeat leaves to the
/// run are an error where they are read together (TYPES-2.3); a conditional
/// with an else fixes them.
#[test]
fn marked_responses_of_two_types_are_undecided_after_a_select_or_a_repeat() {
    let select = "<select><option><text isResponse>t</text></option><option><text isResponse>t</text></option></select> = t";
    let repeat =
        r#"(<repeat for="1 2" valueName="v"><math isResponse>$v</math></repeat>) = (1, 2)"#;
    let cases = r#"<conditionalContent><case condition="true"><text isResponse>t</text></case><else><text isResponse>t</text></else></conditionalContent> = t"#;
    for (part, other, undecided) in [
        (select, "math", true),
        (repeat, "text", true),
        (repeat, "math", false),
        (cases, "math", false),
    ] {
        let doc = load(&format!(
            r#"<answer name="a"><award><when>{part} and <{other} isResponse>x</{other}> = x</when></award></answer><p>$a.currentResponses</p>"#
        ))
        .unwrap();
        let found = (doc.diagnostics().iter()).any(|d| d.code == "doenet-e0091");
        assert_eq!(found, undecided, "{part} {other}: {:?}", doc.diagnostics());
        assert!(doc.resolve_path("a").is_some(), "{part}");
    }
    // Those a repeat makes, of one type, no reference reads whole yet:
    // refused, not blank.
    for read in ["$a", "$a.currentResponses", "$a.submittedResponse"] {
        let doc = load(&format!(
            r#"<answer name="a"><award><when>{repeat}</when></award></answer><p>{read}</p>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter())
                .any(|d| ["cells-unsupported", "doenet-e0102"].contains(&d.code)),
            "{read}: {:?}",
            doc.diagnostics()
        );
    }
}

/// Responses marked in the cases of one conditional, of two types, are an
/// error at the conditional (CHOICES-1.5, #3715).
#[test]
fn cases_that_mark_responses_of_two_types_are_an_error_at_the_conditional() {
    let doc = load(
        r#"<booleanInput name="b"/><answer name="a"><award><when><conditionalContent name="cc"><case condition="$b"><math isResponse>x</math></case><else><text isResponse>a</text></else></conditionalContent> = x</when></award></answer>"#,
    )
    .unwrap();
    let codes: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect();
    assert_eq!(codes, ["doenet-e0082"]);
}

/// An award a conditional in an answer holds is the answer's while its case
/// is shown (#3709).
#[test]
fn an_award_in_a_conditional_is_the_answers_while_shown() {
    for (b, credit) in [("true", "1"), ("false", "0")] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="{b}"/><answer name="a"><mathInput name="mi" prefill="1"/><conditionalContent condition="$b"><award><math>1</math></award></conditionalContent></answer><p name="p">$a.creditAchieved</p>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), credit, "{b}");
    }
}

/// The input an answer's conditional holds, one in each case: what is in
/// the case shown is graded, and what was typed in each is kept.
#[test]
fn an_answer_grades_the_input_of_the_case_shown() {
    let cases = |i: &str| {
        format!(
            r#"<conditionalContent name="cc"><case condition="$b">{i}</case><else>{i}</else></conditionalContent>"#
        )
    };
    let shown = cases(r#"<mathInput name="i"/>"#);
    for answer in [
        format!("{shown}<award><when>$cc.i = 4</when></award>"),
        format!("<p>{shown}</p><award><when>$cc.i = 4</when></award>"),
        format!("{shown}<when>$cc.i = 4</when>"),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><answer name="a">{answer}</answer><p name="p">$a.creditAchieved $a.submittedResponses</p>"#
        ))
        .unwrap();
        let submit = |doc: &mut Document| {
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            common::text(doc, "p")
        };
        common::type_into(&mut doc, "cc.i", "4");
        assert_eq!(submit(&mut doc), "1 4", "{answer}");
        common::set(&mut doc, "b", "value", 1.0);
        common::type_into(&mut doc, "cc.i", "3");
        assert_eq!(submit(&mut doc), "0 3", "{answer}");
        common::set(&mut doc, "b", "value", 0.0);
        assert_eq!(submit(&mut doc), "1 4", "{answer}");
    }
    // A text or a true or false in a case is read as itself.
    for (input, is, prop) in [
        ("<textInput name='i'/>", "<text>b</text>", "text"),
        ("<booleanInput name='i'/>", "true", "boolean"),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><answer name="a">{}<award><when>$cc.i = {is}</when></award></answer>"#,
            cases(input)
        ))
        .unwrap();
        let to = if prop == "text" { doc.intern("b") } else { 1.0 };
        common::set(&mut doc, "cc.i", "value", to);
        let a = doc
            .resolve_path("a")
            .unwrap_or_else(|| panic!("{input}: {:?}", doc.diagnostics()));
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(doc.value("a", "credit"), Some(1.0), "{input}");
    }
    // Content is compared with it (ANSWERS-1.3).
    for rest in ["<award>4</award>", "4"] {
        for held in [shown.clone(), format!("<p>{shown}</p>")] {
            let mut doc = load(&format!(
                r#"<booleanInput name="b"/><answer name="a">{held}{rest}</answer><p name="p">$a.creditAchieved $a.submittedResponses $cc.i</p>"#
            ))
            .unwrap();
            common::type_into(&mut doc, "cc.i", "4");
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(common::text(&doc, "p"), "1 4 4", "{held}{rest}");
        }
    }
    // With nothing that reads it, it is a response that earns nothing
    // (ANSWERS-1.2), and its award's credit is its own.
    for (rest, credit) in [("", 0), ("<award><when>true</when></award>", 1)] {
        for held in [shown.clone(), format!("<p>{shown}</p>")] {
            let mut doc = load(&format!(
                r#"<booleanInput name="b"/><answer name="a">{held}{rest}</answer><p name="p">$a.creditAchieved $a.submittedResponses $a.numResponses</p>"#
            ))
            .unwrap();
            let a = doc.resolve_path("a").unwrap();
            for (case, entered) in [(0.0, "4"), (1.0, "5")] {
                common::set(&mut doc, "b", "value", case);
                common::type_into(&mut doc, "cc.i", entered);
                doc.act(a, "submitAnswer", &[]);
                let is = format!("{credit} {entered} 1");
                assert_eq!(common::text(&doc, "p"), is, "{held}{rest}");
            }
        }
    }
    // Compared with a value of another type it is refused, not given an
    // input the answer adds; so is one of two in a case that nothing reads.
    let two = shown.replacen("</case>", "<textInput/></case>", 1);
    for (held, rest) in [
        (shown.clone(), "<award><text>4</text></award>"),
        (format!("<p>{shown}</p>"), "<award><text>4</text></award>"),
        (two, ""),
    ] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><answer name="a">{held}{rest}</answer>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"),
            "{held}{rest}: {:?}",
            doc.diagnostics()
        );
    }
}

/// `$r[$k]` of a repeat of inputs is the input it names shown again, as
/// `$r[2]` is (REFERENCES-1.3): what is typed in it is typed in that one,
/// whichever it is by then, and nowhere where it names none.
#[test]
fn an_input_an_index_from_a_value_names_is_shown_again() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="2"/>
<p name="q"><repeatForSequence from="1" to="3" valueName="i" name="r"><mathInput prefill="$i"/></repeatForSequence></p>
<p name="p">$r[$k]|<math>$r[$k] + 1</math></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    let shown = (doc.children(p))
        .find_map(|c| match c {
            cells_core::Child::Component(k) => Some(k),
            _ => None,
        })
        .unwrap();
    assert_eq!(doc.component_type(shown), ComponentType::MathInput);
    assert_eq!(text(&doc, "p"), "2|2 + 1");
    let typed = |doc: &mut cells_core::Document, s: &str| {
        let value = doc.parse_math_for(shown, s).unwrap();
        let cell = doc.prop_cells(shown, "expr").unwrap()[0];
        doc.request(&[Request { cell, value }])
    };
    typed(&mut doc, "7");
    assert_eq!(
        (&*text(&doc, "q"), &*text(&doc, "p")),
        ("1, 7, 3", "7|7 + 1")
    );
    type_into(&mut doc, "k", "3");
    typed(&mut doc, "x");
    assert_eq!(
        (&*text(&doc, "q"), &*text(&doc, "p")),
        ("1, 7, x", "x|x + 1")
    );
    type_into(&mut doc, "k", "5");
    assert_eq!(typed(&mut doc, "y").dropped.len(), 1);
    assert_eq!(text(&doc, "q"), "1, 7, x");
    assert_eq!(reference::check(&doc), None);
}

/// An input that shows what is written in it (a choice input) isn't shown
/// by its props alone: refused, not a blank.
#[test]
fn a_choice_input_an_index_from_a_value_names_is_refused() {
    let doc = load(
        r#"<mathInput name="k" prefill="1"/>
<repeatForSequence from="1" to="2" valueName="i" name="r"><choiceInput><choice>a</choice></choiceInput></repeatForSequence>
<p name="p">$r[$k]</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported")
    );
}

/// A value an award's `referencesAreResponses` names and its content reads
/// is a response beside the input the content is compared with
/// (ANSWERS-2.1, #3679); one the content doesn't read is none.
#[test]
fn a_reference_an_awards_content_reads_is_a_response_beside_the_input() {
    for (answer, after) in [
        (
            r#"<answer name="a"><mathInput name="own" prefill="x"/><award referencesAreResponses="$m">$m</award></answer>"#,
            "x, x|2|1",
        ),
        (
            r#"<answer name="a" type="text"><textInput name="own" prefill="b"/><award referencesAreResponses="$t[2]">$t[2]</award></answer>"#,
            "b, b|2|1",
        ),
        (
            r#"<answer name="a"><mathInput name="own" prefill="x"/><award referencesAreResponses="$k">$m</award></answer>"#,
            "x|1|1",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<setup><math name="m">x</math><math name="k">x</math><list name="t" type="text">a b c</list></setup>{answer}<p name="p">$a.submittedResponses|$a.numResponses|$a.creditAchieved</p>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), after, "{answer}");
    }
}

/// An award or a when with nothing in it, or a condition that doesn't
/// parse, earns nothing and leaves the answer's other awards theirs, as in
/// an activity being written (VALUES-1.2).
#[test]
fn an_award_not_yet_written_earns_nothing() {
    for (award, warned) in [
        ("<award></award>", false),
        ("<award/>", false),
        ("<award><when></when></award>", false),
        ("<award><when>$m = </when></award>", true),
        ("<award><when name='w'>$m = x and</when></award>", true),
    ] {
        for (typed, credit) in [("y", "0.5"), ("x", "0")] {
            let mut doc = load(&format!(
                r#"<answer name="a"><mathInput name="m"/>{award}<award credit="0.5">y</award></answer><p name="p">$a.creditAchieved</p>"#
            ))
            .unwrap();
            let bad = (doc.diagnostics().iter()).any(|d| d.code == "cells-bad-math");
            assert_eq!(bad, warned, "{award}");
            common::type_into(&mut doc, "m", typed);
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(common::text(&doc, "p"), credit, "{award} {typed}");
        }
    }
}

/// Bars around a value in a condition are its absolute value; between two
/// conditions `|` is still `or`.
#[test]
fn bars_in_a_condition_are_an_absolute_value() {
    for (when, credits) in [
        ("|$m| = 3", ["1", "1", "0"]),
        ("$m = 4 | $m = 3", ["1", "0", "1"]),
    ] {
        let mut doc = load(&format!(
            r#"<answer name="a"><mathInput name="m"/><award><when>{when}</when></award></answer><p name="p">$a.creditAchieved</p>"#
        ))
        .unwrap();
        let a = doc.resolve_path("a").unwrap();
        for (typed, credit) in ["3", "-3", "4"].into_iter().zip(credits) {
            common::type_into(&mut doc, "m", typed);
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(common::text(&doc, "p"), credit, "{when} {typed}");
        }
    }
}

/// An input written in an answer is a response beside what its
/// `<considerAsResponses>` names, whether a when or an award's content
/// compares it, or nothing does (ANSWERS-1.2).
#[test]
fn an_input_is_a_response_beside_what_is_considered() {
    for (held, after) in [
        ("<award>x</award>", "x, 3|2|1"),
        ("<award><when>$m = x</when></award>", "x, 3|2|1"),
        ("<award><when>$n = 3</when></award>", "x, 3|2|1"),
        (
            "<award><when>$n = 4</when></award><award credit='0.4'>x</award>",
            "x, 3|2|0.4",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<setup><number name="n">3</number></setup><answer name="a"><mathInput name="m"/><considerAsResponses>$n</considerAsResponses>{held}</answer><p name="p">$a.submittedResponses|$a.numResponses|$a.creditAchieved</p>"#
        ))
        .unwrap();
        common::type_into(&mut doc, "m", "x");
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), after, "{held}");
    }
}
