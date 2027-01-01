//! An evaluation shows its value as its function says (ADR 0095): its
//! `displayDigits` and `displayDecimals`, or its own, what a paragraph
//! shows. The numbers themselves are in `src/components/values/`'s
//! `number.spec.rs`, `evaluate.spec.rs` and `curve.spec.rs`.

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
mod common;
use common::text;

#[test]
fn an_evaluation_shows_its_value_as_its_function_says() {
    let doc = load(
        r#"<function displayDigits="5" name="f1" symbolic="false">100sin(x)</function>
           <function displayDecimals="4" name="f2" symbolic="false">100sin(x)</function>
           <function name="f4" symbolic="false">100sin(x)</function>
           <p name="p1"><evaluate function="$f1" input="1" /></p>
           <p name="p2"><evaluate function="$f2" input="1" /></p>
           <p name="p4"><evaluate function="$f4" input="1" /></p>
           <p name="p6"><evaluate function="$f1" input="1" displayDigits="6" /></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "84.147");
    assert_eq!(text(&doc, "p2"), "84.1471");
    assert_eq!(text(&doc, "p4"), "84.15");
    assert_eq!(text(&doc, "p6"), "84.1471");
    assert_eq!(reference::check(&doc), None);
}

/// A running sum or product shows its entries by its own display settings,
/// as the current core's scan operators pass them to the numbers they make.
#[test]
fn a_running_sum_shows_its_entries_by_its_display_settings() {
    let doc = load(
        r#"<cumulativeSum name="s" displayDigits="5">
             <number>1</number><number>1/4</number><number>1/9</number>
           </cumulativeSum>
           <cumulativeProduct name="c" displayDecimals="2">1.05 1.03 1.08</cumulativeProduct>
           <p name="ps">$s</p><p name="pc">$c</p><p name="p3">$s[3]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "s"), "1, 1.25, 1.3611");
    assert_eq!(text(&doc, "ps"), "1, 1.25, 1.3611");
    assert_eq!(text(&doc, "c"), "1.05, 1.08, 1.17");
    assert_eq!(text(&doc, "pc"), "1.05, 1.08, 1.17");
    assert_eq!(text(&doc, "p3"), "1.3611");
    assert_eq!(reference::check(&doc), None);
}

/// A math or number whose whole content is one written math or number
/// takes its display settings and its `unordered`, as one whose whole
/// content is a reference to it does; its own win (#3478).
#[test]
fn a_value_written_as_the_whole_content_gives_its_display_settings() {
    for (src, shows) in [
        (
            r#"<p name="p"><math><math displayDigits="5">8.5203845251</math></math>|<math><number displayDigits="5">8.5203845251</number></math>|<math displayDigits="2"><math displayDigits="5">8.5203845251</math></math></p>"#,
            "8.5204|8.5204|8.5",
        ),
        (
            r#"<p name="p"><number><math displaySmallAsZero="false">0.000000000000000015382487</math></number>|<number><number displayDigits="3" padZeros>8</number></number></p>"#,
            "1.54 * 10^(-17)|8.00",
        ),
        (
            r#"<p name="p"><math name="u"><math unordered>(2,3)</math></math> <boolean>$u = (3,2)</boolean></p>"#,
            "(2, 3) true",
        ),
    ] {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            shows,
            "{src}"
        );
    }
}

/// A math read where a number is, an `<integer>`'s content or a repeat's
/// `length`, is the number it evaluates to, never its handle read as a
/// number: a math input's `immediateValue` and an answer's
/// `submittedResponse` that are no number are NaN (CORE-REQUESTS row 184).
#[test]
fn a_math_read_where_a_number_is_is_its_number_not_its_handle() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="ai"/>1</answer>
        <p name="g"><integer>$a.submittedResponse</integer>|<integer>$ai.immediateValue</integer></p>
        <p name="r">[<repeatForSequence length="$ai.immediateValue">x</repeatForSequence>]</p>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    for typed in ["2x^2/3", "b", "c"] {
        common::type_into(&mut doc, "ai", typed);
        doc.submit(a);
        assert_eq!(text(&doc, "g"), "NaN|NaN", "{typed}");
        assert_eq!(text(&doc, "r"), "[]", "{typed}");
    }
    common::type_into(&mut doc, "ai", "2.6");
    doc.submit(a);
    assert_eq!(text(&doc, "g"), "3|3");
    assert_eq!(text(&doc, "r"), "[xxx]");
}

/// A text of a math, or of a number's math, shows it with the display
/// settings written on it, else its default digits (`1.23`, #3582), and a
/// math of a number's math keeps them
/// (INHERITANCE-1.8, PROPERTIES-1.1); a text of a number's math is a text,
/// not the math it holds.
#[test]
fn a_text_or_a_math_of_a_value_keeps_its_display_settings() {
    let doc = load(
        r#"<math name="m" displayDigits="2">1.23456</math><number name="n" displayDigits="1">1234.4</number>
        <round name="r" numDecimals="3" displayDecimals="1">1.23456</round><math name="x">1.23456</math>
        <p name="t"><text>$m</text>|<text>a $m</text>|<text>$r</text>|<text>$n.math</text>|<text>$x</text></p>
        <p name="g"><math>$n.math</math>|<math simplify>$n.math</math>|<math extend="$n.math"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "t"), "1.2|a 1.2|1.2|1000|1.23");
    assert_eq!(text(&doc, "g"), "1000|1000|1000");
}

