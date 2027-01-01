//! Function macros, `$$f(x)` (ADR 0075): the loader reads one as the
//! `<evaluate function="$f" input="x"/>` it stands for, so it evaluates
//! wherever an `<evaluate>` may stand. Inside math text (a `<math>`, an
//! attribute read as math) it is inlined when its function is a plain
//! formula, else built as an `<evaluate>` whose value the math reads
//! (ADR 0088 and its amendment, `tests/inlined_evaluations.rs`).

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::text;
use common::*;

fn codes(doc: &Document) -> Vec<&'static str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn a_function_macro_in_text_is_an_evaluation() {
    let mut doc = load(
        r#"<numberInput name="n" value="3"><label>n</label></numberInput>
           <function name="f">x^2 + 1</function>
           <p name="p">f(3) = $$f(3), f(n) = $$f($n)</p>"#,
    )
    .unwrap();
    assert!(codes(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "f(3) = 10, f(n) = 10");
    doc.request(&[req(&doc, "n", "value", 2.0)]);
    assert_eq!(text(&doc, "p"), "f(3) = 10, f(n) = 5");
}

#[test]
fn a_function_macro_inside_math_of_no_plain_formula_is_a_leaf() {
    // A function with a domain is no plain formula, so its evaluation is
    // built as an <evaluate> and read as its value (ADR 0088, amended):
    // the domain holds, where inlining would have dropped it.
    let doc = load(
        r#"<function name="f" domain="[0, 1]">x^2</function>
           <math name="m">$$f(0.5) + 1</math>
           <math name="out">$$f(2) + 1</math>"#,
    )
    .unwrap();
    assert!(codes(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(v(&doc, "m", "value"), 1.25);
    assert!(v(&doc, "out", "value").is_nan());
}

#[test]
fn a_function_macro_in_an_attributes_math_is_inlined() {
    // An attribute read as math text inlines it as a `<math>` does (ADR
    // 0088).
    let doc = load(
        r#"<function name="f">x^2</function>
           <graph><shortDescription>g</shortDescription><point name="P" x="$$f(2)" y="1"/></graph>"#,
    )
    .unwrap();
    assert!(codes(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(v(&doc, "P", "x"), 4.0);
}

/// A reference given to a function that names what is no value a function
/// takes (an object, content, a group of several, a list of those, a
/// conditional that can show one) is a blank, with `doenet-w0203` at it,
/// not refused (LISTS-1.7, #4581).
#[test]
fn an_argument_that_is_no_value_is_a_blank_with_a_warning() {
    let setup = r#"<setup><function name="f" variables="x y">x+y</function><function name="g">x^2</function><circle name="c"/></setup>
    <list name="cl"><circle/><circle/></list>
    <list name="lb"><label>a</label><label>b</label></list>
    <list name="gg"><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></list>
    <group name="g2"><math>1</math><math>2</math></group>
    <conditionalContent name="cc"><case condition="true"><group><math>1</math><math>2</math></group></case></conditionalContent>
    <collect name="co" componentType="math" from="$g2"/>"#;
    for (body, shows, warned) in [
        ("$$f($cl)", "＿", 1),
        ("$$f($cl, 3)", "＿ + 3", 1),
        ("$$g(($cl))", "＿²", 1),
        ("$$g($c)", "＿²", 1),
        (r#"<evaluate function="$g" input="$c"/>"#, "＿²", 1),
        ("$$f($lb)", "＿", 1),
        ("$$f($gg)", "＿", 1),
        ("$$f($g2)", "＿", 1),
        ("$$f($cc)", "＿", 1),
        ("$$f($co)", "3", 0),
    ] {
        let doc = load(&format!(r#"{setup}<p name="p">{body}</p>"#)).unwrap();
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            shows,
            "{body}"
        );
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, vec!["doenet-w0203"; warned], "{body}");
    }
}

/// A function reference's arguments are split at commas alone, an
/// `<evaluate>`'s `input` with no comma at its spaces, as a list is
/// (LISTS-1.6).
#[test]
fn an_argument_may_hold_spaces() {
    let defs = r#"<setup><function name="f">x^2</function><function name="g" variables="a b">a-b</function><number name="n">3</number></setup>"#;
    for (content, shown) in [
        ("$$f(y + 1)", "(y + 1)²"),
        ("<math>$$f(y + 1)</math>", "(y + 1)²"),
        ("$$f($n + 1)", "16"),
        ("$$f(- 2)", "4"),
        ("$$g($n + 1, 2)", "2"),
        ("$$g( 1 , 2 )", "-1"),
        ("$$g(3 4)", "＿"),
        (r#"<evaluate function="$g" input="3 4"/>"#, "-1"),
        (r#"<evaluate function="$g" input="$n + 1, 2"/>"#, "2"),
    ] {
        let doc = load(&format!(r#"{defs}<p name="p">{content}</p>"#)).unwrap();
        assert_eq!(common::text(&doc, "p"), shown, "{content}");
    }
}

/// `$$` with no parentheses after it calls nothing: an error at the
/// reference quoting what is written, never read as one `$` (#5118). In a
/// reference's index, `$hex[$$k]`, it stays the value of `k` (choice.rs).
#[test]
fn a_function_macro_with_no_call_is_an_error_at_the_reference() {
    let doc = load(
        r#"<math name="s">x+1</math><function name="f">x^2</function><text name="t">hi</text>
           <p name="a">$$s</p><p name="b">$$f</p><p name="c">$$t</p>"#,
    )
    .unwrap();
    let errs: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-evaluates-nothing")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errs.len(), 3, "{:?}", doc.diagnostics());
    for (e, w) in errs.iter().zip(["$$s", "$$f", "$$t"]) {
        assert!(e.contains(&format!("'{w}'")), "{e}");
    }
    // Never read as `$t`.
    assert!(!text(&doc, "c").contains("hi"), "{}", text(&doc, "c"));
}

/// An index after one function in a call selects nothing, whatever the
/// index: an error at the call, and a box in its place; one that names
/// a repeat's iteration calls its function (DIAGNOSTICS-2.7, #4913).
#[test]
fn an_index_into_one_function_in_a_call_is_an_error() {
    let doc = load(
        r#"<setup><function name="f">x^2</function><number name="k">1</number>
           <group name="g1"><function>x^2</function></group>
           <repeat name="r" for="1 2" valueName="v"><function>x^$v</function></repeat></setup>
           <p name="a">$$f[1](3)</p><p name="b">$$f[$k][1](3)</p><p name="c">$$g1[2](2)</p>
           <p name="d">$$r[2](3)</p><p name="e">$$f(3)</p>"#,
    )
    .unwrap();
    let errs: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0180")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errs.len(), 3, "{:?}", doc.diagnostics());
    for (e, w) in errs
        .iter()
        .zip(["$$f[1](3)", "$$f[$k][1](3)", "$$g1[2](2)"])
    {
        assert!(e.contains(w), "{e}");
    }
    for p in ["a", "b", "c"] {
        assert!(!text(&doc, p).contains("NaN"), "{p}: {}", text(&doc, p));
    }
    assert_eq!(text(&doc, "d"), "9");
    assert_eq!(text(&doc, "e"), "9");
}

/// In a `copy` or an `extend`, `$$s` is the one error too, at the
/// reference, the tag as if it wrote no `copy` (NAMES-1.3, #5118).
#[test]
fn a_bare_call_in_a_copy_is_one_error_at_the_reference() {
    let doc = cells_core::testing::test_utils::load(
        r#"<math name="s">x+1</math><p name="p">[<math copy="$$s"/>][<math extend="$$s"/>]</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "[＿][＿]"
    );
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code.as_ref()).collect();
    assert_eq!(
        codes,
        ["cells-evaluates-nothing", "cells-evaluates-nothing"]
    );
}
