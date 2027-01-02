//! A `<when>` holds a condition as a `<boolean>` does: the case shown, the
//! option drawn and a group are read where they are written (TYPES-2.2,
//! LISTS-2.4). Each was refused, and a `<select>` of text earned nothing
//! with no diagnostic (#3715).

use cells_core::testing::test_utils::load;

const DEFS: &str = r#"<section hide><boolean name="yes">true</boolean><boolean name="no">false</boolean></section>"#;

/// What the answer whose `<when>` holds `when` earns for `typed`.
fn earned(when: &str, typed: &str) -> f64 {
    let source = format!(
        r#"{DEFS}<answer name="a"><mathInput name="i"/><award><when>{when}</when></award></answer>"#
    );
    let mut doc = load(&source).unwrap();
    let wrong: Vec<_> = (doc.diagnostics().iter().map(|d| d.code))
        .filter(|code| !code.starts_with("doenet-a"))
        .collect();
    assert!(wrong.is_empty(), "{when}: {wrong:?}");
    let a = doc.resolve_path("a").unwrap();
    let input = doc.answer_inputs(a)[0];
    let cell = doc.prop_cells(input, "expr").unwrap()[0];
    let value = doc.parse_math_for(input, typed).unwrap();
    doc.request(&[cells_core::Request { cell, value }]);
    doc.submit(a);
    doc.value("a", "creditAchieved").unwrap()
}

fn shown_if(condition: &str, content: &str) -> String {
    format!(r#"<conditionalContent condition="${condition}">{content}</conditionalContent>"#)
}

#[test]
fn what_is_shown_is_the_condition() {
    for when in [
        shown_if("yes", "$i = x"),
        format!("$i = {}", shown_if("yes", "x")),
        format!("$yes and $i = {}", shown_if("yes", "x")),
        format!("$yes and {}", shown_if("yes", "$i = x")),
        format!("{}{}", shown_if("no", "$i = y"), shown_if("yes", "$i = x")),
        r#"<conditionalContent><case condition="$no">$i = y</case><else>$i = x</else></conditionalContent>"#.into(),
        "<select><option>$i = x</option></select>".into(),
        "$i = <select><option>x</option></select>".into(),
        "<group>$i = x</group>".into(),
        "$i = <group><math>x</math></group>".into(),
    ] {
        assert_eq!(earned(&when, "x"), 1.0, "{when}");
        assert_eq!(earned(&when, "y"), 0.0, "{when}");
    }
}

/// Of conditionals side by side, one that shows nothing is no factor of
/// what the others show; where none shows any, the comparison is false.
#[test]
fn conditionals_side_by_side() {
    let (x, y, z) = (
        shown_if("yes", "x"),
        shown_if("no", "y"),
        shown_if("no", "z"),
    );
    for side in [
        format!("{y}{x}"),
        format!("{x}{y}"),
        format!("{y}{x}{z}"),
        format!("{y}{z}{x}"),
    ] {
        assert_eq!(earned(&format!("$i = {side}"), "x"), 1.0, "{side}");
        assert_eq!(earned(&format!("$i = {side}"), "y"), 0.0, "{side}");
    }
    assert_eq!(earned(&format!("$i = {y}{z}"), "y"), 0.0);
    assert_eq!(earned(&format!("$i = {y} or $i = {x}"), "x"), 1.0);
}
