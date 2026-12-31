//! A selection's parameter the load can't analyse is an error at it, which
//! names the part and the `<number>` it is in; one that reads nothing from
//! the variant is its value in any form (CHOICES-2.6, #5397, #5402).
mod common;
use cells_core::testing::test_utils::load;
use common::text;

const SETUP: &str = r#"<setup><selectFromSequence name="a" to="5"/><function name="f">x^2</function>
    <number name="m">$a^2</number><number name="nf">$$f($a)</number><number name="nn"><number>$a</number>^2</number>
    <math name="mm">$a^2</math><number name="chain">$m+1</number><number name="v" valueOnNaN="0">$a+2</number>
    <number name="c" valueOnNaN="3">x</number><math name="s" simplify>x-x+3</math><number name="n9">$$f(3)</number></setup>"#;

#[test]
fn the_part_and_the_number_it_is_in_are_named() {
    for (attrs, attr, reads) in [
        (r#"to="$$f($a)""#, "to", "`$$f($a)`"),
        (r#"to="$a^2+5""#, "to", "`$a^2`"),
        (
            r#"to="30" numToSelect="$m""#,
            "numToSelect",
            "`$m`, a `<number>` holding `$a^2`",
        ),
        (r#"to="$nf""#, "to", "`$nf`, a `<number>` holding `$$f($a)`"),
        (
            r#"to="$nn""#,
            "to",
            "`$nn`, a `<number>` holding `<number>$a</number>^2`",
        ),
        (r#"to="$mm""#, "to", "`$mm`, a `<math>` holding `$a^2`"),
        (r#"to="$chain""#, "to", "`$m`, a `<number>` holding `$a^2`"),
        (r#"to="$a+$m""#, "to", "`$m`, a `<number>` holding `$a^2`"),
    ] {
        let doc = load(&format!("{SETUP}<p><selectFromSequence {attrs}/></p>")).unwrap();
        let said: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-e0074")
            .map(|d| d.message.as_str())
            .collect();
        let start = format!("`{attr}` of `<selectFromSequence>` reads {reads}, which");
        assert!(
            said.len() == 1 && said[0].starts_with(&start),
            "{attrs}: {said:?}"
        );
    }
    let doc = load(&format!(
        r#"{SETUP}<p><select numToSelect="$m">u v</select></p>"#
    ))
    .unwrap();
    let start = "`numToSelect` of `<select>` reads `$m`, a `<number>` holding `$a^2`, which";
    assert!((doc.diagnostics().iter()).any(|d| d.message.starts_with(start)));
}

#[test]
fn a_constant_is_its_value_in_any_form() {
    for (parameter, count) in [("$c", "3"), ("$s", "3"), ("$$f(3)", "9"), ("$n9", "9")] {
        let doc = load(&format!(
            r#"{SETUP}<p><selectFromSequence name="p" to="{parameter}" numToSelect="{count}"/></p><p name="q">$p.numItems</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "q"), count, "{parameter}");
    }
}
