//! A number, or a word, written where a boolean is read is a type mix
//! (VALUES-1.4, #4485): false, with a warning at the tag that holds it; in
//! an attribute, an error at it, read as not written (DIAGNOSTICS-2.8,
//! #5234).

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::{dast_json, load};

/// Whether each paragraph hides, and what each type mix is told at: the
/// element's tag and the attribute.
fn read(src: &str, names: &[&str]) -> (Vec<bool>, Vec<(String, Option<String>)>) {
    let doc = load(src).unwrap();
    let dast = cells_core::dast::load(dast_json(src).as_bytes()).unwrap();
    assert_eq!(reference::check(&doc), None, "{src}");
    let hidden = (names.iter())
        .map(|n| doc.value(n, "hide").is_some_and(|v| v == 1.0))
        .collect();
    let told = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0203")
        .map(|d| {
            let tag = dast.str(d.node.unwrap()).to_string();
            (tag, d.attribute.clone())
        })
        .collect();
    (hidden, told)
}

#[test]
fn a_number_in_a_hide_is_false_and_warned_of() {
    let (hidden, told) = read(
        r#"<p name="a" hide="1">a</p><p name="b" hide="0">b</p><p name="c" hide="not 1">c</p>
           <p name="d" hide="1 or true">d</p><p name="e" hide="1 or false">e</p>"#,
        &["a", "b", "c", "d", "e"],
    );
    assert_eq!(hidden, [false; 5]);
    let at = ("p".to_string(), Some("hide".to_string()));
    assert_eq!(told, vec![at; 5]);
}

/// So is one on a type that reads its own `hide`, and one a reference
/// names.
#[test]
fn whatever_the_type_and_whoever_reads_it() {
    let (hidden, told) = read(
        r#"<repeatForSequence name="r" length="2" hide="1"><p>x</p></repeatForSequence>
           <callAction name="k" hide="not 1"><label>k</label></callAction>
           <p name="p" hide="1">p</p><boolean name="b">$p.hide</boolean>"#,
        &["r", "k", "p"],
    );
    assert_eq!(hidden, [false; 3]);
    assert_eq!(told.len(), 3);
}

/// A condition of literals alone is no type mix.
#[test]
fn a_literal_condition_is_read() {
    let (hidden, told) = read(
        r#"<p name="a" hide="not true">a</p><p name="b" hide="2 > 1">b</p><p name="c" hide="TRUE">c</p>"#,
        &["a", "b", "c"],
    );
    assert_eq!(hidden, [false, true, true]);
    assert_eq!(told, []);
}

#[test]
fn a_type_mix_in_text_is_told_at_its_tag() {
    let (_, told) = read(
        r#"<boolean>not 1</boolean><boolean>1 or true</boolean>
           <conditionalContent><case condition="1">A</case><else>B</else></conditionalContent>"#,
        &[],
    );
    assert_eq!(
        told,
        [
            ("boolean".to_string(), None),
            ("boolean".to_string(), None),
            ("case".to_string(), Some("condition".to_string())),
        ]
    );
}

/// A `disabled`, a `fixed` or a choice's `hide` written as text that is
/// neither `true` nor `false` is a condition too, on the element or on a
/// container of it (ATTRIBUTES-1.3).
#[test]
fn a_literal_condition_disables_fixes_and_hides() {
    for (src, reads) in [
        (r#"<mathInput name="m" disabled="2>1"/>$m.disabled"#, "true"),
        (
            r#"<mathInput name="m" disabled="not true"/>$m.disabled"#,
            "false",
        ),
        (r#"<mathInput name="m" disabled="1"/>$m.disabled"#, "false"),
        (
            r#"<mathInput name="m" disabled="TRUE"/>$m.disabled"#,
            "true",
        ),
        (
            r#"<text name="t" fixed="not false">a</text>$t.fixed"#,
            "true",
        ),
        (
            r#"<conditionalContent hide="2>1">A</conditionalContent>x"#,
            "x",
        ),
        (
            r#"<conditionalContent hide="1">A</conditionalContent>x"#,
            "Ax",
        ),
    ] {
        let doc = load(&format!(r#"<p name="p">{src}</p>"#)).unwrap();
        let shown = common::text(&doc, "p");
        assert!(shown.ends_with(reads), "{src}: {shown}");
    }
    let doc = load(
        r#"<section disabled="not false" fixed="1"><mathInput name="m"/></section><p name="p">$m.disabled $m.fixed</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "true false");
    let warned = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0203")
        .count();
    assert_eq!(warned, 1);
}
