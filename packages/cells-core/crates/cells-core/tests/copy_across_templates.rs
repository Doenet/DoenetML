//! A copy in an iteration, an option or a case of what is written outside
//! it holds what its source holds (COPIES-1.1, #4663), and what can't be
//! read there is refused, never left out.

use cells_core::testing::test_utils::{load, load_error, load_unpruned};
mod common;
use common::text;

#[test]
fn a_copy_takes_its_sources_content() {
    let sources = r#"<setup><mathInput name="mi" prefill="3"/><text name="t">a <math>$mi^2</math></text><list name="l" type="number">$mi <number>$mi+1</number></list><point name="P">(1,<number>$mi</number>)</point></setup>"#;
    let copies =
        r#"<text copy="$t"/>|<text copyWithState="$t"/>|<list copy="$l"/>|<point copy="$P"/>"#;
    for src in [
        format!(r#"{sources}<p name="p"><select><option>{copies}</option></select></p>"#),
        format!(
            r#"{sources}<p name="p"><conditionalContent condition="true">{copies}</conditionalContent></p>"#
        ),
        format!(
            r#"{sources}<p name="p"><repeatForSequence length="1">{copies}</repeatForSequence></p>"#
        ),
    ] {
        for mut doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
            let first = text(&doc, "p");
            assert!(
                first.contains("3, 4") && first.matches("a 3").count() == 2,
                "{src}: {first}"
            );
            common::type_into(&mut doc, "mi", "5");
            let then = text(&doc, "p");
            assert_eq!(
                then,
                first.replace("3, 4", "5, 6").replace('3', "5"),
                "{src}"
            );
        }
    }
}

#[test]
fn what_a_copy_cannot_read_is_refused() {
    for tag in [
        r#"<text extend="$t" styleNumber="2"/>"#,
        r#"<text copy="$t" styleNumber="2"/>"#,
    ] {
        let (code, what) = load_error(&format!(
            r#"<text name="t">a <math>x</math></text><conditionalContent condition="true">{tag}</conditionalContent>"#
        ));
        assert!(
            code == "cells-unsupported" && what.contains("tags in its content"),
            "{tag}: {what}"
        );
    }
}
