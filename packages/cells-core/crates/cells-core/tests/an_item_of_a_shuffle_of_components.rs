//! `$sh[k]` of a shuffle of components, by a number or by an index a value
//! gives, is the component its order puts there, whole (LISTS-2.5, #3163).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::type_into;

/// `body` loaded, with no error.
fn of(body: &str) -> Document {
    let doc = load(body).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{body}: {errors:?}");
    doc
}

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

const SHUFFLES: [&str; 4] = [
    r#"<p name="p"><shuffle name="sh"><group><math>1</math> <math>2</math></group><group><math>3</math> <math>4</math></group></shuffle></p>"#,
    r#"<group name="g"><text>a</text> <text>b</text></group><group name="h"><text>c</text> <text>d</text></group><p name="p"><shuffle name="sh">$g $h</shuffle></p>"#,
    r#"<p name="p"><shuffle name="sh"><m>a</m><group><m>b</m> x</group></shuffle></p>"#,
    r#"<m name="a">a</m><p name="p"><shuffle name="sh">$a <m>b</m></shuffle></p>"#,
];

#[test]
fn by_a_number() {
    for sh in SHUFFLES {
        let doc = of(&format!(r#"{sh}<p name="q">$sh[1], $sh[2]</p>"#));
        assert_eq!(text(&doc, "q"), text(&doc, "p"), "{sh}");
    }
}

#[test]
fn by_an_iterations_index() {
    for sh in SHUFFLES {
        let doc = of(&format!(
            r#"{sh}<p name="q"><repeatForSequence length="2" valueName="v">[$sh[$v]]</repeatForSequence></p>"#
        ));
        let order = text(&doc, "p").replace(", ", "], [");
        assert_eq!(text(&doc, "q"), format!("[{order}]"), "{sh}");
    }
}

#[test]
fn by_what_a_reader_enters() {
    for sh in SHUFFLES {
        let mut doc = of(&format!(
            r#"<mathInput name="i" prefill="1"/>{sh}<p name="q">$sh[$i]</p>"#
        ));
        let shown = text(&doc, "p");
        let (first, second) = shown.split_once(", ").unwrap();
        assert_eq!(text(&doc, "q"), first, "{sh}");
        type_into(&mut doc, "i", "2");
        assert_eq!(text(&doc, "q"), second, "{sh}");
    }
}

/// What is typed in an input of the group an index picks is the group's.
#[test]
fn an_input_in_a_group_picked_is_the_groups() {
    let mut doc = of(
        r#"<shuffle name="sh"><group>A: <mathInput name="a"/> <math name="x">$a</math></group><group>B: <mathInput name="b"/> <math name="y">$b</math></group></shuffle><p name="q">$sh[1]$sh[2]</p><p name="r">$a|$b</p>"#,
    );
    type_into(&mut doc, "a", "7");
    type_into(&mut doc, "b", "8");
    assert_eq!(text(&doc, "r"), "7|8");
    let q = text(&doc, "q");
    assert!(q.contains("7 7") && q.contains("8 8"), "{q}");
}

/// A written group of an item that is no group is an error still, as one of
/// any component that is none (references.md).
#[test]
fn a_group_written_of_an_item_that_is_none_is_an_error() {
    let doc = load(
        r#"<shuffle name="sh"><p>a</p><p>b</p></shuffle><p name="q"><group extend="$sh[1]"/></p>"#,
    )
    .unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.code == "doenet-e0063"));
}

/// A paragraph or a section made from one of its type, by its place, is
/// that one: what it holds, its names and its `hide`.
#[test]
fn a_tag_of_its_type_extends_an_item_by_its_place() {
    let doc = load(
        r#"<setup><p name="a">A<math name="m">x</math></p><p name="b">B<math name="m">y</math></p></setup>
<shuffle name="sh">$a $b</shuffle><shuffle name="t"><p hide="true">C</p><p hide="true">D</p></shuffle>
<p name="p" extend="$sh[1]">!</p><p name="q" extend="$sh[2]"/><p name="r">$p.m$q.m</p><p name="u" extend="$t[1]"/><p name="v" extend="$t[1]" hide="false"/>"#,
    )
    .unwrap();
    assert!(
        (doc.diagnostics().iter()).all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let shown = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    let (p, q, r) = (shown("p"), shown("q"), shown("r"));
    assert!(
        (p == "Ax!" && q == "By" && r == "xy") || (p == "By!" && q == "Ax" && r == "yx"),
        "{p} {q} {r}"
    );
    assert!(doc.hidden_value(doc.resolve_path("u").unwrap()));
    assert!(!doc.hidden_value(doc.resolve_path("v").unwrap()));
}

/// So is a `<feedback>`, bare or in a group, of a condition or of an award
/// (#3767).
#[test]
fn a_feedback_is_an_item() {
    let doc = of(
        r#"<feedback name="f" condition="true">hi</feedback><p name="p"><shuffle name="sh"><m>a</m><feedback extend="$f"/><group><feedback condition="true">yes</feedback></group><feedback condition="false">no</feedback></shuffle></p><p name="q">$sh[1], $sh[2], $sh[3], $sh[4]</p>"#,
    );
    let shown = text(&doc, "p");
    assert!(shown.contains("hi") && shown.contains("yes"), "{shown}");
    assert_eq!(text(&doc, "q"), shown);

    let mut doc = of(
        r#"<answer name="ans"><mathInput name="i"/><award name="w" feedbackText="good"><math>x</math></award></answer><p name="p"><shuffle name="sh"><m>a</m><feedback extend="$w.feedback"/></shuffle></p><shuffle name="t" extend="$sh" hide/><p name="q">$sh[1], $sh[2]</p><p name="r">$t[1], $t[2]</p>"#,
    );
    assert!(!text(&doc, "q").contains("good"));
    type_into(&mut doc, "i", "x");
    let ans = doc.resolve_path("ans").unwrap();
    doc.submit(ans);
    let shown = text(&doc, "p");
    assert!(shown.contains("good"), "{shown}");
    assert_eq!(text(&doc, "q"), shown);
    let copied = text(&doc, "r");
    assert!(copied.contains("good") && copied.contains('a'), "{copied}");
}
