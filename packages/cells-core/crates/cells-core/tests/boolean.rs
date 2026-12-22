//! `<boolean>` and `<booleanInput>` in the core's machinery: which values
//! are state, a lone reference as an alias of the referent's cell, the
//! words a boolean shows, and child elements refused by name. What a
//! boolean and a boolean input hold is in their specs,
//! `src/components/values/boolean.spec.rs` and
//! `src/components/inputs/boolean_input.spec.rs`.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::set;

/// What a student can write is state: a prefilled input, a literal an
/// input is bound to; a condition is not.
#[test]
fn a_written_value_is_state_and_a_condition_is_not() {
    let doc = load(
        r#"<booleanInput name="on" prefill="true"/>
        <boolean name="f">false</boolean><booleanInput name="fi" bindValueTo="$f"/>
        <numberInput name="n" value="2"/><boolean name="gt">$n > 3</boolean>"#,
    )
    .unwrap();
    assert!(doc.is_essential(doc.cell("on", "value").unwrap()));
    assert!(doc.is_essential(doc.cell("f", "value").unwrap()));
    assert!(!doc.is_essential(doc.cell("gt", "value").unwrap()));
}

/// An input's `valueChanged` (ADR 0094) is state of its own.
#[test]
fn value_changed_is_state() {
    let doc = load(r#"<booleanInput name="a"/><booleanInput name="b" bindValueTo="$a"/>"#).unwrap();
    assert!(doc.is_essential(doc.cell("a", "valueChanged").unwrap()));
}

/// An empty boolean is false; an input bound to it makes it state, and it
/// shows its word.
#[test]
fn an_empty_boolean_an_input_writes_is_state_and_shows_its_word() {
    let mut doc = load(r#"<boolean name="b"/><booleanInput name="bi" bindValueTo="$b"/>"#).unwrap();
    assert!(doc.is_essential(doc.cell("b", "value").unwrap()));
    assert_eq!(doc.rendered_text(doc.resolve_path("b").unwrap()), "false");
    let t = set(&mut doc, "bi", "value", 1.0);
    assert!(t.dropped.is_empty());
    assert_eq!(doc.rendered_text(doc.resolve_path("b").unwrap()), "true");
}

#[test]
fn a_lone_reference_aliases_the_referent() {
    let doc = load(
        r#"<booleanInput name="bi"/>
        <boolean name="b1">$bi</boolean>
        <boolean name="b2" extend="$bi"/>
        <boolean name="b3" extend="$b2"/>
        <boolean name="lit">true</boolean>
        <booleanInput name="bound" bindValueTo="$lit"/>"#,
    )
    .unwrap();
    let bi = doc.cell("bi", "value").unwrap();
    assert_eq!(doc.cell("b1", "value"), Some(bi));
    assert_eq!(doc.cell("b2", "value"), Some(bi));
    assert_eq!(doc.cell("b3", "value"), Some(bi));
    assert_eq!(doc.cell("bound", "value"), doc.cell("lit", "value"));
    assert_eq!(reference::check(&doc), None);
}

/// A list written in a condition is refused (no element-wise operation
/// on lists), naming it; any other element is its value (ADR 0113).
#[test]
fn a_list_child_is_unsupported_by_name() {
    let unsupported = |src: &str| {
        let (code, msg) = load_error(src);
        assert_eq!(code, "cells-unsupported", "{msg}");
        msg
    };
    let msg = unsupported(r#"<boolean><list>1 2</list> = <list>1 2</list></boolean>"#);
    assert!(msg.contains("<list>"), "{msg}");
    // A text written there is its value (ADR 0113).
    let doc =
        cells_core::testing::test_utils::load(r#"<boolean name="b"><text>a</text> = a</boolean>"#)
            .unwrap();
    assert_eq!(doc.value("b", "value"), Some(1.0));
}

/// A comparison reads what its operands name even where nothing else
/// does: a math or a list in a `<setup>` is kept live for it, and lists
/// compare in the engine, entry by entry (#3668).
#[test]
fn a_comparison_keeps_what_it_reads_in_a_setup_live() {
    for (src, want) in [
        (
            r#"<setup><math name="x">y</math></setup><boolean name="b">$x + 1 = y+1</boolean>"#,
            1.0,
        ),
        (
            r#"<setup><list name="o">1,2,3</list></setup><boolean name="b">($o) = (1,2,3)</boolean>"#,
            1.0,
        ),
        (
            r#"<setup><list name="o">1,2,3</list><list name="p">1,2,3</list></setup><boolean name="b">$o = $p</boolean>"#,
            1.0,
        ),
        (
            r#"<list name="o">1,2,3</list><list name="p">1,3,2</list><boolean name="b">$o = $p</boolean>"#,
            0.0,
        ),
    ] {
        let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
        assert!(
            doc.diagnostics().iter().all(|d| d.code != "cells-bad-math"),
            "{src}"
        );
        assert_eq!(
            cells_core::testing::prop_value(&doc, "b.value"),
            want,
            "{src}"
        );
    }
}
