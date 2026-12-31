//! A list of objects written in a `<sort sortByProp>` is its items, sorted
//! with those beside it, as a reference to such a list is (LISTS-2.5,
//! #5316): no item lost, none twice.

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> String {
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.rendered_text(doc.resolve_path("r").unwrap())
}

#[test]
fn its_items_are_sorted_with_those_beside_it() {
    assert_eq!(
        shows(
            r#"<p name="r"><sort sortByProp="atomicNumber"><list><atom symbol="C"/><atom symbol="H"/></list> <atom symbol="He"/></sort></p>"#
        ),
        r"\text{H}, \text{He}, \text{C}"
    );
    assert_eq!(
        shows(
            r#"<p name="r"><sort sortByProp="atomicNumber"><list><atom symbol="C"/><atom symbol="H"/></list></sort></p>"#
        ),
        r"\text{H}, \text{C}"
    );
}
