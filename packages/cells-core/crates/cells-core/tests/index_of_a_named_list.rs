//! An `<indexOf>` or a `<searchSorted>` whose target is a list named in an
//! iteration, a case or a pick answers with a position for each entry
//! (VALUES-1.2, #5359).

mod common;

use cells_core::testing::test_utils::load;
use common::set;

#[test]
fn a_target_list_named_in_an_iteration_a_case_or_a_pick_is_a_list_of_targets() {
    let doc = load(
        r#"<setup><repeat name="r" for="1 2" valueName="v"><list name="q" type="number">$v 7</list><number name="one">7</number></repeat><conditionalContent name="c"><case condition="true"><list name="l" type="number">4 5</list></case><else><list name="l" type="number">1 2 3</list></else></conditionalContent><select name="s"><option><list name="k">1 4</list></option></select></setup>
        <p name="p"><indexOf target="$r[2].q">7 2</indexOf>|<indexOf target="$r[2]">7 2</indexOf>|<indexOf target="$r[1].one">1 7</indexOf>|<indexOf target="$c.l">1 4 5</indexOf>|<searchSorted target="$c.l">1 4 5</searchSorted>|<indexOf target="$s.k">4 1</indexOf></p>"#,
    )
    .unwrap();
    // `parts[1]`: the iteration holds two components, no one value.
    let shown = common::text(&doc, "p");
    let parts: Vec<&str> = shown.split('|').collect();
    assert_eq!(parts[0], "2, 1");
    assert_eq!(&parts[2..], ["2", "2, 3", "2, 3", "2, 1"]);
}

#[test]
fn a_list_in_a_case_is_one_blank_target_while_it_is_not_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc" condition="$b"><list name="l" type="number">4 5</list></conditionalContent><p name="p"><indexOf target="$cc.l">5 4</indexOf></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "0");
    let found: Vec<_> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert_eq!(found, ["doenet-i0055"]);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "2, 1");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(common::text(&doc, "p"), "0");
}

/// A selection that draws one is one target wherever it is named (LISTS-1.7).
#[test]
fn a_selection_that_draws_one_is_one_target() {
    let doc = load(
        r#"<setup><select name="s"><option><selectFromSequence type="letters" from="b" to="b"/></option></select><select name="u"><option><group><selectFromSequence name="k" from="7" to="7"/></group></option></select><repeat name="r" for="1 2"><selectFromSequence name="x" from="7" to="7"/></repeat></setup>
        <p name="p"><indexOf type="text" target="$s">a b</indexOf>|<indexOf target="$u">6 7</indexOf>|<indexOf target="$u.k">6 7</indexOf>|<indexOf target="$r[2].x">6 7</indexOf>|<indexOf target="$r[1]">6 7</indexOf>|<boolean><indexOf target="$u.k">6 7</indexOf> = 2</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "2|2|2|2|2|true");
}
