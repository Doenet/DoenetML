//! Text beside the one component of a group or a case is part of what it
//! is (PLACEMENT-1.1), and the numbers a math with a symbol gives.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shown(source: &str) -> String {
    text(&load(source).unwrap(), "p")
}

#[test]
fn a_group_of_one_with_text_beside_it_is_its_content() {
    for (held, want) in [
        ("3+<number>4</number>", "3+4|3 + 4|7|1 + 3 + 4"),
        ("2<math>x</math>", "2x|2 x|NaN|1 + 2 x"),
        ("a <text>b</text>", "a b|a b|NaN|1 + a b"),
        ("<number>4</number>", "4|4|4|1 + 4"),
        (" <number>4</number> ", "4|4|4|1 + 4"),
    ] {
        let source = format!(
            r#"<setup><group name="g">{held}</group></setup><p name="p"><text>$g</text>|<math>$g</math>|<number>$g</number>|<math>1+$g</math></p>"#
        );
        assert_eq!(shown(&source), want, "{held}");
    }
}

#[test]
fn a_case_with_text_beside_its_one_component_is_read_whole_in_math() {
    for (reads, want) in [
        ("<math>$c</math>", "3 + 4"),
        ("<number>$c</number>", "7"),
        ("<math>1+$c</math>", "1 + 3 + 4"),
    ] {
        let source = format!(
            r#"<setup><conditionalContent name="c" condition="true">3+<number>4</number></conditionalContent></setup><p name="p">{reads}</p>"#
        );
        assert!(load(&source).unwrap().diagnostics().is_empty(), "{reads}");
        assert_eq!(shown(&source), want, "{reads}");
    }
}

#[test]
fn the_max_of_what_is_no_number_is_none() {
    for (written, want) in [
        (
            r#"<math name="m">max(x,6)</math><number>$m</number>"#,
            "NaN",
        ),
        (r#"<max name="m">x 6 10</max><number>$m</number>"#, "NaN"),
        (
            r#"<min name="m">x 6 10</min><boolean>$m > 2</boolean>"#,
            "false",
        ),
        ("<number>max(x,6,10)</number>", "NaN"),
        ("<number>min(0/0,3)</number>", "NaN"),
        ("<number>max(3,6)</number>", "6"),
    ] {
        let (setup, reads) = written.split_at(
            written
                .rfind("><")
                .map_or(0, |i| if written.contains("name=") { i + 1 } else { 0 }),
        );
        let source = format!(r#"<setup>{setup}</setup><p name="p">{reads}</p>"#);
        assert_eq!(shown(&source), want, "{written}");
    }
}

#[test]
fn an_angles_measure_is_simplified() {
    for (measure, want) in [
        (r#"degrees="$a*10""#, "30 π/6"),
        (r#"degrees="180-$a""#, "177 59 π/60"),
        (r#"degrees="60/2""#, "30 π/6"),
        (r#"radians="$a*pi/6""#, "90 π/2"),
    ] {
        let source = format!(
            r#"<setup><mathInput name="a" prefill="3"/></setup><angle name="h" {measure}/><p name="p">$h.degrees $h.radians</p>"#
        );
        assert_eq!(shown(&source), want, "{measure}");
    }
}

/// A name that is no plain word, applied to a reference (`log_2($a)`): the
/// function of its value, following it, and a number where it has one.
#[test]
fn a_logarithm_of_a_base_is_read() {
    let mut doc = load(
        r#"<setup><mathInput name="a" prefill="3"/><function name="f">log_2(x)</function></setup><p name="p"><math>log_2($a)</math>|<math>log_$a(9)</math>|<math>f'($a)</math>|<number>log_2(8)</number>|<number>log_$a(9)</number>|<number>$$f($a)</number></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty());
    assert_eq!(text(&doc, "p"), "log₂(3)|log₃(9)|f'(3)|3|2|1.58");
    common::type_into(&mut doc, "a", "9");
    assert_eq!(text(&doc, "p"), "log₂(9)|log₉(9)|f'(9)|3|1|3.17");
}
