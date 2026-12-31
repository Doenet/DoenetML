//! An index read from an entry of a list that is a reference to an input
//! may name nothing: an info at the reference (NAMES-1.3, #4923). A tag
//! whose `extend` holds no reference is made as if it weren't written,
//! its own content shown beside the error (ATTRIBUTES-1.1, #4930).

#[path = "common/mod.rs"]
mod common;

use cells_core::testing::test_utils::load;

#[test]
fn an_index_from_a_list_entry_an_input_gives_is_an_info() {
    let doc = load(
        r#"<mathInput name="mi"><label>m</label></mathInput>
        <setup><list name="l" type="number">10 20 30</list><list type="math" name="mm">$mi 3</list></setup>
        <p name="p">$l[$mm[1]] $l[$mm[2]]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "＿ 30");
    let infos: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0054")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(infos.len(), 1, "{infos:?}");
    assert!(infos[0].contains("'$l[$mm[1]]'"), "{infos:?}");
}

#[test]
fn an_extend_that_is_no_reference_keeps_the_content() {
    let doc = load(
        r#"<text name="s">s</text><p name="p"><text extend="t">a</text></p><p name="q"><text extend="">b</text></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "a");
    assert_eq!(common::text(&doc, "q"), "b");
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| (d.code, d.attribute.clone()))
        .collect();
    assert_eq!(
        codes,
        vec![
            ("cells-bad-attribute-value", Some("extend".to_string())),
            ("cells-bad-attribute-value", Some("extend".to_string()))
        ]
    );
}
