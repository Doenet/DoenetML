//! Where a refused rebuild's error box goes (#3042): the core places it in
//! the build the document kept, after the input whose change was refused,
//! by the rules an error's box follows (DIAGNOSTICS-1.2). The input is the
//! instance that was changed, so in a repeat the error box follows that
//! iteration's input, not the first one written from the same source.

mod common;
use common::set;

use cells_core::testing::test_utils::load;
use cells_core::{BoxPlace, Document, RebuildBox};

/// Nested repeats whose length `$n` reads: past the size budget at 3000.
fn grows(n: &str) -> String {
    format!(
        r#"<repeatForSequence length="{n}" maxNumber="1e9"><repeatForSequence length="{n}" maxNumber="1e9"><number>1</number></repeatForSequence></repeatForSequence>"#
    )
}

fn at(doc: &Document, path: &str, place: BoxPlace) -> Option<RebuildBox> {
    Some(RebuildBox {
        at: doc.resolve_path(path).unwrap_or_else(|| panic!("{path}")),
        place,
    })
}

#[test]
fn at_the_top_level_it_follows_the_input() {
    let src = format!(
        r#"<numberInput name="n" value="2"><label>n</label></numberInput>{}"#,
        grows("$n")
    );
    let mut doc = load(&src).unwrap();
    let tick = set(&mut doc, "n", "value", 3000.0);
    assert!(tick.rebuild_failure.is_some());
    assert_eq!(tick.rebuild_failure_box, at(&doc, "n", BoxPlace::After));
    // A tick that rebuilds has none.
    let tick = set(&mut doc, "n", "value", 3.0);
    assert!(tick.rebuilt);
    assert_eq!(tick.rebuild_failure_box, None);
}

#[test]
fn in_a_repeat_it_follows_the_iteration_whose_input_changed() {
    let src = format!(
        r#"<repeatForSequence name="r" length="3"><numberInput name="k" value="1"><label>k</label></numberInput>{}</repeatForSequence>"#,
        grows("$k")
    );
    let mut doc = load(&src).unwrap();
    let tick = set(&mut doc, "r[2].k", "value", 3000.0);
    assert!(tick.rebuild_failure.is_some());
    assert_eq!(
        tick.rebuild_failure_box,
        at(&doc, "r[2].k", BoxPlace::After)
    );
    assert_ne!(
        tick.rebuild_failure_box,
        at(&doc, "r[1].k", BoxPlace::After)
    );
}

#[test]
fn nested_in_prose_it_follows_the_input_inside_its_paragraph() {
    let src = format!(
        r#"<section name="s"><p name="p">Size: <numberInput name="n" value="2"><label>n</label></numberInput> rows</p>{}</section>"#,
        grows("$n")
    );
    let mut doc = load(&src).unwrap();
    let tick = set(&mut doc, "n", "value", 3000.0);
    assert_eq!(tick.rebuild_failure_box, at(&doc, "n", BoxPlace::After));
}

#[test]
fn in_a_graph_it_follows_the_graph() {
    let src = format!(
        r#"<graph name="g"><point name="P">(2, 0)</point></graph>{}"#,
        grows("$P.x")
    );
    let mut doc = load(&src).unwrap();
    let tick = set(&mut doc, "P", "x", 3000.0);
    assert!(tick.rebuild_failure.is_some(), "{:?}", tick.rebuild_error);
    assert_eq!(tick.rebuild_failure_box, at(&doc, "g", BoxPlace::After));
}

// An input in content not shown, which a follow-up can still change, is
// marked at the place of the outermost content not shown.
#[test]
fn an_input_not_shown_marks_the_place_of_what_hides_it() {
    let src = format!(
        r#"<p name="p" hide><numberInput name="n" value="2"><label>n</label></numberInput></p>{}"#,
        grows("$n")
    );
    let mut doc = load(&src).unwrap();
    let tick = set(&mut doc, "n", "value", 3000.0);
    assert_eq!(tick.rebuild_failure_box, at(&doc, "p", BoxPlace::Before));
}
