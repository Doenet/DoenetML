//! An input made from a prop that holds the value it would hold is an
//! error at the tag, as one made from a math is (REFERENCES-2.2, #4912);
//! one made from an input a path names is that input.

use cells_core::testing::test_utils::load;

fn errors(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .map(|d| d.code)
        .filter(|c| c.contains("-e") || c.starts_with("cells-"))
        .collect()
}

#[test]
fn an_input_made_from_a_value_prop_is_an_error() {
    for src in [
        r#"<fractionInput name="fr"/><mathInput extend="$fr.value"/>"#,
        r#"<mathInput name="mi"/><mathInput extend="$mi.value"/>"#,
        r#"<fractionInput name="fr"/><fractionInput extend="$fr.value"/>"#,
        r#"<booleanInput name="b"/><booleanInput copy="$b.value"/>"#,
    ] {
        assert_eq!(errors(src), ["doenet-e0062"], "{src}");
    }
}

#[test]
fn an_input_a_path_names_is_that_input() {
    let src = r#"<group name="g"><mathInput name="a"/></group><mathInput extend="$g.a"/>"#;
    assert!(errors(src).is_empty(), "{:?}", errors(src));
}
