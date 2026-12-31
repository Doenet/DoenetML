//! A list of texts or of booleans a `<considerAsResponses>` names is one
//! response holding the list (answer.consider-as-responses, #3412), as a
//! list of maths is: live, submitted, and through a reload.

mod common;

use cells_core::testing::test_utils::load;

fn submitted(doenet: &str) -> String {
    let mut doc = load(doenet).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    let a = doc.resolve_path("ans").unwrap();
    doc.act(a, "submitAnswer", &[]);
    common::text(&doc, "p")
}

#[test]
fn a_list_of_texts_is_one_response() {
    assert_eq!(
        submitted(
            r#"<list type="text" name="L">a b</list><answer name="ans"><considerAsResponses>$L</considerAsResponses><award><when>true</when></award></answer><p name="p">$ans.submittedResponses|$ans.numResponses</p>"#
        ),
        "a, b|1"
    );
}

#[test]
fn a_list_of_booleans_is_one_response() {
    assert_eq!(
        submitted(
            r#"<list type="boolean" name="L">true false</list><answer name="ans"><considerAsResponses>$L</considerAsResponses><award><when>true</when></award></answer><p name="p">$ans.submittedResponses|$ans.numResponses</p>"#
        ),
        "true, false|1"
    );
}

#[test]
fn a_list_of_texts_as_long_as_the_run_says_is_submitted_and_reloaded() {
    let d = r#"<textInput name="ti" prefill="a"/><list type="text" name="L">$ti</list><text name="t">c</text><answer name="ans"><considerAsResponses>$L $t</considerAsResponses><award><when>true</when></award></answer><p name="p">$ans.submittedResponses|$ans.numResponses|$ans.submittedResponses.L</p>"#;
    let mut doc = load(d).unwrap();
    let a = doc.resolve_path("ans").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::text(&doc, "p"), "a, c|2|a");
    let id = doc.typed_text("x y");
    common::set(&mut doc, "ti", "value", id);
    assert_eq!(common::text(&doc, "p"), "a, c|2|a");
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::text(&doc, "p"), "x y, c|2|x y");
    let mut reloaded = load(d).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    assert_eq!(common::text(&reloaded, "p"), "x y, c|2|x y");
}
