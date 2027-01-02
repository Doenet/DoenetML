//! An info at load where a reader, or the variant, can leave what is written
//! naming nothing or ignored, and none where the DoenetML shows they can't
//! (DIAGNOSTICS-1.1, DIAGNOSTICS-2.9, #5180).

use cells_core::testing::test_utils::load;

fn codes(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn a_name_that_may_name_nothing() {
    for (source, expected) in [
        // An entry a click waits for; an iteration a repeat is made from.
        (
            r#"<number name="k">2</number><graph><list name="l" type="point"><repeatForSequence length="$k" valueName="v"><point>($v,1)</point></repeatForSequence></list></graph><updateValue triggerWhenObjectsClicked="$l[3]" target="$k" newValue="3"/>"#,
            vec!["doenet-i0054"],
        ),
        (
            r#"<mathInput name="k" prefill="2"/><setup><repeat name="o" for="1 2" valueName="w"><repeat name="i" for="$w 7" valueName="v"><text>$v</text></repeat></repeat></setup><p><repeat extend="$o[$k].i"/></p>"#,
            vec!["doenet-i0054"],
        ),
        (
            r#"<setup><repeat name="o" for="1 2" valueName="w"><repeat name="i" for="$w 7" valueName="v"><text>$v</text></repeat></repeat></setup><p><repeat extend="$o[2].i"/></p>"#,
            vec![],
        ),
        // What the variant picks holds fewer, or never does.
        (
            r#"<setup><select name="s"><option><math name="g">5</math></option><option><math name="g">(1,2)</math></option></select></setup><p>$s.g[2]</p>"#,
            vec!["doenet-i0054"],
        ),
        (
            r#"<setup><select name="s"><option><math name="g">(3,4)</math></option><option><math name="g">(1,2)</math></option></select></setup><p>$s.g[2]</p>"#,
            vec![],
        ),
        // What a pattern matched, shown only while it matches, or not so.
        (
            r#"<mathInput name="e"/><matchesPattern name="a" pattern="()x+()">$e</matchesPattern><p><conditionalContent><case condition="$a">$a.patternMatches[2]</case></conditionalContent></p>"#,
            vec![],
        ),
        (
            r#"<mathInput name="e"/><matchesPattern name="a" pattern="()x+()">$e</matchesPattern><p><conditionalContent><case condition="not $a">$a.patternMatches[2]</case></conditionalContent></p>"#,
            vec!["doenet-i0054"],
        ),
        // A math in a point that an input is bound to.
        (
            r#"<setup><point>(<math name="c">5</math>,1)</point></setup><mathInput bindValueTo="$c"/>"#,
            vec!["cells-position-from-input"],
        ),
        (
            r#"<setup><point>(<math name="c">5</math>,1)</point></setup><p>$c</p>"#,
            vec![],
        ),
        // Of two choices that start chosen, the variant decides which is
        // ignored: a warning at each (#5973).
        (
            r#"<choiceInput shuffleOrder><choice preSelect>a</choice><choice preSelect>b</choice></choiceInput>"#,
            vec!["cells-attribute-ignored", "cells-attribute-ignored"],
        ),
        (
            r#"<choiceInput shuffleOrder selectMultiple><choice preSelect>a</choice><choice preSelect>b</choice></choiceInput>"#,
            vec![],
        ),
    ] {
        assert_eq!(codes(source), expected, "{source}");
    }
}
