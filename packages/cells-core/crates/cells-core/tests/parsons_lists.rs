//! A parsons problem's solution column holds one entry per block placed
//! where a reference reads it (#4927).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn the_solution_column_holds_the_blocks_placed() {
    let src = r#"<parsons name="p" shuffle="false">
  <shortDescription>Steps</shortDescription>
  <block indent="0">a</block><block indent="1">b</block><block>c</block>
</parsons>
<p name="q">$p.numBlocksInSolution|$p.solutionOrder|$p.solutionIndents|<count>$p.initialOrder</count></p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "q"), "0|||3");
    let p = doc.resolve_path("p").unwrap();
    doc.act(p, "updateArrangement", &[2.0, 1.0, 0.0, 1.0, 0.0, 0.0]);
    assert_eq!(text(&doc, "q"), "2|2, 1|1, 0|3");
}

/// A child a problem doesn't take is a warning at the problem (#4928);
/// its blocks, `<anyOrder>`s, label and descriptions are taken.
#[test]
fn a_child_a_problem_does_not_take_is_a_warning() {
    let warned = |src: &str| {
        let doc = load(src).unwrap();
        doc.diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-w0107")
            .count()
    };
    assert_eq!(
        warned(
            r#"<parsons><shortDescription>a</shortDescription><block>a</block><p>x</p><block>b</block></parsons>"#
        ),
        1
    );
    assert_eq!(
        warned(
            r#"<parsons><label>L</label><shortDescription>a</shortDescription><description>d</description><block>a</block><anyOrder><block>b</block><block>c</block></anyOrder></parsons>"#
        ),
        0
    );
}

/// A group or a repeat among its children is no child it doesn't take:
/// what it puts there is the problem's (#4925).
#[test]
fn a_group_or_a_repeat_is_no_stray_child() {
    for src in [
        r#"<parsons shuffle="false"><shortDescription>Count</shortDescription><repeatForSequence from="1" to="3" valueName="v"><block>$v</block></repeatForSequence></parsons>"#,
        r#"<parsons><shortDescription>a</shortDescription><group><block>a</block><block>b</block></group></parsons>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics().iter().all(|d| d.code != "doenet-w0107"),
            "{src}"
        );
    }
}
