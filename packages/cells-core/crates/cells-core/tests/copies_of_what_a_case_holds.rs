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

/// An extend that writes an attribute of its own, of a component every case
/// or option names, is made case by case (#5776), and is what its name
/// reaches: an extend of it, and one in a copied container, too.
#[test]
fn an_extend_writes_over_each_case() {
    let cases = r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><point name="l">(1,2)</point></case><else><point name="l">(3,4)</point></else></conditionalContent>"#;
    let options = r#"<select name="cc"><option><point name="l">(3,4)</point></option><option><point name="l">(3,4)</point></option></select>"#;
    for held in [cases, options] {
        let src = format!(
            r#"<setup>{held}</setup><graph name="g"><point name="k">(9,0)</point><point name="f" extend="$cc.l" x="$k.x"/><point name="h" extend="$f" y="1"/></graph><graph name="gg" extend="$g"/><graph name="gc" copy="$g"/><p name="p">$f|$h|$gg.f|$gg.h|$gc.f|$gc.h</p>"#
        );
        let mut doc = load(&src).unwrap();
        assert!(!has(&doc, "cells-unsupported"));
        assert!(!has(&doc, "cells-unsupported-attribute"));
        assert_eq!(text(&doc, "p"), "(9, 4)|(9, 1)|(9, 4)|(9, 1)|(9, 4)|(9, 1)");
        // The copy's reads the copy's `k`, and `y` is the case's for all.
        common::move_point(&mut doc, "f", 5.0, 6.0);
        assert_eq!(text(&doc, "p"), "(5, 6)|(5, 1)|(5, 6)|(5, 1)|(9, 6)|(9, 1)");
        common::move_point(&mut doc, "gc.f", 7.0, 8.0);
        assert_eq!(text(&doc, "p"), "(5, 8)|(5, 1)|(5, 8)|(5, 1)|(7, 8)|(7, 1)");
    }
}
