//! A `hide` written as a comparison is true where the same words in a
//! `<boolean>` are: an unordered math compares in any order
//! (ATTRIBUTES-1.3, #5356).

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> (String, String) {
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    (text("d"), text("p"))
}

#[test]
fn a_hide_compares_an_unordered_math_in_any_order() {
    let (d, p) = shown(
        r#"<setup><math name="u" unordered>(1, 2)</math></setup>
        <div name="d"><p hide="$u = (2, 1)">a</p>b</div><p name="p"><boolean>$u = (2, 1)</boolean></p>"#,
    );
    assert_eq!((d.as_str(), p.as_str()), ("b", "true"));
}

#[test]
fn and_an_ordered_one_in_order() {
    let (d, p) = shown(
        r#"<setup><math name="u">(1, 2)</math></setup>
        <div name="d"><p hide="$u = (2, 1)">a</p>b</div><p name="p"><boolean>$u = (2, 1)</boolean></p>"#,
    );
    assert_eq!((d.as_str(), p.as_str()), ("ab", "false"));
}
