//! What an item of a `<list>`, a `<sort>` or a `<shuffle>` is where it has
//! a value of another kind to read too (LISTS-2.5): a `<latex>` is a text,
//! a reference to an `<m>` or a `<label>` beside content is that content
//! (#5594), and a function in a graph is its curve (#5639).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn a_latex_is_a_text_among_texts() {
    let doc = load(
        r#"<latex name="x">x^2</latex>
           <p name="p"><list name="l"><text>a</text> <latex>b</latex> $x <pluralize basedOnNumber="2">cat</pluralize></list></p>
           <p name="q"><sort><latex>b</latex> <latex>a</latex> <text>c</text></sort></p>
           <p name="n">$l.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "a, b, x^2, cats");
    assert_eq!(text(&doc, "q"), "a, b, c");
    assert_eq!(text(&doc, "n"), "4");
}

#[test]
fn a_latex_beside_a_math_is_of_another_type() {
    let doc = load(r#"<p name="p"><list><math>x</math> <latex>x</latex></list></p>"#).unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0076"));
}

/// Beside other content they are content; alone they are the values they
/// show, which a `<sum>` adds.
#[test]
fn a_reference_to_an_m_or_a_label_is_content_beside_content() {
    let doc = load(
        r#"<setup><m name="f">3</m><m name="g">4</m><label name="b">b</label></setup>
           <div><list name="l"><p>a</p>$f $b</list></div>
           <div><list name="k"><p>a</p><displayDoenetML><p>b</p></displayDoenetML></list></div>
           <p name="n">$l.numItems $k.numItems</p>
           <p name="s"><list name="v">$f $g</list> <sum>$v</sum></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "n"), "3 2");
    assert_eq!(text(&doc, "s"), "3, 4 7");
}

/// Each holds the function itself in a graph, and its formula elsewhere.
#[test]
fn a_function_in_a_graph_is_its_curve() {
    let doc = load(
        r#"<function name="f">x/10</function><function name="g">x</function>
           <graph><list name="l">$f $g</list></graph><graph><shuffle name="s">$f</shuffle></graph>
           <p name="p"><list name="v">$f $g</list>; <sum>$v</sum></p>"#,
    )
    .unwrap();
    for at in ["l[1]", "l[2]", "s[1]"] {
        let c = doc.resolve_path(at).unwrap();
        assert_eq!(doc.component_type(c).tag(), "function", "{at}");
    }
    assert!(text(&doc, "p").contains(", x;"));
}
