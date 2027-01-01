//! An answer whose content is a collection of texts that isn't a `<list>`
//! (a repeat, a sort) is compared with a list of texts typed
//! (answer.text-list). A repeat's were shown in the page, the answer given
//! away, and what was typed earned nothing.

use cells_core::testing::test_utils::load;

mod common;
use common::v;

#[test]
fn it_is_compared_entry_by_entry_and_not_shown() {
    for content in [
        r#"<repeat for="a b" type="text" valueName="v"><text>$v</text></repeat>"#,
        r#"<repeat for="a b" type="text" valueName="v">$v</repeat>"#,
        r#"<repeatForSequence type="letters" from="a" to="b" valueName="v"><text>$v</text></repeatForSequence>"#,
        r#"<sort type="text">b a</sort>"#,
        r#"<collect componentType="text" from="$g"/>"#,
        "$s",
        "$r",
    ] {
        for answer in [
            format!(r#"<answer name="a" matchPartial>{content}</answer>"#),
            format!(r#"<answer name="a" matchPartial type="text">{content}</answer>"#),
            format!(r#"<answer name="a"><award matchPartial>{content}</award></answer>"#),
        ] {
            let source = format!(
                r#"<setup><group name="g"><text>a</text><text>b</text></group><sort name="s" type="text">b a</sort>
                <repeat name="r" for="a b" type="text" valueName="w"><text>$w</text></repeat></setup>{answer}"#
            );
            for (typed, credit) in [("a, b", 1.0), ("a, c", 0.5), ("c", 0.0), ("a b", 0.0)] {
                let mut doc = load(&source).unwrap();
                let errors = (doc.diagnostics().iter())
                    .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
                    .count();
                assert_eq!(errors, 0, "{answer}: {:?}", doc.diagnostics());
                let a = doc.resolve_path("a").unwrap();
                assert_eq!(doc.rendered_text(a), "", "{answer}");
                let input = doc.answer_inputs(a)[0];
                let id = doc.typed_text(typed);
                doc.act(input, "updateImmediateValue", &[id]);
                doc.act(input, "updateValue", &[]);
                doc.submit(a);
                assert_eq!(v(&doc, "a", "creditAchieved"), credit, "{answer} {typed}");
            }
        }
    }
}
