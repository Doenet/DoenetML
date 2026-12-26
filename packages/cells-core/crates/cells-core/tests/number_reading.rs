//! What numbers are where they are written or read: arithmetic of whole
//! numbers exact, as the current core evaluates it, and an entry of a list
//! of numbers a number wherever it is read (VALUES-2.8).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shown(source: &str) -> String {
    text(&load(source).unwrap(), "p")
}

#[test]
fn arithmetic_of_whole_numbers_is_exact() {
    for (written, want) in [
        ("3*10^25", "3 * 10^25"),
        ("-3*10^25", "-3 * 10^25"),
        ("7*10^23", "7 * 10^23"),
        ("1/10+2/10", "0.3"),
        ("1/49*49", "1"),
        ("-(1/49)*49", "-1"),
        ("(1/2)^3", "0.125"),
        ("2^(-2)", "0.25"),
        ("0.1+0.2", "0.30000000000000004"),
        ("1/0", "∞"),
        ("0^0", "NaN"),
    ] {
        let source = format!(r#"<p name="p"><number displayDigits="17">{written}</number></p>"#);
        assert_eq!(shown(&source), want, "{written}");
    }
}

#[test]
fn an_entry_of_a_list_of_numbers_is_a_number_as_a_text() {
    for (item, want) in [
        (r#"<math name="i">x</math>"#, "NaN, 2 NaN"),
        (r#"<math name="i">2/7</math>"#, "0.286, 2 0.286"),
        (
            r#"<math name="i" displayDigits="5">2/7</math>"#,
            "0.28571, 2 0.28571",
        ),
        (r#"<text name="i">abc</text>"#, "NaN, 2 NaN"),
        (r#"<text name="i">1/2</text>"#, "0.5, 2 0.5"),
    ] {
        let source = format!(
            r#"{item}<list name="l" type="number">$i 2</list><p name="p"><text>$l</text> <text>$l[1]</text></p>"#
        );
        assert_eq!(shown(&source), want, "{item}");
    }
}

#[test]
fn a_derivative_has_the_domain_it_writes() {
    let f = r#"<function name="f">x^2</function>"#;
    for of in ["$f", "x^2", "<function>x^2</function>"] {
        let source = format!(
            r#"{f}<derivative name="d" domain="[0,2]">{of}</derivative><p name="p">$$d(1) $$d(3)</p>"#
        );
        assert_eq!(shown(&source), "2 ＿", "{of}");
    }
}
