//! A group of several that a reference names is read as what is written in
//! it, text, components and references together (PLACEMENT-1.1,
//! REFERENCES-1.3, #5386), and a select of several as its picks (LISTS-1.1).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn shows(source: &str, shown: &str) {
    let doc = load(source).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), shown, "{source}");
}

#[test]
fn a_group_of_text_and_a_reference_is_read_whole() {
    let setup =
        r#"<number name="v">3</number><math name="w">x</math><boolean name="q">true</boolean>"#;
    for (held, read, shown) in [
        ("a $v", "<text>$g</text>|<math>$g</math>", "a 3|a * 3"),
        (
            "2$v+$w",
            "<math>$g</math>|<math simplify>$g+1</math>",
            "2 * 3 + x|x + 7",
        ),
        ("$v$w", "<math>$g</math>|<text>$g</text>", "3 x|3x"),
        (
            "$q and $q",
            "<boolean>$g</boolean>|<text>$g</text>",
            "true|true and true",
        ),
    ] {
        shows(
            &format!(
                r#"<setup>{setup}<group name="g">{held}</group></setup><p name="p">{read}</p>"#
            ),
            shown,
        );
    }
    shows(
        r#"<setup><repeat name="r" for="1 2" valueName="v"><group name="g">a $v</group></repeat></setup><p name="p"><text>$r[2].g</text>|<math>$r[2].g</math>|<text><group copy="$r[2].g"/></text></p>"#,
        "a 2|a * 2|a 2",
    );
}

/// Through a group that holds nothing else, and an iteration (LISTS-2.4).
#[test]
fn a_group_of_several_is_its_text_through_what_holds_it() {
    let g = r#"<group name="x"><number>4</number><math>q</math></group>"#;
    shows(
        &format!(
            r#"<setup><group name="g">{g}</group><group name="h">$g</group><repeat name="r" for="1 2">{g}</repeat></setup><p name="p"><text>$g</text>|<text>$h</text>|<text>$r[2]</text>|<text>$r[2].x</text></p>"#
        ),
        "4q|4q|4q|4q",
    );
}

#[test]
fn a_select_of_several_is_its_picks_by_any_path() {
    let x = r#"<select name="x" numToSelect="2" withReplacement><option><number>5</number></option></select>"#;
    shows(
        &format!(
            r#"<setup><section name="s">{x}</section><repeat name="r" for="1 2">{x}</repeat></setup><p name="p"><text>$s.x</text>|<text>$r[2].x</text>|<math>($r[2].x)</math>|<sum>$r[2].x</sum>|<list>$r[2].x 1</list></p>"#
        ),
        "5, 5|5, 5|(5, 5)|10|5, 5, 1",
    );
}

/// A text input whose prefill is a response, which no kind is known for, by
/// an index or by a select's name: it stopped the load.
#[test]
fn a_prefill_of_a_response_loads() {
    for (answer, prefill) in [
        (r#"<answer name="x">5</answer>"#, "$x[1]"),
        (
            r#"<select name="o"><option><answer>5</answer></option><option><answer>5</answer></option></select>"#,
            "$o",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup>{answer}</setup><p name="p"><textInput name="ti" prefill="{prefill}"/></p>"#
        ));
        assert!(doc.is_ok(), "{prefill}: {:?}", doc.err());
    }
}

/// An `<updateValue>` of an answer named by its select is refused at load: the
/// core can't tell what its response is held as, and a click stopped it.
#[test]
fn an_update_of_an_answer_by_its_selects_name_is_refused() {
    let doc = load(
        r#"<setup><select name="o"><option><answer>5</answer></option><option><answer>5</answer></option></select></setup><updateValue name="u" target="$o" newValue="7"/>"#,
    );
    let doc = doc.unwrap();
    assert!((doc.diagnostics().iter()).any(|d| d.code == "cells-unsupported"));
}
