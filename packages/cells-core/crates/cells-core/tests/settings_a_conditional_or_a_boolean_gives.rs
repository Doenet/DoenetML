//! What a conditional that shows nothing gives an attribute is told of at
//! load (#5716), and a boolean in `addControls` stands for a word in lower
//! case, as one written is read (#5714).

mod common;
use cells_core::testing::test_utils::load;
use common::text;

/// The attributes an info at load says are read as not written.
fn told(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    let mut told: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-setting-default")
        .map(|d| d.attribute.clone().unwrap_or_default())
        .collect();
    told.sort();
    told
}

#[test]
fn a_conditional_that_may_show_nothing_is_told_of() {
    let with = |rest: &str| {
        format!(
            r#"<booleanInput name="b"/><conditionalContent name="c" hide><case condition="$b"><boolean>false</boolean></case>{rest}</conditionalContent>
            <graph showBorder="$c"><point draggable="$c" addControls="$c">(1,2)</point></graph>"#
        )
    };
    assert_eq!(told(&with("")), ["addControls", "draggable", "showBorder"]);
    // One with an else always gives a value.
    let always = with("<else><boolean>true</boolean></else>");
    assert_eq!(told(&always), Vec::<String>::new());
    // One no reader decides is as it is for good.
    let fixed = with("").replace("$b", "false");
    assert_eq!(told(&fixed), Vec::<String>::new());
}

#[test]
fn a_boolean_is_a_word_in_lower_case() {
    let doc = load(
        r#"<graph><circle name="c" addControls="true"/><regularPolygon name="r" addControls="true"/><rectangle name="w" addControls="true"/><circle name="d" addControls="centerAndRadius"/><vector name="v" addControls="headAndTail"/></graph>
        <p name="p">$c.addControls $r.addControls $w.addControls $d.addControls $v.addControls</p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "centerandradius centerandradius centerwidthandheight centerandradius headandtail"
    );
}
