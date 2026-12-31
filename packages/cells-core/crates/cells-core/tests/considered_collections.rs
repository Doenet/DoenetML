//! A `<considerAsResponses>` holding a collection that is no list tag: a
//! `<collect>`, a repeat, a select of several, or the points an object is
//! placed by. A reference to one, or a `<collect>` written there, is one
//! response holding the list; each component a repeat written there makes
//! is a response of its own (answer.consider-as-responses, #3412).

mod common;

use cells_core::testing::test_utils::load;

/// How many responses a submission records, and what `p` shows after it, the
/// source refused nowhere.
fn submitted(source: &str) -> (usize, String) {
    let mut doc = load(source).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{source}: {errors:?}");
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    let shown = common::text(&doc, "p");
    let mut fresh = load(source).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(common::text(&fresh, "p"), shown, "{source}, reloaded");
    (doc.answer_recorded(a).len(), shown)
}

fn considering(before: &str, considered: &str, name: &str) -> (usize, String) {
    let field = match name {
        "" => String::new(),
        name => format!("|$a.submittedResponses.{name}"),
    };
    submitted(&format!(
        r#"{before}<answer name="a"><considerAsResponses>{considered}</considerAsResponses><award><when>true</when></award></answer><p name="p">$a.numResponses|$a.submittedResponses{field}</p>"#
    ))
}

const POINTS: &str = r#"<graph name="g"><point>(1,2)</point><point>(3,4)</point><line name="ln" through="(1,2) (3,4)"/><lineSegment name="ls" endpoints="(5,6) (7,8)"/></graph>"#;

#[test]
fn a_collect_is_one_response_named_as_written() {
    let collect = r#"<collect name="c" componentType="point" from="$g"/>"#;
    let one = (1, "1|(1, 2), (3, 4)|(1, 2), (3, 4)".to_string());
    assert_eq!(
        considering(&format!("{POINTS}<setup>{collect}</setup>"), "$c", "c"),
        one
    );
    assert_eq!(considering(POINTS, collect, "c"), one);
}

#[test]
fn a_repeat_by_reference_is_one_response() {
    for (template, shown) in [
        ("<number>$v^2</number>", "1, 4"),
        ("<text>a$v</text>", "a1, a2"),
        ("<boolean>$v = 1</boolean>", "true, false"),
    ] {
        let repeat = format!(
            r#"<setup><repeatForSequence name="r" length="2" valueName="v">{template}</repeatForSequence></setup>"#
        );
        assert_eq!(
            considering(&repeat, "$r", "r"),
            (1, format!("1|{shown}|{shown}"))
        );
    }
}

/// Of as many entries as it has when submitted.
#[test]
fn a_repeat_of_a_live_count_is_recorded_as_long_as_it_is() {
    let source = r#"<mathInput name="n" prefill="2"/><setup><repeatForSequence name="r" length="$n" valueName="v"><number>$v^2</number></repeatForSequence></setup><answer name="a"><considerAsResponses>$r</considerAsResponses><award><when>true</when></award></answer><p name="p">$a.submittedResponses</p>"#;
    let mut doc = load(source).unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    common::type_into(&mut doc, "n", "3");
    assert_eq!(common::text(&doc, "p"), "1, 4");
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::text(&doc, "p"), "1, 4, 9");
}

/// They stopped the whole document from loading.
#[test]
fn the_points_a_line_or_a_segment_is_placed_by_are_one_response() {
    assert_eq!(
        considering(POINTS, "$ln.points $ls.endpoints", ""),
        (2, "2|(1, 2), (3, 4), (5, 6), (7, 8)".into())
    );
}

/// In the order written, among others.
#[test]
fn a_select_of_several_keeps_its_place() {
    let made = r#"<setup><select name="s" numToSelect="2" type="number">1 1 1</select><number name="k">7</number></setup>"#;
    assert_eq!(
        considering(made, "$s $k", "s"),
        (2, "2|1, 1, 7|1, 1".into())
    );
    assert_eq!(considering(made, "$k $s", "k"), (2, "2|7, 1, 1|7".into()));
}

/// Each component a repeat written there makes, as many as the run makes.
#[test]
fn each_component_of_a_repeat_written_there_is_a_response() {
    let source = r#"<mathInput name="n" prefill="2"/><answer name="a"><considerAsResponses><repeatForSequence length="$n" valueName="v"><number>$v^2</number></repeatForSequence></considerAsResponses><award><when>true</when></award></answer><p name="p">$a.numResponses</p>"#;
    let mut doc = load(source).unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(doc.answer_recorded(a).len(), 2);
    common::type_into(&mut doc, "n", "3");
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(doc.answer_recorded(a).len(), 3);
    assert_eq!(common::text(&doc, "p"), "3");
}

/// The answer's own repeat of inputs, named whole or by an iteration that no
/// when reads: each input a response.
#[test]
fn an_answers_own_repeat_of_inputs_is_a_response_each() {
    let repeat =
        r#"<repeat name="r" for="1 2" valueName="v"><mathInput name="mi" prefill="$v"/></repeat>"#;
    for considered in ["$r", "$r[1].mi $r[2].mi"] {
        assert_eq!(
            submitted(&format!(
                r#"<answer name="a">{repeat}<considerAsResponses>{considered}</considerAsResponses><award><when>true</when></award></answer><p name="p">$a.numResponses|$a.submittedResponses</p>"#
            )),
            (2, "2|1, 2".into()),
            "{considered}"
        );
    }
}
