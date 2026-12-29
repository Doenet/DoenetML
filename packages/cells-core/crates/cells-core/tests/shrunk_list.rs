//! A list longer, as its document loads, than what reads it can take: an
//! error, and none once a reader makes the list short enough. The document
//! is then the one that loads with the list that short, with what the
//! reader did in it (#3847).

mod common;

use std::collections::HashMap;

use cells_core::Document;
use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};
use common::type_into;

const REPEAT: &str = r#"<setup><repeatForSequence name="r" length="$n" valueName="v"><number>$v</number></repeatForSequence></setup>"#;

const READERS: [&str; 6] = [
    "<text>$r</text>",
    r#"<tally>$r</tally>"#,
    r#"<indexOf target="3 2">$r</indexOf>"#,
    r#"<text name="t">$r</text>|$t|$t.list"#,
    r#"<repeatForSequence length="2" valueName="w"><text>$w: $r</text> </repeatForSequence>"#,
    r#"<text>$r</text> <tally>$r</tally>"#,
];

fn source(n: &str, body: &str) -> String {
    format!(
        r#"<mathInput name="n" prefill="{n}"/><textInput name="ti" prefill="was"/>{REPEAT}<p name="q">{body}</p><p name="echo">$ti</p>"#
    )
}

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

fn messages(doc: &Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .map(|d| d.message.clone())
        .collect()
}

/// Whether something is wrong with it, but for what its inputs lack.
fn refused(doc: &Document) -> bool {
    // Not the info at a count a reader enters (DIAGNOSTICS-2.9).
    (messages(doc).iter()).any(|m| {
        !m.starts_with("For accessibility") && !m.contains("is read from what a reader enters")
    })
}

#[test]
fn a_list_made_short_enough_is_read() {
    for body in READERS {
        for load in [load, load_unpruned] {
            let mut doc = load(&source("70", body)).unwrap();
            assert!(refused(&doc), "{body}: 70 refused");
            let id = doc.typed_text("typed");
            common::set(&mut doc, "ti", "value", id);
            let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
            view.tree(&doc);
            for n in ["5", "2", "40", "3"] {
                let tick = type_into(&mut doc, "n", n);
                assert_eq!(tick.dropped, vec![], "{body} at {n}");
                view.after_tick(&doc, &tick);
                let fresh = load(&source(n, body)).unwrap();
                assert_eq!(shown(&doc), shown(&fresh), "{body} at {n}");
                assert_eq!(messages(&doc), messages(&fresh), "{body} at {n}");
                assert_eq!(common::text(&doc, "echo"), "typed", "{body} at {n}");
            }
        }
    }
}

/// Still too long, it is still an error, and the change is taken.
#[test]
fn a_list_still_too_long_is_an_error_still() {
    let mut doc = load(&source("90", READERS[0])).unwrap();
    let was = (shown(&doc), messages(&doc));
    let tick = type_into(&mut doc, "n", "70");
    assert_eq!(tick.dropped, vec![]);
    assert_eq!((shown(&doc), messages(&doc)), was);
    type_into(&mut doc, "n", "4");
    assert_eq!(shown(&doc), "1, 2, 3, 4");
}

/// Saved with the list short, it is read when the state is restored.
#[test]
fn a_restored_state_with_a_short_list_is_read() {
    let mut doc = load(&source("70", READERS[0])).unwrap();
    type_into(&mut doc, "n", "4");
    let state = doc.save_state();
    let mut again = load(&source("70", READERS[0])).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(shown(&again), "1, 2, 3, 4");
    assert!(!refused(&again));
}
