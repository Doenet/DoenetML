//! A repeat in error is a box: what reads it, a reference to it or an
//! extend of it, is the blank and reports nothing of its own; the error
//! is at the repeat alone (DIAGNOSTICS-2.4, #5079).

use cells_core::testing::test_utils::load;

#[test]
fn readers_of_a_repeat_in_error_are_the_blank() {
    let src = r#"<repeat name="r" for="1 2" valueName="v"><p>$v</p></repeat><repeat name="r2" extend="$r" for="3 4"/><p name="p1">[$r2]</p><p name="p2">[<repeat extend="$r2"/>]</p>"#;
    let doc = load(src).unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0056"]);
    for p in ["p1", "p2"] {
        assert_eq!(
            doc.rendered_text(doc.resolve_path(p).unwrap()),
            "[＿]",
            "{p}"
        );
    }
}

/// So is the repeat that a name a conditional's cases share makes of one in
/// error in a case; the other case's shows.
#[test]
fn a_repeat_in_error_in_one_case_is_the_one_error() {
    let src = r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="cc"><case condition="$b"><repeat name="r" for="" valueName="v">$v</repeat></case><else><repeat name="r" for="1 2" valueName="v">$v</repeat></else></conditionalContent><p name="p">$cc.r</p>"#;
    let doc = load(src).unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0072"]);
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1, 2");
}
