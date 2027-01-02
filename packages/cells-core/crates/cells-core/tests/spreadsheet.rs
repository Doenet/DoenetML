//! What a reader types into a spreadsheet (spreadsheet.reader-edits, ADR
//! 0134): the `onChange` action writes a place's text, the `<cell>` placed
//! there or the place's own; `fixed` and `disabled` refuse it; a reload
//! keeps it (SAVING-2.1).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::type_into;

fn text(doc: &Document, name: &str, prop: &str) -> String {
    let cell = doc
        .cell(name, prop)
        .unwrap_or_else(|| panic!("no {name}.{prop}"));
    doc.text_value(cell)
}

/// Type `s` at the place `(row, col)`, from 0, as the bridge sends a
/// Handsontable change; how many writes were dropped.
fn type_at(doc: &mut Document, sheet: &str, row: u32, col: u32, s: &str) -> usize {
    let c = doc.resolve_path(sheet).unwrap();
    let id = doc.typed_text(s);
    doc.act(c, "onChange", &[f64::from(row), f64::from(col), id])
        .dropped
        .len()
}

const SHEET: &str = r#"<spreadsheet name="s" minNumRows="2" minNumColumns="3">
  <row><cell fixed>locked</cell><cell name="c">open</cell></row>
  <row fixed><cell>held</cell></row>
</spreadsheet>
<text name="b1">$s.cellB1.text</text>
<text name="a2">$s.cellA2.text</text>
<text name="c2">$s.cellC2.text</text>
<number name="n">$s.cellC2.number</number>"#;

#[test]
fn typing_writes_the_cell_placed_there_or_the_place() {
    let mut doc = load(SHEET).unwrap();
    assert_eq!(text(&doc, "b1", "value"), "open");
    assert_eq!(type_at(&mut doc, "s", 0, 1, "new"), 0);
    assert_eq!(text(&doc, "c", "text"), "new");
    assert_eq!(text(&doc, "b1", "value"), "new");
    // A place no cell fills holds what was typed, and reads it as math.
    assert_eq!(text(&doc, "c2", "value"), "");
    assert_eq!(type_at(&mut doc, "s", 1, 2, "2+3"), 0);
    assert_eq!(text(&doc, "c2", "value"), "2+3");
    assert_eq!(doc.value("n", "value"), Some(5.0));
    // Clearing a cell leaves the empty text.
    assert_eq!(type_at(&mut doc, "s", 1, 2, ""), 0);
    assert_eq!(text(&doc, "c2", "value"), "");
}

#[test]
fn a_fixed_cell_or_row_refuses_what_is_typed_and_no_other() {
    let mut doc = load(SHEET).unwrap();
    assert_eq!(type_at(&mut doc, "s", 0, 0, "x"), 1);
    assert_eq!(type_at(&mut doc, "s", 1, 0, "x"), 1);
    assert_eq!(text(&doc, "a2", "value"), "held");
    assert_eq!(type_at(&mut doc, "s", 1, 1, "y"), 0);
    // A place past the grid is no place.
    assert_eq!(type_at(&mut doc, "s", 7, 7, "z"), 0);
}

#[test]
fn a_fixed_or_disabled_spreadsheet_takes_nothing_typed() {
    for attr in ["fixed", "disabled"] {
        let src = format!(
            r#"<spreadsheet name="s" {attr} minNumRows="1" minNumColumns="2"><cell>a</cell></spreadsheet>
<text name="a1">$s.cellA1.text</text><text name="b1">$s.cellB1.text</text>"#
        );
        let mut doc = load(&src).unwrap();
        type_at(&mut doc, "s", 0, 0, "x");
        type_at(&mut doc, "s", 0, 1, "y");
        assert_eq!(text(&doc, "a1", "value"), "a", "{attr}");
        assert_eq!(text(&doc, "b1", "value"), "", "{attr}");
    }
}

