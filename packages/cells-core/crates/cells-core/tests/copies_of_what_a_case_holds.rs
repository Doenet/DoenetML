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

/// A tag that writes children too, made of a component each case or option
/// holds, is that one component: it has what each writes, literals the same
/// in each, and holds what the one shown holds, then its own (REFERENCES-1.9,
/// #5918).
#[test]
fn a_tag_with_children_holds_what_each_case_holds_beside_them() {
    let graph = |p: &str| {
        format!(r#"<graph name="t" xMin="-3" styleNumber="2"><point name="P">{p}</point></graph>"#)
    };
    let (one, two) = (graph("(1,2)"), graph("(5,6)"));
    let own = r#"<graph name="g" extend="$s.t"><point name="Q">(3,4)</point></graph>
        <p name="q">$g.P|$Q|$g.xMin|$g.styleNumber|$Q.styleNumber</p>"#;
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><conditionalContent name="s"><case condition="$b">{one}</case><else>{two}</else></conditionalContent>{own}"#
    ))
    .unwrap();
    assert!(!has(&doc, "cells-unsupported"));
    for _ in 0..2 {
        assert_eq!(text(&doc, "q"), "(5, 6)|(3, 4)|-3|2|2");
        common::set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "q"), "(1, 2)|(3, 4)|-3|2|2");
        common::set(&mut doc, "b", "value", 0.0);
    }
    let doc = load(&format!(
        r#"<select name="s"><option>{one}</option><option>{one}</option></select>{own}"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "q"), "(1, 2)|(3, 4)|-3|2|2");
}

/// It takes one number, not one more for the component in it, and is hidden
/// as that one is written, unless it says otherwise.
#[test]
fn a_tag_with_children_is_the_component_each_option_holds() {
    let t = r#"<section name="t"><p name="k">a</p></section>"#;
    let doc = load(&format!(
        r#"<setup><select name="s"><option>{t}</option><option>{t}</option></select></setup>
        <section name="u" extend="$s.t"><p>more</p></section><section name="v"/>
        <p name="q">$u.sectionNumber|$v.sectionNumber</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "q"), "1|2");
    let t = r#"<p name="t" hide>a</p>"#;
    let doc = load(&format!(
        r#"<setup><select name="s"><option>{t}</option><option>{t}</option></select></setup>
        <p name="u" extend="$s.t"> more</p><p name="v" extend="$s.t" hide="false"> more</p>
        <p name="q">$u.hide|$v.hide</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "q"), "true|false");
    assert_eq!(text(&doc, "v"), "a more");
}

/// Where the cases write different attributes, and no property says all that
/// one does (the half of an axis drawn), the one tag can't have each's:
/// refused, not drawn as one component in another. (One a property gives is
/// read from the one shown, `tests/case_copies.rs`.)
#[test]
fn cases_that_write_different_attributes_are_refused() {
    let doc = load(
        r#"<select name="s"><option><graph name="t" displayXAxis="positiveOnly"/></option><option><graph name="t"/></option></select>
        <graph extend="$s.t"><point/></graph>"#,
    )
    .unwrap();
    assert!(has(&doc, "cells-unsupported"));
}
