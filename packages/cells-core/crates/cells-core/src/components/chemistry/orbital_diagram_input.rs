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
use crate::components::define::*;
use crate::components::{ComponentType, OrRef};
use crate::error::Result;
use crate::program::{MISSING, VecOp};
use crate::sym::Chem;
use crate::sym::chemistry::{
    MAX_ARROWS, MAX_BOXES, MAX_ROWS, ROW_CELLS, arrows, box_code, diagram_of_sugar, grid_rows,
    pack, row_json, sugar_pieces, unpack,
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
    flags: [copyable, worked],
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
        // Whether the grid is its own: 0 while it follows a prefill that
        // can change, 1 once a reader changed it.
        entered: by_planner { read_by_action, unnamed },
        // The text of the `<orbitalDiagram>` it is bound to, which an
        // action writes whole; no value where it is bound to none.
        boundText: by_planner { text, written_by_action, read_by_action, private },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
    }
    attributes {
        // Rows of boxes, as an `<orbitalDiagram>`'s text writes them, or a
        // reference to a diagram, followed until a reader changes it.
        prefill: Content,
        prefillLabel: TextOrRef,
        // The diagram it holds, an `<orbitalDiagram>`'s or another input's
        // (INTERACTION-1.1), as the one reference written as its child does
        // (`Dast::write_matrix_input_children`).
        bindValueTo: Ref,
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
    }
    params { NUM_ROWS, SELECTED_ROW, SELECTED_BOX, ENTERED }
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

/// The diagram it starts with.
enum Prefill {
    /// One the load knows.
    Known(String),
    /// One it reads, whose text this is.
    Read(Source),
}

/// The diagram it starts with: its `prefill` (rows of boxes as an
/// `<orbitalDiagram>`'s text writes them, or the diagram it names), one
/// empty row without one.
fn prefilled(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) -> Result<Prefill> {
    let nothing = || Prefill::Known(diagram_of_sugar(&[], None));
    Ok(match attrs.prefill.as_ref().map(|v| &v.value) {
        None | Some(ChildValue::Blank) => nothing(),
        Some(ChildValue::Text { text, .. }) => {
            let pieces = sugar_pieces(text);
            // An entry that is no box: an error at the prefill, read as
            // not written (DIAGNOSTICS-2.8, #5234).
            match crate::sym::chemistry::sugar_entry_no_box(&pieces) {
                Some(entry) => {
                    let message = format!(
                        "`prefill` can't hold `{entry}`, so it is ignored. Each box is `u`, `d`, `e` or arrows such as `ud`."
                    );
                    let args = [
                        ("attribute", "prefill".to_string()),
                        ("value", entry),
                        ("wanted", "orbitalBox".to_string()),
                    ];
                    ctx.error_at_attribute("prefill", "cells-bad-attribute-value", &message, &args);
                    nothing()
                }
                None => Prefill::Known(diagram_of_sugar(&pieces, None)),
            }
        }
        Some(ChildValue::Reference(p)) => {
            let p = *p;
            match known_diagram(ctx, p) {
                Some(diagram) => Prefill::Known(diagram),
                None => Prefill::Read(read_diagram(ctx, p)?),
            }
        }
        Some(ChildValue::Math) => return Err(unsupported_prefill()),
    })
}