/// A math that is a fraction of integers is no number to `isNumber`, as
/// the current core's tree holds a quotient, simplified or not; a decimal
/// and an integer are (#2987).
#[test]
fn a_fraction_of_integers_is_no_number() {
    let doc = load(
        r#"<math name="a">152/3</math><math name="b" simplify>152/3</math><math name="c">0.5</math><math name="d" simplify>6/2</math>
        <variance population name="v" simplify><math>6/2</math><number>17</number><number>5-4</number></variance>
        <p name="p">$a.isNumber $b.isNumber $c.isNumber $d.isNumber $v.isNumber</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false false true true false");
}

/// `mod(a, b)` written in math text is evaluated as `<mod>` computes it:
/// in a number, and in an anchor over a reference; a `<math>` keeps it
/// as written, a number only once simplified (CORE-REQUESTS row 190).
#[test]
fn mod_written_in_math_text_is_evaluated() {
    let doc = load(
        r#"<number name="k">4</number>
        <graph><text anchor="(mod($k,3), 1)" name="u">D</text></graph>
        <p name="p"><number>mod(4,3)</number>|<number>mod(-1,3)</number>|<number>mod(7.5,2)</number>|<number>mod($k-1, 3)+1</number>|<math>mod(x,3)</math>|$u.anchor</p>
        <p name="q"><math name="m">mod(17,3)</math>|<math simplify>mod($k,3)</math>|$m.isNumber</p>
        <p name="r"><math name="e">mod(<number>17</number>,<number>3</number>)</math>|$e.isNumber|<math simplify>mod(<number>17</number>,3)</math>|<number>mod(<number>17</number>,3)</number></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1|2|1.5|1|mod(x, 3)|(1, 1)");
    // A math keeps it as the current core does: no number until simplified.
    assert_eq!(text(&doc, "q"), "mod(17, 3)|1|false");
    // So with elements inside it: as written, a number where one is read.
    assert_eq!(text(&doc, "r"), "mod(17, 3)|false|2|2");
}

/// A `<math>` keeps `min` and `max` as written too, as the current core
/// does, with numbers, elements or references in them; simplified, or
/// in a `<number>`, they are evaluated (#4740).
#[test]
fn a_math_keeps_min_and_max_as_written() {
    let doc = load(
        r#"<setup><number name="a">3</number><number name="b">17</number></setup>
        <p name="p"><math name="m0">min(3,17)</math>|<math simplify>min(3,17)</math>|<math name="m2">min(<number>3</number>,<number>17</number>)</math>|<math name="m3" simplify>max(<number>3</number><number>17</number>)</math>|<math name="m4">max($a,$b)</math>|<number>min(3,17)</number></p>
        <p name="q">$m0.isNumber $m2.isNumber $m3.isNumber $m4.isNumber</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "min(3, 17)|3|min(3, 17)|51|max(3, 17)|3");
    assert_eq!(text(&doc, "q"), "false false true false");
}

/// CORE-REQUESTS row 195: a `<number>` evaluates the engine's functions of
/// numbers as the current core does, over literals and references; `log(x,
/// b)` is kept as written, so NaN as a number, and `round(x, n)` is to `n`
/// decimal places (math.functions, #4832); `log(0)`
/// is NaN, a math's number too; and a formula keeps `round`, `floor`, `min`
/// and `max` as written.
#[test]
fn the_engines_functions_are_evaluated_in_a_number() {
    let doc = load(
        r#"<number name="n">5</number>
        <p name="p"><number>erf(1)</number>|<number>acoth(2)</number>|<number>acsch(2)</number>|<number>asech(0.5)</number>|<number>atan2(1,2)</number>|<number>nPr(5,2)</number>|<number>nCr(5,2)</number>|<number>nthroot(-8,3)</number>|<number>5!</number>|<number>arg(-1)</number>|<number>re(3)</number>|<number>im(3)</number></p>
        <p name="q"><number>log(0)</number>|<number>log(8,2)</number>|<number>round(2.345,2)</number>|<number>nCr($n,2)</number>|<number>$n!</number>|<number>log($n*8/5,2)</number>|$l.number</p><math name="l">log(0)</math>
        <function name="f">round(x, 2)</function><function name="g">floor(x) + max(x, 1)</function>
        <p name="r">$$g(2.5)|<math>round(x)</math>|<math>log(8,2)</math>|<math>erf(1)</math></p>"#,
    )
    .unwrap();
    assert_eq!(
        text(&doc, "p"),
        "0.843|0.549|0.481|1.32|0.464|20|10|-2|120|3.14|3|0"
    );
    assert_eq!(text(&doc, "q"), "NaN|NaN|2.35|10|120|NaN|NaN");
    // A formula and a math keep them as written: the engine's to read.
    assert_eq!(text(&doc, "r"), "4.5|round(x)|log(8, 2)|erf(1)");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}
