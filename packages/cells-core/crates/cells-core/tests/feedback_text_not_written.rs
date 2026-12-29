//! An award's and a choice's `feedbackText`, not written, is a blank, not
//! the empty text (VALUES-2.3, #4555).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_feedback_text_not_written_is_a_blank() {
    let src = r#"<setup><answer><mathInput/><award name="w1">1</award><award name="w2" feedbackText="hello">2</award><award name="w3" feedbackText="">3</award></answer></setup>
        <p name="p">$w1.feedbackText|<text extend="$w1.feedbackText"/>|$w2.feedbackText|[$w3.feedbackText]</p>
        <p name="q"><boolean>$w1.feedbackText = $w1.feedbackText</boolean>|<boolean>$w2.feedbackText = $w2.feedbackText</boolean></p>
        <setup><choiceInput><choice name="c">a</choice><choice name="d" feedbackText="x">b</choice></choiceInput></setup>
        <p name="r">$c.feedbackText|$d.feedbackText</p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "＿|＿|hello|[]");
        assert_eq!(text(&doc, "q"), "false|true");
        assert_eq!(text(&doc, "r"), "＿|x");
    }
}
