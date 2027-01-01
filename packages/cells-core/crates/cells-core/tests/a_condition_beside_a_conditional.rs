//! What a `<boolean>` holds beside a `<conditionalContent>` is one condition,
//! with the case shown in its place; where none is shown a comparison with
//! it is false (CHOICES-1.8, VALUES-1.3), as on the JavaScript core.

use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;

/// What `<boolean>` of `content` shows with `b` false, with it true, and
/// then with `n` changed by an entry from 1 to 2.
fn shows(content: &str) -> [bool; 3] {
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><number name="n">1</number><mathInput name="i" bindValueTo="$n"/><boolean name="z">{content}</boolean>"#
    ))
    .unwrap();
    let said: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .collect();
    assert!(said.is_empty(), "{content}: {said:?}");
    let z = |doc: &cells_core::Document| doc.value("z", "value") == Some(1.0);
    let load = z(&doc);
    request_prop(&mut doc, "b.value", 1.0);
    let shown = z(&doc);
    request_prop(&mut doc, "n.value", 2.0);
    [load, shown, z(&doc)]
}

#[test]
fn a_comparison_of_the_case_shown() {
    let one = r#"<conditionalContent condition="$b">$n</conditionalContent>"#;
    let both =
        "<conditionalContent><case condition=\"$b\">$n</case><else>5</else></conditionalContent>";
    let of = |t: &str, x: &str, y: &str| {
        format!(
            r#"<conditionalContent><case condition="$b"><{t}>{x}</{t}></case><else><{t}>{y}</{t}></else></conditionalContent>"#
        )
    };
    for (content, want) in [
        (format!("{one} = 1"), [false, true, false]),
        (format!("not ({one} = 1)"), [true, false, true]),
        (format!("{both} = 5"), [true, false, false]),
        (format!("1 = {both}"), [false, true, false]),
        (format!("{both}+1 = 2"), [false, true, false]),
        (format!("{both} < 3 and {one} = 1"), [false, true, false]),
        (format!("{both} = <math>1</math>"), [false, true, false]),
        (format!("{} = a", of("text", "a", "b")), [false, true, true]),
        (
            format!("{} or false", of("boolean", "true", "false")),
            [false, true, true],
        ),
    ] {
        assert_eq!(shows(&content), want, "{content}");
    }
}

/// Each case is compared as the `<boolean>` says.
#[test]
fn it_compares_as_the_boolean_says() {
    let doc = load(
        r#"<boolean name="b">true</boolean>
        <boolean name="y" caseInsensitiveMatch><conditionalContent condition="$b"><text>A</text></conditionalContent> = a</boolean>
        <boolean name="n"><conditionalContent condition="$b"><text>A</text></conditionalContent> = a</boolean>"#,
    )
    .unwrap();
    assert_eq!(doc.value("y", "value"), Some(1.0));
    assert_eq!(doc.value("n", "value"), Some(0.0));
}

/// A name that nothing uses, of the conditional or of a value beside it,
/// changes nothing.
#[test]
fn a_name_nothing_uses_changes_nothing() {
    let named = r#"<conditionalContent name="c"><case condition="$b">$n</case><else>5</else></conditionalContent>"#;
    for (content, want) in [
        (format!("{named} = 1"), [false, true, false]),
        (
            format!(r#"{named} = <math name="k">5</math>"#),
            [true, false, false],
        ),
        (
            r#"<conditionalContent name="c"><case condition="$b"><math name="k">1</math></case><else><math name="l">2</math></else></conditionalContent> = 1"#.to_string(),
            [false, true, true],
        ),
    ] {
        assert_eq!(shows(&content), want, "{content}");
    }
}