/// `disabled` on a cell, or on the row it is written in, keeps a reader
/// from typing into the place it fills, and no other (INHERITANCE-1.4).
#[test]
fn a_disabled_cell_or_rows_cell_takes_nothing_typed() {
    let src = r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2">
  <row><cell disabled>q</cell><cell>r</cell></row>
  <row disabled><cell>u</cell></row>
</spreadsheet>
<text name="a1">$s.cellA1.text</text><text name="b1">$s.cellB1.text</text>
<text name="a2">$s.cellA2.text</text><text name="b2">$s.cellB2.text</text>"#;
    let mut doc = load(src).unwrap();
    type_at(&mut doc, "s", 0, 0, "x");
    type_at(&mut doc, "s", 0, 1, "y");
    type_at(&mut doc, "s", 1, 0, "z");
    type_at(&mut doc, "s", 1, 1, "w");
    assert_eq!(text(&doc, "a1", "value"), "q");
    assert_eq!(text(&doc, "b1", "value"), "y");
    assert_eq!(text(&doc, "a2", "value"), "u");
    assert_eq!(text(&doc, "b2", "value"), "w");
}

#[test]
fn a_reload_keeps_what_was_typed() {
    let mut doc = load(SHEET).unwrap();
    type_at(&mut doc, "s", 0, 1, "new");
    type_at(&mut doc, "s", 1, 2, "typed");
    let saved = doc.save_state();
    let mut fresh = load(SHEET).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(text(&fresh, "b1", "value"), "new");
    assert_eq!(text(&fresh, "c2", "value"), "typed");
}

/// A grid a repeat grows keeps what was typed at each place, by its row
/// and column, across the rebuild and a reload.
#[test]
fn a_grown_grid_keeps_what_was_typed() {
    const SRC: &str = r#"<setup><sequence name="q" from="1" to="$n"/></setup>
<mathInput name="n" prefill="2"/>
<spreadsheet name="s" minNumRows="1" minNumColumns="2">
  <repeat for="$q" valueName="v"><row><cell>$v</cell></row></repeat>
</spreadsheet>
<text name="b2">$s.cellB2.text</text>"#;
    let mut doc = load(SRC).unwrap();
    assert_eq!(doc.value("s", "numRows"), Some(2.0));
    type_at(&mut doc, "s", 1, 1, "kept");
    type_into(&mut doc, "n", "4");
    assert_eq!(doc.value("s", "numRows"), Some(4.0));
    assert_eq!(text(&doc, "b2", "value"), "kept");
    let saved = doc.save_state();
    let mut fresh = load(SRC).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(fresh.value("s", "numRows"), Some(4.0));
    assert_eq!(text(&fresh, "b2", "value"), "kept");
}

