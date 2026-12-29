//! The host's `readOnly` flag (`Document::set_read_only`): a read-only
//! document refuses every request and action and changes nothing, as the
//! current core refuses every update; made writable again, it takes them.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};
use common::{req, set};

#[test]
fn a_read_only_document_refuses_requests() {
    let mut doc = load(r#"<booleanInput name="bi"/><boolean name="b">$bi</boolean>"#).unwrap();
    doc.set_read_only(true);
    assert!(doc.read_only());
    let t = set(&mut doc, "bi", "value", 1.0);
    assert!(t.changed.is_empty());
    assert_eq!(t.dropped.len(), 1);
    assert_eq!(doc.rendered_text(doc.resolve_path("b").unwrap()), "false");

    doc.set_read_only(false);
    let t = set(&mut doc, "bi", "value", 1.0);
    assert!(t.dropped.is_empty());
    assert_eq!(doc.rendered_text(doc.resolve_path("b").unwrap()), "true");
}

#[test]
fn a_read_only_document_refuses_a_submission_and_a_drag() {
    let mut doc = load(
        r#"<graph><point name="p">(1,2)</point></graph>
        <booleanInput name="bi"/>
        <answer name="a"><award><when>$bi</when></award></answer>"#,
    )
    .unwrap();
    set(&mut doc, "bi", "value", 1.0);
    doc.set_read_only(true);
    let a = doc.resolve_path("a").unwrap();
    let credit = doc.cell("a", "creditAchieved").unwrap();
    let t = doc.submit(a);
    assert!(t.changed.is_empty());
    assert_eq!(doc.cells[credit.index()], 0.0);

    let x = doc.cell("p", "x").unwrap();
    let before = doc.cells[x.index()];
    let t = set(&mut doc, "p", "x", 5.0);
    assert!(t.changed.is_empty());
    assert_eq!(doc.cells[x.index()], before);
}

/// A disabled section or hint is still the reader's to open and close, in a
/// load that computes its `disabled` and in the viewer's alike; an input in
/// it takes nothing (INHERITANCE-1.4).
#[test]
fn a_disabled_section_still_opens() {
    for load in [load, load_unpruned] {
        let mut doc = load(
            r#"<section name="s" disabled collapsible><title>S</title><booleanInput name="bi"/></section>
            <hint name="h" disabled><p>Content</p></hint>"#,
        )
        .unwrap();
        for (name, prop) in [("s", "openState"), ("h", "open")] {
            let c = doc.resolve_path(name).unwrap();
            assert!(!doc.comp_disabled(c), "{name}");
            let to = 1.0 - doc.value(name, prop).unwrap();
            let r = req(&doc, name, prop, to);
            let t = doc.request_from(c, &[r]);
            assert!(t.dropped.is_empty(), "{name}");
            assert_eq!(doc.value(name, prop), Some(to), "{name}");
        }
        let bi = doc.resolve_path("bi").unwrap();
        assert!(doc.comp_disabled(bi));
    }
}

/// An `<updateValue>` pressed in a read-only document changes nothing, and
/// does not blame its target for it (`doenet-w0223`).
#[test]
fn a_read_only_document_refuses_an_action_without_a_warning() {
    let mut doc = load(
        r#"<number name="n">1</number>
        <updateValue name="u" target="$n" newValue="$n+1"/>"#,
    )
    .unwrap();
    doc.set_read_only(true);
    let u = doc.resolve_path("u").unwrap();
    let t = doc.act(u, "updateValue", &[]);
    assert_eq!(t.dropped.len(), 1);
    assert!(t.warnings.is_empty(), "{:?}", t.warnings);
    assert_eq!(doc.value("n", "value"), Some(1.0));
}

/// A reader may still turn a read-only document's pages and open its
/// divisions, which changes no work (CORE-REQUESTS row 78, the current
/// core's `overrideReadOnly`), from the paginator or its controls, even
/// with the document drawn disabled.
#[test]
fn a_read_only_document_still_turns_pages_and_opens_divisions() {
    // Unpruned, so the document's `disabled` reaches what it holds, as
    // the core API draws a read-only document.
    let mut doc = load_unpruned(
        r#"<document disabled><paginator name="pgn"><p>one</p><p>two</p><p>three</p></paginator>
        <paginatorControls name="pc" paginator="$pgn"/>
        <section name="s" collapsible><title>S</title><p>in</p></section>
        <hint name="h"><title>Hello</title><p>Content</p></hint>
        <number name="n">1</number><updateValue target="$n" newValue="$n+1" triggerWhen="$h.open"/>
        <solution name="sol"><p>Sol</p></solution>
        <hint name="h2"><p>Two</p></hint><hint name="h3"><p>Three</p></hint>
        <callAction target="$h2" actionName="revealHint" triggerWhen="$h.open"/>
        <triggerSet triggerWhen="$h.open"><callAction target="$h3" actionName="revealHint"/></triggerSet>
        <booleanInput name="bi"/></document>"#,
    )
    .unwrap();
    let h = doc.resolve_path("h").unwrap();
    assert_eq!(doc.value("h", "disabled"), Some(1.0));
    // A disabled container is still the reader's to open (INHERITANCE-1.4).
    assert!(!doc.comp_disabled(h));
    doc.set_read_only(true);
    let pgn = doc.resolve_path("pgn").unwrap();
    let pc = doc.resolve_path("pc").unwrap();
    let t = doc.act(pgn, "setPage", &[2.0]);
    assert!(t.dropped.is_empty(), "{t:?}");
    assert_eq!(doc.value("pgn", "currentPage"), Some(2.0));
    doc.act(pc, "setPage", &[3.0]);
    assert_eq!(doc.value("pgn", "currentPage"), Some(3.0));
    assert_eq!(doc.value("s", "openState"), Some(1.0));
    let t = set(&mut doc, "s", "openState", 0.0);
    assert!(t.dropped.is_empty(), "{t:?}");
    assert_eq!(doc.value("s", "openState"), Some(0.0));
    let t = set(&mut doc, "h", "open", 1.0);
    assert!(t.dropped.is_empty(), "{t:?}");
    assert_eq!(doc.value("h", "open"), Some(1.0));
    // From the hint itself, which the document's disabled reaches.
    let r = req(&doc, "h", "open", 0.0);
    let t = doc.request_from(h, &[r]);
    assert!(t.dropped.is_empty(), "{t:?}");
    assert_eq!(doc.value("h", "open"), Some(0.0));
    // An action that only opens a hint acts, alone or in a set.
    assert_eq!(doc.value("h2", "open"), Some(1.0));
    assert_eq!(doc.value("h3", "open"), Some(1.0));
    let t = set(&mut doc, "sol", "open", 1.0);
    assert!(t.dropped.is_empty(), "{t:?}");
    assert_eq!(doc.value("sol", "open"), Some(1.0));
    // What opening it triggers is work, and is not done.
    assert_eq!(doc.value("n", "value"), Some(1.0));
    // Work is still refused.
    let t = set(&mut doc, "bi", "value", 1.0);
    assert_eq!(t.dropped.len(), 1);
}
