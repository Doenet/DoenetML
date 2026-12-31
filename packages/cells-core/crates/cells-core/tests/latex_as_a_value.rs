//! A `<latex>` read where a value is wanted is the math its LaTeX writes,
//! or that math's number; a `<text>` of it is the LaTeX (VALUES-2.7, #4516).

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

fn shows(src: &str, want: &str) {
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), want, "{src}");
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_latex_is_the_math_it_writes() {
    let given = r#"<setup><latex name="a">2^{3}</latex><latex name="f">\frac{x}{y}</latex><latex name="d">\frac{d}{dx}</latex></setup>"#;
    shows(
        &format!(
            r#"{given}<p name="p"><number>$a</number>|<number>$a+1</number>|<math>$f+1</math>|<math>$d</math>|<boolean>$a=8</boolean>|<sum>$a 1</sum></p>"#
        ),
        "8|9|x/y + 1|d/(d x)|true|2\u{b3} + 1",
    );
    shows(
        &format!(
            r#"{given}<p name="p"><number extend="$a"/>|<math extend="$f"/>|<number copy="$a"/></p>"#
        ),
        "8|x/y|8",
    );
}

#[test]
fn a_text_of_a_latex_is_its_latex() {
    shows(
        r#"<setup><latex name="f">\frac{x}{y}</latex></setup><p name="p"><text>$f</text>|<text>a $f b</text>|<text extend="$f"/>|<text copy="$f"/>|$f</p>"#,
        r"\frac{x}{y}|a \frac{x}{y} b|\frac{x}{y}|\frac{x}{y}|\frac{x}{y}",
    );
}

/// The values its LaTeX holds are followed.
#[test]
fn a_latex_follows_what_it_holds() {
    let src = r#"<setup><mathInput name="mi" prefill="7"/><latex name="a">\frac{$mi}{2}</latex></setup><p name="p"><math>$a</math>|<number>$a</number></p>"#;
    shows(src, "7/2|3.5");
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        common::type_into(&mut doc, "mi", "3");
        assert_eq!(text(&doc, "p"), "3/2|1.5");
        assert_eq!(reference::check(&doc), None);
    }
}
