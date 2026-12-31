//! `simplifyOnCompare` written as a reference (ATTRIBUTES-1.4, #5713): each
//! side of a symbolic comparison is simplified as what it reads says as the
//! document runs, in a condition and against an award's or answer's
//! content; read as not written where that is none of its words.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::{set, text, type_into};

fn submit(doc: &mut Document, name: &str) {
    let answer = doc.resolve_path(name).unwrap();
    doc.act(answer, "submitAnswer", &[]);
}

#[test]
fn a_condition_follows_the_level() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/><text name="t">foo</text><number name="n">1</number>
<p name="p"><boolean symbolicEquality simplifyOnCompare="$b"><math>x+x</math> = <math>2x</math></boolean></p>
<p name="q"><boolean symbolicEquality simplifyOnCompare="$t"><math>x+x</math> = <math>2x</math></boolean> <boolean symbolicEquality simplifyOnCompare="$n"><math>x+x</math> = <math>2x</math></boolean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "true");
    assert_eq!(text(&doc, "q"), "false false");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), "false");
    let found: Vec<_> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| matches!(*c, "doenet-w0279" | "doenet-w0203"))
        .collect();
    assert_eq!(found, ["doenet-w0279", "doenet-w0203"]);
}

#[test]
fn grading_follows_the_level() {
    let mut doc = load(
        r#"<booleanInput name="b"/>
<answer name="content" symbolicEquality simplifyOnCompare="$b"><mathInput name="m1"/>2x</answer>
<answer name="award" symbolicEquality simplifyOnCompare="$b"><mathInput name="m2"/><award>2x</award></answer>
<answer name="when" symbolicEquality simplifyOnCompare="$b"><mathInput name="m3"/><award><when>$m3 = 2x</when></award></answer>
<p name="p">$content.creditAchieved $award.creditAchieved $when.creditAchieved</p>"#,
    )
    .unwrap();
    for (level, want) in [(0.0, "0 0 0"), (1.0, "1 1 1"), (0.0, "0 0 0")] {
        set(&mut doc, "b", "value", level);
        for (answer, input) in [("content", "m1"), ("award", "m2"), ("when", "m3")] {
            type_into(&mut doc, input, "x+x");
            submit(&mut doc, answer);
        }
        assert_eq!(text(&doc, "p"), want, "{level}");
    }
}
