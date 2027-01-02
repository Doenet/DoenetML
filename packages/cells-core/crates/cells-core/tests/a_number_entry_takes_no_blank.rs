//! An entry of a list of numbers takes what a `<number>` takes, and no
//! blank (LISTS-1.2, INTERACTION-1.1, ACTIONS-1.3, #5669).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn an_action_that_writes_a_blank_to_a_number_is_an_error_at_load() {
    for target in ["$l[2]", "$n", "$n.value", "$i"] {
        let doc = load(&format!(
            r#"<setup><list name="l" type="number">1 2 3</list><number name="n">3</number><integer name="i">3</integer></setup><p>a<updateValue target="{target}" newValue="()"/></p>"#
        ))
        .unwrap();
        let codes: Vec<_> = (doc.diagnostics().iter())
            .map(|d| d.code)
            .filter(|c| !c.starts_with("doenet-a"))
            .collect();
        assert_eq!(codes, ["cells-action-never-acts"], "{target}");
    }
}

#[test]
fn a_coordinate_and_a_math_entry_take_a_blank() {
    let doc = load(
        r#"<setup><list name="l">1 2 3</list></setup><graph><point name="P">(1,2)</point></graph><updateValue target="$l[2]" newValue="()"/><updateValue target="$P.x" newValue="()"/>"#,
    )
    .unwrap();
    assert!(
        (doc.diagnostics().iter()).all(|d| d.code != "cells-action-never-acts"),
        "{:?}",
        doc.diagnostics()
    );
}
