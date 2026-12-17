//! `<orbitalDiagramInput>`: an orbital diagram a student builds, row by
//! row, box by box and arrow by arrow, as the current core's
//! `OrbitalDiagramInput.js`.
//!
//! What it holds is a fixed grid of essential cells (ADR 0094's input
//! state, capped as a list is, ADR 0041 decision 2): [`MAX_ROWS`] rows of
//! a label (a string id), how many boxes, and the arrows in each of up to
//! [`MAX_BOXES`] boxes, a box's arrows one base-27 digit of a number
//! ([`box_code`], [`pack`]: an element has fewer than 256 cells), and how
//! many of the rows are live. An action writes those cells, so adding a row or a box
//! changes no structure; the diagram (`value`, `rows`) is made from them
//! in the tick. The current core's limits are the grid's: 20 rows, 17
//! boxes a row, 3 arrows a box.

use super::chem;
use crate::ActionView;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::program::MISSING;
use crate::sym::Chem;
use crate::sym::chemistry::{
    MAX_ARROWS, MAX_BOXES, MAX_ROWS, ROW_CELLS, arrows, box_code, diagram_of_sugar, diagram_rows,
    empty_diagram, pack, sugar_pieces, unpack,
};
use crate::tick::Request;

component! {
    /// `<orbitalDiagramInput prefill="(u,d) (u)" prefillLabel="1s 2s"/>`:
    /// its `value` is the diagram as an `<orbitalDiagram>` holds it, the
    /// first row first, and `rows` the same rows the last first, as they
    /// are drawn. A student adds and removes rows, boxes and arrows, and
    /// names a row, by its actions, each on the selected row (or the top
    /// one) and the selected box (or the last one), as the current core's.
    tags: ["orbitalDiagramInput"],
    flags: [copyable],
    reads_as: OrbitalDiagram,
    text: Text(value),
    needs: Label,
    default_prop: value,
    sequence: [grid] quiet [grid] written [grid],
    props {
        value: by_planner { text, rendered },
        rows: by_planner { text, rendered },
        numRows: by_planner { written_by_action, read_by_action },
        // The row's place in `value`, from 1 (the bottom row as drawn);
        // 0 for none.
        selectedRowIndex: by_planner { written_by_action, rendered, read_by_action },
        // From 1 in the selected row; 0 for none.
        selectedBoxIndex: by_planner { written_by_action, rendered, read_by_action },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
    }
    attributes {
        prefill: Text,
        prefillLabel: Text,
    }
    actions {
        addRow: add_row,
        removeRow: remove_row,
        addBox: add_box,
        removeBox: remove_box,
        addUpArrow: add_up_arrow,
        addDownArrow: add_down_arrow,
        removeArrow: remove_arrow,
        updateRowText: update_row_text,
        selectRow: select_row,
        selectBox: select_box,
        setDiagram: set_diagram,
    }
    params { NUM_ROWS, SELECTED_ROW, SELECTED_BOX }
    children: None,
    planner: Plan(plan),
}

/// How many cells the grid holds.
const GRID: usize = MAX_ROWS * ROW_CELLS;

/// One row as an action reads and writes it: its label (a string id,
/// missing for none) and its boxes' codes ([`box_code`]).
#[derive(Debug, Clone, PartialEq)]
struct Row {
    label: f64,
    boxes: Vec<f64>,
}

impl Row {
    /// An empty row, unlabeled.
    fn empty() -> Self {
        Row {
            label: MISSING,
            boxes: Vec::new(),
        }
    }

    /// The row's cells, as the grid holds them.
    fn cells(&self) -> Vec<f64> {
        let mut cells = vec![self.label, self.boxes.len() as f64];
        cells.extend(pack(&self.boxes));
        cells
    }

    /// The row the grid cells `cells` hold.
    fn of(cells: &[f64]) -> Self {
        let n = whole(cells[1]).min(MAX_BOXES);
        let mut boxes = unpack(&cells[2..ROW_CELLS]);
        boxes.truncate(n);
        Row {
            label: cells[0],
            boxes,
        }
    }
}

