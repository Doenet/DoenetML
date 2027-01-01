//! Where a reader drags an entry of a list made from text (#4378): the
//! list keeps it, entry by entry, through a reload, and `$l[k].anchor`
//! reads it (LISTS-2.8, LISTS-1.4).

mod common;

use cells_core::testing::test_utils::load;
use cells_core::{Document, PointRequest};

fn drag(doc: &mut Document, row: &str, x: f64, y: f64) {
    let cells = [
        doc.cell(row, "anchorX").unwrap(),
        doc.cell(row, "anchorY").unwrap(),
    ];
    let outcome = doc.request_points(&[PointRequest {
        cells,
        values: [x, y],
    }]);
    assert!(outcome.dropped.is_empty(), "{row}: {:?}", outcome.dropped);
}

#[test]
fn a_dragged_entry_keeps_its_anchor_through_a_reload() {
    for (ty, text) in [
        ("number", "3 <number>4</number>"),
        ("math", "x <math>y</math>"),
        ("text", "a <text>b</text>"),
    ] {
        let source = format!(
            r#"<graph><list name="l" type="{ty}">{text}</list></graph><graph><{ty} name="e" extend="$l[1]"/></graph>
<p name="p">$l[1].anchor $l[1].draggable $l[1].fixed|$l[2].anchor $l[2].draggable $l[2].fixed</p>"#
        );
        let mut doc = load(&source).unwrap();
        let at = |doc: &Document| common::text(doc, "p");
        assert_eq!(at(&doc), "(0, 0) true false|(0, 0) true false", "{ty}");
        drag(&mut doc, "l[1]", 2.0, 3.0);
        assert_eq!(at(&doc), "(2, 3) true false|(0, 0) true false", "{ty}");
        drag(&mut doc, "l[2]", 1.0, -1.0);
        assert_eq!(at(&doc), "(2, 3) true false|(1, -1) true false", "{ty}");
        let state = doc.save_state();
        let mut reloaded = load(&source).unwrap();
        reloaded.restore_state(&state).unwrap();
        assert_eq!(at(&reloaded), at(&doc), "{ty}");
        // An extend of the entry is drawn where the entry is.
        drag(&mut doc, "e", 5.0, 6.0);
        assert_eq!(at(&doc), "(5, 6) true false|(1, -1) true false", "{ty}");
    }
}

#[test]
fn an_entrys_place_reads_where_no_graph_draws_it() {
    for (of, read) in [
        ("$l[2].draggable", "true"),
        ("$l[2].anchorX", "0"),
        ("$l[2].anchor", "(0, 0)"),
    ] {
        for list in [
            r#"<list name="l">x y</list>"#,
            r#"<list name="l" type="text">x y</list>"#,
            r#"<sort name="l">3 1</sort>"#,
        ] {
            let doc = load(&format!(r#"{list}<p name="p">{of}</p>"#)).unwrap();
            assert_eq!(common::text(&doc, "p"), read, "{of} of {list}");
            assert!(doc.diagnostics().is_empty(), "{of} of {list}");
        }
    }
}

#[test]
fn a_name_an_entry_lacks_is_told_of_as_one() {
    let doc = load(r#"<list name="l">x y</list><p name="p">$l[2].bogus</p>"#).unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-e0106"]);
}

#[test]
fn an_extend_of_a_list_has_its_entries_places() {
    let mut doc = load(
        r#"<graph><list name="l" type="math"><math anchor="(5,0)" draggable="false">x</math> y</list></graph><list name="k" extend="$l"/><list name="j" extend="$k"/><p name="p">$j[1].anchor $j[1].draggable $j[1].fixed|$j[2].anchor $j[2].draggable $j[2].fixed</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "(5, 0) false false|(0, 0) true false"
    );
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a"))
    );
    drag(&mut doc, "l[2]", 1.0, 2.0);
    assert_eq!(
        common::text(&doc, "p"),
        "(5, 0) false false|(1, 2) true false"
    );
}
