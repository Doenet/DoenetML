//! An attribute of words written as a reference (ATTRIBUTES-1.4, #5711,
//! #5713, #5714): a text is compared with the words alone, `true` and
//! `false` none of them; a boolean stands for the word `true` or `false`
//! does; a text that can't change and is none is a warning at the
//! attribute, another type an error at the reference, each read as not
//! written. The property reads the word.

use cells_core::testing::test_utils::load;

#[test]
fn a_math_simplify_reads_a_word() {
    let doc = load(
        r#"<text name="t">foo</text><number name="n">1</number><boolean name="b">true</boolean><text name="tt">true</text><text name="tf">Full</text>
<math name="m1" simplify="$t">x+x</math><math name="m2" simplify="$n">x+x</math><math name="m3" simplify="$b">x+x</math><math name="m4" simplify="$tt">x+x</math><math name="m5" simplify="$tf">x+x</math>
<p name="w">$m1.simplify $m3.simplify $m4.simplify $m5.simplify</p>"#,
    )
    .unwrap();
    let shows = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(shows("m1"), "x + x");
    assert_eq!(shows("m2"), "x + x");
    assert_eq!(shows("m3"), "2 x");
    assert_eq!(shows("m4"), "x + x");
    assert_eq!(shows("m5"), "2 x");
    assert_eq!(shows("w"), "none full none full");
    let found: Vec<_> = (doc.diagnostics().iter())
        .map(|d| (d.code, d.kind, d.attribute.clone()))
        .collect();
    use cells_core::DiagnosticKind::{Error, Warning};
    assert_eq!(
        found,
        [
            ("doenet-w0279", Warning, Some("simplify".to_string())),
            ("doenet-w0203", Error, None),
            ("doenet-w0279", Warning, Some("simplify".to_string())),
        ]
    );
}

#[test]
fn add_controls_reads_a_word() {
    let doc = load(
        r#"<text name="t">foo</text><boolean name="b">true</boolean><text name="tt">true</text><text name="ta">All</text><text name="f">false</text>
<graph name="g1" addControls="$t" decorative/><graph name="g2" addControls="$b" decorative/><graph name="g3" addControls="$tt" grid="$tt" decorative><point name="P" addControls="$f">(1,2)</point></graph><graph name="g4" addControls="$ta" decorative/>
<p name="w">$g1.addControls $g2.addControls $g3.addControls $g4.addControls $P.addControls</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("w").unwrap()),
        "none all none all both"
    );
    let warned: Vec<_> = (doc.diagnostics().iter())
        .map(|d| (d.code, d.attribute.clone().unwrap_or_default()))
        .collect();
    let at = |a: &str| ("doenet-w0279", a.to_string());
    assert_eq!(warned.len(), 4, "{warned:?}");
    for a in ["addControls", "grid"] {
        assert!(warned.contains(&at(a)), "{warned:?}");
    }
}
