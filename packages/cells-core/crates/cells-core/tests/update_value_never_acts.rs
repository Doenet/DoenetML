//! An `<updateValue>` that can never act, as the DoenetML alone shows, is
//! an error at load; one that a reader can make act or not has an info at
//! load (#4120, #5179, ACTIONS-1.2, ACTIONS-1.6).

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap();
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn a_0_for_the_style_number_of_a_graphical_object_never_acts() {
    let src = r#"<graph><point name="P" styleNumber="2">(1,2)</point></graph><text name="t" styleNumber="2">a</text><mathInput name="mi" prefill="3"/>
        <updateValue name="u" target="$P.styleNumber" newValue="0"/><updateValue name="v" target="$P.styleNumber" newValue="$mi"/><updateValue name="w" target="$t.styleNumber" newValue="0"/>"#;
    // An error at `u`, an info at `v`; a text's style number takes a 0.
    assert_eq!(codes(src), ["cells-action-never-acts", "doenet-w0223"]);
}

#[test]
fn a_target_named_only_in_cases_false_as_written_never_acts() {
    let never = r#"<conditionalContent><case condition="false"><number name="n">1</number></case></conditionalContent><updateValue target="$n" newValue="5"/>"#;
    assert_eq!(codes(never), ["cells-action-never-acts"]);
    // Named in the `<else>` too, which shows: no error.
    let shown = r#"<conditionalContent><case condition="false"><number name="n">1</number></case><else><number name="n">2</number></else></conditionalContent><updateValue target="$n" newValue="5"/>"#;
    assert_eq!(codes(shown), Vec::<&str>::new());
}
