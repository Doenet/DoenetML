//! What an extend or a reference may be made from, and the one error each
//! that may not has: a label from a text (INHERITANCE-1.9, #5815), one
//! thing from a list in error (DIAGNOSTICS-2.4, #5766), a list of another
//! `type` (LISTS-2.8, #4988), a branch of a choice (REFERENCES-1.9, #4990),
//! and a list from itself (NAMES-1.7, #5414).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn codes(src: &str) -> Vec<String> {
    (load(src).unwrap().diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| !c.starts_with("doenet-a") && c != "cells-label-labels-nothing")
        .collect()
}

#[test]
fn a_label_is_made_from_a_text_whole_or_by_a_property() {
    let src = r#"<mathInput name="mi" prefill="1"/><label name="m">two</label><text name="t">v $mi</text>
        <p name="p">[<label extend="$m.value"/>] [<label name="a" extend="$t"/>] [<label copy="$m.value"/>] [<label extend="$t.value"/>] [<label extend="$a"/>]</p>
        <graph><point name="P"><label extend="$t.value"/></point></graph><p name="q">$P.label</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "[two] [v 1] [two] [v 1] [v 1]");
    type_into(&mut doc, "mi", "5");
    assert_eq!(text(&doc, "p"), "[two] [v 5] [two] [v 5] [v 5]");
    assert_eq!(text(&doc, "q"), "v 5");
    assert!(codes(src).is_empty());
    // Not from a math (REFERENCES-2.2).
    let math = r#"<math name="x">x</math><p><label extend="$x"/></p>"#;
    assert_eq!(codes(math), ["doenet-e0065"]);
}

#[test]
fn one_thing_made_from_a_list_in_error_reports_nothing_more() {
    for tag in ["sort", "shuffle", "list"] {
        let made = r#"<p><math extend="$s"/>|<text copy="$s"/></p>"#;
        let wrong = format!(r#"<{tag} name="s"><number>3</number><text>a</text></{tag}>{made}"#);
        assert_eq!(codes(&wrong), ["doenet-e0076"], "{tag}");
        let right = format!(r#"<{tag} name="s"><number>3</number></{tag}><math extend="$s"/>"#);
        assert!(
            !codes(&right).contains(&"doenet-e0076".to_string()),
            "{tag}"
        );
    }
    let of_two = r#"<list name="s">1 2</list><math extend="$s"/>"#;
    assert_eq!(codes(of_two), ["doenet-e0064"]);
}

#[test]
fn a_type_on_an_extend_of_a_list_is_one_error_whichever_it_names() {
    for ty in ["math", "text", "number"] {
        let src = format!(
            r#"<list name="b" type="math">1 2</list><p><list extend="$b" type="{ty}"/></p>"#
        );
        assert_eq!(codes(&src), ["doenet-e0056"], "{ty}");
    }
}

#[test]
fn a_branch_of_a_choice_is_extended_nowhere() {
    let choices = r#"<setup><conditionalContent><case name="c" condition="false"><text>a</text></case><else name="e"><text>b</text></else></conditionalContent>
        <select><option name="o"><text>c</text></option></select></setup>"#;
    for (use_, tag) in [
        (r#"<case extend="$c"/>"#, "`<case>`"),
        (r#"<else extend="$e"/>"#, "`<else>`"),
        (r#"<option extend="$o"/>"#, "`<option>`"),
        ("$c", "`<case>`"),
        ("$e", "`<else>`"),
        ("$o", "`<option>`"),
    ] {
        let doc = load(&format!("{choices}<section>{use_}</section>")).unwrap();
        let found: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-e0061")
            .collect();
        assert_eq!(found.len(), 1, "{use_}");
        assert!(
            found[0].message.starts_with(tag),
            "{use_}: {}",
            found[0].message
        );
    }
}

#[test]
fn a_list_made_from_itself_is_a_cycle_whatever_it_holds() {
    for src in [
        r#"<list name="a" extend="$a"><math>1</math></list>"#,
        r#"<list name="a">$a 1</list>"#,
    ] {
        assert_eq!(codes(src), ["doenet-e0005"], "{src}");
    }
    let two = r#"<list name="a" extend="$b"><math>1</math></list><list name="b" extend="$a"><text>q</text></list>"#;
    assert_eq!(codes(two), ["doenet-e0005"; 2]);
    let mix = r#"<list name="b"><math>1</math></list><list extend="$b"><text>q</text></list>"#;
    assert_eq!(codes(mix), ["doenet-e0076"]);
}