/// The rows it starts with: its `prefill` (rows of boxes as an
/// `<orbitalDiagram>`'s text writes them), each named by its
/// `prefillLabel` where that names it; one empty row without one. Rows,
/// boxes and arrows past the grid's are dropped.
fn prefilled(attrs: &Attrs) -> Vec<(String, Vec<String>)> {
    let pieces = sugar_pieces(attrs.prefill.as_deref().unwrap_or(""));
    let labels: Vec<String> = attrs
        .prefillLabel
        .as_deref()
        .unwrap_or("")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    let diagram = if pieces.is_empty() {
        empty_diagram()
    } else {
        diagram_of_sugar(&pieces, &labels)
    };
    let mut rows = diagram_rows(&diagram).unwrap_or_default();
    rows.truncate(MAX_ROWS);
    for (_, boxes) in &mut rows {
        boxes.truncate(MAX_BOXES);
        for b in boxes.iter_mut() {
            b.truncate(MAX_ARROWS);
        }
    }
    rows
}

/// The grid's essential cells, its prefill in them; `value` and `rows`
/// the diagram of the live rows.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let rows = prefilled(&attrs);
    let mut cells = Vec::with_capacity(GRID);
    for r in 0..MAX_ROWS {
        let at = |j: usize| GivenId::Attr(attr::prefill, (r * ROW_CELLS + j) as u32);
        let (label, row) = match rows.get(r) {
            Some((label, boxes)) => {
                let row = Row {
                    label: MISSING,
                    boxes: boxes.iter().map(|a| box_code(a)).collect(),
                };
                (label.as_str(), row)
            }
            None => ("", Row::empty()),
        };
        for (j, v) in row.cells().into_iter().enumerate() {
            cells.push(if j == 0 && !label.is_empty() {
                Wire::given_text(at(0), ctx.intern(label))
            } else {
                Wire::given(at(j), v)
            });
        }
    }
    let mut wiring = ElemWiring::with_list(ComponentType::OrbitalDiagramInput, GRID);
    wiring.set_sequence("grid", cells);
    let grid = wiring.sequence_ports("grid");
    let at = Props::PORTS;
    let mut args = vec![at.numRows];
    for row in grid.chunks(ROW_CELLS) {
        args.push(wiring.hidden(Source::computed(chem(Chem::DiagramRow), row.to_vec())));
    }
    wiring.set_planned(Planned {
        value: Wire::computed(chem(Chem::Diagram { reversed: false }), args.clone()),
        rows: Wire::computed(chem(Chem::Diagram { reversed: true }), args),
        numRows: Wire::param(param::NUM_ROWS, rows.len() as f64),
        selectedRowIndex: Wire::param(param::SELECTED_ROW, 0.0),
        selectedBoxIndex: Wire::param(param::SELECTED_BOX, 0.0),
    });
    Ok(wiring)
}

/// A count or an index read from a cell: a whole number, at least 0.
fn whole(x: f64) -> usize {
    if x.is_finite() && x > 0.0 {
        x.round() as usize
    } else {
        0
    }
}

/// What an action reads of the input: its live rows, in `value`'s order,
/// and the selections.
struct State {
    /// The live rows.
    rows: Vec<Row>,
    /// The selected row, its place in `value` from 1; 0 for none.
    row: usize,
    /// The selected box, from 1; 0 for none.
    box_index: usize,
}

impl State {
    fn of(view: &ActionView<'_>) -> Self {
        let at = Props::AT;
        let n = whole(view.value(at.numRows)).clamp(1, MAX_ROWS);
        let grid = view.sequence(0);
        State {
            rows: grid.chunks(ROW_CELLS).take(n).map(Row::of).collect(),
            row: whole(view.value(at.selectedRowIndex)),
            box_index: whole(view.value(at.selectedBoxIndex)),
        }
    }

