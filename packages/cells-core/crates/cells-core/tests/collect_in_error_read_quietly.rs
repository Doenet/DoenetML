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
