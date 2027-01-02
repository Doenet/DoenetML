//! A `newValue` written with a comma outside brackets, for a target that is
//! one value, is an error at `newValue`, and the click changes nothing
//! (#5831, LISTS-1.7, ACTIONS-1.3).

use cells_core::testing::test_utils::load;
mod common;
use common::text as shown;

fn after_a_click(source: &str, name: &str) -> (Vec<&'static str>, String) {
    let mut doc = load(source).unwrap();
    let codes = doc.diagnostics().iter().map(|d| d.code).collect();
    let uv = doc.resolve_path("u").unwrap();
    let _ = doc.trigger(uv);
    (codes, shown(&doc, name))
}

#[test]
fn for_one_value_it_is_an_error_and_writes_nothing() {
    for (source, before) in [
        // By a reference, and beside one.
        (
            r#"<math name="a">1</math><math name="m">3</math><updateValue name="u" target="$m" newValue="$a, 2"/>"#,
            "3",
        ),
        (
            r#"<number name="m">3</number><updateValue name="u" target="$m" newValue="1, 2"/>"#,
            "3",
        ),
        (
            r#"<point name="m">(3,4)</point><updateValue name="u" target="$m" newValue="1, 2"/>"#,
            "(3, 4)",
        ),
        (
            r#"<point name="P">(3,4)</point><math extend="$P.x" name="m"/><updateValue name="u" target="$P.x" newValue="1, 2"/>"#,
            "3",
        ),
        // In a conditional and in a repeat.
        (
            r#"<conditionalContent><case condition="true"><math name="m">3</math><updateValue name="u" target="$m" newValue="1, 2"/></case></conditionalContent><math extend="$m" name="n"/>"#,
            "3",
        ),
        (
            r#"<repeatForSequence name="r" length="1"><math name="m">3</math></repeatForSequence><updateValue name="u" target="$r[1].m" newValue="1, 2"/><math extend="$r[1].m" name="m"/>"#,
            "3",
        ),
    ] {
        let name = if source.contains(r#"name="n""#) {
            "n"
        } else {
            "m"
        };
        let (codes, after) = after_a_click(source, name);
        assert_eq!(codes, ["doenet-e0098"], "{source}");
        assert_eq!(after, before, "{source}");
    }
}

#[test]
fn a_tuple_a_text_and_a_list_are_no_error() {
    for (source, after) in [
        (
            r#"<point name="m">(3,4)</point><updateValue name="u" target="$m" newValue="(1, 2)"/>"#,
            "(1, 2)",
        ),
        (
            r#"<text name="m">a</text><updateValue name="u" target="$m" newValue="b, c"/>"#,
            "b, c",
        ),
        (
            r#"<list name="m">3</list><updateValue name="u" target="$m" newValue="1, 2"/>"#,
            "1, 2",
        ),
    ] {
        let (codes, shows) = after_a_click(source, "m");
        assert!(codes.is_empty(), "{source}: {codes:?}");
        assert_eq!(shows, after, "{source}");
    }
}

#[test]
fn a_list_input_takes_one() {
    let mi = r#"<group name="g"><mathInput list name="mi"/></group>"#;
    for (made, target) in [
        ("", "$mi"),
        ("", "$mi.value"),
        ("", "$g"),
        // By a copy, whole and inside a wrapper.
        (r#"<group extend="$g" name="g2"/>"#, "$g2"),
        (r#"<group extend="$g" name="g2"/>"#, "$g2.mi"),
        (r#"<mathInput extend="$mi" name="m2"/>"#, "$m2"),
        (
            r#"<conditionalContent name="cc"><case condition="true"><mathInput extend="$mi"/></case></conditionalContent>"#,
            "$cc",
        ),
        (
            r#"<conditionalContent name="cc"><case condition="true"><group extend="$g"/></case></conditionalContent>"#,
            "$cc",
        ),
        (
            r#"<select name="s"><option><mathInput extend="$mi"/></option></select>"#,
            "$s",
        ),
    ] {
        let source = format!(
            r#"{mi}{made}<updateValue name="u" target="{target}" newValue="1, 2"/><p name="m">$mi</p>"#
        );
        let (codes, shows) = after_a_click(&source, "m");
        assert!(!codes.contains(&"doenet-e0098"), "{source}: {codes:?}");
        assert_eq!(shows, "1, 2", "{source}");
    }
}