    /// The row an action changes, by its place in `value`: the selected
    /// one, else the last (the top one as drawn).
    fn active(&self) -> usize {
        let n = self.rows.len();
        match self.row {
            0 => n - 1,
            k => (k - 1).min(n - 1),
        }
    }

    /// The box an action on the active row changes: the selected one, else
    /// the last; none past the row's boxes.
    fn active_box(&self) -> Option<usize> {
        let c = self.rows[self.active()].boxes.len();
        match self.box_index {
            0 => c.checked_sub(1),
            k => (k <= c).then(|| k - 1),
        }
    }
}

/// Requests writing `new`, the live rows after an action, over `old`,
/// those before: each grid cell that changes, and how many rows are live.
fn write_rows(view: &ActionView<'_>, old: &[Row], new: &[Row]) -> Vec<Request> {
    let ty = ComponentType::OrbitalDiagramInput;
    let n_props = ty.prop_defs().len() + ty.shape().list_props(GRID);
    let start = ty.sequence_slots(n_props, 0).start;
    let mut out = Vec::new();
    for (r, row) in new.iter().enumerate() {
        let before = old.get(r).map(Row::cells);
        for (j, v) in row.cells().into_iter().enumerate() {
            let same = before
                .as_ref()
                .is_some_and(|b| b[j] == v || (b[j].is_nan() && v.is_nan()));
            if !same {
                out.push(view.request(start + r * ROW_CELLS + j, v));
            }
        }
    }
    if new.len() != old.len() {
        out.push(view.request(Props::AT.numRows, new.len() as f64));
    }
    out
}

/// Requests clearing the selections asked for that are made.
fn deselect(view: &ActionView<'_>, s: &State, row: bool, box_index: bool) -> Vec<Request> {
    let at = Props::AT;
    let mut out = Vec::new();
    if row && s.row != 0 {
        out.push(view.request(at.selectedRowIndex, 0.0));
    }
    if box_index && s.box_index != 0 {
        out.push(view.request(at.selectedBoxIndex, 0.0));
    }
    out
}

/// `addRow`: an empty row on top, up to the grid's; neither row nor box
/// selected after.
fn add_row(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let s = State::of(view);
    let mut rows = s.rows.clone();
    if rows.len() < MAX_ROWS {
        rows.push(Row::empty());
    }
    let mut out = write_rows(view, &s.rows, &rows);
    out.extend(deselect(view, &s, true, true));
    out
}

/// `removeRow`: the active row, but never the last one left; neither row
/// nor box selected after.
fn remove_row(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let s = State::of(view);
    let mut rows = s.rows.clone();
    if rows.len() > 1 {
        rows.remove(s.active());
    }
    let mut out = write_rows(view, &s.rows, &rows);
    out.extend(deselect(view, &s, true, true));
    out
}

/// `addBox`: an empty box at the end of the active row, up to the grid's;
/// no box selected after, where a row is.
fn add_box(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let s = State::of(view);
    let mut rows = s.rows.clone();
    let row = &mut rows[s.active()];
    if row.boxes.len() < MAX_BOXES {
        row.boxes.push(0.0);
    }
    let mut out = write_rows(view, &s.rows, &rows);
    out.extend(deselect(view, &s, false, s.row != 0));
    out
}

/// `removeBox`: the active box; no box selected after.
fn remove_box(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let s = State::of(view);
    let mut rows = s.rows.clone();
    if let Some(b) = s.active_box() {
        rows[s.active()].boxes.remove(b);
    }
    let mut out = write_rows(view, &s.rows, &rows);
    out.extend(deselect(view, &s, false, true));
    out
}

/// The active box's arrows changed by `change`, when there is a box.
fn arrows_changed(view: &ActionView<'_>, change: impl FnOnce(&mut String)) -> Vec<Request> {
    let s = State::of(view);
    let Some(b) = s.active_box() else {
        return Vec::new();
    };
    let mut rows = s.rows.clone();
    let code = &mut rows[s.active()].boxes[b];
    let mut a = arrows(*code);
    change(&mut a);
    *code = box_code(&a);
    write_rows(view, &s.rows, &rows)
}

