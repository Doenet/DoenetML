//! A copy with state of an extend of a list of maths starts from the
//! list's entries as they are, an entry written as text a math, not the
//! number of its expression (#4439).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_copy_with_state_of_an_extend_of_a_math_list_keeps_text_entries() {
    let mut doc = load(
        r#"<mathInput name="m" prefill="a"/><list name="l" type="math">$m <math>y</math> z</list><mathInput name="ml3" bindValueTo="$l[3]"/><list name="e" extend="$l"/><list name="ee" extend="$e"/><booleanInput name="b"/><p name="p"><list copyWithState="$e"/>|<list copyWithState="$ee"/>|<list copyWithState="$l"/></p><conditionalContent condition="$b"><p name="q"><list copyWithState="$e"/></p></conditionalContent>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "a, y, z|a, y, z|a, y, z");
    type_into(&mut doc, "ml3", "s");
    assert_eq!(text(&doc, "p"), "a, y, z|a, y, z|a, y, z");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "q"), "a, y, s");
}
