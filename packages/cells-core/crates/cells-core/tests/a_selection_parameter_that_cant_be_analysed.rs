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

/// The code of each error of `doenetml`, and what it is at.
fn errors_at(doenetml: &str) -> Vec<(String, String)> {
    let doc = load(doenetml).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| (d.code.to_string(), d.attribute.clone().unwrap_or_default()))
        .collect()
}

/// A count an input can change is an error at it, though the load knows its
/// value now, of each selection; one nothing can change is none (#5345).
#[test]
fn a_count_an_input_changes_is_an_error_at_it() {
    for tag in [
        "selectRandomNumbers",
        "selectFromSequence",
        "selectPrimeNumbers",
    ] {
        let one = |input: &str| {
            errors_at(&format!(
                r#"<number name="k">2</number>{input}<p><{tag} to="10" numToSelect="$k"/></p>"#
            ))
        };
        let at = |code: &str, attr: &str| vec![(code.to_string(), attr.to_string())];
        assert_eq!(
            one(r#"<mathInput bindValueTo="$k"/>"#),
            at("doenet-e0070", "numToSelect"),
            "{tag}"
        );
        assert_eq!(one(""), Vec::new(), "{tag}");
    }
}

/// A point is no number, but the error of one a reader drags is at the
/// attribute that reads it (#5345).
#[test]
fn a_parameter_that_is_a_dragged_anchor_is_an_error_at_it() {
    assert_eq!(
        errors_at(
            r#"<graph><number name="n">3</number></graph><p><selectRandomNumbers type="gaussian" mean="$n.anchor"/></p>"#
        ),
        [("doenet-e0070".to_string(), "mean".to_string())]
    );
}

/// The axis of a graph whose axes are fixed can't change, so a mean may
/// read it, but the load doesn't work out a sequence from it (#5345).
#[test]
fn a_fixed_graphs_axis() {
    let of = |select: &str| {
        errors_at(&format!(
            r#"<graph name="g" fixAxes xMax="7"/><p><{select}/></p>"#
        ))
    };
    assert_eq!(
        of(r#"selectFromSequence to="$g.xMax""#),
        [("doenet-e0074".to_string(), "to".to_string())]
    );
    assert_eq!(
        of(r#"selectRandomNumbers type="gaussian" mean="$g.xMax""#),
        Vec::new()
    );
}

/// A `<number valueOnNaN>` of another selection's value is no form a
/// parameter takes, whatever its values, and one of a constant is.
#[test]
fn a_value_on_nan_of_a_pick_is_an_error_at_the_parameter() {
    for (tag, marks) in [
        (r#"<selectFromSequence to="$v" numToSelect="3"/>"#, 1),
        (r#"<selectFromSequence to="$v"/>"#, 1),
        (
            r#"<select numToSelect="$v" withReplacement type="text">u w</select>"#,
            1,
        ),
        (r#"<selectFromSequence to="$c"/>"#, 0),
    ] {
        let doc = load(&format!("{SETUP}<p>{tag}</p>")).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code.starts_with("doenet-e"))
            .collect();
        assert_eq!(errors.len(), marks, "{tag}: {errors:?}");
        assert!(
            (errors.iter()).all(|d| d.code == "doenet-e0074"
                && d.message
                    .contains("reads `$v`, a `<number>` holding `$a+2`")),
            "{tag}: {errors:?}"
        );
    }
}