/// `addUpArrow`: an up arrow after the active box's, up to three.
fn add_up_arrow(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    arrows_changed(view, |a| add_arrow(a, 'U'))
}

/// `addDownArrow`: a down arrow after the active box's, up to three.
fn add_down_arrow(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    arrows_changed(view, |a| add_arrow(a, 'D'))
}

/// `arrow` after those of `a`, when it holds fewer than three.
fn add_arrow(a: &mut String, arrow: char) {
    if a.len() < MAX_ARROWS {
        a.push(arrow);
    }
}

/// `removeArrow`: the active box's last arrow.
fn remove_arrow(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    arrows_changed(view, |a| {
        a.pop();
    })
}

/// `updateRowText`: the active row's label, the string id its argument
/// is (the caller interns the text, as a renderer's write of a text
/// does).
fn update_row_text(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let Some(&id) = args.first() else {
        return Vec::new();
    };
    let s = State::of(view);
    let mut rows = s.rows.clone();
    rows[s.active()].label = id;
    write_rows(view, &s.rows, &rows)
}

/// `setDiagram`: the whole diagram, as the core API's request for its
/// `value` writes it (ADR 0120, Decision 4): `args` the number of rows,
/// then each row, the first (the bottom one as drawn) first, as its label
/// (a string id), its number of boxes and their codes ([`box_code`]). A
/// diagram the arguments do not spell out whole (too few of them, a count
/// that is no whole number, rows or boxes past the grid's) changes
/// nothing, and a code past [`MAX_ARROWS`] arrows is cut to them. A
/// selection that no longer names a row or a box is cleared.
fn set_diagram(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let count = |x: Option<&f64>, max: usize| -> Option<usize> {
        let &x = x?;
        (x.fract() == 0.0 && x >= 0.0 && x <= max as f64).then_some(x as usize)
    };
    let Some(n) = count(args.first(), MAX_ROWS).filter(|&n| n >= 1) else {
        return Vec::new();
    };
    let largest = 3f64.powi(MAX_ARROWS as i32);
    let mut rows = Vec::with_capacity(n);
    let mut at = 1;
    for _ in 0..n {
        let label = match args.get(at) {
            Some(&id) => id,
            None => return Vec::new(),
        };
        let Some(nb) = count(args.get(at + 1), MAX_BOXES) else {
            return Vec::new();
        };
        let Some(codes) = args.get(at + 2..at + 2 + nb) else {
            return Vec::new();
        };
        if codes
            .iter()
            .any(|&c| c.fract() != 0.0 || c < 0.0 || c >= largest)
        {
            return Vec::new();
        }
        rows.push(Row {
            label,
            boxes: codes.to_vec(),
        });
        at += 2 + nb;
    }
    if at != args.len() {
        return Vec::new();
    }
    let s = State::of(view);
    let mut out = write_rows(view, &s.rows, &rows);
    let row_gone = s.row > rows.len();
    let box_gone = s.box_index != 0
        && (row_gone || {
            let k = if s.row == 0 { rows.len() } else { s.row };
            s.box_index > rows[k - 1].boxes.len()
        });
    out.extend(deselect(view, &s, row_gone, box_gone));
    out
}

/// `selectRow`: the row its argument names, rounded to one of the rows or
/// 0; 0 for an argument that is no number.
fn select_row(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let s = State::of(view);
    let index = match args.first() {
        Some(x) if x.is_finite() => x.round().clamp(0.0, s.rows.len() as f64),
        _ => 0.0,
    };
    vec![view.request(Props::AT.selectedRowIndex, index)]
}

/// `selectBox`: the box its argument names, rounded, at least 0; 0 for an
/// argument that is no number.
fn select_box(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let index = match args.first() {
        Some(x) if x.is_finite() => x.round().max(0.0),
        _ => 0.0,
    };
    vec![view.request(Props::AT.selectedBoxIndex, index)]
}

#[cfg(all(test, feature = "testing"))]
#[path = "orbital_diagram_input.spec.rs"]
mod spec;