/// An extend may name a place's text by an index a repeat computes, an
/// extend written before or after the spreadsheet: the grid is made
/// before extends are planned (ADR 0134).
#[test]
fn an_extend_reads_a_place_by_an_index_from_a_repeat() {
    let mut doc = load(
        r#"<p name="p"><repeat for="1 2" indexName="i"><text extend="$s.cells[$i][2].text"/></repeat></p>
        <p name="q"><repeat for="1 2" indexName="i"><text extend="$s.cells[$i][3].text"/></repeat></p>
        <spreadsheet name="s"><repeat for="5 6" valueName="v"><row><cell>$v</cell><cell>x$v</cell></row></repeat></spreadsheet>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let shown = |doc: &Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(shown(&doc, "p"), "x5, x6");
    assert_eq!(type_at(&mut doc, "s", 1, 2, "y"), 0);
    assert_eq!(shown(&doc, "q"), "y");
}

/// A cell that extends another spreadsheet's cell by its address, in a
/// repeat: its contents are the place's, once the grids are made (the
/// measures-of-spread benchmark's `<cell extend="$B.cells[$i+2][2]"/>`).
#[test]
fn a_cell_extends_a_place_by_its_address() {
    let mut doc = load(
        r#"<spreadsheet name="d"><repeat for="1 2" indexName="i"><row><cell extend="$s.cells[$i+1][2]"/><cell fixed extend="$s.cellA1"/><cell extend="$s.cellC1"/></row></repeat></spreadsheet>
        <spreadsheet name="s"><row><cell>h</cell><cell>head</cell></row><repeat for="5 6" valueName="v"><row><cell>$v</cell><cell>x$v</cell></row></repeat></spreadsheet>
        <p name="p"><text extend="$d.cells[2][1].text"/> <text extend="$d.cellB1.text"/> <text extend="$d.cellC2.text"/></p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let shown = |doc: &Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(shown(&doc, "p").trim(), "x6 h");
    // It follows what is typed into the place it extends.
    assert_eq!(type_at(&mut doc, "s", 0, 2, "z"), 0);
    assert_eq!(shown(&doc, "p"), "x6 h z");
}

/// A cell, in a tabular or alone, draws what it holds, a list of texts
/// too: its math is not made of a text (CORE-REQUESTS row 121, as the
/// current core's `renderCommas` test).
#[test]
fn a_cell_holding_a_list_of_texts_draws_them() {
    let doc = load(
        r#"<choiceInput name="ci"><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
        <cell name="c">$ci.choiceTexts</cell>
        <tabular><row><cell name="d">$ci.choiceTexts</cell><cell name="e">2</cell></row></tabular>
        <number name="n">$e.number+1</number>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let shown = |p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(shown("c"), "yes, no, maybe");
    assert_eq!(shown("d"), "yes, no, maybe");
    assert_eq!(shown("n"), "3");
}

/// A cell's `prefill` is a text attribute, references and all, as the
/// current core's: a tabular's empty cell holds the text they show, and
/// its math and number are read from it. A reference in a layout
/// attribute boxes the cell, and a reference to it reads the missing
/// value (it tripped a debug assertion). A spreadsheet's are below
/// ([`a_prefill_from_a_reference_is_followed_until_typed_over`]).
#[test]
fn a_cells_prefill_may_hold_references() {
    let doc = load(
        r#"<text name="t1">hi</text><number name="k">3</number>
        <tabular><row><cell name="c" prefill="$t1 there"/><cell name="d" prefill="$k"/></row></tabular>
        <text name="x">$c.text</text><number name="n">$d.number+1</number>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let shown = |p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(shown("x"), "hi there");
    assert_eq!(shown("n"), "4");

    let doc = load(
        r#"<text name="a">left</text><tabular><row><cell name="c" hAlign="$a">B</cell></row></tabular>
        <text name="x">$c.text $c.hAlign</text>"#,
    )
    .unwrap();
    // An alignment may be a reference too (#4032): one that is no
    // alignment is read as not written.
    assert_eq!(doc.rendered_text(doc.resolve_path("x").unwrap()), "B start");
}

/// What is typed into a copied range lands on the source's places, a
/// cell's or a place's own, and typing into the source shows in the copy
/// (ADR 0134); a fixed cell refuses it through the copy too.
#[test]
fn typing_into_a_copied_range_changes_its_source() {
    let mut doc = load(
        r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2"><row><cell>a</cell><cell fixed>b</cell></row></spreadsheet>
<spreadsheet name="t"><cellBlock extend="$s.rangeA1B2"/></spreadsheet>
<text name="x">$s.cellA1 $t.cellA1 [$s.cellB2] [$t.cellB2]</text>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "x", "value"), "a a [] []");
    assert_eq!(type_at(&mut doc, "t", 0, 0, "p"), 0);
    assert_eq!(type_at(&mut doc, "t", 1, 1, "q"), 0);
    assert_eq!(text(&doc, "x", "value"), "p p [q] [q]");
    assert_eq!(type_at(&mut doc, "s", 0, 0, "r"), 0);
    assert_eq!(text(&doc, "x", "value"), "r r [q] [q]");
    // The source's fixed cell refuses it through the copy.
    assert_eq!(type_at(&mut doc, "t", 0, 1, "z"), 1);
    assert_eq!(text(&doc, "x", "value"), "r r [q] [q]");
}

#[test]
fn a_formulas_result_follows_what_is_typed() {
    let mut doc = load(
        r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2"><cell>2</cell><cell>=A1*3</cell></spreadsheet>
<text name="x">$s.evaluatedCellB1 $s.evaluatedCellA2</text>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "x", "value"), "6 ");
    assert_eq!(type_at(&mut doc, "s", 0, 0, "5"), 0);
    assert_eq!(text(&doc, "x", "value"), "15 ");
    // A formula typed at a place no cell fills is computed too.
    assert_eq!(type_at(&mut doc, "s", 1, 0, "=B1-A1"), 0);
    assert_eq!(text(&doc, "x", "value"), "15 10");
    assert_eq!(type_at(&mut doc, "s", 0, 0, "y"), 0);
    assert_eq!(text(&doc, "x", "value"), "#VALUE! #VALUE!");
}

const PREFILLED: &str = r#"<text name="t1">hello</text><number name="n1">5</number><boolean name="b1">true</boolean><math name="m1">x^2</math>
<spreadsheet name="s" minNumRows="2" minNumColumns="4"><row><cell prefill="$t1"/><cell prefill="$n1"/><cell prefill="$b1"/><cell prefill="$m1"/></row></spreadsheet>
<textInput name="ti" bindValueTo="$t1"/>
<text name="x">$s.cellA1 $s.cellB1 $s.cellC1 $s.cellD1</text>
<text name="y">$t1 $n1 $b1</text>"#;

#[test]
fn a_prefill_from_a_reference_is_followed_until_typed_over() {
    let mut doc = load(PREFILLED).unwrap();
    assert_eq!(text(&doc, "x", "value"), "hello 5 true x²");
    assert_eq!(type_at(&mut doc, "s", 0, 1, "ab"), 0);
    assert_eq!(text(&doc, "x", "value"), "hello ab true x²");
    // What it references is as it was.
    assert_eq!(text(&doc, "y", "value"), "hello 5 true");
    // Typed over, a cell no longer follows its prefill; one not typed
    // over does.
    assert_eq!(type_at(&mut doc, "s", 0, 0, ""), 0);
    assert_eq!(text(&doc, "x", "value"), " ab true x²");
    // A reload keeps what was typed (SAVING-2.1).
    let saved = doc.save_state();
    let mut fresh = load(PREFILLED).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(text(&fresh, "x", "value"), " ab true x²");
}

/// A cell read as a point (`pointsInCells`, #2970): a tuple of two its
/// coordinates, by any address a cell has; anything else the
/// blank (VALUES-1.3, #4592).
#[test]
fn the_cells_read_as_points() {
    let doc = load(
        r#"<spreadsheet name="s" minNumRows="1" minNumColumns="1">
          <row><cell>(1,2)</cell><cell>3</cell></row>
          <row><cell>(3,4)</cell></row>
        </spreadsheet>
        <p name="p">$s.pointsInCellA1 $s.pointsInCells[2][1] $s.pointsInRows[1][1] $s.pointsInColumns[1][2] $s.pointsInColumn1[2]</p>
        <p name="q">$s.pointsInCellB1</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let shows = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shows("p"), "(1, 2) (3, 4) (1, 2) (3, 4) (3, 4)");
    assert_eq!(shows("q"), "＿");
}

/// A list made from one place read as a point holds that point, by any
/// address a place has (spreadsheet.points-in-cells).
#[test]
fn a_list_of_one_place_read_as_a_point() {
    let mut doc = load(
        r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2">
          <row><cell>(1,2)</cell><cell>3</cell></row>
          <row><cell>(3,4)</cell><cell>(5,6)</cell></row>
        </spreadsheet><mathInput name="n" prefill="1"/>
        <p name="p"><pointList extend="$s.pointsInCellA2"/> <pointList extend="$s.pointsInCells[2][1]"/></p>
        <p name="q"><pointList extend="$s.pointsInCellB1"/></p>
        <p name="r"><pointList name="l" extend="$s.pointsInRow2[$n]"/> $l[1].x</p>"#,
    )
    .unwrap();
    let shows =
        |doc: &cells_core::Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shows(&doc, "p"), "(3, 4) (3, 4)");
    assert_eq!(shows(&doc, "q"), "＿");
    assert_eq!(shows(&doc, "r"), "(3, 4) 3");
    let n = doc.resolve_path("n").unwrap();
    let two = doc.parse_math_for(n, "2").unwrap();
    doc.act(n, "updateImmediateValue", &[two]);
    doc.act(n, "updateValue", &[]);
    assert_eq!(shows(&doc, "r"), "(5, 6) 5");
}

/// A spreadsheet in a copy of what holds it has places of its own
/// (COPIES-1.1): what was typed in it went to the original's. One in an
/// extend shares them.
#[test]
fn a_spreadsheet_in_a_copied_group_or_module_is_its_own() {
    let shown = |doc: &Document| doc.rendered_text(doc.resolve_path("q").unwrap());
    for tag in ["group", "module"] {
        for (link, typed, both) in [
            ("copy", "1||7|8", "9||7|8"),
            ("extend", "7|8|7|8", "9|8|9|8"),
        ] {
            let mut doc = load(&format!(
                r#"<{tag} name="h"><spreadsheet name="v"><row><cell name="c">1</cell></row></spreadsheet></{tag}>
                   <{tag} {link}="$h" name="w"/>
                   <p name="q">$h.c.text|$h.v.cellA2.text|$w.c.text|$w.v.cellA2.text</p>"#
            ))
            .unwrap();
            assert_eq!(shown(&doc), "1||1|", "{tag} {link}");
            assert_eq!(type_at(&mut doc, "w.v", 0, 0, "7"), 0);
            assert_eq!(type_at(&mut doc, "w.v", 1, 0, "8"), 0);
            assert_eq!(shown(&doc), typed, "{tag} {link}");
            assert_eq!(type_at(&mut doc, "h.v", 0, 0, "9"), 0);
            assert_eq!(shown(&doc), both, "{tag} {link}");
            let state = doc.save_state();
            doc.restore_state(&state).unwrap();
            assert_eq!(shown(&doc), both, "{tag} {link}, reloaded");
        }
    }
}

/// What a copied group holds reads the copy's own spreadsheet: a formula,
/// a reference to a place, and an extend of the spreadsheet beside it.
#[test]
fn what_reads_a_spreadsheet_in_a_copy_reads_the_copys() {
    let mut doc = load(
        r#"<group name="h"><spreadsheet name="v" minNumRows="3"><row><cell name="c">1</cell><cell>=A1+4</cell></row></spreadsheet>
             <spreadsheet name="u" extend="$v"/><text name="z">$v.cellA1.text</text></group>
           <group copy="$h" name="w"/><group copy="$w" name="x"/>
           <p name="q">$h.z,$h.v.evaluatedCellB1.text|$w.z,$w.v.evaluatedCellB1.text|$x.z,$x.v.evaluatedCellB1.text</p>"#,
    )
    .unwrap();
    let shown = |doc: &Document| doc.rendered_text(doc.resolve_path("q").unwrap());
    assert_eq!(shown(&doc), "1,5|1,5|1,5");
    assert_eq!(type_at(&mut doc, "w.u", 0, 0, "7"), 0);
    assert_eq!(shown(&doc), "1,5|7,11|1,5");
}

/// A copy of a group that holds a spreadsheet and an extend or copy of one
/// of its cells was refused: its extend shows the copy's own spreadsheet,
/// and its copy of a cell stays as it was made.
#[test]
fn a_copied_group_with_a_spreadsheet_and_a_cell_of_it() {
    for (link, typed) in [("copy", "1,,2|7,8,2|1,,2"), ("extend", "7,8,2|7,8,2|7,8,2")] {
        let mut doc = load(&format!(
            r#"<group name="h"><spreadsheet name="v"><row><cell>1</cell><cell>2</cell></row></spreadsheet>
                 <cell extend="$v.cellA1" name="d"/><cell extend="$v.cellA2" name="e"/><cell copy="$v.cellB1" name="f"/></group>
               <group {link}="$h" name="w"/><group {link}="$w" name="x"/>
               <p name="q">$h.d.text,$h.e.text,$h.f.text|$w.d.text,$w.e.text,$w.f.text|$x.d.text,$x.e.text,$x.f.text</p>"#
        ))
        .unwrap();
        let shown = |doc: &Document| doc.rendered_text(doc.resolve_path("q").unwrap());
        assert_eq!(shown(&doc), "1,,2|1,,2|1,,2", "{link}");
        assert_eq!(type_at(&mut doc, "w.v", 0, 0, "7"), 0);
        assert_eq!(type_at(&mut doc, "w.v", 1, 0, "8"), 0);
        assert_eq!(shown(&doc), typed, "{link}");
        let state = doc.save_state();
        doc.restore_state(&state).unwrap();
        assert_eq!(shown(&doc), typed, "{link}, reloaded");
    }
}

/// `$c.number` is NaN where the cell's math has none, a blank's too, as a
/// math's and a text's are (math.number, text.properties); it was a blank.
/// A number computed from the blank cell is still a blank (VALUES-2.3).
#[test]
fn the_number_of_a_blank_cell_is_nan() {
    let mut doc = load(
        r#"<mathInput name="mi"/><spreadsheet name="s" minNumRows="2" minNumColumns="3">
<row><cell name="a"/><cell name="b">x(</cell><cell name="c"><math/></cell></row>
<row><cell name="d">$mi</cell><cell name="e">5</cell></row></spreadsheet>
<cell name="f"/><cell name="g"><math>2+1</math></cell>
<p name="p">$a.number|$b.number|$c.number|$d.number|$e.number|$f.number|$g.number|$s.cellA1.number|$s.cellC2.number|$s.cellB2.number</p>
<p name="q"><number>$s.cellA1+1</number>|<number>$s.cellC2+1</number>|<number>$s.cellA2+1</number>|<number>$s.cellA2</number></p>"#,
    )
    .unwrap();
    let shown = |doc: &Document, p: &str| doc.rendered_text(doc.resolve_path(p).unwrap());
    assert_eq!(shown(&doc, "p"), "NaN|NaN|NaN|NaN|5|NaN|3|NaN|NaN|5");
    assert_eq!(shown(&doc, "q"), "＿|＿|＿|＿");
    type_into(&mut doc, "mi", "4");
    assert_eq!(shown(&doc, "p"), "NaN|NaN|NaN|4|5|NaN|3|NaN|NaN|5");
    assert_eq!(shown(&doc, "q"), "＿|＿|5|4");
}

/// A cell's coordinates may be letters, shown as a point's are, and a list
/// may be made from the points of the row or column an index names
/// (spreadsheet.points-in-cells, #2970).
#[test]
fn points_with_letters_and_the_points_of_an_indexed_row() {
    let mut doc = load(
        r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2">
          <row><cell>(x,q)</cell><cell>(1,2)</cell></row>
          <row><cell>hi</cell><cell>(3,4)</cell></row>
        </spreadsheet>
        <mathInput name="n" prefill="1"/>
        <p name="p">$s.pointsInCellA1</p>
        <p name="q"><pointList extend="$s.pointsInCells"/></p>
        <p name="r"><pointList extend="$s.pointsInRows[$n]"/></p>
        <p name="c"><pointList extend="$s.pointsInColumns[$n]"/></p>"#,
    )
    .unwrap();
    let shows =
        |doc: &cells_core::Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shows(&doc, "p"), "(x, q)");
    assert_eq!(shows(&doc, "q"), "(x, q), (1, 2), ＿, (3, 4)");
    assert_eq!(shows(&doc, "r"), "(x, q), (1, 2)");
    assert_eq!(shows(&doc, "c"), "(x, q), ＿");
    let n = doc.resolve_path("n").unwrap();
    let two = doc.parse_math_for(n, "2").unwrap();
    doc.act(n, "updateImmediateValue", &[two]);
    doc.act(n, "updateValue", &[]);
    assert_eq!(shows(&doc, "r"), "＿, (3, 4)");
    assert_eq!(shows(&doc, "c"), "(1, 2), (3, 4)");
}

/// Such a list drawn in a graph is shown in a paragraph by a reference as
/// the points it holds (#2970).
#[test]
fn a_graphs_list_of_a_cells_point_is_shown_in_a_paragraph() {
    let doc = load(
        r#"<spreadsheet name="s" minNumRows="2" minNumColumns="2">
          <row><cell>(x,q)</cell><cell>(1,2)</cell></row>
        </spreadsheet><mathInput name="n" prefill="2"/>
        <graph><pointList name="l" extend="$s.pointsInCellB1"/>
          <pointList name="k" extend="$s.pointsInRow1[$n]"/>
          <pointList name="m" extend="$s.pointsInCells"/></graph>
        <p name="p">$l</p><p name="q">$k</p><p name="r">$m</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let shows = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shows("p"), "(1, 2)");
    assert_eq!(shows("q"), "(1, 2)");
    assert_eq!(shows("r"), "(x, q), (1, 2), ＿, ＿");
}

/// A list of the points of the row or column an index names holds one blank
/// while the index names none, as the current core does (#2970).
#[test]
fn an_index_that_names_no_row_gives_one_blank() {
    let mut doc = load(
        r#"<spreadsheet name="s" minNumRows="3" minNumColumns="2">
          <row><cell>(1,2)</cell><cell>(3,4)</cell></row>
        </spreadsheet><mathInput name="n"/>
        <p name="r"><pointList name="l" extend="$s.pointsInRows[$n]"/></p>
        <p name="c"><pointList name="m" extend="$s.pointsInColumns[$n]"/></p>
        <p name="k">$l.numItems $m.numItems</p>
        <p name="w"><pointList extend="$s.pointsInRows[$n]">(7,8)</pointList></p>
        <p name="two"><pointList extend="$s.pointsInRows[1]"/></p>"#,
    )
    .unwrap();
    let shows =
        |doc: &cells_core::Document, n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    let n = doc.resolve_path("n").unwrap();
    for (typed, r, c, k, w) in [
        ("", "＿", "＿", "1 1", "＿, (7, 8)"),
        (
            "1",
            "(1, 2), (3, 4)",
            "(1, 2), ＿, ＿",
            "2 3",
            "(1, 2), (3, 4), (7, 8)",
        ),
        ("4", "＿", "＿", "1 1", "＿, (7, 8)"),
        ("0", "＿", "＿", "1 1", "＿, (7, 8)"),
    ] {
        if !typed.is_empty() {
            let v = doc.parse_math_for(n, typed).unwrap();
            doc.act(n, "updateImmediateValue", &[v]);
            doc.act(n, "updateValue", &[]);
        }
        assert_eq!(shows(&doc, "r"), r, "{typed}");
        assert_eq!(shows(&doc, "c"), c, "{typed}");
        assert_eq!(shows(&doc, "k"), k, "{typed}");
        assert_eq!(shows(&doc, "w"), w, "{typed}");
        assert_eq!(shows(&doc, "two"), "(1, 2), (3, 4)");
    }
}

/// A cell an extend with rows of its own shares is computed in the source,
/// and the extend's own formulas read that value; a copy's cells are its
/// own (spreadsheet.extend, #4026).
#[test]
fn a_shared_cells_formula_is_computed_in_the_source() {
    let src = |how: &str| {
        format!(
            r#"<spreadsheet name="s" minNumRows="1" minNumColumns="2"><row><cell name="c">1</cell><cell>=SUM(A1:A9)</cell></row></spreadsheet>
<spreadsheet name="t" {how}="$s"><row><cell>10</cell><cell>=A1+B1</cell></row></spreadsheet>
<spreadsheet name="u" extend="$t"><row><cell>100</cell><cell>=SUM(A1:B2)</cell></row></spreadsheet>
<text name="x">$s.evaluatedCellB1 $t.evaluatedCellB1 $t.evaluatedCellB2 $u.evaluatedCellB1 $u.evaluatedCellB3</text>"#
        )
    };
    let mut doc = load(&src("extend")).unwrap();
    assert_eq!(text(&doc, "x", "value"), "1 1 2 1 14");
    assert_eq!(type_at(&mut doc, "t", 0, 0, "5"), 0);
    assert_eq!(text(&doc, "x", "value"), "5 5 10 5 30");
    let mut doc = load(&src("copy")).unwrap();
    assert_eq!(text(&doc, "x", "value"), "1 11 12 11 34");
    assert_eq!(type_at(&mut doc, "t", 0, 0, "5"), 0);
    assert_eq!(text(&doc, "x", "value"), "1 15 20 15 50");
}
