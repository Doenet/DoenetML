//! An evaluation inside math (`<math>$$f(x) + 1</math>`, an `<evaluate>`
//! in math text) is its function's formula with the inputs substituted,
//! inlined when compiled, when the function is a plain formula by its
//! syntax; any other is built as an `<evaluate>` whose value the math
//! reads (ADR 0088 and its amendment). A plain one inlining cannot read
//! is refused where the evaluation is written.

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
    // Plain by its syntax (ADR 0088, amended), so inlined, and refused
    // for what only planning sees.
    for (src, why) in [
        (
            r#"<function name="f" variables="s t">s t</function><math>$$f(1)</math>"#,
            "at 1 inputs, where it takes 2",
        ),
        (
            r#"<function name="f">ax</function><math>$$f(1)</math>"#,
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
