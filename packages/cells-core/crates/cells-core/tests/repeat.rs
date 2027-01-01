//! `<repeatForSequence>`, `<collect>`, indexed references and rebuilds.

mod common;

use cells_core::CellIdx;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error, load_via_binary};
use cells_core::{Child, Document, Request};
use common::{set, text, type_into};

fn req(cell: CellIdx, value: f64) -> Request {
    Request { cell, value }
}

/// Cell of `$path.prop` where `path` alternates names and 1-based positions,
/// e.g. `["r", "3", "p"]` for `r[3].p`.
fn cell(doc: &Document, path: &[&str], prop: &str) -> CellIdx {
    let mut text = String::new();
    for (i, part) in path.iter().enumerate() {
        if part.parse::<usize>().is_ok() {
            text.push_str(&format!("[{part}]"));
        } else {
            if i > 0 {
                text.push('.');
            }
            text.push_str(part);
        }
    }
    let c = doc
        .resolve_path(&text)
        .unwrap_or_else(|| panic!("no component at {path:?}"));
    doc.prop_cells(c, prop).unwrap()[0]
}

fn val(doc: &Document, path: &[&str], prop: &str) -> f64 {
    doc.cells[cell(doc, path, prop).index()]
}

const POINTS: &str = r#"
<numberInput name="n" value="3"/>
<graph name="g">
  <repeatForSequence name="r" length="$n" valueName="v" indexName="i">
    <point name="p" x="$v" y="1"/>
  </repeatForSequence>
</graph>"#;

#[test]
fn repeat_expands_to_its_count_and_names_are_scoped() {
    let doc = load(POINTS).unwrap();
    assert_eq!(reference::check(&doc), None);
    let r = doc.resolve_path("r").unwrap();
    let kids: Vec<_> = doc.children(r).collect();
    assert_eq!(kids.len(), 3);
    assert_eq!(val(&doc, &["r", "1", "p"], "x"), 1.0);
    assert_eq!(val(&doc, &["r", "3", "p"], "x"), 3.0);
    assert_eq!(val(&doc, &["r", "2", "p"], "y"), 1.0);
    // Dragging a coordinate bound to the sequence value, which reads only
    // constants, is dropped,
    // as it is in the current core.
    let mut doc = doc;
    let tick = doc.request(&[req(cell(&doc, &["r", "2", "p"], "x"), 5.0)]);
    assert_eq!(tick.dropped.len(), 1);
    // The same document from the binary wire format.
    let bin = load_via_binary(POINTS).unwrap();
    assert_eq!(bin.cells.len(), doc.cells.len());
}

