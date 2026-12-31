//! A `<callAction>` whose target is an entry of a list of maths or of
//! intervals runs that entry's action, and one it doesn't have is an error
//! at load (LISTS-2.6, ACTIONS-1.5, #4695).

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn a_call_action_on_an_entry_of_a_list_of_maths_clicks_it() {
    let mut doc = load(
        r#"<graph><list name="il" type="interval">(1,2) [3,4]</list></graph>
        <p name="v"><number name="n2">0</number> <number name="nAll">0</number></p>
        <updateValue target="$n2" newValue="$n2+1" triggerWhenObjectsClicked="$il[2]"/>
        <updateValue target="$nAll" newValue="$nAll+1" triggerWhenObjectsClicked="$il"/>
        <callAction name="ca" target="$il[2]" actionName="mathClicked"/><callAction name="other" target="$il[2]" actionName="numberClicked"/>
        <graph><list name="ml" type="math">x y</list></graph><p name="w"><number name="nm">0</number></p>
        <updateValue target="$nm" newValue="$nm+1" triggerWhenObjectsClicked="$ml[2]"/><callAction name="mc" target="$ml[2]" actionName="mathClicked"/>"#,
    )
    .unwrap();
    let errors: Vec<String> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(
        errors,
        [
            "Cannot call numberClicked on component `$il[2]`: a <interval> has no action of that name"
        ]
    );
    for name in ["ca", "mc"] {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "callAction", &[]);
    }
    assert_eq!(common::text(&doc, "v"), "1 1");
    assert_eq!(common::text(&doc, "w"), "1");
}
