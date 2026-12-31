//! An input whose content is only a `<conditionalContent>` holds what the
//! conditional shows: nothing while no case is shown, never what a case
//! holds back (CHOICES-1.8, #5217).

use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;

fn shows_while_b(src: &str, shown: &str, hidden: &str) {
    let mut doc = load(src).unwrap();
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), hidden, "at the load");
    request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(p(&doc), shown, "once b is checked");
    request_prop(&mut doc, "b.value", 0.0);
    assert_eq!(p(&doc), hidden, "once b is unchecked");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a"))
    );
}

#[test]
fn a_math_input_holding_a_false_conditional_is_blank() {
    shows_while_b(
        r#"<number name="r">6</number><booleanInput name="b"/>
        <p name="p"><mathInput name="m" disabled><conditionalContent condition="$b">$r</conditionalContent></mathInput> value: $m</p>"#,
        "6 value: 6",
        "＿ value: ＿",
    );
    shows_while_b(
        r#"<number name="r">6</number><booleanInput name="b"/>
        <p name="p"><mathInput name="m" disabled><conditionalContent><case condition="$b">$r</case><else/></conditionalContent></mathInput> value: $m</p>"#,
        "6 value: 6",
        "＿ value: ＿",
    );
}

#[test]
fn a_text_input_holding_a_false_conditional_is_empty() {
    shows_while_b(
        r#"<text name="w">hey</text><booleanInput name="b"/>
        <p name="p"><textInput name="t" disabled><conditionalContent condition="$b">$w</conditionalContent></textInput> value: $t</p>"#,
        "hey value: hey",
        " value: ",
    );
}

/// What an input of `tag`, enabled and holding a conditional of `$b`, and
/// `$v` are after `entry` is typed into it, then what the input shows once
/// `$b` is changed.
fn entered(tag: &str, conditional: &str, b: bool, entry: &str) -> [String; 3] {
    let (value, start) = match tag {
        "booleanInput" => ("boolean", "true"),
        "textInput" => ("text", "hey"),
        _ => ("number", "6"),
    };
    let mut doc = load(&format!(
        r#"<{value} name="v">{start}</{value}><booleanInput name="b" prefill="{b}"/>
        <{tag} name="i">{conditional}</{tag}>"#
    ))
    .unwrap();
    let i = doc.resolve_path("i").unwrap();
    match tag {
        "booleanInput" => {
            request_prop(&mut doc, "i.value", f64::from(u8::from(entry == "true")));
        }
        "textInput" => {
            let h = doc.intern(entry);
            doc.act(i, "updateImmediateValue", &[h]);
            doc.act(i, "updateValue", &[]);
        }
        _ => {
            let h = doc.parse_math(entry).unwrap();
            doc.act(i, "updateImmediateValue", &[h]);
            doc.act(i, "updateValue", &[]);
        }
    }
    let shown =
        |doc: &cells_core::Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    let (input, value) = (shown(&doc, "i"), shown(&doc, "v"));
    request_prop(&mut doc, "b.value", f64::from(u8::from(!b)));
    [input, value, shown(&doc, "i")]
}

/// An entry reaches what the case shown refers to (INTERACTION-1.1).
#[test]
fn an_entry_reaches_the_case_shown() {
    let one = r#"<conditionalContent condition="$b">$v</conditionalContent>"#;
    let with_else =
        r#"<conditionalContent><case condition="$b">$v</case><else>$v</else></conditionalContent>"#;
    for (tag, entry, start, none) in [
        ("booleanInput", "false", "true", "false"),
        ("textInput", "yo", "hey", ""),
        ("mathInput", "7", "6", "＿"),
    ] {
        let entry_kept = |after: &str| [entry, entry, after].map(String::from);
        assert_eq!(entered(tag, one, true, entry), entry_kept(none), "{tag}");
        assert_eq!(entered(tag, with_else, true, entry), entry_kept(entry));
        assert_eq!(entered(tag, with_else, false, entry), entry_kept(entry));
        // Nothing is shown, so there is nothing to write: it snaps back.
        let kept = [none, start, start].map(String::from);
        assert_eq!(entered(tag, one, false, "true"), kept, "{tag}");
    }
}

/// So does a check of an input bound to a `<boolean>` that holds one, and
/// a value written in the case shown can be changed.
#[test]
fn an_entry_reaches_a_boolean_bound_or_written() {
    let mut doc = load(
        r#"<boolean name="b">true</boolean><boolean name="v">true</boolean>
        <boolean name="q"><conditionalContent condition="$b">$v</conditionalContent></boolean>
        <booleanInput name="i" bindValueTo="$q"/>
        <booleanInput name="j"><conditionalContent condition="$b">true</conditionalContent></booleanInput>"#,
    )
    .unwrap();
    request_prop(&mut doc, "i.value", 0.0);
    request_prop(&mut doc, "j.value", 0.0);
    for name in ["v", "q", "i", "j"] {
        assert_eq!(doc.value(name, "value"), Some(0.0), "{name}");
    }
    let mut doc = load(
        r#"<boolean name="b">true</boolean><text name="v">hey</text>
        <text name="q"><conditionalContent condition="$b">$v</conditionalContent></text>
        <textInput name="i" bindValueTo="$q"/>"#,
    )
    .unwrap();
    let i = doc.resolve_path("i").unwrap();
    let entry = doc.intern("yo");
    doc.act(i, "updateImmediateValue", &[entry]);
    doc.act(i, "updateValue", &[]);
    for name in ["v", "q", "i"] {
        assert_eq!(doc.rendered_text(doc.resolve_path(name).unwrap()), "yo");
    }
}
