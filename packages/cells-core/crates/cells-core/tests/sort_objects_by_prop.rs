//! A sort by a prop of objects read elsewhere as their entries (a
//! rectangle's vertices) sorts the objects (LISTS-2.5, #4717).

use cells_core::testing::test_utils::load;

fn shown(doenet: &str) -> String {
    let doc = load(doenet).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{doenet}: {errors:?}");
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn written_rectangles_are_sorted_by_their_width() {
    assert_eq!(
        shown(
            r#"<setup><sort name="s" sortByProp="width"><rectangle width="4"><label>A</label></rectangle><rectangle width="2"><label>B</label></rectangle></sort></setup><p name="p">$s[1].label $s[2].label</p>"#
        ),
        "B A"
    );
}

#[test]
fn a_list_of_rectangles_is_sorted_by_their_width() {
    assert_eq!(
        shown(
            r#"<graph><list name="l"><rectangle width="4"><label>A</label></rectangle><rectangle width="2"><label>B</label></rectangle></list></graph><setup><sort name="s" sortByProp="width">$l</sort></setup><p name="p">$s[1].label $s[2].label</p>"#
        ),
        "B A"
    );
}

/// What a list that says its type makes its items, or one of several
/// types a type they share (#4719), this core doesn't model for objects:
/// a sort of them by a prop stays refused, never sorted by the props they
/// have as written.
#[test]
fn a_sort_of_a_typed_or_mixed_list_of_objects_by_a_prop_stays_refused() {
    for list in [
        r#"<list name="l" type="polygon"><rectangle width="4"/><rectangle width="2"/></list>"#,
        r#"<list name="l"><rectangle width="4"/><polygon vertices="(0,0) (2,0) (2,2)"/></list>"#,
    ] {
        let doc = load(&format!(
            r#"<graph>{list}</graph><setup><sort name="s" sortByProp="width">$l</sort></setup>"#
        ))
        .unwrap();
        let errors = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .count();
        assert!(errors > 0, "{list}: sorted silently");
    }
}

#[test]
fn a_list_typed_as_its_rectangles_is_sorted_by_their_width() {
    assert_eq!(
        shown(
            r#"<graph><list name="l" type="rectangle"><rectangle width="4"><label>A</label></rectangle><rectangle width="2"><label>B</label></rectangle></list></graph><setup><sort name="s" sortByProp="width">$l</sort></setup><p name="p">$s[1].label $s[2].label</p>"#
        ),
        "B A"
    );
}

/// A sort by `text` elsewhere reads each paragraph's text, but names it in
/// no reference: a paragraph holding a sort of atoms has no diagnostic
/// (#5566), and paragraphs sorted by their text still are.
#[test]
fn a_sort_by_text_elsewhere_says_nothing_of_a_sort_of_atoms() {
    let doc = load(
        r#"<p name="p"><sort sortByProp="symbol"><atom symbol="O"/><atom symbol="C"/></sort></p><p name="q"><sort sortByProp="text"><text>b</text><text>a</text></sort></p><sort name="ps" sortByProp="text"><p>z</p><p>y</p></sort>"#,
    )
    .unwrap();
    let said: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect();
    assert!(said.is_empty(), "{said:?}");
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        r"\text{C}, \text{O}"
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "a, b");
    assert_eq!(doc.rendered_text(doc.resolve_path("ps").unwrap()), "yz");
}
