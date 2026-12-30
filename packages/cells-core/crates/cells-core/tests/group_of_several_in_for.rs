//! A `<group>` in a repeat's `for` that holds several components is one
//! item (REPEATS-2.1, #4057), its components shown together, never the
//! group iterated component by component (#3825). One holding one
//! component stands for it.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn errors(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_group_of_several_values_in_for_is_one_item() {
    for (src, shown) in [
        (
            r#"<group name="h"><text>a</text><text>b</text><text>c</text></group><p name="p"><repeat for="$h" valueName="v">[$v]</repeat></p>"#,
            "[abc]",
        ),
        (
            r#"<group name="h"><group><math>1</math><math>2</math></group><math>5</math></group><p name="p"><repeat for="$h" valueName="v">[$v]</repeat></p>"#,
            "[125]",
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(errors(&doc).is_empty(), "{src}: {:?}", doc.diagnostics());
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            shown,
            "{src}"
        );
    }
}

#[test]
fn a_group_of_one_component_stands_for_it() {
    let src = r#"<group name="k"><math>7</math></group><p name="p"><repeat for="$k" valueName="v">[$v]</repeat> <repeat for="$k 3" valueName="v">[$v]</repeat></p>"#;
    let doc = load(src).unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "[7] [7], [3]"
    );
}

#[test]
fn a_group_of_one_list_among_groups_stands_for_the_list() {
    let src = r#"<setup><group name="g"><list>3 4</list></group><group name="k"><math>7</math></group></setup><p name="p"><repeat for="$g $k" valueName="v">[$v]</repeat></p>"#;
    let doc = load(src).unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "[3], [4], [7]"
    );
}