/// The text of the diagram reference `p` names, which may change: another
/// diagram's or orbital diagram input's, or an atom's `orbitalDiagram`.
fn read_diagram(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Source> {
    match ctx.reference_type(p)? {
        Some(ComponentType::OrbitalDiagram | ComponentType::OrbitalDiagramInput) => {
            Ok(Source::Flow(Flow::Alias(ctx.reference_prop(p, "value")?)))
        }
        _ if ctx
            .ref_prop_name(p)
            .is_some_and(|name| name.eq_ignore_ascii_case("orbitalDiagram")) =>
        {
            Ok(Source::reference(p))
        }
        _ => Err(unsupported_prefill()),
    }
}

/// The names of its rows a reference `p` gives (`prefillLabel="$t"`,
/// #3010): a text's. From another type, a type mix, read as not written
/// (VALUES-1.4).
fn read_labels(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Option<Source> {
    if ctx.is_nothing(p) {
        return None;
    }
    if ctx.ref_kind(p) == Some(ValueKind::Text) {
        return Some(Source::reference(p));
    }
    let message = format!(
        "`{}` isn't a text, so `prefillLabel` is read as not written. Write the labels, or name a text that holds them.",
        ctx.ref_written(p)
    );
    let _ = ctx.type_mix(Some(p), &message);
    None
}

/// The diagram reference `p` names where the load knows it, as an
/// `<orbitalDiagram>` holds it: an `<atom>`'s `orbitalDiagram`, the atom
/// written with a literal `symbol` or `atomicNumber` (`$boron.orbitalDiagram`,
/// as the docs write it), or an `<orbitalDiagram>` of rows written as text.
/// None for any other, which a reader's change could move ([`read_diagram`]).
fn known_diagram(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Option<String> {
    let prop = ctx.ref_prop_name(p);
    let e = ctx.ref_of_elem(p)?;
    if !ctx.ref_written_alone(e) {
        return None;
    }
    match (ctx.ref_elem_type(e)?, prop.as_deref()) {
        (ComponentType::Atom, Some(prop)) if prop.eq_ignore_ascii_case("orbitalDiagram") => {
            let number = match ctx.ref_written_text(e, "symbol") {
                Some(symbol) => crate::sym::chemistry::number_of_symbol(&symbol),
                None => ctx.ref_written_text(e, "atomicNumber")?.parse().ok()?,
            };
            let element = crate::sym::chemistry::element(number)?;
            crate::sym::chemistry::orbital_diagram(&element.electron_configuration)
        }
        (ComponentType::OrbitalDiagram, None) => {
            let (text, _) = ctx.ref_written_content(e)?;
            let labels = ctx.ref_written_text(e, "labels");
            Some(diagram_of_sugar(&sugar_pieces(&text), labels.as_deref()))
        }
        _ => None,
    }
}

fn unsupported_prefill() -> crate::error::Error {
    crate::error::Error::Unsupported(
        "<orbitalDiagramInput> with a prefill other than rows of boxes or a diagram (an <atom>'s orbitalDiagram, an <orbitalDiagram>, another <orbitalDiagramInput>)".into(),
    )
}

/// Planned as bound to what `p` names (orbitalDiagramInput.bound): an input
/// whose grid, rows and diagram are its own, or a diagram, read into the
/// grid, whose text an action writes. Its selections are its own, and its
/// prefill isn't used. None where `p` names no diagram, a type mix, read as
/// not written (VALUES-1.4).
fn bound(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Option<ElemWiring>> {
    let ty = ComponentType::OrbitalDiagramInput;
    let p = ctx.stand_in(p).unwrap_or(p);
    let mut wiring = ElemWiring::with_list(ty, GRID);
    let at = Props::PORTS;
    let selections = [
        Wire::param(param::SELECTED_ROW, 0.0),
        Wire::param(param::SELECTED_BOX, 0.0),
    ];
    let [row, box_index] = selections;
    if ctx.ref_prop_name(p).is_none() && ctx.reference_type(p)? == Some(ty) {
        let grid = ctx.private_sequence(p, ty, GRID, "grid");
        wiring.set_sequence("grid", grid.into_iter().map(Wire::from).collect());
        let mut its = |name| -> Wire {
            ctx.with_private_prop(p, ty, name)
                .map_or_else(Source::absent, Source::reference)
                .into()
        };
        wiring.set_planned(Planned {
            value: its("value"),
            rows: its("rows"),
            numRows: its("numRows"),
            selectedRowIndex: row,
            selectedBoxIndex: box_index,
            entered: its("entered"),
            boundText: its("boundText"),
        });
        return Ok(Some(wiring));
    }
    let Ok(diagram) = read_diagram(ctx, p) else {
        let message = format!(
            "`{}` isn't an orbital diagram, so `bindValueTo` is read as not written. Name an `<orbitalDiagram>` or another `<orbitalDiagramInput>`.",
            ctx.ref_written(p)
        );
        let _ = ctx.type_mix(Some(p), &message);
        return Ok(None);
    };
    let none = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(ctx.intern("")))));
    let cells = (0..GRID)
        .map(|k| {
            let cell = Chem::GridCell {
                row: (k / ROW_CELLS) as u8,
                cell: (k % ROW_CELLS) as u8,
            };
            Source::computed(chem(cell), vec![at.boundText, none]).into()
        })
        .collect();
    wiring.set_sequence("grid", cells);
    let mut args = vec![at.numRows];
    for row in wiring.sequence_ports("grid").chunks(ROW_CELLS) {
        args.push(wiring.hidden(Source::computed(chem(Chem::DiagramRow), row.to_vec())));
    }
    wiring.set_planned(Planned {
        value: Wire::own(at.boundText),
        rows: Wire::computed(chem(Chem::Diagram { reversed: true }), args),
        numRows: Wire::computed(chem(Chem::RowCount), vec![at.boundText]),
        selectedRowIndex: row,
        selectedBoxIndex: box_index,
        entered: Wire::constant(1.0),
        boundText: diagram.into(),
    });
    Ok(Some(wiring))
}

/// The grid's essential cells, its prefill in them, or following it until
/// a reader changes one (INTERACTION-1.1, #3010); `value` and `rows` the
/// diagram of the live rows.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    if let Some(p) = attrs.bindValueTo.filter(|&p| !ctx.names_error(p))
        && let Some(wiring) = bound(ctx, p)?
    {
        return Ok(wiring);
    }
    let prefill = prefilled(ctx, &attrs)?;
    let (labels, read_labels) = match attrs.prefillLabel.take() {
        Some(OrRef::Literal(labels)) => (Some(labels), None),
        Some(OrRef::Ref(p)) => (None, read_labels(ctx, p)),
        None => (None, None),
    };
    let mut rows = grid_rows(match &prefill {
        Prefill::Known(diagram) => Some(diagram),
        Prefill::Read(_) => None,
    });
    if let Prefill::Known(_) = prefill {
        super::warn_labels_past_rows(ctx, "prefillLabel", labels.as_deref(), rows.len());
    }
    let mut wiring = ElemWiring::with_list(ComponentType::OrbitalDiagramInput, GRID);
    let at = Props::PORTS;
    let followed = match (prefill, read_labels) {
        (Prefill::Known(_), None) => None,
        (prefill, read_labels) => {
            let diagram = match prefill {
                Prefill::Read(diagram) => diagram,
                Prefill::Known(diagram) => {
                    Source::Leaf(Leaf::GivenText(Some(ctx.intern(&diagram))))
                }
            };
            let labels = read_labels.unwrap_or_else(|| {
                let id = ctx.intern(labels.as_deref().unwrap_or(""));
                Source::Leaf(Leaf::GivenText(Some(id)))
            });
            // The rows a reader changes are written whole, over these.
            rows.clear();
            Some([wiring.hidden(diagram), wiring.hidden(labels)])
        }
    };
    let words: Vec<&str> = labels.as_deref().unwrap_or("").split_whitespace().collect();
    let mut cells = Vec::with_capacity(GRID);
    for r in 0..MAX_ROWS {
        let id = |j: usize| GivenId::Attr(attr::prefill, (r * ROW_CELLS + j) as u32);
        let (label, row) = match rows.get(r) {
            Some((label, boxes)) => {
                let row = Row {
                    label: MISSING,
                    boxes: boxes.iter().map(|a| box_code(a)).collect(),
                };
                (words.get(r).copied().unwrap_or(label), row)
            }
            None => ("", Row::empty()),
        };
        for (j, v) in row.cells().into_iter().enumerate() {
            // A label's cell is a text's, named or not: a saved one goes
            // back only into a cell of its type.
            let own = if j == 0 {
                Wire::given_text(id(0), ctx.intern(label))
            } else {
                Wire::given(id(j), v)
            };
            cells.push(match followed {
                None => own,
                Some([diagram, labels]) => {
                    let cell = Chem::GridCell {
                        row: r as u8,
                        cell: j as u8,
                    };
                    let from = wiring.hidden(Source::computed(chem(cell), vec![diagram, labels]));
                    let own = wiring.hidden_wire(own);
                    Source::vector(VecOp::Follow, vec![at.entered, from, own]).into()
                }
            });
        }
    }
    wiring.set_sequence("grid", cells);
    let grid = wiring.sequence_ports("grid");
    let mut args = vec![at.numRows];
    for row in grid.chunks(ROW_CELLS) {
        args.push(wiring.hidden(Source::computed(chem(Chem::DiagramRow), row.to_vec())));
    }
    let (num_rows, entered) = match followed {
        None => (
            Wire::param(param::NUM_ROWS, rows.len() as f64),
            Wire::constant(1.0),
        ),
        Some([diagram, _]) => {
            let from = wiring.hidden(Source::computed(chem(Chem::RowCount), vec![diagram]));
            let own = wiring.param(param::NUM_ROWS, 1.0);
            (
                Source::vector(VecOp::Follow, vec![at.entered, from, own]).into(),
                Wire::param(param::ENTERED, 0.0),
            )
        }
    };
    wiring.set_planned(Planned {
        value: Wire::computed(chem(Chem::Diagram { reversed: false }), args.clone()),
        rows: Wire::computed(chem(Chem::Diagram { reversed: true }), args),
        numRows: num_rows,
        selectedRowIndex: Wire::param(param::SELECTED_ROW, 0.0),
        selectedBoxIndex: Wire::param(param::SELECTED_BOX, 0.0),
        entered,
        boundText: Wire::absent(),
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
/// those before: each grid cell that changes, and how many rows are live;
/// none where they are the same.
fn write_rows(view: &ActionView<'_>, old: &[Row], new: &[Row]) -> Vec<Request> {
    let ty = ComponentType::OrbitalDiagramInput;
    let n_props = ty.prop_defs().len() + ty.shape().list_props(GRID);
    let start = ty.sequence_slots(n_props, 0).start;
    let mut out = Vec::new();
    if new == old {
        return out;
    }
    // Bound to a diagram, whose text it is.
    if !view.value(Props::AT.boundText).is_nan() {
        let rows: Vec<String> = (new.iter())
            .map(|row| {
                let boxes: Vec<String> = row.boxes.iter().map(|&code| arrows(code)).collect();
                row_json(&view.text_of_value(row.label), &boxes)
            })
            .collect();
        view.request_text(Props::AT.boundText, format!("[{}]", rows.join(",")));
        return out;
    }
    // The first change of a grid that follows its prefill writes every row:
    // what it held is no longer what the prefill gives.
    let first = view.value(Props::AT.entered) == 0.0;
    for (r, row) in new.iter().enumerate() {
        let before = old.get(r).filter(|_| !first).map(Row::cells);
        for (j, v) in row.cells().into_iter().enumerate() {
            let same = before
                .as_ref()
                .is_some_and(|b| b[j] == v || (b[j].is_nan() && v.is_nan()));
            if !same {
                out.push(view.request(start + r * ROW_CELLS + j, v));
            }
        }
    }
    if first || new.len() != old.len() {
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
