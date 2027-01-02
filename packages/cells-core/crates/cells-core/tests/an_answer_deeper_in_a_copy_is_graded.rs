//! An answer anywhere in what is copied is graded in the copy as in the
//! original (COPIES-1.1, ANSWERS-2.2): in a paragraph, a box, a group, a
//! case or an iteration of a copied section or module, not only as its
//! direct child.

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};

const ANSWERS: [&str; 7] = [
    r#"<award name="w"><when>true</when></award>"#,
    r#"<award name="w" credit="$half"><when>true</when></award>"#,
    r#"<mathInput prefill="x"/><award name="w" credit="0.5">x</award>"#,
    r#"<mathInput name="mi" prefill="x"/><award name="w"><when>$mi = y</when></award><award credit="0.5"><when>$mi = x</when></award>"#,
    r#"<mathInput prefill="x"/><group><award>x</award></group>"#,
    r#"<mathInput name="mi" prefill="x"/><when>$mi = x</when>"#,
    r#"<booleanInput name="bi" prefill="true"/><award><when>$bi</when></award>"#,
];

const AROUND: [(&str, &str); 6] = [
    ("", ""),
    ("<p>", "</p>"),
    (
        r#"<sideBySide><aside collapsible="false">"#,
        "</aside></sideBySide>",
    ),
    ("<group><p>", "</p></group>"),
    (
        r#"<conditionalContent><case condition="$half = 0.5"><p>"#,
        "</p></case></conditionalContent>",
    ),
    (
        r#"<repeatForSequence name="r" length="1"><p>"#,
        "</p></repeatForSequence>",
    ),
];

/// What the answer of the section or module `of` is given, submitted.
fn graded(doc: &mut Document, of: &str) -> f64 {
    let path = [format!("{of}.ans"), format!("{of}.r[1].ans")]
        .into_iter()
        .find(|p| doc.resolve_path(p).is_some())
        .unwrap();
    let answer = doc.resolve_path(&path).unwrap();
    doc.act(answer, "submitAnswer", &[]);
    doc.value(&path, "creditAchieved").unwrap()
}

#[test]
fn as_in_the_original() {
    for answer in ANSWERS {
        for (open, close) in AROUND {
            for copy in ["copy", "extend", "copyWithState"] {
                let src = format!(
                    r#"<section name="m"><number name="half">0.5</number>{open}<answer name="ans">{answer}</answer>{close}</section><section {copy}="$m" name="c"/>"#
                );
                for load in [load, load_unpruned] {
                    let mut doc = load(&src).unwrap();
                    let original = graded(&mut doc, "m");
                    assert!(original > 0.0, "{src}");
                    assert_eq!(graded(&mut doc, "c"), original, "{src}");
                }
            }
        }
    }
}

/// The credit follows what the copy itself holds.
#[test]
fn by_the_copys_own_credit() {
    let mut doc = load(
        r#"<setup><module name="m"><number name="done">0</number><updateValue name="next" target="$done" newValue="$done + 1"/><sideBySide><answer name="ans"><award credit="$done/4"><when>true</when></award></answer></sideBySide></module></setup><module copy="$m" name="c"/>"#,
    )
    .unwrap();
    let next = doc.resolve_path("c.next").unwrap();
    for credit in [0.25, 0.5, 0.75] {
        doc.act(next, "updateValue", &[]);
        assert_eq!(graded(&mut doc, "c"), credit);
    }
}
