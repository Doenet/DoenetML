//! A conditional whose case holds one reference, extended as a value, is
//! what the reference names in the case shown: one through an extend of a
//! module, an entry of a list, or a math's value (REFERENCES-2.2, #4896).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn a_case_naming_a_module_extend_or_an_entry_is_what_it_names() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><setup><math name="n">5</math></setup><module name="mod"><math name="go" extend="$n"/></module><module name="m2" extend="$mod"/><module name="ml"><list name="l" type="math">1 2</list></module><module name="ml2" extend="$ml"/><conditionalContent name="cc"><case condition="$b">$m2.go</case><else><math>3</math></else></conditionalContent><conditionalContent name="dd"><case condition="$b"><math>4</math></case><else>$ml2.l[1]</else></conditionalContent><p name="p"><math extend="$cc"/>|<math extend="$dd"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "3|1");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "5|4");
}

#[test]
fn a_case_naming_a_maths_value_is_that_value() {
    let doc = load(
        r#"<math name="m">(1,2)</math><setup><conditionalContent name="cc"><case condition="true">$m.value</case></conditionalContent></setup><p name="p"><point extend="$cc"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "(1, 2)");
}
