//! LaTeX a reference gives (a `<latex>`, a `<text isLatex>`, `$m.latex`) is
//! the math it writes wherever a math is read (VALUES-2.7, #4336, #4516): a
//! math input bound to it, and a list's entry, read it as text, a blank.

mod common;

use cells_core::testing::test_utils::load;
use common::{text, type_into};

const SOURCE: &str = r#"<latex name="l">\frac12</latex><text name="t" isLatex>\frac12</text><math name="m">1/2</math>"#;

#[test]
fn it_is_the_math_it_writes() {
    for (read, shown) in [
        (
            r#"<mathInput name="i" bindValueTo="$l"/><math>$i</math>"#,
            "1/2",
        ),
        (
            r#"<mathInput name="i" bindValueTo="$t"/><math>$i</math>"#,
            "1/2",
        ),
        (
            r#"<mathInput name="i" bindValueTo="$m.latex"/><math>$i</math>"#,
            "1/2",
        ),
        (
            r#"<mathInput name="i" prefill="$l"/><math>$i</math>"#,
            "1/2",
        ),
        (r#"<sum>$m.latex 1</sum>"#, "1/2 + 1"),
        (r#"<list type="math">$m.latex $t</list>"#, "1/2, 1/2"),
        (r#"<list type="number">$m.latex 1</list>"#, "0.5, 1"),
    ] {
        let doc = load(&format!(r#"{SOURCE}<p name="p">{read}</p>"#)).unwrap();
        assert!(
            text(&doc, "p").ends_with(shown),
            "{read}: {}",
            text(&doc, "p")
        );
    }
}

#[test]
fn an_entry_is_written_to_it_as_latex() {
    let mut doc = load(&format!(
        r#"{SOURCE}<mathInput name="i" bindValueTo="$l"/><math name="x">$l</math>"#
    ))
    .unwrap();
    type_into(&mut doc, "i", "sqrt(y)");
    assert_eq!(text(&doc, "l"), r"\sqrt{y}");
    assert_eq!(text(&doc, "x"), "sqrt(y)");
}
