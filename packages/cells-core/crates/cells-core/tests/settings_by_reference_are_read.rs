//! An on/off or word setting given by a reference is what the reference
//! holds, fixed or changing (ATTRIBUTES-1.2): never on for being written, nor
//! off for being a reference.

use cells_core::testing::test_utils::load;

mod common;
use common::{set, text};

/// The credit `answer` earns submitted with `unordered="$b"`, `b` as
/// written in `b`.
fn credit(b: &str, body: &str) -> String {
    let shown = r#"<p name="p">$ans.creditAchieved</p>"#;
    let mut doc = load(&format!("{b}{body}{shown}")).unwrap();
    let answer = doc.resolve_path("ans").unwrap();
    doc.act(answer, "submitAnswer", &[]);
    text(&doc, "p")
}

/// A list an award compares with is in any order while its `unordered` says
/// so (LISTS-2.3, ANSWERS-2.5).
#[test]
fn a_lists_unordered_decides_the_credit() {
    let typed = r#"<mathInput name="mi" list="true" prefill="2, 1"/>"#;
    let listed = r#"<list name="l" unordered="$b">1 2</list>"#;
    let bodies = [
        format!(r#"<answer name="ans">{typed}<award>{listed}</award></answer>"#),
        format!(r#"<answer name="ans">{typed}{listed}</answer>"#),
        format!(r#"{listed}<answer name="ans">{typed}<award>$l</award></answer>"#),
        format!(r#"{listed}<answer name="ans">{typed}<award><when>$mi = $l</when></award></answer>"#),
        r#"<list name="l" type="text" unordered="$b">x y</list><list name="k" type="text">y x</list><answer name="ans"><award><when>$l = $k</when></award></answer>"#.to_string(),
    ];
    for body in &bodies {
        for (says, earns) in [("true", "1"), ("false", "0")] {
            for b in [
                format!(r#"<setup><boolean name="b">{says}</boolean></setup>"#),
                format!(r#"<booleanInput name="b" prefill="{says}"/>"#),
            ] {
                assert_eq!(credit(&b, body), earns, "{b}{body}");
            }
        }
    }
}

/// Each side's own is read: one that is on is enough.
#[test]
fn either_list_may_be_the_unordered_one() {
    let mut doc = load(
        r#"<booleanInput name="a"/><booleanInput name="b"/>
        <list name="l" type="text" unordered="$a">x y</list><list name="k" type="text" unordered="$b">y x</list>
        <list name="m" type="number" unordered="$a">1 2</list><list name="n" type="number" unordered="$b">2 1</list>
        <p name="p"><boolean>$l = $k</boolean> <boolean>$m = $n</boolean></p>"#,
    )
    .unwrap();
    for (a, b, equal) in [(0.0, 0.0, "false"), (1.0, 0.0, "true"), (0.0, 1.0, "true")] {
        set(&mut doc, "a", "value", a);
        set(&mut doc, "b", "value", b);
        assert_eq!(text(&doc, "p"), format!("{equal} {equal}"), "{a} {b}");
    }
}

/// answer.disable-wrong-choices, by what `disableWrongChoices` holds as it
/// is submitted.
#[test]
fn wrong_choices_are_disabled_as_the_reference_says() {
    for (says, disabled) in [("true", "true"), ("false", "false")] {
        for b in [
            format!(r#"<setup><boolean name="b">{says}</boolean></setup>"#),
            format!(r#"<booleanInput name="b" prefill="{says}"/>"#),
        ] {
            let body = r#"<answer name="ans" disableWrongChoices="$b"><choice credit="1">x</choice><choice name="c" preSelect="true">y</choice></answer>"#;
            let mut doc = load(&format!(r#"{b}{body}<p name="p">$c.disabled</p>"#)).unwrap();
            let answer = doc.resolve_path("ans").unwrap();
            doc.act(answer, "submitAnswer", &[]);
            assert_eq!(text(&doc, "p"), disabled, "{b}");
        }
    }
}

/// The view of `src`, as what is sent a renderer.
fn view(src: &str) -> String {
    let doc = load(src).unwrap();
    let flags = cells_core::view::DisplayFlags::default();
    let mut view = cells_core::view::View::new(&doc, flags, Default::default());
    serde_json::to_string(&view.tree(&doc)).unwrap()
}

/// A `fixed` spreadsheet sends each of its cells so (spreadsheet.reader-edits),
/// and a point where its label goes.
#[test]
fn a_spreadsheet_and_a_point_are_sent_what_the_reference_holds() {
    for (says, fixed) in [("true", true), ("false", false)] {
        for b in [
            format!(r#"<setup><boolean name="b">{says}</boolean></setup>"#),
            format!(r#"<booleanInput name="b" prefill="{says}"/>"#),
        ] {
            let sent = view(&format!(r#"{b}<spreadsheet fixed="$b"/>"#));
            assert_eq!(
                sent.contains(r#""cellsFixed":[[true,"#),
                fixed,
                "{b}: {sent}"
            );
        }
    }
    let sent = view(
        r#"<setup><text name="t">lowerLeft</text></setup>
        <graph><point labelPosition="$t"><label>P</label>(1,2)</point></graph>"#,
    );
    assert!(sent.contains(r#""labelPosition":"lowerleft""#), "{sent}");
}
