//! A collect with no `componentType` is in error, and that error is the one
//! cause: a reference to it through a conditional's branches, or by an
//! index, reports nothing more and shows the blank (DIAGNOSTICS-2.4,
//! DIAGNOSTICS-2.5, #4671, #3847).

use cells_core::testing::test_utils::load;

const G: &str = r#"<group name="g"><math>1</math><math>2</math></group>"#;

fn check(body: &str) {
    let doc = load(&format!("{G}{body}")).unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(
        codes.iter().all(|&c| c == "cells-bad-collect"),
        "{body}: {codes:?}"
    );
    assert!(!codes.is_empty(), "{body}");
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "＿", "{body}");
}

#[test]
fn a_collect_in_error_in_one_branch() {
    check(
        r#"<conditionalContent name="cc"><case condition="true"><collect name="x" from="$g"/></case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>"#,
    );
}

#[test]
fn a_collect_in_error_in_each_branch() {
    check(
        r#"<conditionalContent name="cc"><case condition="true"><collect name="x" from="$g"/></case><else><collect name="x" from="$g"/></else></conditionalContent><p name="p">$cc.x</p>"#,
    );
}

#[test]
fn an_index_into_a_collect_in_error() {
    check(r#"<collect name="q" from="$g"/><p name="p">$q[1]</p>"#);
}

const Q: &str = r#"<collect name="q" from="$g"/>"#;

fn beside_a_list(x: &str) -> String {
    format!(
        r#"{Q}<group name="gq">$q</group><conditionalContent name="cc"><case condition="true">{x}</case><else><list name="x" type="math">1 2</list></else></conditionalContent><p name="p">$cc.x</p>"#
    )
}

/// What reads it in a branch is as little to be told apart from a list.
#[test]
fn a_reader_of_a_collect_in_error_in_one_branch() {
    for x in [
        r#"<repeat name="x" for="$q" valueName="v">$v</repeat>"#,
        r#"<repeat name="x" for="$q" valueName="v" type="math">$v</repeat>"#,
        r#"<repeat name="x" for="1 2" valueName="v">$q[1]</repeat>"#,
        r#"<group name="x">$q</group>"#,
        r#"<group name="x">$gq</group>"#,
        r#"<sort name="x">$q</sort>"#,
        r#"<select name="x" numToSelect="2"><option>$q</option><option>$q</option></select>"#,
    ] {
        check(&beside_a_list(x));
    }
}

/// A type that does change is still an error, whatever else is in error.
#[test]
fn a_type_that_changes_is_still_an_error() {
    for x in [
        r#"<math name="x">1</math>"#,
        r#"<group name="x"><math>1</math><text>a</text></group>"#,
        r#"<repeat name="x" for="1 2" valueName="v"><text>a</text></repeat>"#,
        r#"<repeat name="x" for="$q" valueName="v" type="text">$v</repeat>"#,
        r#"<conditionalContent><case condition="true"><repeat name="x" for="$q" valueName="v">$v</repeat></case><else><list name="x" type="text">a</list></else></conditionalContent>"#,
    ] {
        let doc = load(&format!("{G}{}", beside_a_list(x))).unwrap();
        let changes = (doc.diagnostics().iter()).filter(|d| d.code == "doenet-e0094");
        assert_eq!(changes.count(), 1, "{x}");
    }
}
