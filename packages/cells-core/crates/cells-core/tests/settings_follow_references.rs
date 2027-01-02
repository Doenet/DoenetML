//! Settings given by references that were read, without a word, as if they
//! weren't written, or that dropped another setting (ATTRIBUTES-1.2, #4820).

mod common;
use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::*;
use serde_json::Value;

/// The values of prop `key` in the page's tree, in the order made.
fn shown(doc: &Document, key: &str) -> Vec<Value> {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(doc);
    let mut found: Vec<_> = (root.elements.iter())
        .filter_map(|(id, element)| match element {
            Element::Component { properties, .. } => Some((id, properties.get(key)?.clone())),
            Element::Error { .. } => None,
        })
        .collect();
    found.sort_by_key(|(id, _)| **id);
    found.into_iter().map(|(_, value)| value).collect()
}

/// The title was blank.
#[test]
fn a_title_that_references_decide_follows_them() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/>
        <problem name="s" includeAutoName="$b" includeAutoNumber="true"><title/><p>1</p></problem>
        <section name="u" includeAutoNumberIfNoTitle="$b"><p>1</p></section>
        <exercise name="v" noAutoTitle="$b"><p>1</p></exercise>
        <aside name="w" includeAutoNameIfNoTitle="$b"><p>1</p></aside>
        <proof name="x" noAutoTitle="$b"><p>1</p></proof>
        <p name="p">$s.title|$u.title|$v.title|$w.title|$x.title</p>"#,
    )
    .unwrap();
    let both = [text(&doc, "p"), {
        set(&mut doc, "b", "value", 0.0);
        text(&doc, "p")
    }];
    // As with the value of each written in its place.
    let written = ["true", "false"].map(|b| {
        let doc = load(&format!(
            r#"<booleanInput name="b" prefill="true"/>
            <problem name="s" includeAutoName="{b}" includeAutoNumber="true"><title/><p>1</p></problem>
            <section name="u" includeAutoNumberIfNoTitle="{b}"><p>1</p></section>
            <exercise name="v" noAutoTitle="{b}"><p>1</p></exercise>
            <aside name="w" includeAutoNameIfNoTitle="{b}"><p>1</p></aside>
            <proof name="x" noAutoTitle="{b}"><p>1</p></proof>
            <p name="p">$s.title|$u.title|$v.title|$w.title|$x.title</p>"#
        ))
        .unwrap();
        text(&doc, "p")
    });
    assert_eq!(both, written);
    assert_ne!(both[0], both[1]);
}

/// It had no value over math, and `forceSymbolic` was dropped.
#[test]
fn a_spread_whose_population_a_reference_gives_is_its_expression() {
    let mut doc = load(
        r#"<booleanInput name="b"/><mathInput name="k" prefill="3"/><p name="p"><variance population="$b">x y</variance>; <standardDeviation population="$b" forceSymbolic>3 1</standardDeviation>; <variance population="$b"><repeatForSequence from="1" to="$k" valueName="v"><number>$v</number></repeatForSequence></variance></p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "(x² + y² - (x + y)²/2)/1; sqrt((3² + 1² - (3 + 1)²/2)/1); 1"
    );
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(
        text(&doc, "p"),
        "(x² + y² - (x + y)²/2)/2; sqrt((3² + 1² - (3 + 1)²/2)/2); 0.667"
    );
}

/// The label was "Check Work" whatever the reference held.
#[test]
fn a_button_says_whether_it_shows_correctness_as_a_reference_decides() {
    let mut doc = load(
        r#"<booleanInput name="b"/><answer name="a" showCorrectness="$b">x</answer>
        <section name="s" sectionWideCheckWork showCorrectness="$b"><answer>x</answer></section>
        <section showCorrectness="$b"><answer name="c">x</answer><answer name="d" showCorrectness>x</answer></section>
        <p name="p">$a.submitLabel, $s.submitLabel, $c.submitLabel, $d.submitLabel</p>"#,
    )
    .unwrap();
    let no = "Submit Response";
    assert_eq!(text(&doc, "p"), format!("{no}, {no}, {no}, Check Work"));
    set(&mut doc, "b", "value", 1.0);
    let yes = "Check Work";
    assert_eq!(text(&doc, "p"), format!("{yes}, {yes}, {yes}, {yes}"));
}

