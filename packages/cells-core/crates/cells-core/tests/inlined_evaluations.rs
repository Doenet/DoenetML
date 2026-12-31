//! An evaluation inside math (`<math>$$f(x) + 1</math>`, an `<evaluate>`
//! in math text) is its value: in a `<math>` or a condition an `<evaluate>`
//! built there, elsewhere (a point's coordinates, a function's formula) its
//! function's formula with the inputs substituted, inlined when compiled,
//! when the function is a plain formula by its syntax (ADR 0088 and its
//! amendments). A plain one inlining cannot read is refused where the
//! evaluation is written.

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn refusal(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .find(|d| d.message.contains("evaluat"))
        .unwrap_or_else(|| panic!("{src}: not refused: {:?}", doc.diagnostics()))
        .message
        .clone()
}

#[test]
fn an_evaluation_in_a_repeat_reads_a_function_outside_it() {
    let doc = load(
        r#"<number name="c">10</number>
           <function name="f">x^2 + $c</function>
           <p name="p"><repeatForSequence from="1" to="3" valueName="v"><math>$$f($v)</math></repeatForSequence></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "11, 14, 19");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn an_evaluation_inlining_cannot_read_stays_refused() {
    // Plain by its syntax (ADR 0088, amended), so inlined where nothing
    // shows it, and refused for what only planning sees.
    for (src, why) in [
        (
            r#"<function name="f">ax</function><point>($$f(1),1)</point>"#,
            "'ax'",
        ),
        // A free symbol the function it lands in takes as its variable.
        (
            r#"<function name="g" variables="t">t + x</function><function name="f">$$g(x)</function>"#,
            "free symbol 'x'",
        ),
    ] {
        let m = refusal(src);
        assert!(m.contains(why), "{src}: {m}");
    }
    // One of itself is the circular dependency any other is.
    let doc = load(r#"<function name="f">$$f(x)</function><math>$$f(1)</math>"#).unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0005"));
}

/// One given another number of inputs than its function takes is a blank
/// where it stands, with the count's diagnostic at it: a warning at a call,
/// an error at the `input` an `<evaluate>` writes (LISTS-1.7,
/// DIAGNOSTICS-2.5, #5353).
#[test]
fn an_evaluation_of_a_wrong_count_is_a_blank_there() {
    use cells_core::DiagnosticKind as Kind;
    let defs = r#"<setup><function name="f" variables="s t">s t</function><mathInput name="mi" prefill="3"/></setup>"#;
    for (call, kind) in [
        ("$$f(1)", Kind::Warning),
        ("$$f((1,2))", Kind::Warning),
        ("$$f(1,2,3)", Kind::Warning),
        ("$$f($mi)", Kind::Warning),
        (r#"<evaluate function="$f" input="1"/>"#, Kind::Error),
    ] {
        let src = format!(
            r#"{defs}<graph><point name="P">({call},1)</point></graph><function name="g" variables="s">{call}+s</function><p name="p">$P|$$g(1)</p>"#
        );
        let doc = load(&src).unwrap();
        assert_eq!(common::text(&doc, "p"), "(＿, 1)|＿ + 1", "{call}");
        let said: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| !d.code.starts_with("doenet-a"))
            .map(|d| (d.code.to_string(), d.kind))
            .collect();
        assert_eq!(said, vec![("doenet-w0249".to_string(), kind); 2], "{call}");
    }
}

/// What a `<math>` shows of an evaluation is its value simplified, the math
/// around it as written (function.evaluate, #4294), a list its inputs (#4681).
/// The shown forms are the current core's.
#[test]
fn a_math_shows_an_evaluation_as_its_value() {
    let defs = r#"<setup><function name="f">x^2+1</function><function name="g" variables="a b">a - b</function><list type="math" name="l">3 4</list></setup><mathInput list name="mi" prefill="3, 4"><label>mi</label></mathInput>"#;
    for (math, shown) in [
        ("<math>$$f(2)</math>", "5"),
        ("<math>$$f(2)+1</math>", "5 + 1"),
        ("<math>3$$f(2)</math>", "3 * 5"),
        ("<math>3$$f(x)</math>", "3 (x² + 1)"),
        ("<math>$$f($$f(1))</math>", "5"),
        ("<math simplify>$$f(2)+1</math>", "6"),
        ("<math splitSymbols=\"false\">$$f(2)+ab</math>", "5 + ab"),
        (r"<math format='latex'>\frac{$$f(2)}{2}</math>", "5/2"),
        ("<interval>[0,$$f(2)]</interval>", "[0, 5]"),
        ("<math>$$g($l)</math>", "-1"),
        ("<math>$$g($mi)+1</math>", "-1 + 1"),
        ("<math>$$g((3,4))</math>", "＿"),
        ("<math>$$g(3)</math>", "＿"),
    ] {
        let doc = load(&format!(r#"{defs}<p name="p">{math}</p>"#)).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{math}");
        assert_eq!(reference::check(&doc), None);
    }
}

/// A condition reads one as math does (ADR 0088, amended 2026-12-25).
#[test]
fn an_evaluation_in_a_condition_is_its_value() {
    for symbolic in ["true", "false"] {
        let doc = load(&format!(
            r#"<function name="f" symbolic="{symbolic}">x^2</function><number name="n">2</number>
               <p name="p"><boolean>$$f(2) > 3</boolean> <boolean>$$f($n) + 1 = 6</boolean>
               <boolean>not ($$f($n) = 4)</boolean></p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(
            text(&doc, "p").split_whitespace().collect::<Vec<_>>(),
            ["true", "false", "false"]
        );
    }
}

/// A condition reads an evaluation as it does any element with a value
/// (PLACEMENT-1.1).
#[test]
fn a_condition_reads_an_evaluation() {
    let defs = r#"<setup><function name="f">x^2+1</function><function name="g" domain="[0,1]">x^2</function></setup><mathInput name="mi" prefill="2"><label>mi</label></mathInput>"#;
    for (content, shown) in [
        ("<boolean>$$f($mi)=5</boolean>", "true"),
        ("<boolean>$$f($mi)>=6 and $$f(x)=x^2+1</boolean>", "false"),
        ("<boolean>$$f(x)=x^2+1</boolean>", "true"),
        ("<boolean>$$g(5)=1</boolean>", "false"),
        (
            r#"<conditionalContent condition="$$f($mi)>4">yes</conditionalContent>"#,
            "yes",
        ),
        (
            r#"<conditionalContent><case condition="$$f($mi)>9">big</case><else>small</else></conditionalContent>"#,
            "small",
        ),
    ] {
        let doc = load(&format!(r#"{defs}<p name="p">{content}</p>"#)).unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{content}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(text(&doc, "p"), shown, "{content}");
        assert_eq!(reference::check(&doc), None);
    }
    let mut doc = load(&format!(
        r#"{defs}<answer name="a"><award><when>$mi = $$f(1)</when></award></answer>"#
    ))
    .unwrap();
    let answer = doc.resolve_path("a").unwrap();
    doc.submit(answer);
    assert_eq!(
        cells_core::testing::prop_value(&doc, "a.creditAchieved"),
        1.0
    );
}

#[test]
fn an_evaluation_of_a_function_no_formula_inlines_is_a_leaf() {
    // Not plain by its syntax (ADR 0088, amended): built as an <evaluate>,
    // its value read in the math.
    for (src, value) in [
        (
            r#"<function name="f" domain="(0, 2]">x^2</function><math name="m">$$f(1)</math>"#,
            1.0,
        ),
        (
            r#"<function name="f" symbolic="false">x^2</function><math name="m">$$f(3)</math>"#,
            9.0,
        ),
        (
            r#"<function name="f" through="(1,2) (3,4)"/><math name="m">$$f(1)</math>"#,
            2.0,
        ),
        (
            r#"<function name="f">x^2</function><derivative name="d">$f</derivative><math name="m">$$d(1)</math>"#,
            2.0,
        ),
        // Its formula reads math that holds its variable.
        (
            r#"<math name="g">x^2</math><function name="f">$g + 1</function><math name="m">$$f(1)</math>"#,
            2.0,
        ),
        (
            r#"<function name="g">x^2</function><function name="f">$g</function><math name="m">$$f(1)</math>"#,
            1.0,
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.code != "cells-unsupported"),
            "{src}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(
            cells_core::testing::prop_value(&doc, "m.value"),
            value,
            "{src}"
        );
    }
}

/// A condition written in an attribute reads an evaluation of a function
/// with a domain, or given by points, as `<boolean>` does: `hide`, a
/// conditional's own `condition`, a case's, and a copy's.
#[test]
fn a_condition_attribute_reads_an_evaluation_of_any_function() {
    let doc = load(
        r#"<setup><function name="g" domain="[0,1]">x^2</function><function name="h" through="(0,0) (1,1) (2,4)"/></setup>
           <p name="p"><text hide="$$g(1)=1">a</text>|<text hide="$$g(5)=25">b</text>|<conditionalContent name="c" condition="$$g(0.5)<4">c</conditionalContent>|<conditionalContent condition="$$g(5)=25">d</conditionalContent>|<conditionalContent><case condition="$$g(5)=25">e</case><case condition="$$h(2)=4">f</case><else>g</else></conditionalContent>|<conditionalContent copy="$c"/>|<conditionalContent copy="$c" condition="$$h(1)=2"/></p>
           <repeat for="0 1" valueName="n"><p name="q"><conditionalContent condition="$$g($n)=1">$n</conditionalContent></p></repeat>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "|b|c||f|c|");
    assert_eq!(reference::check(&doc), None);
}
