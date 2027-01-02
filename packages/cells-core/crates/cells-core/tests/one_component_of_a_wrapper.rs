//! What a wrapper holds that isn't counted among its components
//! (LISTS-2.4, VALUES-1.7, #5009): what holds nothing, and what is in error
//! beside another component. A branch that holds only an error decides
//! nothing about what the others are.

mod common;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;
use common::text;

/// Loads `src` with a text of `$t`, and gives that text, and the codes of
/// what the load reports.
fn shown(src: &str) -> (String, Vec<&'static str>) {
    let doc = load(&format!("{src}<text name=\"o\">$t</text>")).unwrap();
    let codes = (doc.diagnostics().iter())
        .filter(|d| d.kind != DiagnosticKind::Accessibility)
        .map(|d| d.code)
        .collect();
    (text(&doc, "o"), codes)
}

#[test]
fn what_holds_nothing_is_not_counted() {
    for nothing in [
        "<group/>",
        "<group><group/></group>",
        "<list/>",
        "$e",
        r#"<repeat for="$e"><math>1</math></repeat>"#,
        r#"<repeatForSequence length="0"><math>1</math></repeatForSequence>"#,
    ] {
        let of = |held: &str, made: &str| {
            shown(&format!(
                r#"<setup><group name="e"/><group name="g">{held}</group></setup>{made}"#
            ))
        };
        let extend = r#"<math name="t" extend="$g"/>"#;
        let one = ("7".to_string(), vec![]);
        assert_eq!(
            of(&format!("{nothing}<math>7</math>"), extend),
            one,
            "{nothing}"
        );
        assert_eq!(
            of(&format!("<math>7</math>{nothing}"), extend),
            one,
            "{nothing}"
        );
        let bare = r#"<math name="t">$g</math>"#;
        assert_eq!(
            of(&format!("<math>7</math>{nothing}"), bare),
            one,
            "{nothing}"
        );
        let point = format!("<point>(1,2)</point>{nothing}");
        let two = ("2".to_string(), vec![]);
        assert_eq!(
            of(&point, r#"<math name="t">$g[2]</math>"#),
            two,
            "{nothing}"
        );
        assert_eq!(
            of(&point, r#"<math name="t">$g.y</math>"#),
            two,
            "{nothing}"
        );
        // Alone, the group holds nothing.
        let blank = ("＿".to_string(), vec!["doenet-i0055"]);
        assert_eq!(
            of(&format!("{nothing}{nothing}"), extend),
            blank,
            "{nothing}"
        );
    }
}

#[test]
fn what_could_show_something_is_counted() {
    let (_, codes) = shown(
        r#"<booleanInput name="b"/><setup><group name="g"><conditionalContent><case condition="$b"><text>a</text></case></conditionalContent><math>6</math></group></setup><math name="t" extend="$g"/>"#,
    );
    assert!(codes.contains(&"doenet-e0065"), "{codes:?}");
    let (_, codes) = shown(
        r#"<setup><group name="g"><math>1</math><math>2</math></group></setup><math name="t" extend="$g"/>"#,
    );
    assert!(codes.contains(&"doenet-e0065"), "{codes:?}");
}

#[test]
fn what_is_in_error_beside_another_is_not_counted() {
    for (error, code) in [
        ("<bogus/>", "doenet-e0002"),
        ("$nothing", "doenet-e0104"),
        (r#"<math extend="$nothing"/>"#, "doenet-e0104"),
        (r#"<repeat for=""><math>3</math></repeat>"#, "doenet-e0072"),
    ] {
        for wrapper in [
            format!(r#"<group name="g"><math>3</math>{error}</group>"#),
            format!(r#"<select name="g"><option>{error}<math>3</math></option></select>"#),
            format!(
                r#"<conditionalContent name="g"><case condition="true"><math>3</math>{error}</case><else><math>4</math></else></conditionalContent>"#
            ),
        ] {
            let src = format!(r#"<setup>{wrapper}</setup><math name="t" extend="$g"/>"#);
            assert_eq!(shown(&src), ("3".to_string(), vec![code]), "{src}");
        }
    }
    // With nothing but errors, a blank, and no error of its own.
    assert_eq!(
        shown(
            r#"<setup><group name="g"><bogus/>$nothing</group></setup><math name="t" extend="$g"/>"#
        ),
        ("＿".to_string(), vec!["doenet-e0002", "doenet-e0104"])
    );
}

/// A component in error only for the wrapper it is in counts: left out, it
/// would be made from the others.
#[test]
fn what_is_made_from_its_own_wrapper_is_counted() {
    let doc = load(
        r#"<group name="g"><math extend="$g"/><text>a</text></group><conditionalContent name="cc"><case condition="true"><text>x</text><text extend="$cc"/></case><else><math>1</math></else></conditionalContent>"#,
    )
    .unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .count();
    assert_eq!(errors, 2, "{:?}", doc.diagnostics());
}

#[test]
fn an_iteration_counts_as_a_group_does() {
    assert_eq!(
        shown(
            r#"<setup><repeat for="1 2" name="r" valueName="v"><math>$v</math><group/></repeat></setup><math name="t" extend="$r[2]"/>"#
        ),
        ("2".to_string(), vec![])
    );
}

#[test]
fn a_branch_of_an_error_or_of_nothing_is_a_blank_while_it_is_shown() {
    for (held, code) in [
        ("$nothing", "doenet-e0104"),
        ("<bogus/>", "doenet-e0002"),
        ("<group/>", "doenet-i0055"),
    ] {
        let src = format!(
            r#"<booleanInput name="b" prefill="true"/><setup><conditionalContent name="cc"><case condition="$b"><math>3</math></case><else>{held}</else></conditionalContent></setup><math name="t" extend="$cc"/><text name="o">$t</text>"#
        );
        let mut doc = load(&src).unwrap();
        let codes: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind != DiagnosticKind::Accessibility)
            .map(|d| d.code)
            .collect();
        assert_eq!(codes, [code], "{held}");
        assert_eq!(text(&doc, "o"), "3");
        common::set(&mut doc, "b", "value", 0.0);
        assert_eq!(text(&doc, "o"), "＿", "{held}");
        common::set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "o"), "3");
    }
}

/// An input in a case is its value for a tag made from the conditional
/// (REFERENCES-2.2), beside a value or a case in error, and so for a point
/// or a copy made from it.
#[test]
fn an_input_in_a_case_is_its_value_beside_another_case() {
    const PAIR: &str = r#"<mathInput prefill="(3,4)"/>"#;
    for (case, other, made, shown, then) in [
        (
            PAIR,
            "<math>(5,6)</math>",
            "math extend",
            "(3, 4)",
            "(5, 6)",
        ),
        (
            PAIR,
            "<math>(5,6)</math>",
            "point extend",
            "(3, 4)",
            "(5, 6)",
        ),
        (PAIR, "<math>(5,6)</math>", "math copy", "(3, 4)", "(3, 4)"),
        (PAIR, "$nothing", "math extend", "(3, 4)", "＿"),
        (PAIR, "$nothing", "point extend", "(3, 4)", "＿"),
        (PAIR, "$nothing", "math copy", "(3, 4)", "(3, 4)"),
        (
            "<math>(3,4)</math>",
            "$nothing",
            "point extend",
            "(3, 4)",
            "＿",
        ),
        ("<math>3</math>", "$nothing", "math copy", "3", "3"),
        (
            r#"<textInput prefill="a"/>"#,
            "<text>b</text>",
            "text extend",
            "a",
            "b",
        ),
    ] {
        let body = format!(
            r#"<booleanInput name="b" prefill="true"/><conditionalContent name="c"><case condition="$b">{case}</case><else>{other}</else></conditionalContent><{made}="$c" name="m"/><p name="p">$m</p>"#
        );
        let mut doc = load(&body).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        let expected: &[&str] = match other {
            "$nothing" => &["doenet-e0104"],
            _ => &[],
        };
        assert_eq!(errors, expected, "{body}");
        assert_eq!(common::text(&doc, "p"), shown, "{body}");
        common::set(&mut doc, "b", "value", 0.0);
        assert_eq!(common::text(&doc, "p"), then, "{body}, the other case");
    }
}
