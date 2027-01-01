//! What is written in an answer and is no part of one, a paragraph or a
//! figure, is left out with a warning at it, and the answer is graded.

use cells_core::testing::test_utils::load;

mod common;
use common::{text, type_into};

#[test]
fn what_is_no_part_of_an_answer_is_left_out() {
    for stray in [
        "<p>hi</p>",
        "<graph/>",
        r#"<matching name="m"><premise>a</premise><response>b</response></matching>"#,
        r#"<cardSort name="m"><card>a</card><pile>b</pile></cardSort>"#,
        "<circle/>",
        r#"<feedback condition="true">hi</feedback>"#,
    ] {
        for rest in [
            r#"<mathInput name="mi"/><award>x</award>"#,
            r#"<mathInput name="mi"/><award><when>$mi = x</when></award>"#,
            r#"<mathInput name="mi"/>x"#,
        ] {
            let source = format!(
                r#"<answer name="a">{stray}{rest}</answer><p name="p">$a.creditAchieved</p>"#
            );
            let mut doc = load(&source).unwrap();
            let left_out = (doc.diagnostics().iter()).filter(|d| d.code == "doenet-w0107");
            assert_eq!(left_out.count(), 1, "{source}: {:?}", doc.diagnostics());
            type_into(&mut doc, "mi", "x");
            let a = doc.resolve_path("a").unwrap();
            doc.act(a, "submitAnswer", &[]);
            assert_eq!(text(&doc, "p"), "1", "{source}");
        }
    }
}

/// What is left out is still named from elsewhere.
#[test]
fn a_figure_left_out_is_read() {
    let doc = load(
        r#"<answer name="a"><graph><point name="P">(3,4)</point></graph><award><when>$P.x = 3</when></award></answer><p name="p">$P.y</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "4");
}

/// One with nothing else earns nothing.
#[test]
fn an_answer_of_a_paragraph_alone_is_drawn() {
    let mut doc =
        load(r#"<answer name="a"><p>hi</p></answer><p name="p">$a.creditAchieved</p>"#).unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(text(&doc, "p"), "0");
}
