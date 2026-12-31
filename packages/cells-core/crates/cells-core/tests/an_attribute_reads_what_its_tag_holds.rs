//! NAMES-2.1 and NAMES-1.5: a reference anywhere in an attribute, in an
//! index and in an evaluation too, finds what is written inside its tag
//! first, before a component of that name beside the tag; on a copy, not
//! what the copy brings.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shows(src: &str, p: &[(&str, &str)]) {
    let doc = load(src).unwrap();
    for &(name, expected) in p {
        assert_eq!(text(&doc, name), expected, "{name} of {src}");
    }
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
}

#[test]
fn a_written_modules_attribute_reads_the_modules_own_names() {
    // Names beside the module and in it, at the root, where both are in
    // sight from the module's parent, and in a section.
    let module = r#"<setup><number name="w">1</number><number name="i">1</number><list name="L" type="number">7 8 9</list><function name="f">x</function></setup>
        <module name="g" a="$w" b="-$w" c="$L[$i]" d="$$f(3)" e="$$f($w)" h="$w 2">
        <moduleAttributes><number name="a"/><number name="b"/><number name="c"/><number name="d"/><number name="e"/><list name="h" type="number"/></moduleAttributes>
        <setup><number name="w">5</number><number name="i">3</number><function name="f">x^2</function></setup>
        <p name="p">$a, $b, $c, $d, $e, $h</p></module>"#;
    let expected = "5, -5, 9, 9, 25, 5, 2";
    shows(module, &[("g.p", expected)]);
    // The clones of the module read their own, in a copy of what is around
    // it and a copy of that, with a copy of the module beside it.
    shows(
        &format!(
            r#"<section name="S">{module}<module name="k" copy="$g"/></section><section name="T" copy="$S"/><section name="U" copy="$T"/>"#
        ),
        &[
            ("S.g.p", expected),
            ("S.k.p", expected),
            ("T.g.p", expected),
            ("T.k.p", expected),
            ("U.g.p", expected),
            ("U.k.p", expected),
        ],
    );
}

#[test]
fn an_index_or_an_evaluation_on_a_copy_reads_what_is_written_in_it_not_what_it_brings() {
    shows(
        r#"<section><graph decorative name="G"><setup><function name="f">x^2</function><number name="i">3</number></setup></graph></section>
        <section><setup><function name="f">x</function><number name="i">1</number><list name="L" type="number">7 8 9</list></setup>
        <graph decorative name="H" copy="$G" xMin="-$$f(4)" yMin="-$L[$i]"/><p name="p">$H.xMin $H.yMin</p></section>
        <section><setup><function name="f">x</function><number name="i">1</number><list name="L" type="number">7 8 9</list></setup>
        <graph decorative name="K" copy="$G" xMin="-$$f(4)" yMin="-$L[$i]"><setup><function name="f">x+1</function><number name="i">2</number></setup></graph>
        <p name="q">$K.xMin $K.yMin</p></section>"#,
        &[("p", "-4 -7"), ("q", "-5 -8")],
    );
}

#[test]
fn an_index_in_an_attribute_reads_the_tags_own_child_first() {
    shows(
        r#"<number name="i">2</number><setup><list name="L" type="number">1 2 3</list></setup><graph decorative name="G" xMin="-$L[$i]"><setup><number name="i">3</number></setup></graph><p name="p">$G.xMin</p>"#,
        &[("p", "-3")],
    );
}

#[test]
fn an_attribute_naming_its_own_tag_reads_it_before_another_of_its_name() {
    // #4914, NAMES-2.1.
    let doc = load(
        r#"<div name="d"><p name="a" hide="$a.h"><boolean name="h">true</boolean> A</p><p name="a" hide="$a.h"><boolean name="h">false</boolean> B</p></div>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.rendered_text(doc.resolve_path("d").unwrap()), "false B");
}
