//! An `<option>`'s `selectWeight` written with a reference is a document
//! constant, evaluated when the document loads (CHOICES-2.1, CHOICES-2.10,
//! #5805).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shows(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn codes(doc: &Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| d.code.starts_with("doenet-e") || d.code.starts_with("doenet-w"))
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_number_or_a_sections_number_weighs_an_option() {
    let doc = load(
        r#"<setup><number name="z">0</number></setup><section/><section name="s"/>
        <p name="p"><select><option selectWeight="$z"><text>a</text></option><option selectWeight="$s.ownNumber"><text>b</text></option></select></p>
        <p name="q"><select><option selectWeight="$z+1"><text>c</text></option><option selectWeight="2$z"><text>d</text></option></select></p>
        <group><select><option selectWeight="$t.ownNumber"><section/></option></select></group><section name="t"/><p name="r">$t.ownNumber</p>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), [""; 0], "{:?}", doc.diagnostics());
    assert_eq!(shows(&doc, "p"), "b");
    assert_eq!(shows(&doc, "q"), "c");
    assert_eq!(shows(&doc, "r"), "4");
}

#[test]
fn a_weight_that_can_change_is_an_error_and_the_rest_loads() {
    let doc = load(
        r#"<mathInput name="n" prefill="1"/>
        <p name="p"><select><option selectWeight="$n"><text>a</text></option><option><text>b</text></option></select></p><p name="q">end</p>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc).len(), 1, "{:?}", doc.diagnostics());
    assert_eq!(shows(&doc, "q"), "end");
}

#[test]
fn a_copy_of_a_select_weighs_its_options_alike() {
    let doc = load(
        r#"<setup><number name="z">0</number></setup>
        <group name="g"><select><option selectWeight="$z"><text>a</text></option><option><text>b</text></option></select></group>
        <p name="p"><group copy="$g"/><group extend="$g"/></p>"#,
    )
    .unwrap();
    assert_eq!(codes(&doc), [""; 0], "{:?}", doc.diagnostics());
    let p = shows(&doc, "p");
    assert!(p.contains('b') && !p.contains('a'), "{p}");
}

/// One the iteration or the variant decides weighs each select's own
/// options, and those of iterations a reader adds.
#[test]
fn a_weight_may_differ_by_iteration_and_by_variant() {
    let select = |a: &str, b: &str| {
        format!(
            r#"<select><option selectWeight="{a}"><text>x</text></option><option selectWeight="{b}"><text>y</text></option></select>"#
        )
    };
    let doc = load(&format!(
        r#"<list name="l">0 5 0</list>
        <p name="p"><repeat for="0 1 0 1" valueName="v">{}</repeat></p>
        <p name="q"><repeat for="1 2 3" valueName="v" indexName="i">{}</repeat></p>
        <p name="r"><repeat for="0 1" valueName="u"><repeat for="0 1" valueName="v">{}</repeat></repeat></p>
        <setup><selectFromSequence name="k" from="0" to="1"/></setup><p name="s">$k {}</p>"#,
        select("$v", "1-$v"),
        select("$l[$i]", "($v-2)^2"),
        select("($u-$v)^2", "1-($u-$v)^2"),
        select("$k", "1-$k"),
    ))
    .unwrap();
    assert_eq!(codes(&doc), [""; 0], "{:?}", doc.diagnostics());
    let plain = |name: &str| shows(&doc, name).replace([',', ' '], "");
    assert_eq!(plain("p"), "yxyx");
    assert_eq!(plain("q"), "yxy");
    assert_eq!(plain("r"), "yxxy");
    assert!(
        ["0y", "1x"].contains(&plain("s").as_str()),
        "{}",
        plain("s")
    );

    let mut doc = load(&format!(
        r#"<mathInput name="n" prefill="2"/><p name="p"><repeatForSequence length="$n" valueName="v">{}</repeatForSequence></p>"#,
        select("2-$v", "$v-1"),
    ))
    .unwrap();
    let plain = |doc: &Document| shows(doc, "p").replace([',', ' '], "");
    assert_eq!(plain(&doc), "xy");
    let n = doc.resolve_path("n").unwrap();
    let four = doc.parse_math_for(n, "4").unwrap();
    doc.act(n, "updateImmediateValue", &[four]);
    doc.act(n, "updateValue", &[]);
    assert_eq!(plain(&doc), "xyyy");
}
