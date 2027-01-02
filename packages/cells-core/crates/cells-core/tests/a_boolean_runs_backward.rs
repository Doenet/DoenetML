//! A boolean that is `$b` or `not $b` once its fixed operands are filled in
//! runs backward to `$b`; one of two changeable operands doesn't
//! (INTERACTION-2.2, #3208).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// `$b` and `$x` as loaded and after the input bound to `$x`, whose content
/// is `content`, is toggled, and whether the binding is warned.
fn toggled(content: &str) -> (String, String, bool) {
    let mut doc = load(&format!(
        r#"<boolean name="a">true</boolean><boolean name="t" fixed>true</boolean><boolean name="f" fixed>false</boolean>
        <boolean name="b">false</boolean><number name="n">3</number>
        <boolean name="x">{content}</boolean><booleanInput name="bi">$x</booleanInput><p name="p">$b $x</p>"#
    ))
    .unwrap();
    let before = text(&doc, "p");
    let warned = (doc.diagnostics().iter()).any(|d| d.code == "cells-request-lands-nowhere");
    let to = 1.0 - v(&doc, "x", "value");
    set_unchecked(&mut doc, "bi", "value", to);
    (before, text(&doc, "p"), warned)
}

#[test]
fn it_is_the_one_operand_that_changes() {
    for content in [
        "$b = true",
        "$b != false",
        "true = $b",
        "$b = $t",
        "$b and true",
        "$t and $b",
        "$b and true and $t",
        "$b or false",
        "$f or $b",
        "$b xor false",
        "not ($b = false)",
        "($b = false) = false",
        "<and>true $b $t</and>",
        "<or>$b false</or>",
        "<xor>false $b</xor>",
        "<iff>$b true</iff>",
        "<implies>true $b</implies>",
    ] {
        let want = ("false false".into(), "true true".into(), false);
        assert_eq!(toggled(content), want, "{content}");
    }
}

#[test]
fn it_is_the_not_of_the_one_that_changes() {
    for content in [
        "$b = false",
        "false = $b",
        "$b != true",
        "$b = not $t",
        "$t xor $b",
        "not $b or false",
        "not ($b and true)",
        "<xor>true $b</xor>",
        "<iff>$b $f</iff>",
        "<implies>$b false</implies>",
    ] {
        let want = ("false true".into(), "true false".into(), false);
        assert_eq!(toggled(content), want, "{content}");
    }
}

/// Snaps back, with the warning at the binding.
#[test]
fn of_two_that_change_or_of_one_that_is_settled_it_does_not() {
    for content in [
        "$a = $b",
        "$a and $b",
        "$a or $b",
        "$a xor $b",
        "$b and $n > 2",
        "$n > 7 or $b",
        "$n = 3",
        "$b and false",
        "true or $b",
        "<and>$a $b</and>",
        "<or>$a $b false</or>",
        "<implies>$b $a</implies>",
    ] {
        let (before, after, warned) = toggled(content);
        assert_eq!(before, after, "{content}");
        assert!(warned, "{content}");
    }
}

/// A blank is not true: a missing entry equals neither.
#[test]
fn a_blank_operand_is_not_true() {
    let doc = load(
        r#"<booleanList name="l">true</booleanList><p name="p"><boolean>$l[2] = false</boolean> <boolean>$l[2] and true</boolean> <boolean>$l[2] xor true</boolean> <iff>$l[2] false</iff> <implies>$l[2] false</implies></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false false true true true");
}
