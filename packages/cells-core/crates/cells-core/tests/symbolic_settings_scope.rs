//! `simplifyOnCompare` and `expandOnCompare` are judged by the
//! `symbolicEquality` in force where they are written
//! (answer.compare-settings, #5220).

use cells_core::testing::test_utils::load;

/// The attribute and node index of each `doenet-w0071`.
fn warned(doc: &cells_core::Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0071")
        .map(|d| d.attribute.clone().unwrap_or_default())
        .collect()
}

/// One on an answer with `symbolicEquality` acts in the award that keeps
/// it, though another award turns it off: no warning.
#[test]
fn a_setting_beside_symbolic_equality_is_no_warning_though_an_award_turns_it_off() {
    let doc = load(
        r#"<answer name="a" symbolicEquality simplifyOnCompare="normalizeOrder">
          <mathInput name="i"/>
          <award><when>$i = 2x</when></award>
          <award credit="0" symbolicEquality="false"><when>$i = 3x</when></award>
        </answer>"#,
    )
    .unwrap();
    assert!(warned(&doc).is_empty(), "{:?}", warned(&doc));
}

/// Without `symbolicEquality`, or on an award that turns it off, it is.
#[test]
fn a_setting_without_symbolic_equality_is_a_warning() {
    let doc = load(
        r#"<answer simplifyOnCompare="normalizeOrder"><mathInput name="j"/><award><when>$j = 2x</when></award></answer>
        <answer symbolicEquality><mathInput name="k"/><award symbolicEquality="false" expandOnCompare><when>$k = 2x</when></award></answer>"#,
    )
    .unwrap();
    assert_eq!(warned(&doc), ["simplifyOnCompare", "expandOnCompare"]);
}
