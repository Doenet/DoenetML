//! A copy of a component that is itself made from what a case of a
//! conditional holds: its value is written at no one place (COPIES-1.5).
mod common;
use common::text;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn has(doc: &Document, code: &str) -> bool {
    doc.diagnostics().iter().any(|d| d.code == code)
}

fn copied(tag: &str, held: &str, link: &str, own: &str) -> String {
    format!(
        r#"<conditionalContent condition="true">{held}</conditionalContent>
        <{tag} name="b" {link}="$a"/><{tag} name="c" copy="$b" {own}/><p name="q">$c|<{tag} copy="$c"/></p>"#
    )
}

#[test]
fn a_value_is_copied() {
    for link in ["copy", "extend"] {
        for (tag, held, value) in [
            ("number", r#"<number name="a">3</number>"#, "3|3"),
            ("text", r#"<text name="a">hi</text>"#, "hi|hi"),
            (
                "boolean",
                r#"<boolean name="a">true</boolean>"#,
                "true|true",
            ),
            ("point", r#"<point name="a">(3,4)</point>"#, "(3, 4)|(3, 4)"),
            ("math", r#"<math name="a">x+1</math>"#, "x + 1|x + 1"),
        ] {
            let doc = load(&copied(tag, held, link, "")).unwrap();
            assert_eq!(text(&doc, "q"), value, "{link} {tag}");
            assert!(!has(&doc, "cells-unsupported"), "{link} {tag}");
        }
    }
}

#[test]
fn what_is_no_one_value_is_refused() {
    for (tag, held) in [
        ("line", r#"<line name="a" through="(1,2) (3,4)"/>"#),
        ("circle", r#"<circle name="a" radius="4"/>"#),
        ("matrix", r#"<matrix name="a"><row>1 2</row></matrix>"#),
    ] {
        let src = format!(
            r#"<conditionalContent condition="true">{held}</conditionalContent><{tag} name="b" copy="$a"/><{tag} name="c" copy="$b"/>"#
        );
        assert!(has(&load(&src).unwrap(), "cells-unsupported"), "{tag}");
    }
    let own = copied(
        "point",
        r#"<point name="a">(3,4)</point>"#,
        "copy",
        r#"x="7""#,
    );
    assert!(has(&load(&own).unwrap(), "cells-unsupported"));
}
