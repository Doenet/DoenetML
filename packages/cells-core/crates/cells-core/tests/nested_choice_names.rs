//! A name a conditional nested in a case holds, read through the outer
//! conditional (CHOICES-1.5, #4598): a property after it is its
//! component's, and its type is that of the components in the inner
//! branches, not the inner `<conditionalContent>`'s.

mod common;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn errors(doc: &cells_core::Document) -> Vec<String> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect()
}

/// `$P.x` of a point a nested case holds, with an inner `<else>` or none,
/// follows both conditionals.
#[test]
fn a_property_after_a_name_a_nested_case_holds_is_its_components() {
    for inner_else in ["", r#"<else><point name="P">(5,6)</point></else>"#] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><booleanInput name="c" prefill="true"/><conditionalContent><case condition="$b"><conditionalContent><case condition="$c"><point name="P">(1,2)</point></case>{inner_else}</conditionalContent></case><else><point name="P">(3,4)</point></else></conditionalContent><p name="p"><number extend="$P.x"/></p>"#
        ))
        .unwrap();
        let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
        assert_eq!(errors(&doc), [""; 0], "{inner_else}");
        assert_eq!(shown(&doc), "3", "{inner_else}");
        common::set(&mut doc, "b", "value", 1.0);
        assert_eq!(shown(&doc), "1", "{inner_else}");
        common::set(&mut doc, "c", "value", 0.0);
        let none = if inner_else.is_empty() { "＿" } else { "5" };
        assert_eq!(shown(&doc), none, "{inner_else}");
        common::set(&mut doc, "b", "value", 0.0);
        assert_eq!(shown(&doc), "3", "{inner_else}");
    }
}

/// A name that is a `<math>` in one nested case and a `<text>` in another
/// is an error that names those two types.
#[test]
fn a_name_of_two_types_in_a_nested_conditional_names_them() {
    let doc = load(r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><conditionalContent><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent></case><else><math name="x">3</math></else></conditionalContent><p>[$x]</p>"#).unwrap();
    let errors = errors(&doc);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("`<math>`") && errors[0].contains("`<text>`"),
        "{errors:?}"
    );
    assert!(!errors[0].contains("conditionalContent"), "{errors:?}");
}

/// A name after a group a nested case holds is still a name: one an inner
/// branch lacks is an error, not a property.
#[test]
fn a_name_after_a_group_a_nested_case_holds_stays_a_name() {
    let doc = load(r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><group name="h"><math name="x">1</math></group></case><else><conditionalContent><case condition="true"><group name="h"><math name="y">1</math></group></case><else><group name="h"><math name="y">2</math></group></else></conditionalContent></else></conditionalContent><p>[$h.x]</p>"#).unwrap();
    let errors = errors(&doc);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("has no `h.x`"), "{errors:?}");
}

/// A repeat made from a name one case holds and another lacks is the
/// every-branch error at the reference (`doenet-e0093`), not a refusal of
/// the repeat (DIAGNOSTICS-2.7, #4745).
#[test]
fn a_repeat_made_from_a_name_a_case_lacks_is_the_every_branch_error() {
    let doc = load(r#"<setup><conditionalContent name="cl"><case condition="false"><repeat name="rl" for="1 2" valueName="v"><text>a$v</text></repeat></case><else><math>1</math></else></conditionalContent></setup><p name="q"><repeat extend="$cl.rl"/>|x</p>"#).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    assert_eq!(errors, ["doenet-e0093"]);
}