/// It was expanded whatever the reference held.
#[test]
fn a_text_input_expanded_by_a_reference_follows_it() {
    let mut doc = load(
        r#"<booleanInput name="b"/><textInput name="x" expanded="$b"/><textInput name="y" expanded="$b" width="80%" height="90px"/>
        <answer expanded="$b"><textInput name="z"/><award><when>$z = hi</when></award></answer><answer type="text" expanded="$b">hi</answer>
        <p name="p">$x.expanded $x.width, $y.width $y.height, $z.expanded $z.width</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false 100px, 100px 90px, false 100px");
    assert_eq!(shown(&doc, "expanded"), [false, false, false, false]);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "true 100%, 80% 90px, true 100%");
    assert_eq!(shown(&doc, "expanded"), [true, true, true, true]);
}

/// The page showed them as if it weren't written.
#[test]
fn the_page_follows_references_in_settings_only_it_reads() {
    let doc = load(
        r#"<booleanInput name="b" prefill="true"/><number renderAsMath="$b">5.125</number><subsetOfRealsInput fixed="$b"/><subsetOfRealsInput disabled="$b"/>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "latex"), ["5.13"]);
    assert_eq!(
        shown(&doc, "fixed").iter().filter(|f| **f == true).count(),
        2
    );
}

/// `domain` had one interval, and one written for each input was refused.
#[test]
fn a_functions_domain_has_an_interval_for_each_input_a_reference_counts() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><function name="f" numInputs="$n">x+y</function><function name="g" numInputs="$n" domain="(0,1) (2,3)">x+y</function>
        <p name="p">$f.domain; $g.domain; $$g(1/2, 5/2); $$g(5, 5)</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(-∞, ∞), (-∞, ∞); (0, 1), (2, 3); 3; ＿");
    type_into(&mut doc, "n", "1");
    assert_eq!(text(&doc, "p"), "(-∞, ∞); (-∞, ∞); ＿; ＿");
}

/// Settings read as the document loads: an error at each reference to what
/// can change, where there was none, or one at no place.
#[test]
fn a_reference_in_a_setting_read_at_the_load_is_an_error_at_it() {
    for (source, attr) in [
        (r#"<answer handGraded="$b">x</answer>"#, "handGraded"),
        (
            r#"<aside boxed completedColor="$t"><p>1</p></aside>"#,
            "completedColor",
        ),
        (
            r#"<proof boxed notStartedColorDarkMode="$t"><p>1</p></proof>"#,
            "notStartedColorDarkMode",
        ),
    ] {
        let doc = load(&format!(
            r#"<booleanInput name="b"/><textInput name="t"/>{source}"#
        ))
        .unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| format!("{:?}", d.kind) == "Error")
            .map(|d| (d.code, d.message.contains(&format!("`{attr}`"))))
            .collect();
        assert_eq!(errors, [("doenet-e0090", true)], "{source}");
    }
}

/// It was refused.
#[test]
fn a_step_is_boxed_as_its_cascades_box_all_reads() {
    let mut doc = load(
        r#"<booleanInput name="b"/><cascade boxAll="$b"><section name="s"><p>a</p></section><aside name="t"><p>a</p></aside><section name="u" boxed="false"><p>a</p></section></cascade>
        <p name="p">$s.boxed $t.boxed $u.boxed</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false false false");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "true true false");
}

/// A group made from one in an iteration was refused in a `<text>`
/// (REFERENCES-1.3, #5386).
#[test]
fn a_text_holds_a_group_made_from_one_in_an_iteration() {
    let doc = load(
        r#"<repeat name="r" for="1 2" valueName="v"><group name="g"><math>$v</math></group>
        <group name="h"><math>$v</math><math>3</math></group></repeat>
        <text name="a">a <group copy="$r[1].g"/> b</text><text name="b"><group extend="$r[2].g"/></text>
        <text name="c"><group copy="$r[1].h"/></text>"#,
    )
    .unwrap();
    for (name, says) in [("a", "a 1 b"), ("b", "2"), ("c", "13")] {
        assert_eq!(text(&doc, name), says, "{name}");
    }
}
