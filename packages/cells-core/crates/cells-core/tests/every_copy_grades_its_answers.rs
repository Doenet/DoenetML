//! An answer in every kind of container, in every kind of copy of what
//! holds it, is graded: wrong work earns nothing and right work full credit,
//! of the answer, of the copy that holds it and of the document (COPIES-1.1,
//! INHERITANCE-1.1, ANSWERS-2.2). A `copy` grades its own work; an `extend`
//! and a bare reference are the same answer again, so their source's credit
//! moves with theirs.

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::{CompIdx, DiagnosticKind, Document, Request};

/// What is around the answer.
const AROUND: [(&str, &str); 15] = [
    ("", ""),
    ("<p>", "</p>"),
    ("<div>", "</div>"),
    ("<sideBySide><p>a</p><p>", "</p></sideBySide>"),
    (r#"<aside collapsible="false">"#, "</aside>"),
    ("<section><p>", "</p></section>"),
    ("<problem><p>", "</p></problem>"),
    ("<section><exercise>", "</exercise></section>"),
    ("<problems><problem>", "</problem></problems>"),
    ("<ol><li>", "</li></ol>"),
    ("<group><p>", "</p></group>"),
    (
        r#"<repeatForSequence name="r" length="1"><p>"#,
        "</p></repeatForSequence>",
    ),
    (
        r#"<conditionalContent><case condition="true"><p>"#,
        "</p></case></conditionalContent>",
    ),
    (r#"<select name="r"><option><p>"#, "</p></option></select>"),
    (
        "<table><tabular><row><cell>",
        "</cell></row></tabular></table>",
    ),
];

/// How `c` is made from `m`, and whether it is `m`'s own answer again.
const COPIES: [(&str, &str, bool); 8] = [
    (
        r#"<section name="m">BODY</section>"#,
        r#"<section name="c" copy="$m"/>"#,
        false,
    ),
    (
        r#"<section name="m">BODY</section>"#,
        r#"<section name="c" copyWithState="$m"/>"#,
        false,
    ),
    (
        r#"<section name="m">BODY</section>"#,
        r#"<section name="c" extend="$m"/>"#,
        true,
    ),
    (
        r#"<section name="m">BODY</section>"#,
        r#"<section name="c">$m</section>"#,
        true,
    ),
    (
        r#"<setup><section name="m">BODY</section></setup><setup><section name="k" copy="$m"/></setup>"#,
        r#"<section name="c" copy="$k"/>"#,
        false,
    ),
    (
        r#"<setup><module name="m"><moduleAttributes><number name="q">1</number></moduleAttributes>BODY</module></setup>"#,
        r#"<module name="c" copy="$m" q="2"/>"#,
        false,
    ),
    (
        r#"<setup><module name="m"><moduleAttributes><number name="q">1</number></moduleAttributes>BODY</module></setup>"#,
        r#"<module name="c" copy="$m"/>"#,
        false,
    ),
    (
        r#"<setup><module name="m"><moduleAttributes><number name="q">1</number></moduleAttributes>BODY</module></setup>"#,
        r#"<module name="c" extend="$m"/>"#,
        true,
    ),
];

/// Answers right once `bi` is true.
const ANSWERS: [&str; 5] = [
    r#"<booleanInput name="bi"/><award><when>$bi</when></award>"#,
    r#"<booleanInput name="bi"/><when>$bi</when>"#,
    r#"<booleanInput name="bi"/><award><when><boolean extend="$bi"/></when></award>"#,
    r#"<booleanInput name="bi"/><booleanInput name="other"/><award credit="1"><when>$bi and not $other</when></award>"#,
    r#"<booleanInput name="bi"/><group><award><when>$bi = true</when></award></group>"#,
];

/// The component named `name` in `of`, in a pick or an iteration too.
fn inside(doc: &Document, of: &str, name: &str) -> CompIdx {
    ["", "r.", "r[1].", "m.", "m.r.", "m.r[1]."]
        .iter()
        .find_map(|on| doc.resolve_path(&format!("{of}.{on}{name}")))
        .unwrap_or_else(|| panic!("no {name} in {of}"))
}

fn credit(doc: &Document, of: CompIdx) -> f64 {
    doc.cells[doc.prop_cells(of, "creditAchieved").unwrap()[0].index()]
}

/// Enter `value` in the input of `of`, and submit its answer.
fn submit(doc: &mut Document, of: &str, value: f64) -> f64 {
    let input = inside(doc, of, "bi");
    let cell = doc.prop_cells(input, "value").unwrap()[0];
    assert!(doc.request(&[Request { cell, value }]).dropped.is_empty());
    let answer = inside(doc, of, "ans");
    let submitted = doc.act(answer, "submitAnswer", &[]);
    assert_eq!(submitted.dropped, []);
    credit(doc, answer)
}

#[test]
fn right_and_wrong_work() {
    for answer in ANSWERS {
        for (open, close) in AROUND {
            for (source, copy, shared) in COPIES {
                let body = format!(r#"{open}<answer name="ans">{answer}</answer>{close}"#);
                let src = format!("{}{copy}", source.replace("BODY", &body));
                // What of the document's credit the copy is: all of it but
                // for a source beside it, which weighs as much and moves
                // with it only where it is the same answer.
                let part = if shared || source.starts_with("<setup>") {
                    1.0
                } else {
                    0.5
                };
                for load in [load, load_unpruned] {
                    let mut doc = load(&src).unwrap();
                    let said = doc
                        .diagnostics()
                        .iter()
                        .filter(|d| d.kind != DiagnosticKind::Accessibility)
                        .count();
                    assert_eq!(said, 0, "{src}");
                    for right in [0.0, 1.0, 0.0, 1.0] {
                        assert_eq!(submit(&mut doc, "c", right), right, "{src}");
                        let own = inside(&doc, "m", "ans");
                        let of_source = if shared { right } else { 0.0 };
                        assert_eq!(credit(&doc, own), of_source, "{src}");
                        let c = doc.resolve_path("c").unwrap();
                        if doc.component_type(c).tag() == "section" {
                            assert_eq!(credit(&doc, c), right, "{src}");
                        }
                        let whole = doc
                            .children(doc.root)
                            .find_map(|k| match k {
                                cells_core::Child::Component(k)
                                    if doc.component_type(k).tag() == "document" =>
                                {
                                    Some(k)
                                }
                                _ => None,
                            })
                            .unwrap_or(doc.root);
                        assert_eq!(credit(&doc, whole), part * right, "document, {src}");
                    }
                }
            }
        }
    }
}
