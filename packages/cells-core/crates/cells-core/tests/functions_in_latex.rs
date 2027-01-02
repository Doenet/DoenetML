//! A function applied in LaTeX, as the editor writes it or by its name in
//! `\operatorname` (math.functions, #5950).

use cells_core::Document;
use cells_core::testing::test_utils::load;

/// `latex` typed into input `name` and entered.
fn enter(doc: &mut Document, name: &str, latex: &str) {
    let c = doc.resolve_path(name).unwrap();
    let value = doc.parse_math_latex_for(c, latex).unwrap();
    let cell = doc.prop_cells(c, "expr").unwrap()[0];
    doc.request(&[cells_core::Request { cell, value }]);
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// What a math written in LaTeX shows.
fn latex(source: &str) -> String {
    let doc = load(&format!(
        r#"<p name="p"><math format="latex">{source}</math></p>"#
    ))
    .unwrap();
    shown(&doc, "p")
}

const ANSWERS: &str = r#"<mathInput name="a"/><answer name="t"><award><when>$a=max(x,3)</when></award></answer>
<mathInput name="b"/><answer name="l"><award><when>$b=<math format="latex">\operatorname{mod}(x,3)</math></when></award></answer>
<mathInput name="c" splitSymbols="false"/><answer name="w"><award><math>min(x,3)</math></award></answer>
<p name="p">$t.creditAchieved $l.creditAchieved</p><p name="q">$a|$b|$c</p>"#;

#[test]
fn a_function_typed_is_the_one_of_the_key_and_is_kept() {
    let mut doc = load(ANSWERS).unwrap();
    enter(&mut doc, "a", r"\max\left(x,3\right)");
    enter(&mut doc, "b", r"\operatorname{mod}\left(x,3\right)");
    enter(&mut doc, "c", "min(x,3)");
    for name in ["t", "l"] {
        let answer = doc.resolve_path(name).unwrap();
        doc.submit(answer);
    }
    assert_eq!(shown(&doc, "p"), "1 1");
    assert_eq!(shown(&doc, "q"), "max(x, 3)|mod(x, 3)|min(x, 3)");
    let mut again = load(ANSWERS).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    assert_eq!(shown(&again, "p"), "1 1");
    assert_eq!(shown(&again, "q"), "max(x, 3)|mod(x, 3)|min(x, 3)");
}

#[test]
fn a_name_is_a_symbol_where_no_argument_follows() {
    assert_eq!(latex(r"v_{\operatorname{max}}+1"), "v_max + 1");
    assert_eq!(latex(r"\operatorname{count} = 3"), "count = 3");
    assert_eq!(latex(r"\max^2(x,3)"), "max²(x, 3)");
    // Letters typed one by one are a product.
    assert_eq!(latex("max"), "m a x");
    assert_eq!(latex("max(b)"), "m a x b");
}

#[test]
fn a_command_of_another_meaning_is_refused() {
    for source in [r"\sum_{i=1}^n i", r"17 \mod 3", r"\max x", r"x_\min"] {
        assert_eq!(latex(source), "\u{ff3f}", "{source}");
    }
    assert_eq!(latex(r"\gcd(x,3)"), "gcd(x, 3)");
}

/// The attribute names the symbols read as functions beside these.
#[test]
fn function_symbols_written_leave_these() {
    let doc = load(
        r#"<p name="p"><math format="latex" functionSymbols="h">h(x) \max(x,3) f(x)</math></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "h(x) max(x, 3) f x");
}
