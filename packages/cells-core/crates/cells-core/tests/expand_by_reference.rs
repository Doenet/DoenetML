//! `expand` may be a reference on every tag whose value it changes, followed
//! as the document runs (ATTRIBUTES-1.2, #3010): each shows what it shows
//! with `expand` written while the value is true, and what it shows with
//! none while it is false.

mod common;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

#[test]
fn a_tags_expand_follows_its_reference() {
    const P: &str = "(x+1)(x+2)";
    let cases = [
        ("sum", format!("<math>{P}</math><math>y</math>")),
        ("product", "<math>x+1</math><math>x+2</math>".to_string()),
        ("max", format!("<math>{P}</math>")),
        ("mean", format!("<math>{P}</math><math>y</math>")),
        ("mod", format!("<math>{P}</math><math>y</math>")),
        ("gcd", format!("<math>{P}</math><math>y</math>")),
        ("abs", P.to_string()),
        ("round", format!("3.14159{P}")),
        ("setSmallToZero", format!("{P}+0.00000000000000000001")),
        ("convertSetToList", format!("{{{P},y}}")),
        ("variance", "<math>x+1</math><math>y</math>".to_string()),
        ("interval", format!("({P}, 7y)")),
        ("matrix", format!("<row>{P} 2</row><row>3 y</row>")),
        ("matrix", "$given".to_string()),
    ];
    let mut failed = Vec::new();
    for (tag, content) in cases {
        for simplify in ["", r#"simplify="none""#, "simplify"] {
            let body = format!(
                r#"<setup><math name="given">((x+1)(x+2), y)</math></setup><booleanInput name="on"/>
                   <{tag} name="f" {simplify} expand="$on">{content}</{tag}>
                   <{tag} name="plain" {simplify}>{content}</{tag}>
                   <{tag} name="full" {simplify} expand>{content}</{tag}>
                   <{tag} name="copy" extend="$f"/>
                   <text name="p">$f</text><text name="off">$plain</text>
                   <text name="expanded">$full</text><text name="again">$copy</text>
                   <text name="says">$f.expand</text>"#
            );
            let mut doc = load(&body).unwrap();
            let codes: Vec<_> = (doc.diagnostics().iter())
                .filter(|d| d.kind != DiagnosticKind::Accessibility)
                .map(|d| d.code)
                .collect();
            let shown = |doc: &cells_core::Document| {
                ["p", "again", "off", "expanded", "says"].map(|n| common::text(doc, n))
            };
            let before = shown(&doc);
            common::set(&mut doc, "on", "value", 1.0);
            let after = shown(&doc);
            let [p, again, off, _, says] = &before;
            let good = codes.is_empty() && p == off && again == off && says == "false";
            let [p, again, _, expanded, says] = &after;
            let good = good && p == expanded && again == expanded && says == "true";
            if !good {
                failed.push(format!(
                    "{tag} {simplify}: {codes:?}\n  {before:?}\n  {after:?}"
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Over numbers it changes nothing, and a value of another type is an error
/// at the reference, read as not written.
#[test]
fn expand_by_reference_over_numbers_and_of_another_type() {
    let doc = load(
        r#"<booleanInput name="on" prefill="true"/><number name="k">2</number>
           <sum name="s" expand="$on">$k <number>3</number></sum><max name="m" expand="$on">$k 3</max>
           <abs name="a" expand="$on">-$k</abs><round name="r" expand="$on">$k+0.2</round>
           <wrapNumberPeriodic name="w" expand="$on" lowerValue="0" upperValue="1.5">$k</wrapNumberPeriodic>
           <number name="n">$s + 1</number><text name="p">$n $s $m $a $r $w</text>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "6 5 3 2 2 0.5");
    let doc = load(
        r#"<number name="k">2</number><sum name="s" expand="$k"><math>(x+1)(x+2)</math><math>y</math></sum>
           <sum name="t"><math>(x+1)(x+2)</math><math>y</math></sum><text name="p">$s</text><text name="q">$t</text>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), common::text(&doc, "q"));
    let errors = (doc.diagnostics().iter()).filter(|d| d.kind == DiagnosticKind::Error);
    assert_eq!(errors.count(), 1);
}
