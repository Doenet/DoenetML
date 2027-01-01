//! The error of an extend that writes content quotes the reference as
//! written, its index too (DIAGNOSTICS-2.5, #4730).

use cells_core::testing::test_utils::load;

#[test]
fn the_error_quotes_the_reference_with_its_index() {
    let doc = load(
        r#"<setup><list name="ml" type="math">a b</list><polygon name="g" vertices="(1,2) (3,4) (5,6)"/></setup><p name="p"><math name="y" extend="$ml[1]">+1</math>|<point name="z" extend="$g.vertices[1]">(3,4)</point></p>"#,
    )
    .unwrap();
    let messages: Vec<String> = doc
        .diagnostics()
        .iter()
        .map(|d| d.message.to_string())
        .collect();
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages[0].contains("`$ml[1]`"), "{messages:?}");
    assert!(messages[1].contains("'$g.vertices[1]'"), "{messages:?}");
}
