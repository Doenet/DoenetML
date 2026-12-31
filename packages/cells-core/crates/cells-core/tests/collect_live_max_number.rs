//! A collect's `maxNumber` may come from a value that can change, such as
//! an input: the collect follows it, and the count of what it gathers
//! from, keeping the first that many (collect.max-number, #3832).

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn a_max_number_from_an_input_is_followed() {
    let mut doc = load(
        r#"<mathInput name="m" prefill="2"/>
        <mathInput name="n" prefill="3"/>
        <graph name="g"><repeatForSequence length="$n" valueName="x"><point>($x, 0)</point></repeatForSequence></graph>
        <p name="a"><collect componentType="point" from="$g" maxNumber="$m"/></p>
        <p name="b"><collect componentType="point" from="$g" maxNumber="2$m"/></p>"#,
    )
    .unwrap();
    let infos = (doc.diagnostics().iter())
        .filter(|d| d.attribute.as_deref() == Some("maxNumber"))
        .count();
    assert_eq!(infos, 2, "an info at each maxNumber a reader sets");
    let shown = |doc: &cells_core::Document| (common::text(doc, "a"), common::text(doc, "b"));
    assert_eq!(
        shown(&doc),
        ("(1, 0), (2, 0)".into(), "(1, 0), (2, 0), (3, 0)".into())
    );
    common::type_into(&mut doc, "m", "1");
    assert_eq!(shown(&doc), ("(1, 0)".into(), "(1, 0), (2, 0)".into()));
    common::type_into(&mut doc, "n", "5");
    assert_eq!(shown(&doc), ("(1, 0)".into(), "(1, 0), (2, 0)".into()));
    common::type_into(&mut doc, "m", "4");
    assert_eq!(
        shown(&doc),
        (
            "(1, 0), (2, 0), (3, 0), (4, 0)".into(),
            "(1, 0), (2, 0), (3, 0), (4, 0), (5, 0)".into()
        )
    );
    common::type_into(&mut doc, "n", "2");
    assert_eq!(
        shown(&doc),
        ("(1, 0), (2, 0)".into(), "(1, 0), (2, 0)".into())
    );
    common::type_into(&mut doc, "m", "0");
    assert_eq!(shown(&doc), (String::new(), String::new()));
    // Blank, it is no maximum.
    common::type_into(&mut doc, "m", "");
    assert_eq!(
        shown(&doc),
        ("(1, 0), (2, 0)".into(), "(1, 0), (2, 0)".into())
    );
}
