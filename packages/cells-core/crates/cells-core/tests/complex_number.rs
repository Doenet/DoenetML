//! A `<number>` of a constant that is a complex number is NaN with a
//! warning at load: this core's numbers are real, where the current core's
//! may be complex (#3501).

use cells_core::testing::test_utils::load;
mod common;
use common::text;

fn warned(src: &str) -> usize {
    let doc = load(src).unwrap();
    let said = |d: &&cells_core::Diagnostic| {
        d.code == "cells-unsupported" && d.message.contains("complex number")
    };
    doc.diagnostics().iter().filter(said).count()
}

#[test]
fn a_complex_number_is_nan_with_a_warning() {
    for n in ["1+i", "i", "2i", "sqrt(-4)", "(-4)^0.5"] {
        let src = format!(r#"<p name="p"><number>{n}</number></p>"#);
        assert_eq!(text(&load(&src).unwrap(), "p"), "NaN", "{n}");
        assert_eq!(warned(&src), 1, "{n}");
    }
    let named = r#"<math name="m">1+i</math><number>$m</number>"#;
    assert_eq!(warned(named), 1);
}

#[test]
fn a_real_number_and_what_is_no_number_have_none() {
    let src = r#"<math name="m">i^2</math><math name="x">x</math><number>$m</number><number>$x</number>
        <number>i^2</number><number>(1+i)(1-i)</number><number>|3+4i|</number><number>x</number><number>1/0</number>
        <number>(-8)^(1/3)</number><number>e^(i pi)</number><number/><number>1 2</number><math>1+i</math>"#;
    assert_eq!(warned(src), 0);
}