#[test]
fn changing_the_count_rebuilds_within_the_tick_and_keeps_moved_points() {
    let mut doc = load(POINTS).unwrap();
    // Move iteration 2's point, then shrink past it, then grow back.
    let p2y = cell(&doc, &["r", "2", "p"], "y");
    let tick = doc.request(&[req(p2y, 7.5)]);
    assert!(!tick.rebuilt);
    assert_eq!(val(&doc, &["r", "2", "p"], "y"), 7.5);

    let n = doc.cell("n", "value").unwrap();
    let tick = doc.request(&[req(n, 1.0)]);
    assert!(tick.rebuilt, "a structural change rebuilds");
    assert!(tick.changed.is_empty());
    assert_eq!(doc.children(doc.resolve_path("r").unwrap()).count(), 1);
    assert_eq!(
        doc.value("n", "value"),
        Some(1.0),
        "the input's value survived the rebuild"
    );

    let n = doc.cell("n", "value").unwrap();
    let tick = doc.request(&[req(n, 5.0)]);
    assert!(tick.rebuilt);
    assert_eq!(doc.children(doc.resolve_path("r").unwrap()).count(), 5);
    assert_eq!(
        val(&doc, &["r", "2", "p"], "y"),
        7.5,
        "iteration 2 came back where it was left"
    );
    assert_eq!(
        val(&doc, &["r", "5", "p"], "y"),
        1.0,
        "new iterations start from the template"
    );
    assert_eq!(val(&doc, &["r", "5", "p"], "x"), 5.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn indexed_references_from_outside_and_a_missing_referent() {
    let mut doc = load(&format!("{POINTS}<number name=\"third\">$r[3].p.x</number><number name=\"tenth\">$r[10].p.y</number><point name=\"q\" coords=\"$r[2].p\"/>")).unwrap();
    assert_eq!(doc.value("third", "value"), Some(3.0));
    assert!(
        doc.value("tenth", "value").unwrap().is_nan(),
        "no referent is NaN"
    );
    assert_eq!(doc.value("q", "x"), Some(2.0));
    // A request on the missing cell is dropped, not stored.
    let tick = doc.request(&[req(doc.cell("tenth", "value").unwrap(), 4.0)]);
    assert_eq!(tick.dropped.len(), 1);
    // Growing past 10 gives the reference a referent after the rebuild.
    let n = doc.cell("n", "value").unwrap();
    doc.request(&[req(n, 12.0)]);
    assert_eq!(doc.value("tenth", "value"), Some(1.0));
    // And dragging the tenth point through the reference works.
    doc.request(&[req(doc.cell("tenth", "value").unwrap(), 4.5)]);
    assert_eq!(val(&doc, &["r", "10", "p"], "y"), 4.5);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_forward_lag_is_a_cycle_and_a_dynamic_index_is_rejected() {
    let err = load(r#"<repeatForSequence name="r" length="2" indexName="i"><number name="x">-$r[$i+1].x</number><number name="y">-$r[$i-1].x</number></repeatForSequence>"#).err();
    assert!(
        err.is_none(),
        "a lag that only goes one way is fine: {err:?}"
    );
    cells_core::testing::test_utils::load_cycle(
        r#"<repeatForSequence name="r" length="2" indexName="i"><number name="x">-$r[$i+1].y</number><number name="y">-$r[$i-1].x</number></repeatForSequence>"#,
    );
    // A sign with nothing after it is no index the core plans (a sum
    // and a difference are, row 8 of the viewer's core requests).
    let (code, m) = load_error(
        r#"<numberInput name="k" value="1"/><point name="p" x="3" y="4"/><number>$p[$k-]</number>"#,
    );
    assert_eq!(code, "cells-dynamic-index", "{m}");
}

#[test]
fn single_component_iteration_can_be_referenced_bare() {
    let doc = load(r#"<repeatForSequence name="r" length="3" valueName="v"><point x="$v" y="0"/></repeatForSequence><graph>$r[2]</graph><point name="q" coords="$r[3]"/>"#).unwrap();
    assert_eq!(doc.value("q", "x"), Some(3.0));
    let g = doc
        .children(doc.root)
        .filter_map(|c| {
            if let Child::Component(c) = c {
                Some(c)
            } else {
                None
            }
        })
        .nth(1)
        .unwrap();
    let copy = doc.children(g).next().unwrap();
    let Child::Component(copy) = copy else {
        panic!()
    };
    assert_eq!(
        doc.prop_cells(copy, "x").unwrap()[0],
        cell(&doc, &["r", "2"], "x")
    );
}

#[test]
fn nested_repeats_scope_names_per_iteration_and_survive_rebuilds() {
    let mut doc = load(
        r#"<numberInput name="n" value="2"/>
           <repeatForSequence name="outer" length="$n" indexName="i">
             <repeatForSequence name="inner" length="3" indexName="j">
               <point name="p" x="$i" y="$j"/>
               <point name="q" x="0" y="0"/>
             </repeatForSequence>
           </repeatForSequence>"#,
    )
    .unwrap();
    assert_eq!(val(&doc, &["outer", "2", "inner", "3", "p"], "x"), 2.0);
    assert_eq!(val(&doc, &["outer", "2", "inner", "3", "p"], "y"), 3.0);
    let c = cell(&doc, &["outer", "1", "inner", "2", "q"], "x");
    doc.request(&[req(c, 9.0)]);
    let n = doc.cell("n", "value").unwrap();
    doc.request(&[req(n, 3.0)]);
    assert_eq!(val(&doc, &["outer", "1", "inner", "2", "q"], "x"), 9.0);
    assert_eq!(val(&doc, &["outer", "2", "inner", "2", "q"], "x"), 0.0);
    assert_eq!(val(&doc, &["outer", "3", "inner", "1", "p"], "x"), 3.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn load_settles_in_two_passes_and_reports_it() {
    let (doc, t) = Document::load(
        cells_core::testing::test_utils::dast_json(POINTS).as_bytes(),
        Default::default(),
    )
    .unwrap();
    assert_eq!(t.passes, 2);
    assert!(doc.structure_settled());
    let (_, t) = Document::load(
        cells_core::testing::test_utils::dast_json(r#"<point name="p"/>"#).as_bytes(),
        Default::default(),
    )
    .unwrap();
    assert_eq!(t.passes, 1);
}

#[test]
fn structural_depth_counts_cross_iteration_count_dependencies() {
    // Counts from inputs or from another repeat's count are depth 1 and
    // settle in the second pass. A nested repeat is one deeper, because its
    // count cannot exist until the enclosing iteration does, but that is
    // not a warning: nesting is ordinary authoring.
    let (doc, t) = Document::load(
        cells_core::testing::test_utils::dast_json(
            r#"<numberInput name="n" value="2"/>
           <repeatForSequence name="a" length="$n"><point/></repeatForSequence>
           <repeatForSequence name="b" length="$a.count" indexName="i">
             <repeatForSequence name="c" length="$i"><point/></repeatForSequence>
           </repeatForSequence>"#,
        )
        .as_bytes(),
        Default::default(),
    )
    .unwrap();
    assert_eq!(
        doc.loaded.structural_depth, 2,
        "a is depth 1, b (reading a's count) 2, and c inside b 2"
    );
    assert_eq!(t.passes, 3);
    assert!(doc.warnings().is_empty());

    // A count that reads a cell inside another repeat's iterations is one
    // link deeper and costs one more pass, which is the core's own work,
    // nothing an author can change: no warning (#4875).
    let (doc, t) = Document::load(cells_core::testing::test_utils::dast_json(
        r#"<numberInput name="n" value="3"/>
           <repeatForSequence name="a" length="$n" indexName="i"><number name="k">$i</number></repeatForSequence>
           <repeatForSequence name="b" length="$a[3].k"><point name="q" x="2"/></repeatForSequence>
           <repeatForSequence name="c" length="$b[1].q.x"><point/></repeatForSequence>"#,
    ).as_bytes(), Default::default()).unwrap();
    // b reads inside a, c reads inside b: a chain of two links, so depth 3
    // and one pass per link beyond the two every repeat needs.
    assert_eq!(doc.loaded.structural_depth, 3);
    assert_eq!(t.passes, 4);
    let w = doc.warnings();
    assert!(w.is_empty(), "{w:?}");
    // The depth is the abstract build's, so a load at a
    // count that stamps nothing reports the same (ADR 0014).
    let empty = load(
        r#"<numberInput name="n" value="0"/>
           <repeatForSequence name="a" length="$n" indexName="i"><number name="k">$i</number></repeatForSequence>
           <repeatForSequence name="b" length="$a[3].k"><point name="q" x="2"/></repeatForSequence>
           <repeatForSequence name="c" length="$b[1].q.x"><point/></repeatForSequence>"#,
    )
    .unwrap();
    assert_eq!(empty.loaded.structural_depth, 3);
    assert_eq!(empty.warnings(), w);
}

#[test]
fn sibling_repeats_do_not_share_scopes() {
    let mut doc = load(
        r#"<numberInput name="n" value="2"/>
           <repeatForSequence name="a" length="$n" valueName="v"><point name="p" x="$v" y="1"/></repeatForSequence>
           <repeatForSequence name="b" length="$n" valueName="v"><point name="p" x="$v" y="2"/></repeatForSequence>
           <number name="ay">$a[2].p.y</number><number name="by">$b[2].p.y</number>"#,
    )
    .unwrap();
    assert_eq!(doc.value("ay", "value"), Some(1.0));
    assert_eq!(doc.value("by", "value"), Some(2.0));
    // Values survive a rebuild per repeat, not per position.
    let c = cell(&doc, &["b", "2", "p"], "y");
    doc.request(&[req(c, 7.0)]);
    let n = doc.cell("n", "value").unwrap();
    doc.request(&[req(n, 3.0)]);
    assert_eq!(val(&doc, &["a", "2", "p"], "y"), 1.0);
    assert_eq!(val(&doc, &["b", "2", "p"], "y"), 7.0);
}

// The session keeps the count every repeat last asked for (`Session::
// counts`): a nested repeat in an iteration that disappears and returns
// is stamped with it, so the rebuild that brings it back settles in the
// one pass it makes. A new iteration's nested repeat has no count yet: it
// is stamped empty and the rebuild takes a second pass.
#[test]
fn a_returning_iteration_stamps_its_nested_repeat_in_one_pass() {
    let mut doc = load(
        r#"<numberInput name="n" value="2"/>
           <repeatForSequence name="outer" length="$n">
             <numberInput name="m" value="2"/>
             <repeatForSequence name="inner" length="$m"><point/></repeatForSequence>
           </repeatForSequence>"#,
    )
    .unwrap();
    let inner = |doc: &Document| -> Vec<u32> {
        let mut r: Vec<_> = doc
            .structure
            .repeats
            .iter()
            .filter(|r| r.scope != cells_core::build::ScopeId::DOCUMENT)
            .map(|r| (r.scope, r.iterations))
            .collect();
        r.sort();
        r.into_iter().map(|(_, n)| n).collect()
    };
    assert_eq!(inner(&doc), [2, 2]);
    let m2 = cell(&doc, &["outer", "2", "m"], "value");
    let t = doc.request(&[req(m2, 5.0)]);
    assert_eq!((t.rebuilt, t.rebuild_passes), (true, 1));
    assert_eq!(inner(&doc), [2, 5]);
    let n = doc.cell("n", "value").unwrap();
    let t = doc.request(&[req(n, 1.0)]);
    assert_eq!((t.rebuilt, t.rebuild_passes), (true, 1));
    assert_eq!(inner(&doc), [2]);
    // Iteration 2 returns with m and its inner count as they were left.
    let t = doc.request(&[req(n, 2.0)]);
    assert_eq!((t.rebuilt, t.rebuild_passes), (true, 1));
    assert_eq!(inner(&doc), [2, 5]);
    assert_eq!(val(&doc, &["outer", "2", "m"], "value"), 5.0);
    // Iteration 3 is new.
    let t = doc.request(&[req(n, 3.0)]);
    assert_eq!((t.rebuilt, t.rebuild_passes), (true, 2));
    assert_eq!(inner(&doc), [2, 5, 2]);
    assert!(doc.structure_settled());
    assert_eq!(reference::check(&doc), None);
}

/// An iteration index name indexes inside a `<math>`'s text as anywhere
/// else.
#[test]
fn an_index_name_indexes_inside_a_math() {
    let src = r#"<collect name="c" from="$g" componentType="number"/>
        <group name="g"><number>10</number><number>20</number></group>
        <repeatForSequence name="r" length="2" indexName="i">
          <math name="m">$c[$i] + 1</math><number name="n">$c[$i]</number>
        </repeatForSequence>"#;
    let doc = load(src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.value("r[2].n", "value"), Some(20.0));
    assert_eq!(doc.value("r[2].m", "value"), Some(21.0));
}

/// A cell may index a repeat: `$r[$k].p.x` is the
/// `x` of whichever iteration `k` names, NaN past the count, and a request
/// on it writes that iteration's point.
#[test]
fn a_cell_indexes_a_repeat_and_a_request_through_it_writes_that_iteration() {
    let mut doc = load(
        r#"<numberInput name="k" value="1"/><repeatForSequence name="r" length="3"><point name="p" x="0" y="0"/></repeatForSequence><number name="x">$r[$k].p.x</number><point name="q" x="$r[$k].p.x" y="0"/>"#,
    )
    .unwrap();
    assert_eq!(doc.value("x", "value"), Some(0.0));
    let k = doc.cell("k", "value").unwrap();
    doc.request(&[req(k, 3.0)]);
    // A request through the reference (from the point, whose x a renderer
    // may drag) writes iteration 3's point.
    let qx = doc.cell("q", "x").unwrap();
    let tick = doc.request(&[req(qx, 7.5)]);
    assert!(tick.dropped.is_empty(), "{:?}", tick.dropped);
    assert_eq!(val(&doc, &["r", "3", "p"], "x"), 7.5);
    assert_eq!(val(&doc, &["r", "1", "p"], "x"), 0.0);
    assert_eq!(doc.value("x", "value"), Some(7.5));
    // Which iteration is read follows the index.
    doc.request(&[req(k, 1.0)]);
    assert_eq!(doc.value("x", "value"), Some(0.0));
    // Past the count there is no value.
    doc.request(&[req(k, 4.0)]);
    assert!(doc.value("x", "value").unwrap().is_nan());
    doc.request(&[req(k, 3.0)]);
    assert_eq!(doc.value("x", "value"), Some(7.5));
    assert_eq!(reference::check(&doc), None);
}

/// More items than one choose reads are read in chunks: a cell indexing a
/// long repeat reads every iteration, and the inverse still writes the
/// one it names.
#[test]
fn a_cell_indexes_a_repeat_longer_than_one_choose_reads() {
    let mut doc = load(
        r#"<numberInput name="k" value="1"/><repeatForSequence name="r" length="130" valueName="v"><point name="p" x="$v" y="0"/></repeatForSequence><number name="x">$r[$k].p.y</number><point name="q" x="$r[$k].p.x" y="$r[$k].p.y"/>"#,
    )
    .unwrap();
    let k = doc.cell("k", "value").unwrap();
    for i in [1.0, 63.0, 64.0, 127.0, 130.0] {
        doc.request(&[req(k, i)]);
        assert_eq!(doc.value("q", "x"), Some(i), "iteration {i}");
    }
    doc.request(&[req(k, 131.0)]);
    assert!(doc.value("q", "x").unwrap().is_nan());
    doc.request(&[req(k, 100.0)]);
    let qy = doc.cell("q", "y").unwrap();
    let tick = doc.request(&[req(qy, -2.0)]);
    assert!(tick.dropped.is_empty(), "{:?}", tick.dropped);
    assert_eq!(val(&doc, &["r", "100", "p"], "y"), -2.0);
    assert_eq!(val(&doc, &["r", "99", "p"], "y"), 0.0);
    assert_eq!(doc.value("x", "value"), Some(-2.0));
    assert_eq!(reference::check(&doc), None);
}

/// A repeat's text is its iterations' texts separated by commas, each
/// iteration's own text before its first component included, and what is
/// never rendered (a `<setup>` in the body) left out, as the current
/// core's `repeat.test.ts` reads it.
#[test]
fn a_repeats_text_is_one_item_per_iteration() {
    let doc = load(
        r#"<sequence name="s" from="1" to="3"/>
        <p name="t"><repeat for="$s" indexName="i">a <math>($i, $i)</math></repeat></p>
        <p name="u"><repeat for="$s" valueName="b"><setup><sequence name="s2" from="1" to="$b"/></setup><repeat for="$s2" valueName="a"><math>($a, $b)</math></repeat></repeat></p>
        <p name="v"><repeat for="$s" indexName="i"><math>($i, 2, $i)</math>: <math>($i, $i, $i)</math></repeat></p>"#,
    )
    .unwrap();
    let text = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(text("t"), "a (1, 1), a (2, 2), a (3, 3)");
    // A tuple of three or more shows its entries.
    assert_eq!(
        text("v"),
        "(1, 2, 1): (1, 1, 1), (2, 2, 2): (2, 2, 2), (3, 2, 3): (3, 3, 3)"
    );
    assert_eq!(text("u"), "(1, 1), (1, 2), (2, 2), (1, 3), (2, 3), (3, 3)");
}

/// A path names a collect's copy by its original's name, as the current
/// core names a collect's replacements: `c.A`.
#[test]
fn a_path_names_a_collected_copy_by_its_originals_name() {
    let doc = load(
        r#"<graph name="g1"><point name="A" x="1" y="2"/><point name="B" x="3" y="4"/></graph>
           <graph name="g2"><collect componentType="point" from="$g1" name="c"/></graph>"#,
    )
    .unwrap();
    let a = doc.resolve_path("c.A").expect("c.A");
    assert_eq!(doc.resolve_path("c[1]"), Some(a));
    assert_eq!(val(&doc, &["c", "B"], "x"), 3.0);
    assert_eq!(doc.resolve_path("c.nope"), None);
}

/// A repeat built as an error has no iterations: a path into one names
/// nothing, not a component of its first (`repeat.test.ts`, "isResponse").
#[test]
fn a_path_into_a_repeat_built_as_an_error_names_nothing() {
    let doc = load(
        r#"<sequence name="s" length="2"/><point name="P"/>
        <repeat valueName="v" for="$P 3" name="r"><p name="p">hi $v</p></repeat>
        <repeat valueName="v" for="$s" name="r2"><p name="p">hi $v</p></repeat>"#,
    )
    .unwrap();
    assert_eq!(doc.resolve_path("r[1].p"), None);
    assert_eq!(doc.resolve_path("r[2].p"), None);
    let p = doc.resolve_path("r2[2].p").unwrap();
    assert_eq!(doc.rendered_text(p), "hi 2");
}

/// `r[1].ans` names a component inside an iteration's component, as the
/// current core resolves it (`repeatForSequence.test.ts`, "restore state
/// with answers").
#[test]
fn a_path_into_an_iteration_names_a_component_inside_it() {
    let doc = load(
        r#"<repeatForSequence valueName="v" length="2" name="r">
            <p name="p">$v + $v = <answer name="ans">2$v</answer> <number name="n">$v</number></p>
        </repeatForSequence>"#,
    )
    .unwrap();
    let n2 = doc.resolve_path("r[2].n").unwrap();
    assert_eq!(doc.rendered_text(n2), "2");
    let ans = doc.resolve_path("r[1].ans").unwrap();
    assert_eq!(doc.component_type(ans).tag(), "answer");
    assert_eq!(doc.resolve_path("r[1].nothing"), None);
}

/// An index after an iteration holding one component reads into that
/// component (LISTS-2.4): `$a[2][3]` is iteration 3 of the repeat iteration
/// 2 holds, and `$a[2][1][3]` an index into the number iteration 1 of that
/// repeat holds, an error (`indexSelectsInstances.test.ts`, "reads the old
/// form of an index into nested repeats with the new meaning").
#[test]
fn an_index_after_an_iteration_of_one_reads_into_its_component() {
    let doc = load(
        r#"<p><repeatForSequence from="1" to="3" valueName="i" name="a">
          <repeatForSequence from="1" to="3" valueName="j" name="b">
            <number name="c">$i + 3$j</number>
          </repeatForSequence>
        </repeatForSequence></p>
        <number name="n1" extend="$a[2][3]" />
        <number name="n3" extend="$a[2][3].c" />
        <number name="n5">$a[2][3]</number>
        <p name="p1">$a[2][3]</p>
        <p name="p2">$a[2][1][3]</p>"#,
    )
    .unwrap();
    for name in ["n1", "n3", "n5", "p1"] {
        let c = doc.resolve_path(name).unwrap();
        assert_eq!(doc.rendered_text(c), "11", "{name}");
    }
    let p2 = doc.resolve_path("p2").unwrap();
    assert_eq!(doc.rendered_text(p2), "\u{ff3f}");
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("$a[2][1][3]"), "{errors:?}");
    assert_eq!(reference::check(&doc), None);
}

/// A component a cell chooses, `$r[$n].t`, reads as its value, and
/// follows the cell (REPEATS, "the index can come from a value").
#[test]
fn a_component_a_cell_chooses_reads_as_its_value() {
    let mut doc = load(
        r#"<repeat name="r" for="a b c" valueName="v"><text name="t">$v!</text></repeat>
        <mathInput name="n" prefill="2"/><p name="p">$r[$n].t</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "b!");
    let n = doc.resolve_path("n").unwrap();
    let h = doc.parse_math_for(n, "3").unwrap();
    let cell = doc.cell("n", "expr").unwrap();
    doc.request(&[Request { cell, value: h }]);
    assert_eq!(doc.rendered_text(p), "c!");
    assert_eq!(reference::check(&doc), None);
}

/// A repeat over a collect of inputs (`<repeat for="$c">`): each
/// iteration's stand-in reads its input's props through the collect, where
/// the walk names no one element, and holds a text prop (a `label`) as a
/// text, as its type declares (CORE-REQUESTS row 25).
#[test]
fn a_repeat_over_a_collect_of_inputs_holds_their_texts_as_texts() {
    let doc = load(
        r#"<repeatForSequence length="2" valueName="i" name="r"><mathInput name="v" prefill="$i"/></repeatForSequence>
           <setup><collect from="$r" componentType="mathInput" name="c"/></setup>
           <repeat for="$c" valueName="input" name="q"><math>$input.value</math></repeat>"#,
    )
    .unwrap();
    assert_eq!(reference::check(&doc), None);
}

/// A repeat over a list of components iterates over its items, objects
/// of one type, each prop its item's (LISTS-2.5, REPEATS-2.1).
#[test]
fn a_repeat_over_a_list_of_objects_iterates_over_them() {
    let doc = load(
        r#"<list name="l"><circle radius="2"/><circle radius="3" center="(1,1)"/></list><repeat name="r" for="$l" valueName="v"><p>$v.radius $v.center</p></repeat><p name="c">$r.numItems</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("r").unwrap()),
        "2 (0, 0)3 (1, 1)"
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("c").unwrap()), "2");
}

/// What paragraph `name` shows.
fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

/// A repeat over computed collections (#3822, #3825): a list of points,
/// one point an iteration; a list operator whose count follows an input;
/// a collect of a content type, each item the component it gathers.
#[test]
fn a_repeat_goes_over_points_an_operators_results_and_a_collect_of_content() {
    let doc = load(
        r#"<setup><list name="pl" type="point">(1,2) (5,6)</list></setup>
           <p name="p"><repeat for="$pl" valueName="q" indexName="i">$i:$q $q.coords[2]</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "1:(1, 2) 2, 2:(5, 6) 6");

    let mut doc = load(
        r#"<mathInput name="n" prefill="3"><label>n</label></mathInput><setup><sequence name="sq" length="$n"/></setup>
           <cumulativeSum name="cum">$sq</cumulativeSum>
           <p name="p"><repeat for="$cum" valueName="c" indexName="i"><text>$i:$c</text></repeat></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "1:1, 2:3, 3:6");
    for (typed, shows) in [("4", "1:1, 2:3, 3:6, 4:10"), ("0", ""), ("2", "1:1, 2:3")] {
        let h = doc.parse_math(typed).unwrap();
        let n = doc.resolve_path("n").unwrap();
        doc.act(n, "updateImmediateValue", &[h]);
        doc.act(n, "updateValue", &[]);
        assert_eq!(shown(&doc, "p"), shows, "n = {typed}");
    }

    let doc = load(
        r#"<graph name="gr" decorative><image source="a.png" aspectRatio="3" decorative/><image source="b.png" aspectRatio="2" decorative/></graph>
           <collect name="c" componentType="image" from="$gr"/>
           <p name="p"><repeat for="$c" valueName="e">$e.aspectRatio</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "3, 2");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
}

/// A repeat whose `for` names nothing, or holds a reference that does,
/// makes no iteration for it, and its only error is the reference's own
/// (DIAGNOSTICS-2.4), whatever `type` says and however the template
/// extends the item.
#[test]
fn a_for_naming_nothing_gives_only_the_references_error() {
    for (src, shows) in [
        (
            r#"<p name="p">a<repeat for="$nothing" type="text" valueName="v"><point extend="$v"/></repeat>b</p>"#,
            "ab",
        ),
        (
            r#"<group name="g">$nothing</group><p name="p"><repeat for="$g" type="text" valueName="x"><point extend="$x"/></repeat></p>"#,
            "",
        ),
        (
            r#"<list name="e"/><p name="p"><repeat for="$e $nothing" type="text" valueName="w"><point extend="$w"/></repeat></p>"#,
            "",
        ),
        (
            r#"<list name="l">1 2</list><p name="p"><repeat for="$l $nothing" valueName="v">[$v]</repeat></p>"#,
            "[1], [2]",
        ),
    ] {
        let doc = load(src).unwrap();
        assert_eq!(shown(&doc, "p"), shows, "{src}");
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-e0104"], "{src}");
    }
}

/// A repeat over a collect of any kind (CORE-REQUESTS row 193): each item
/// is the component gathered, with its own list where its type has one (a
/// circle's points, a polygon's vertices), however many it has. So is a
/// copy of the item. A write to that copy reaches the source, and a collect
/// whose count follows a repeat's gives that many items.
#[test]
fn a_repeat_over_a_collect_of_circles_or_polygons_has_one_item_each() {
    let src = r#"<graph name="g" decorative><circle name="C" center="(1,2)" radius="3"/><circle/></graph>
           <collect name="c" componentType="circle" from="$g"/>
           <p name="p"><repeat for="$c" valueName="v">$v.center $v.radius</repeat></p>"#;
    for doc in [load(src).unwrap(), load_via_binary(src).unwrap()] {
        assert_eq!(shown(&doc, "p"), "(1, 2) 3, (0, 0) 1");
    }

    let src = r#"<graph name="g" decorative><polygon name="A" vertices="(0,0) (1,0) (0,1)"/><polygon name="B" vertices="(2,2) (3,2) (3,3) (2,3)"/></graph>
           <collect name="c" componentType="polygon" from="$g"/>
           <p name="p"><repeat for="$c" valueName="u" indexName="i">$i: $u.vertices</repeat></p>
           <graph name="h" decorative><repeat name="r" for="$c" valueName="w"><polygon name="pp" extend="$w"/></repeat></graph>
           <p name="q">$B.vertices</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(
        shown(&doc, "p"),
        "1: (0, 0), (1, 0), (0, 1), 2: (2, 2), (3, 2), (3, 3), (2, 3)"
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let pp = doc.resolve_path("r[2].pp").unwrap();
    let vertices = doc.prop_cells(pp, "vertices").unwrap();
    assert_eq!(vertices.len(), 8);
    doc.request(&[req(vertices[0], 7.0)]);
    assert_eq!(shown(&doc, "q"), "(7, 2), (3, 2), (3, 3), (2, 3)");

    let mut doc = load(
        r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
           <graph name="g" decorative><repeatForSequence length="$n" valueName="k"><circle center="($k,0)" radius="$k"/></repeatForSequence></graph>
           <collect name="c" componentType="circle" from="$g"/>
           <p name="p"><repeat for="$c" valueName="u">$u.center $u.radius</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "(1, 0) 1, (2, 0) 2");
    let h = doc.parse_math("3").unwrap();
    let n = doc.resolve_path("n").unwrap();
    doc.act(n, "updateImmediateValue", &[h]);
    doc.act(n, "updateValue", &[]);
    assert_eq!(shown(&doc, "p"), "(1, 0) 1, (2, 0) 2, (3, 0) 3");

    // A copy of what a collect gathers, by the iteration's index, beside a
    // sequence whose count reads the constant the collect's style is.
    for src in [
        r#"<p name="src"><math>2.34567</math><math>3.45678</math></p><collect name="col" componentType="math" from="$src"/>
           <p name="p"><repeat for="$col" valueName="v">$v</repeat></p><p><repeatForSequence from="1" to="2">x</repeatForSequence></p>"#,
        r#"<p name="src"><math>2.34567</math><math>3.45678</math></p><collect name="col" componentType="math" from="$src"/>
           <p name="p"><repeatForSequence from="1" to="2" indexName="i"><math extend="$col[$i]"/></repeatForSequence></p>"#,
    ] {
        let doc = load(src).unwrap();
        assert_eq!(shown(&doc, "p"), "2.35, 3.46", "{src}");
    }
}

/// A repeat over content (a paragraph, a group of several components)
/// shows each item where `$v` is written, and `$v.P` is the `P` of the
/// item of the iteration (REPEATS-2.1, ADR 0144).
#[test]
fn a_repeat_over_content_shows_each_item_and_names_in_it() {
    let doc = load(
        r#"<setup><p name="a">one</p><group name="g"><p>two</p><p>three</p></group></setup><repeat name="r" for="$a $g" valueName="v"><div>$v</div></repeat>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("r").unwrap()),
        "onetwothree"
    );
    let doc = load(
        r#"<setup><group name="g1"><math name="P">1</math><text>a</text></group><group name="g2"><math name="P">2</math><text>b</text></group></setup><p name="x"><repeat for="$g1 $g2" valueName="d">[$d.P]</repeat></p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("x").unwrap()),
        "[1], [2]"
    );
}

/// A repeat over content skips an empty group and takes a group of
/// several as one item, but leaves a group of composites alone (which may
/// hold nothing at run time) and a list holding an item in error to the
/// path they had: neither fails the load (ADR 0144).
#[test]
fn a_repeat_over_content_leaves_what_may_hold_nothing_or_is_in_error() {
    let doc = load(
        r#"<setup><group name="e"/><group name="g"><point name="P">(1,0)</point><text>z</text></group></setup><p name="x"><repeat for="$e $g" valueName="d">[$d.P]</repeat></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("x").unwrap()),
        "[(1, 0)]"
    );
    let doc = load(
        r#"<setup><group name="none"><conditionalContent><case condition="false"><point name="P">(1,0)</point></case></conditionalContent></group><group name="g"><point name="P">(1,0)</point><text>z</text></group></setup><p><repeat for="$none $g" valueName="d">[$d.P]</repeat></p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(!codes.iter().any(|c| c == "doenet-e0093"), "{codes:?}");
    let doc = load(
        r#"<p><list name="l5"><bogus/> 3</list></p><p><repeat for="$l5" valueName="v"><math>$v</math></repeat></p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(codes.iter().any(|c| c == "doenet-e0002"), "{codes:?}");
}

/// An extend of an iteration holding one `$ref` is a copy of what the
/// reference names, typed as it is, here a math a conditional's branches
/// declare, following the case shown (#3811; NAMES' case).
#[test]
fn an_extend_of_an_iteration_holding_a_reference_is_what_it_names() {
    let mut doc = load(
        r#"<booleanInput name="bi"/>
           <conditionalContent name="cc"><case condition="$bi"><math name="x">(1,2,3)</math></case><else><math name="x">(4,5)</math></else></conditionalContent>
           <math name="m">(6,7)</math>
           <repeat name="r" for="1" valueName="v">$cc.x</repeat>
           <repeat name="s" for="1" valueName="v">$m</repeat>
           <math name="e" extend="$r[1]"/><math name="f" extend="$s[1]"/>
           <p name="p">$e $e[2] $f</p>"#,
    )
    .unwrap();
    let shows = |doc: &Document| doc.resolve_path("p").map(|c| doc.rendered_text(c));
    assert_eq!(shows(&doc).as_deref(), Some("(4, 5) 5 (6, 7)"));
    let bi = doc.resolve_path("bi").unwrap();
    let value = doc.prop_cells(bi, "value").unwrap()[0];
    doc.request(&[Request {
        cell: value,
        value: 1.0,
    }]);
    assert_eq!(shows(&doc).as_deref(), Some("(1, 2, 3) 2 (6, 7)"));
}

/// An index past what an iteration holds, and an index after a group
/// made from an iteration of several, are errors that say how many
/// components it holds (DIAGNOSTICS-2.7, #3811).
#[test]
fn an_index_past_an_iteration_or_into_a_group_of_it_says_what_it_holds() {
    let doc = load(
        r#"<repeat name="r" for="a b" valueName="v"><text>$v</text><text>!</text></repeat>
           <group name="g" extend="$r[1]"/>
           <p name="p">[$r[1][3]] [$g[2]]</p>"#,
    )
    .unwrap();
    let said = |at: &str| {
        doc.diagnostics()
            .iter()
            .find(|d| d.code == "doenet-w0188" && d.message.contains(at))
            .unwrap_or_else(|| panic!("{at}: {:?}", doc.diagnostics()))
            .message
            .clone()
    };
    assert!(said("$r[1][3]").contains("2 components"));
    assert!(said("$g[2]").contains("2 components"));
}

#[test]
fn a_written_type_types_every_item_of_a_repeat_converting_as_a_list_does() {
    // repeat.type, REPEATS-2.1, LISTS-2.8 (#3826): over a literal list
    // with references and over a list of values, a `type` reads each
    // item as its type, with no error; a boolean beside another type, and
    // are refused at the repeat, never read as
    // another value.
    let doc = load(
        r#"<setup><text name="t">5</text><number name="n">3</number>
        <list name="ml" type="math">1/4 3</list><list name="tl" type="text">a b</list>
        <mathInput name="m" list prefill="1/2, 3"/></setup>
        <p name="a"><repeat type="number" for="1 $t" valueName="v"><number>$v+1</number></repeat></p>
        <p name="b"><repeat for="2 $n" type="text" valueName="v">[$v]</repeat></p>
        <p name="c"><repeat for="$ml" type="number" valueName="v">$v</repeat></p>
        <p name="d"><repeat for="$tl" type="math" valueName="v"><math>2$v</math></repeat></p>
        <p name="e"><repeat for="$m" type="number" valueName="v">[$v]</repeat></p>"#,
    )
    .unwrap();
    let text = |n| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(text("a"), "2, 6");
    assert_eq!(text("b"), "[2], [3]");
    assert_eq!(text("c"), "0.25, 3");
    assert_eq!(text("d"), "2 a, 2 b");
    assert_eq!(text("e"), "[0.5], [3]");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
    let refused =
        load(r#"<setup><list name="nl" type="number">1 2</list></setup><p name="p"><repeat for="$nl" type="boolean" valueName="v">$v</repeat></p>"#)
            .unwrap();
    assert!(
        refused
            .diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported" && d.message.contains("type=\"boolean\""))
    );
    // Each entry of a list input as the text it shows (#3826).
    let doc = load(
        r#"<setup><mathInput name="m" list prefill="1/2, x"/></setup><p name="p"><repeat for="$m" type="text" valueName="v">[$v]</repeat></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "[1/2], [x]"
    );
}

#[test]
fn a_repeat_over_a_sequence_of_maths_iterates_its_terms() {
    // REPEATS-2.1, ADR 0074: a `<sequence type="math">` lists maths, so a
    // repeat over it makes a math per term, `1/4, 5/4`, not the numbers
    // its positions less one (`0, 1`); a written type converts them.
    let doc = load(
        r#"<setup><sequence name="sm" type="math" from="1/4" to="2"/>
        <sequence name="sx" type="math" from="x" length="2"/></setup>
        <p name="a"><repeat for="$sm" valueName="v">$v</repeat></p>
        <p name="b"><repeat for="$sx" valueName="v"><math>2$v</math></repeat></p>
        <p name="c"><repeat for="$sm" type="number" valueName="v">$v</repeat></p>
        <p name="d"><repeat for="$sx" type="text" valueName="v">[$v]</repeat></p>"#,
    )
    .unwrap();
    let text = |n| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(text("a"), "1/4, 5/4");
    assert_eq!(text("b"), "2 x, 2 (x + 1)");
    assert_eq!(text("c"), "0.25, 1.25");
    assert_eq!(text("d"), "[x], [x + 1]");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// What is a wrapper of one component stands for it, so an index after it
/// is an index of the component: an iteration, the pick of a select of one
/// option, one holding only a `$ref`, a setup aside (LISTS-2.4,
/// CHOICES-1.8).
#[test]
fn an_index_after_a_wrapper_of_one_reads_into_what_it_holds() {
    let doc = load(
        r#"<list name="l">7 8</list>
           <repeatForSequence name="r" length="2" valueName="i"><setup><number name="k">1</number></setup><list>$i 9</list></repeatForSequence>
           <repeatForSequence name="q" length="2"><setup/>$l</repeatForSequence>
           <select name="s"><option><setup/><list>3 4</list></option></select>
           <select name="t"><option>$l</option></select>
           <p name="p">$r[2][1] $r[2][2] $q[1][2] $s[2] $t[2]</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "2 9 8 4 8");
}

/// An index past the iterations or the picks the DoenetML fixes, or past a
/// list's end or below 1, is one error at the reference, which stands for
/// the missing value: the list it is written in keeps its other entries, a
/// repeat made from it is that error's box alone (DIAGNOSTICS-2.7).
#[test]
fn an_index_past_a_fixed_end_is_one_error_and_a_blank() {
    let doc = load(
        r#"<repeatForSequence name="r" length="2"><number name="x">4</number></repeatForSequence>
           <select name="s" numToSelect="2"><option><repeat name="w" for="a b"><text>c</text></repeat></option><option><repeat name="w" for="a b"><text>d</text></repeat></option></select>
           <list name="l">1 2</list>
           <list name="a" type="number">0 $r[3].x 9</list>
           <list name="b" type="number">0 $l[0] 9</list>
           <repeat extend="$s[3].w"/>
           <p name="p">$a.numItems $a[3] $b[3]</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "3 9 9");
    let mut said: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| (d.code, d.message.contains("makes 2")))
        .collect();
    said.sort_unstable();
    assert_eq!(
        said,
        [
            ("cells-no-entry", true),
            ("cells-no-entry", true),
            ("doenet-e0104", false)
        ],
        "{:?}",
        doc.diagnostics()
    );
}

/// A symbol among a polygon's vertices is one of them: an index of a later
/// vertex is not past the end.
#[test]
fn a_vertex_after_a_symbol_is_not_past_the_end() {
    let doc = load(
        r#"<graph decorative><polygon name="pg" vertices="(1,2) A (5,6)"/></graph><p name="p"><math>$pg.vertices[3][1]</math></p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "5");
}

/// A `hide` not given is false, so a number that counts it is 0, not the
/// missing value (NAMES-1.7: `$n.hide` is what is written on `n`).
#[test]
fn a_hide_not_given_counts_as_0() {
    let doc = load(
        r#"<number name="n">1</number><text name="m" hide>a</text>
           <p name="p"><number convertBoolean>$n.hide</number> <number convertBoolean>$n.hide+1</number> <number convertBoolean>$m.hide</number> $n.hide</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "0 1 1 false");
}

/// A value tag holding only an input is that error's box, marked at the
/// input, with no blank beside it (REFERENCES-1.11).
#[test]
fn a_value_tag_holding_only_an_input_is_one_box() {
    let doc = load(r#"<p name="p">[<math><mathInput/></math>]</p>"#).unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "[]");
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    assert_eq!(errors, ["doenet-e0100"]);
}

/// What `name` shows, and the codes of the core's own diagnostics.
fn shows_and_codes(src: &str, name: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    (doc.rendered_text(doc.resolve_path(name).unwrap()), codes)
}

/// The item of a repeat over a repeat, read through an iteration of its
/// own repeat (`$r[2].d`, `$r[2].d.P`), is the iteration it stands for,
/// from inside other repeats as well (#3825).
#[test]
fn an_item_of_several_is_read_through_its_iteration() {
    let source = r#"<setup><repeat name="s" for="1 2" valueName="k"><math name="P">$k</math><text>z</text></repeat></setup>"#;
    let over = r#"<repeat for="$s" valueName="d" name="r">[$d.P]</repeat>"#;
    let (text, codes) = shows_and_codes(
        &format!(r#"{source}<p>{over}</p><p name="p">$r[2].d $r[2].d.P $r[1].d.P</p>"#),
        "p",
    );
    assert_eq!((text.as_str(), codes), ("2z 2 1", vec![]));
    let (text, codes) = shows_and_codes(
        &format!(
            r#"{source}<p><repeat for="1 2" name="q">{over}</repeat></p><p name="p">$q[2].r[2].d.P $q[1].r[1].d</p>"#
        ),
        "p",
    );
    assert_eq!((text.as_str(), codes), ("2 1z", vec![]));
    // The source in the outer iteration too: that iteration's.
    let (text, codes) = shows_and_codes(
        r#"<p><repeat for="1 2" valueName="j" name="q"><setup><repeat name="s" for="1 2" valueName="k"><number name="P">$k+10*$j</number><text>z</text></repeat></setup><repeat for="$s" valueName="d" name="r">[$d.P]</repeat></repeat></p><p name="p">$q[2].r[1].d.P $q[1].r[2].d.P</p>"#,
        "p",
    );
    assert_eq!((text.as_str(), codes), ("21 12", vec![]));
}

/// A group whose conditionals never show a case is no item, and one beside
/// a component is a part of one item, whatever it shows (REPEATS-2.1).
#[test]
fn a_group_with_conditionals_is_one_item_or_none() {
    let (text, codes) = shows_and_codes(
        r#"<setup><group name="none"><conditionalContent><case condition="false"><point name="P">(1,0)</point></case></conditionalContent><conditionalContent><case condition="false"><text>a</text></case></conditionalContent></group><group name="g"><point name="P">(1,0)</point><text>z</text></group></setup><p name="p"><repeat name="r" for="$none $g" valueName="d">[$d.P]</repeat> $r.numItems</p>"#,
        "p",
    );
    assert_eq!((text.as_str(), codes), ("[(1, 0)] 1", vec![]));
    let (text, codes) = shows_and_codes(
        r#"<booleanInput name="b"/><setup><group name="g"><math name="P">1</math><conditionalContent><case condition="$b"><math>9</math></case></conditionalContent></group></setup><p name="p"><repeat for="$g" valueName="d">[$d.P / $d]</repeat></p>"#,
        "p",
    );
    assert_eq!((text.as_str(), codes), ("[1 / 1]", vec![]));
    // One that may show nothing, alone: an item or none, refused rather
    // than always counted.
    let (_, codes) = shows_and_codes(
        r#"<booleanInput name="b"/><setup><group name="g"><conditionalContent><case condition="$b"><math>9</math></case></conditionalContent></group></setup><p name="p"><repeat for="$g" valueName="d">[$d]</repeat></p>"#,
        "p",
    );
    assert_eq!(codes, ["cells-unsupported"]);
}

/// Objects of tags built on one common tag are of that tag: a rectangle
/// beside a triangle, polygons (REPEATS-2.1, LISTS-2.5). A list of the
/// item's (its vertices), as long as each has, is refused, not a blank.
#[test]
fn a_repeat_over_polygons_of_several_tags_reads_a_polygons_properties() {
    let shapes =
        r#"<rectangle name="A" width="4"/><triangle name="B" vertices="(0,0) (2,0) (0,2)"/>"#;
    let (text, codes) = shows_and_codes(
        &format!(
            r#"<graph>{shapes}</graph><p name="p"><repeat for="$A $B" valueName="v">$v.numVertices $v.area</repeat></p>"#
        ),
        "p",
    );
    assert_eq!((text.as_str(), codes), ("4 4, 3 2", vec![]));
    let list = format!(r#"<graph><list name="l">{shapes}</list></graph>"#);
    let (text, codes) = shows_and_codes(
        &format!(r#"{list}<p name="p"><repeat for="$l" valueName="v">$v.numVertices</repeat></p>"#),
        "p",
    );
    assert_eq!((text.as_str(), codes), ("4, 3", vec![]));
    let (_, codes) = shows_and_codes(
        &format!(r#"{list}<p name="p"><repeat for="$l" valueName="v">$v.width</repeat></p>"#),
        "p",
    );
    assert_eq!(codes, ["doenet-e0106"]);
    let (_, codes) = shows_and_codes(
        &format!(r#"{list}<p name="p"><repeat for="$l" valueName="v">$v.vertices</repeat></p>"#),
        "p",
    );
    assert_eq!(codes, ["cells-unsupported"]);
    // One of them is read.
    let (text, codes) = shows_and_codes(
        &format!(r#"{list}<p name="p"><repeat for="$l" valueName="v">$v.vertices[2]</repeat></p>"#),
        "p",
    );
    assert_eq!((text.as_str(), codes), ("(4, 0), (2, 0)", vec![]));
}

/// What a cell picks among symbolic maths is the expression, in every
/// reader, a number beside them the number it is; a `<number>` reads the
/// number it has. A write goes to the iteration picked.
#[test]
fn a_cell_picks_among_symbolic_maths_the_expression_of_one() {
    let mut doc = load(
        r#"<numberInput name="k" value="2"/><repeat name="r" for="x 6 7+y" valueName="v"><math name="m">$v</math></repeat>
        <p name="p">$r[$k].m|<math>$r[$k].m/2</math>|<number>$r[$k].m</number>|<text>$r[$k].m</text>|<math extend="$r[$k].m.value"/></p>"#,
    )
    .unwrap();
    let p = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let k = doc.cell("k", "value").unwrap();
    assert_eq!(p(&doc), "6|6/2|6|6|6");
    doc.request(&[req(k, 1.0)]);
    assert_eq!(p(&doc), "x|x/2|NaN|x|x");
    doc.request(&[req(k, 3.0)]);
    assert_eq!(p(&doc), "7 + y|(7 + y)/2|NaN|7 + y|7 + y");
    doc.request(&[req(k, 4.0)]);
    assert_eq!(p(&doc), "\u{ff3f}|\u{ff3f}/2|\u{ff3f}|\u{ff3f}|\u{ff3f}");
    assert_eq!(reference::check(&doc), None);
}

/// A group made from the iteration a cell names holds its values and names,
/// and follows the cell (#3811, REFERENCES-1.10); one whose component would
/// lose its own `hide` or display is refused.
#[test]
fn a_group_extends_the_iteration_a_cell_names() {
    let mut doc = load(
        r#"<numberInput name="k" value="2"/><repeat name="r" for="5 6 7" valueName="v" indexName="i"><math name="m">x+$v</math><text name="t"> of $i</text></repeat>
        <p name="p"><group name="h" extend="$r[$k]"/>|$h.m|$h.t|$h.v|$h.i</p>"#,
    )
    .unwrap();
    let p = |doc: &Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let k = doc.cell("k", "value").unwrap();
    assert_eq!(p(&doc), "x + 6 of 2|x + 6| of 2|6|2");
    doc.request(&[req(k, 3.0)]);
    assert_eq!(p(&doc), "x + 7 of 3|x + 7| of 3|7|3");
    assert_eq!(reference::check(&doc), None);

    let doc = load(
        r#"<numberInput name="k" value="2"/><repeat name="r" for="5 6 7" valueName="v"><math hide>$v</math></repeat><p name="p">[<group extend="$r[$k]"/>]</p>"#,
    )
    .unwrap();
    // An iteration whose component writes its own `hide` is copied whole,
    // case by case (#3811), so that is kept: no refusal.
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-uncopyable-type")
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "[]");
}

/// `$r[$n]` is the one component iteration `n` holds, shown as `$r[2]` is
/// (REPEATS-1.2, #3794): a formula as written, in a sentence and in math,
/// and an input bound to it writes through it.
#[test]
fn an_iteration_a_cell_picks_shows_and_takes_writes_as_one_a_number_picks() {
    for index in ["$n", "2"] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="2"/><math name="a">6</math>
<repeat for="1 $a" valueName="v" name="r"><math>$v/3</math></repeat>
<repeat for="1 2" name="w"><math>x</math></repeat>
<repeat for="1 2" valueName="i" name="q"><repeat for="7 8" valueName="j"><math>$i$j</math></repeat></repeat>
<p name="p">$r[{index}]|<math>$r[{index}]</math>|<m>$r[{index}]</m>|<number>$r[{index}]</number>|$q[2][{index}]|$q[{index}][1]</p><p name="p2">$w[1] $w[2]</p>
<mathInput name="i">$w[{index}]</mathInput>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "6/3|6/3|6/3|2|2 * 8|2 * 7", "{index}");
        type_into(&mut doc, "i", "9");
        assert_eq!(text(&doc, "p2"), "x 9", "{index}");
        if index == "$n" {
            type_into(&mut doc, "n", "1");
            assert_eq!(text(&doc, "p"), "1/3|1/3|1/3|0.333|2 * 7|1 * 7");
        }
    }
}

/// An iteration that holds a repeat, or a component with no value, is
/// shown whole by its index (REPEATS-1.2, #3794); an index past what the
/// repeats around it make is an error.
#[test]
fn an_iteration_holding_a_repeat_or_a_paragraph_is_shown_by_its_index() {
    let doc = load(
        r#"<repeat for="1 2" valueName="i" name="r"><repeat for="7 8" valueName="j"><repeat for="4 5" valueName="k"><math>$i$j$k</math></repeat></repeat></repeat>
<repeat for="1 2 3" valueName="i" name="s"><p>a$i</p></repeat>
<p name="p">$r[2][1]</p><section name="q">$s[3]</section>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2 * 7 * 4, 2 * 7 * 5");
    assert_eq!(text(&doc, "q"), "a3");
    let doc = load(
        r#"<repeat for="1 2" valueName="i" name="r"><repeat for="7 8" valueName="j"><repeat for="4 5" valueName="k"><math>$i$j$k</math></repeat></repeat></repeat><p name="p">$r[3][1]</p>"#,
    )
    .unwrap();
    assert!(!doc.diagnostics().is_empty());
    let sequence = r#"<repeatForSequence type="letters" from="a" to="c" valueName="i" name="r"><repeatForSequence type="letters" from="a" to="b" valueName="j"><text>$i$j</text></repeatForSequence></repeatForSequence>"#;
    let doc = load(&format!(r#"{sequence}<p name="p">$r[2] $r[3][2]</p>"#)).unwrap();
    assert_eq!(text(&doc, "p"), "ba, bb cb");
    assert!(doc.diagnostics().is_empty());
    let doc = load(&format!(r#"{sequence}<p name="p">$r[4]</p>"#)).unwrap();
    assert!(!doc.diagnostics().is_empty());
}

/// An index a cell gives, then one within that iteration's own repeat: a
/// blank where that repeat makes fewer (REPEATS-1.2), and the component's
/// own display settings, by a name too.
#[test]
fn a_cell_index_reaches_into_repeats_of_different_lengths() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/>
<repeatForSequence from="1" to="3" valueName="i" name="r"><repeatForSequence from="1" to="$i" valueName="j" name="q"><number name="m" displayDigits="5">$i+$j/7</number></repeatForSequence></repeatForSequence>
<p name="p">[$r[$n].q[2]] [$r[$n][3]] [$r[$n][1].m]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "[2.2857] [＿] [2.1429]");
    type_into(&mut doc, "n", "3");
    assert_eq!(text(&doc, "p"), "[3.2857] [3.4286] [3.1429]");
    type_into(&mut doc, "n", "7");
    assert_eq!(text(&doc, "p"), "[＿] [＿] [＿]");
}

/// A `<group>` made from an iteration, or from a group in one, shows nothing
/// while the repeat is too short to have it, and follows it back (#3811).
#[test]
fn a_group_made_from_an_iteration_shows_nothing_while_it_is_withheld() {
    let mut doc = load(
        r#"<numberInput name="n" value="3"/><repeatForSequence name="r" from="1" to="$n" valueName="v"><group name="m"><text>$v!</text></group><group name="h" hide><text>h</text></group></repeatForSequence>
<p name="p">[<group extend="$r[2].m"/>][<group extend="$r[2].h"/>][<group extend="$r[2]"/>]</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "[2!][][2!]");
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(text(&doc, "p"), "[][][]");
    set(&mut doc, "n", "value", 2.0);
    assert_eq!(text(&doc, "p"), "[2!][][2!]");
}

/// The text of paragraph `p` of a document with `body` in it, and the codes
/// of its errors.
fn shown_with_errors(before: &str, body: &str) -> (String, Vec<&'static str>) {
    let doc = load(&format!("{before}<p name=\"p\">{body}</p>")).unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    (common::text(&doc, "p"), errors)
}

/// A repeat over one entry of a collection, or several, by an index goes
/// over those values, typed as they are or as its `type` says, and values of
/// two types are an error at it (REPEATS-2.1, #3858).
#[test]
fn a_repeat_goes_over_entries_by_an_index() {
    let before = r#"<sort name="so">3 1 2</sort><list name="l">3 1 2</list><text name="t">hi</text><mathInput name="i" prefill="3"/>
        <shuffle name="sh"><boolean>true</boolean><boolean>true</boolean></shuffle>
        <repeat name="r" for="4 5" valueName="q"><math>$q</math></repeat>"#;
    for (repeat, shown) in [
        (r#"for="$so[2]""#, "[2]"),
        (r#"for="$so[2]" type="text""#, "[2]"),
        (r#"for="$so[$i]""#, "[3]"),
        (r#"for="$so[3] $so[1] 7""#, "[3], [1], [7]"),
        (r#"for="$l[2]""#, "[1]"),
        (r#"for="$r[2]""#, "[5]"),
        (r#"for="$sh[2] $sh[1]""#, "[true], [true]"),
    ] {
        let body = format!(r#"<repeat {repeat} valueName="v">[$v]</repeat>"#);
        assert_eq!(
            shown_with_errors(before, &body),
            (shown.to_string(), vec![]),
            "{repeat}"
        );
    }
    let mixed = r#"<repeat for="$so[2] $t" valueName="v">$v</repeat>"#;
    assert_eq!(shown_with_errors(before, mixed).1, ["doenet-e0081"]);
}

/// A repeat over a list written empty makes no iterations, and what its
/// template would make of an item is no error (#4577); one over a list a
/// list input writes reads its entries as its `type` says (repeat.type).
#[test]
fn a_repeat_over_an_empty_list_makes_nothing() {
    for (list, ty) in [
        (r#"type="text""#, r#"type="math""#),
        (r#"type="math""#, r#"type="text""#),
        ("", r#"type="text""#),
        (r#"type="text""#, ""),
    ] {
        let before = format!(r#"<list name="e" {list}/>"#);
        let body = format!(
            r#"[<repeat for="$e" {ty} valueName="v"><point extend="$v"/><text>$v</text></repeat>]"#
        );
        assert_eq!(
            shown_with_errors(&before, &body),
            ("[]".to_string(), vec![]),
            "{list} {ty}"
        );
    }
    let before =
        r#"<list name="m" type="math">1 x+1</list><mathInput list name="mi">$m</mathInput>"#;
    let body = r#"<repeat for="$m" type="text" valueName="v"><text>$v</text></repeat>"#;
    let shown = "1, x + 1".to_string();
    assert_eq!(shown_with_errors(before, body), (shown, vec![]));
}

/// A list of a repeat's value is a list of texts or of booleans where the
/// value is one, by its pieces, by its `type` or by what its `for` names: a
/// text is not read as math there, nor a boolean a blank (LISTS-2.5).
#[test]
fn a_list_of_a_repeats_value_is_of_its_type() {
    let before = r#"<list name="tl" type="text">hello!, 6*3 -2</list><list name="bl" type="boolean">true false</list><boolean name="b">true</boolean>
        <repeat name="r" for="true false" type="boolean" valueName="q"><boolean>$q</boolean></repeat>
        <shuffle name="sh"><boolean>true</boolean><boolean>true</boolean></shuffle>"#;
    for (repeat, shown) in [
        (r#"for="hello!" type="text""#, "hello!, hello!"),
        (r#"for="$tl""#, "hello!, hello!, 6*3 -2, 6*3 -2"),
        (
            r#"for="true false" type="boolean""#,
            "true, true, false, false",
        ),
        (r#"for="$bl""#, "true, true, false, false"),
        (r#"for="$b $b""#, "true, true, true, true"),
        (r#"for="$r""#, "true, true, false, false"),
        (r#"for="$sh""#, "true, true, true, true"),
        (r#"for="$sh[1]""#, "true, true"),
        (r#"for="3 4""#, "3, 3, 4, 4"),
    ] {
        let body = format!(r#"<repeat {repeat} valueName="v"><list>$v $v</list></repeat>"#);
        assert_eq!(
            shown_with_errors(before, &body),
            (shown.to_string(), vec![]),
            "{repeat}"
        );
    }
}

/// A copy of a copy has what the copy between writes, before what the first
/// repeat does (COPIES-1.10): its `for`, its parameters, its `hide`, in a
/// bare reference, an extend, a copy and a copied container.
#[test]
fn a_copy_of_a_copy_takes_the_attributes_the_copy_between_writes() {
    let shown = |src: &str| {
        let doc = load(&format!(r#"<group name="all">{src}</group>"#)).unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{src}: {:?}",
            doc.diagnostics()
        );
        text(&doc, "all")
    };
    const R: &str = r#"<repeat for="1 2" valueName="v" name="r"><math>$v</math></repeat>;"#;
    assert_eq!(
        shown(&format!(
            r#"{R}<repeat copy="$r" name="q" for="4 5 6"/>;$q;<repeat extend="$q"/>;<repeat copy="$q"/>"#
        )),
        "1, 2;4, 5, 6;4, 5, 6;4, 5, 6;4, 5, 6"
    );
    assert_eq!(
        shown(&format!(
            r#"{R}<group name="g"><repeat copy="$r" name="q" for="4 5 6"/></group>;<group copy="$g"/>"#
        )),
        "1, 2;4, 5, 6;4, 5, 6"
    );
    assert_eq!(
        shown(&format!(
            r#"{R}<repeat for="1 2" name="o" valueName="u"><repeat copy="$r" name="q" for="$u 6"/>;</repeat>!<repeat copy="$o[2].q"/>"#
        )),
        "1, 2;1, 6;, 2, 6;!2, 6"
    );
    assert_eq!(
        shown(&format!(
            r#"{R}<repeat copy="$r" name="q" hide/>;<repeat copy="$q"/>"#
        )),
        "1, 2;;"
    );
    assert_eq!(
        shown(
            r#"<text name="f">b</text>;<repeatForSequence type="letters" from="$f" length="2" valueName="v" name="r"><text name="a">$v</text></repeatForSequence>;<repeatForSequence copy="$r" name="q" from="c"/>;<repeatForSequence extend="$q"/>;<repeatForSequence copy="$q" length="3"/>;$q[2].a"#
        ),
        "b;b, c;c, d;c, d;c, d, e;d"
    );
}

/// A copy of a repeat may name its value and index anew (COPIES-1.12): what
/// it copies sees them by the names its source gives, and what is written
/// in it by its own, or a component further out of that name (NAMES-1.4,
/// #4753).
#[test]
fn a_copy_of_a_repeat_names_its_value_and_index_anew() {
    let shown = |src: &str| {
        let doc = load(&format!(r#"<group name="all">{src}</group>"#)).unwrap();
        assert!(
            doc.diagnostics().is_empty(),
            "{src}: {:?}",
            doc.diagnostics()
        );
        text(&doc, "all")
    };
    const R: &str = r#"<repeat for="5 6" valueName="v" indexName="k" name="r"><number>$v+10$k</number></repeat>;"#;
    for (copy, shows) in [
        (r#"<repeat copy="$r" valueName="u"/>"#, "15, 26;15, 26"),
        // One name for the other item.
        (r#"<repeat copy="$r" valueName="k"/>"#, "15, 26;15, 26"),
        (
            r#"<repeat copy="$r" valueName="k" indexName="v"/>"#,
            "15, 26;15, 26",
        ),
        (
            r#"<repeat copy="$r" valueName="k" indexName="v"><text>:$k$v</text></repeat>"#,
            "15, 26;15:51, 26:62",
        ),
        // A copy of a copy, and from outside.
        (
            r#"<repeat copy="$r" name="q" valueName="u"/>;<repeat copy="$q" valueName="w"><text>:$w</text></repeat>;$q[2].u;$q[1].v"#,
            "15, 26;15, 26;15:5, 26:6;6;5",
        ),
    ] {
        assert_eq!(shown(&format!("{R}{copy}")), shows, "{copy}");
    }
    // Written in the copy, a name only the source gives is looked for
    // further out; and written in the source, one only the copy gives.
    assert_eq!(
        shown(
            r#"<text name="v">o</text>;<text name="u">p</text>;<repeat for="5 6" valueName="v" name="r"><text>$v$u</text></repeat>;<repeat copy="$r" valueName="u"><text>:$u$v</text></repeat>"#
        ),
        "o;p;5p, 6p;5p:5o, 6p:6o"
    );
}

/// One reference to one object in `for` (an input, a point) is one item,
/// as among several references (REPEATS-2.1, #3825).
#[test]
fn a_repeat_over_one_object_has_it_as_its_one_item() {
    let doc = load(
        r#"<textInput name="ti" prefill="hello"/><point name="A">(1,2)</point>
        <p name="p"><repeat for="$ti" valueName="x">[<text extend="$x"/>]</repeat></p>
        <p name="q"><repeat for="$A" valueName="x">[$x.x]</repeat></p>"#,
    )
    .unwrap();
    let shown = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shown("p"), "[hello]");
    assert_eq!(shown("q"), "[1]");
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a"))
    );
}

/// A point of a polygon that one case or another shows, by either's tag
/// (REFERENCES-1.3).
#[test]
fn a_vertex_of_a_rectangle_or_a_triangle_a_case_shows() {
    let (text, codes) = shows_and_codes(
        r#"<graph><conditionalContent name="c"><case condition="false"><rectangle name="x" width="4"/></case><else><triangle name="x" vertices="(0,0) (2,0) (0,2)"/></else></conditionalContent></graph><p name="p">$c.x.vertices[2]|$c.x.vertices[3].y</p>"#,
        "p",
    );
    assert_eq!((text.as_str(), codes), ("(2, 0)|2", vec![]));
}
