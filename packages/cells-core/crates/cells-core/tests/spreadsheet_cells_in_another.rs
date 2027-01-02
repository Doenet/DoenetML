//! Cells of a spreadsheet read by another component: one by reference in
//! another spreadsheet (`$s.cells[1][$n]`), and the cells once their
//! formulas are computed, one or a whole row, column or range
//! (`spreadsheet.evaluated-cells`: "Its entries are cells", #2970).

mod common;

use cells_core::testing::test_utils::load;
use common::{text, type_into};

const SHEET: &str = r#"<spreadsheet name="s" minNumRows="3" minNumColumns="3">
      <row><cell>1</cell><cell>2</cell><cell>=A1+B1</cell></row>
      <row><cell>D</cell><cell>5</cell><cell>F</cell></row>
      <row><cell>F</cell><cell>=B1+B2</cell><cell>I</cell></row>
    </spreadsheet>"#;

/// What `p` shows with `n` blank, then each of 1 to 4.
fn shown(rest: &str) -> Vec<String> {
    let mut doc = load(&format!(r#"{SHEET}<mathInput name="n"/>{rest}"#)).unwrap();
    let mut seen = vec![text(&doc, "p")];
    for n in ["1", "2", "3", "4"] {
        type_into(&mut doc, "n", n);
        seen.push(text(&doc, "p"));
    }
    seen
}

#[test]
fn a_cell_extends_an_evaluated_cell() {
    let mut doc = load(&format!(
        r#"{SHEET}<setup><cell extend="$s.evaluatedCellC1" name="a"/><cell extend="$s.evaluatedRows[3][2]" name="b"/></setup><p name="p">$a.text $a.number $b.text $s.cellC1.text</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "3 3 7 =A1+B1");
    // It follows what a formula reads.
    let s = doc.resolve_path("s").unwrap();
    let typed = doc.typed_text("4");
    doc.act(s, "onChange", &[0.0, 0.0, typed]);
    assert_eq!(text(&doc, "p"), "6 6 7 =A1+B1");
}

#[test]
fn a_spreadsheet_holds_one_cell_of_another_by_reference() {
    for (cells, want) in [
        (
            "cells",
            [
                "[＿] [] 0",
                "[1] [] 1",
                "[2] [] 1",
                "[=A1+B1] [] 1",
                "[＿] [] 0",
            ],
        ),
        (
            "evaluatedRows",
            ["[＿] [] 0", "[1] [] 1", "[2] [] 1", "[3] [] 1", "[＿] [] 0"],
        ),
    ] {
        let seen = shown(&format!(
            r#"<spreadsheet name="t" minNumRows="0" minNumColumns="0">$s.{cells}[1][$n]</spreadsheet><p name="p">[$t.cellA1.text] [] $t.numColumns</p>"#
        ));
        assert_eq!(seen, want, "{cells}");
    }
}

#[test]
fn a_spreadsheet_holds_a_whole_row_column_or_range_evaluated() {
    let seen = shown(
        r#"<spreadsheet name="t" minNumRows="0" minNumColumns="0">$s.evaluatedRows[$n]</spreadsheet><p name="p">[$t.cellA1.text] [$t.evaluatedCellC1.text]</p>"#,
    );
    assert_eq!(
        seen,
        ["[＿] [＿]", "[1] [3]", "[D] [F]", "[F] [I]", "[＿] [＿]"]
    );
    let doc = load(&format!(
        r#"{SHEET}<spreadsheet name="t" minNumRows="0" minNumColumns="0">$s.evaluatedRow1 $s.evaluatedRangeB1B3</spreadsheet><p name="p">[$t.cellC1.text] [$t.cellA4.text]</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "[3] [7]");
}
