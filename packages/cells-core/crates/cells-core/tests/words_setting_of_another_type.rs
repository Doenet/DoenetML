//! A setting of words only (`size`, `labelPosition`, `lineStyle`) written
//! as a reference to a boolean, a number or a point is a type mix at the
//! reference, and the setting is read as not written: the tag is drawn
//! (ATTRIBUTES-1.4, VALUES-1.4, #5713). The core reports a type mix as a
//! warning (#3311).

use cells_core::testing::test_utils::load;

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_value_of_another_type_in_a_setting_of_words_is_a_type_mix() {
    for (src, n) in [
        (
            r#"<boolean name="b">true</boolean><graph name="g" size="$b"/>"#,
            1,
        ),
        (
            r#"<number name="n">1</number><graph><point name="P" labelPosition="$n">(1,2)<label>A</label></point><line name="l" lineStyle="$n"/></graph>"#,
            2,
        ),
        (
            r#"<graph><point name="Q" fixed>(1,2)</point></graph><graph name="h" size="$Q"/>"#,
            1,
        ),
    ] {
        assert_eq!(codes(src), vec!["doenet-w0203"; n], "{src}");
    }
}

#[test]
fn a_boolean_in_a_setting_that_takes_true_stands_for_its_word() {
    // `grid` takes `true` and `false` among its words.
    let src = r#"<boolean name="b">true</boolean><graph name="g" grid="$b"/>"#;
    assert!(codes(src).is_empty(), "{:?}", codes(src));
}
