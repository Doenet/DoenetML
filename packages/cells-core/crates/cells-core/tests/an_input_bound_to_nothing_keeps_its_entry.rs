//! An input whose binding holds nothing is bound to nothing: it starts from
//! its prefill and keeps what is entered; one bound to a conditional is so
//! while no case is shown (INTERACTION-1.1, VALUES-1.7, #5970).

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::{set, text, type_into};

fn enter(doc: &mut Document, tag: &str, name: &str, typed: &str) {
    if tag == "mathInput" {
        type_into(doc, name, typed);
        return;
    }
    let input = doc.resolve_path(name).unwrap();
    let typed = doc.typed_text(typed);
    doc.act(input, "updateImmediateValue", &[typed]);
    doc.act(input, "updateValue", &[]);
}

/// Each diagnostic but those of accessibility: its code, and its attribute.
fn told(doc: &Document) -> Vec<(&'static str, Option<String>)> {
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.code, d.attribute.clone()))
        .collect()
}

#[test]
fn what_names_an_empty_group_binds_nothing() {
    for (bound, warns) in [
        (r#"<I name="i" P bindValueTo=""/>"#, true),
        (r#"<I name="i" P bindValueTo="$e"/>"#, true),
        (r#"<I name="i" P>$e</I>"#, false),
        (r#"<I name="i" P><label>L</label>$e</I>"#, false),
    ] {
        for (tag, prefill, shown, typed) in [
            ("mathInput", "7", "7", "4"),
            ("mathInput", "$k", "9", "4"),
            ("textInput", "a", "a", "x"),
            ("textInput", "$k", "9", "x"),
        ] {
            let input = bound
                .replace('I', tag)
                .replace(" P", &format!(r#" prefill="{prefill}""#));
            let source = format!(
                r#"<setup><group name="e"/><math name="k">9</math></setup>{input}<p name="p">$i</p>"#
            );
            let mut doc = load(&source).unwrap();
            assert_eq!(text(&doc, "p"), shown, "{source}");
            assert_eq!(
                told(&doc).len(),
                usize::from(warns),
                "{source} {:?}",
                told(&doc)
            );
            enter(&mut doc, tag, "i", typed);
            assert_eq!(text(&doc, "p"), typed, "{source}");
        }
    }
}

#[test]
fn one_bound_to_a_conditional_has_its_own_entry_while_no_case_is_shown() {
    for (of, infos) in [(r#">$cc</"#, 0), (r#" bindValueTo="$cc"></"#, 1)] {
        for (value, typed) in [
            (r#"<number name="n">1</number>"#, "8"),
            (r#"<math name="n">1</math>"#, "8"),
            (r#"<math name="n">1</math>"#, "y"),
            (r#"<text name="n">1</text>"#, "8"),
        ] {
            for (tag, prefill, own, entered) in [
                ("mathInput", "7", "7", "5"),
                ("mathInput", "$k", "9", "5"),
                ("textInput", "a", "a", "b"),
                ("textInput", "$k", "9", "b"),
            ] {
                let source = format!(
                    r#"<booleanInput name="c"/><setup><math name="k">9</math>{value}<conditionalContent name="cc" condition="$c">$n</conditionalContent></setup><{tag} name="i" prefill="{prefill}"{of}{tag}><p name="p">$i|$n</p>"#
                );
                let mut doc = load(&source).unwrap();
                let told = told(&doc);
                assert_eq!(told.len(), infos, "{source} {told:?}");
                assert!(told.iter().all(|t| t.0 == "doenet-i0055"), "{told:?}");
                let show = |doc: &mut Document, v: f64| set(doc, "c", "value", v);
                assert_eq!(text(&doc, "p"), format!("{own}|1"), "{source}");
                show(&mut doc, 1.0);
                assert_eq!(text(&doc, "p"), "1|1", "{source}");
                show(&mut doc, 0.0);
                enter(&mut doc, tag, "i", entered);
                assert_eq!(text(&doc, "p"), format!("{entered}|1"), "{source}");
                show(&mut doc, 1.0);
                assert_eq!(text(&doc, "p"), "1|1", "{source}");
                enter(&mut doc, tag, "i", typed);
                assert_eq!(text(&doc, "p"), format!("{typed}|{typed}"), "{source}");
                show(&mut doc, 0.0);
                assert_eq!(text(&doc, "p"), format!("{entered}|{typed}"), "{source}");
            }
        }
    }
}

#[test]
fn a_boolean_input_too() {
    let source = r#"<setup><group name="e"/><boolean name="n"/><conditionalContent name="cc" condition="$c">$n</conditionalContent></setup><booleanInput name="c"/>
        <booleanInput name="a" prefill="true">$e</booleanInput><booleanInput name="b" prefill="true" bindValueTo="$e"/><booleanInput name="d" prefill="true">$cc</booleanInput>
        <booleanInput name="f" prefill="$k" bindValueTo="$cc"/><booleanInput name="k" prefill="true"/><p name="p">$a $b $d $f|$n</p>"#;
    let mut doc = load(source).unwrap();
    assert_eq!(text(&doc, "p"), "true true true true|false");
    assert_eq!(told(&doc).len(), 2, "{:?}", told(&doc));
    for name in ["a", "b", "d", "f"] {
        set(&mut doc, name, "value", 0.0);
    }
    assert_eq!(text(&doc, "p"), "false false false false|false");
    set(&mut doc, "d", "value", 1.0);
    set(&mut doc, "c", "value", 1.0);
    assert_eq!(text(&doc, "p"), "false false false false|false");
    set(&mut doc, "f", "value", 1.0);
    assert_eq!(text(&doc, "p"), "false false true true|true");
    set(&mut doc, "c", "value", 0.0);
    assert_eq!(text(&doc, "p"), "false false true false|true");
}
