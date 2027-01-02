//! What is written in an award beside what it compares and is no part of
//! it is left out with a warning at it, and the answer is graded.

use cells_core::testing::test_utils::load;

mod common;
use common::{text, type_into};

#[test]
fn what_is_no_part_of_an_award_is_left_out() {
    for stray in [
        "<p>hi</p>",
        "<graph/>",
        "<hint>hi</hint>",
        "<label>hi</label>",
        "<feedback>hi</feedback>",
        "<em>hi</em>",
        "<answer>2</answer>",
    ] {
        for holds in ["x", "<math>x</math>", "<when>$mi = x</when>", "$x"] {
            for award in [format!("{stray}{holds}"), format!("{holds} {stray}")] {
                let source = format!(
                    r#"<math name="x">x</math><answer name="a"><mathInput name="mi"/><award credit="0.5">{award}</award></answer><p name="p">$a.creditAchieved</p>"#
                );
                let mut doc = load(&source).unwrap();
                let codes: Vec<_> = (doc.diagnostics().iter().map(|d| d.code))
                    .filter(|c| !c.starts_with("doenet-a"))
                    .collect();
                assert_eq!(codes, ["doenet-w0107"], "{source}: {:?}", doc.diagnostics());
                type_into(&mut doc, "mi", "x");
                let a = doc.resolve_path("a").unwrap();
                doc.act(a, "submitAnswer", &[]);
                assert_eq!(text(&doc, "p"), "0.5", "{source}");
            }
        }
    }
}

/// What is left out is still named from elsewhere, and an author's own
/// `<setup>` is no content.
#[test]
fn what_is_left_out_is_read() {
    for (open, close) in [("", ""), ("<setup>", "</setup>")] {
        let doc = load(&format!(
            r#"<answer name="a"><award>{open}<graph><point name="P">(3,4)</point></graph>{close}<math>$P.x</math></award></answer><p name="p">$P.y</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "4");
    }
}
