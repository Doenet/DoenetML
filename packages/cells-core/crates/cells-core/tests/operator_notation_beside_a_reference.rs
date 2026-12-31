//! An operator's notation that a math holds as written, `dy/dx`, `\pm x`,
//! `\overline{x}`, `\vec{x}`, beside a reference in the same math: the
//! reference is its value there (math.content), in text and in LaTeX, and
//! an answer compares with it (#5215, #5216).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_derivative_beside_a_reference_is_a_math() {
    let src = r#"<number name="k">4</number>
    <p name="p"><math>dy/dx = $k</math>|<math>$k + dy/dx</math>|<math>d^2y/dx^2 = $k</math></p>
    <p name="l"><math format="latex">\frac{dy}{dx} = $k</math>|<math format="latex">$k\frac{dy}{dx}</math></p>
    <p name="c"><math>4 dy/dx</math>|<math>$k dy/dx</math></p>
    <mathInput name="i"/>
    <answer name="a"><award><when>$i = $k dy/dx</when></award></answer><p name="credit">$a.creditAchieved</p>"#;
    let mut doc = load(src).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code.starts_with("cells-"))
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(common::text(&doc, "p"), "dy/dx = 4|4 + dy/dx|d²y/dx² = 4");
    assert_eq!(common::text(&doc, "l"), "dy/dx = 4|4 (dy/dx)");
    // As a constant math shows it.
    let [constant, with_ref] = <[String; 2]>::try_from(
        common::text(&doc, "c")
            .split('|')
            .map(str::to_string)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    assert_eq!(constant, with_ref);
    common::type_into(&mut doc, "i", "4 dy/dx");
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(common::text(&doc, "credit"), "1");
}

#[test]
fn a_reference_after_pm_or_in_an_accented_subscript_is_a_math() {
    let src = r#"<number name="k">4</number>
    <p name="p"><math format="latex">\pm $k</math>|<math format="latex">\overline{x}_{$k}</math>|<math format="latex">\vec{x}_{$k}</math></p>
    <p name="c"><math format="latex">\pm 4</math>|<math format="latex">\overline{x}_{4}</math>|<math format="latex">\vec{x}_{4}</math></p>"#;
    let doc = load(src).unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code.starts_with("cells-")),
        "{:?}",
        doc.diagnostics()
    );
    // Each shown as the same math written with the number is.
    assert_eq!(common::text(&doc, "p"), common::text(&doc, "c"));
}
