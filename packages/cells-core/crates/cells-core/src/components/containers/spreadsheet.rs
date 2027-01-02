//! `<spreadsheet>`: a grid of cells a reader types into (ADR 0134). Its
//! `<cell>`s, `<row>`s, `<column>`s and `<cellBlock>`s are placed when the
//! document is built, after its repeats are stamped, by the current core's
//! rule (`determineCellMapping`); the grid it draws is a structural
//! sequence of places it owns, `numRows` by `numColumns`, a repeat over
//! rows whose item repeats over columns (ADR 0041, ADR 0045). A place's
//! `text` is the text of the `<cell>` placed there, else what the reader
//! typed there.

use crate::compile::api::*;
use crate::compile::ir::{Arg, Flow, Sel};
use crate::components::define::*;
use crate::components::{ComponentType, OrRef};
use crate::document::{ActionView, CompIdx};
use crate::error::Result;
use crate::program::SymKind;
use crate::program::texts::Sep;
use crate::tick::Request;

component! {
    /// `<spreadsheet>`: its cells, placed when built, and the grid of
    /// places it owns, `numRows` by `numColumns`: at least `minNumRows`
    /// by `minNumColumns` (4 by 4), more to hold every cell placed. Its
    /// headers, what stays in view and what is hidden are presentation
    /// as written (ADR 0089), read back as props (ADR 0124).
    tags: ["spreadsheet"],
    flags: [container, gathered_whole],
    list_item: Top,
    props {
        numRows: by_planner { rendered },
        numColumns: by_planner { rendered },
        minNumRows: by_planner,
        minNumColumns: by_planner,
        // How far the cells placed reach, counted when built.
        placedRows: aggregate(PlacedRows, PlacedCells) { private },
        placedColumns: aggregate(PlacedColumns, PlacedCells) { private },
        // Shown or not, a display setting (ADR 0071).
        hide: display,
        // Attributes read back as the current core shows them (ADR 0124).
        width: echo("100%"),
        // Its `height` as written, else 40 pixels and 23 a row, as the
        // current core's default.
        height: by_planner { text, derived },
        // Its headers, and how many rows and columns stay in view,
        // rounded a half up (PROPERTIES-2.1).
        rowHeaders: by_planner { boolean, rendered },
        columnHeaders: by_planner { boolean, rendered },
        fixedRowsTop: by_planner { rendered },
        fixedColumnsLeft: by_planner { rendered },
        // The rows and columns hidden, by number from 1, read back as a
        // list (PROPERTIES-2.1); the renderer reads the attribute as
        // written (ADR 0089). Made only where read (ADR 0127).
        hiddenRows: by_planner { derived },
        hiddenColumns: by_planner { derived },
    }
    presentation {
        width,
        height,
        hiddenColumns,
        hiddenRows,
    }
    attributes {
        minNumRows: Scalar,
        minNumColumns: Scalar,
        rowHeaders: OptFlag,
        columnHeaders: OptFlag,
        fixedRowsTop: Scalar,
        fixedColumnsLeft: Scalar,
        height: LengthOrRef,
    }
    actions {
        onChange: on_change [Edit],
    }
    inner {
        grid: SpreadsheetGrid,
    }
    planner: Plan(plan),
}

/// The grid of places a spreadsheet owns: a repeat over its rows.
pub(crate) mod grid {
    use crate::components::define::*;

    component! {
        /// The places of a `<spreadsheet>`, `numRows` rows of
        /// `numColumns`, made by the spreadsheet.
        tags: ["_spreadsheetGrid"],
        flags: [internal, owned],
        renders: Never,
        structure: Repeat { count: numRows },
        item: SpreadsheetRow(super::row),
        props {
            numRows: by_planner,
            numColumns: by_planner,
            // Its rows' texts, as its formulas read them (#2970); made
            // only where a reference reads an evaluated cell (ADR 0127).
            packedTexts: aggregate(TextsWith(crate::program::texts::Sep::Record), Iterations) {
                private, text, derived
            },
        }
        children: None,
    }
}

/// A row of a spreadsheet's grid: a repeat over its columns.
pub(crate) mod grid_row {
    use crate::components::define::*;

    component! {
        /// A row of a `<spreadsheet>`'s grid: `numColumns` places.
        tags: ["_spreadsheetRow"],
        flags: [internal],
        renders: Never,
        structure: Repeat { count: numColumns },
        item: SpreadsheetPlace(super::place),
        default_prop: packedTexts,
        props {
            numColumns: by_planner,
            // Its places' texts, as the grid's formulas read them (#2970),
            // and, for its places, the grid's and its own row from 0: made
            // only where a reference reads an evaluated cell (ADR 0127).
            // Its default prop, which the grid joins, so not private.
            packedTexts: aggregate(TextsWith(crate::program::texts::Sep::Unit), Iterations) {
                text, derived
            },
            sheetTexts: by_planner { private, text, derived },
            sheetRow: by_planner { private, derived },
            // How many rows the grid has, for its places' `columnLength`.
            columnLength: by_planner { private, derived },
        }
        children: None,
    }
}

/// A place of a spreadsheet's grid.
pub(crate) mod place {
    use crate::components::define::*;

    component! {
        /// A place of a `<spreadsheet>`'s grid, read as a `<cell>` is:
        /// `text`, the text of the cell placed there, else what a reader
        /// typed there (the blank at first); `math` and `number` that
        /// text read as math.
        tags: ["_spreadsheetPlace"],
        flags: [internal],
        renders: Never,
        reads_as: Text,
        default_prop: text,
        props {
            text: aggregate(PlaceText, PlacedCells) { interactive, text },
            math: by_planner,
            number: by_planner { derived },
            typed: by_planner { private, text },
            // Its text as the grid's formulas read it: its text, but a
            // cell an extend shares with its source is computed there
            // (spreadsheet.extend, #4026).
            sheetText: aggregate(PlaceText, PlacedCells) { private, text, derived },
            // What it shows once its formula is computed, and that read
            // as a number (`spreadsheet.evaluated-cells`): planned only
            // where a reference reads an evaluated cell (ADR 0127).
            evaluated: by_planner { text, derived },
            evaluatedNumber: by_planner { derived },
            // Its text read as a point (`pointsInCells`, #2970): a tuple
            // of two, its coordinates; else a point with none. Planned
            // only where a reference reads a point in a cell (ADR 0127).
            pointX: by_planner { derived },
            pointY: by_planner { derived },
            // How many places its row and its column have: how many points
            // a list of those of an indexed one holds (#2970).
            rowLength: by_planner { private, derived },
            columnLength: by_planner { private, derived },
        }
        combined_props {
            point: [pointX, pointY],
        }
        children: None,
    }
}

/// `onChange(row, column, text, …)`: what a reader typed into the grid,
/// each a place, from 0, and a typed text (`Document::typed_text`, ADR
/// 0121), as the current core's `onChange` takes Handsontable's changes.
/// Each is a request on that place's `text`: the text of the `<cell>`
/// placed there, which a `fixed` or `disabled` on the cell or what holds
/// it refuses (INHERITANCE-1.1, INHERITANCE-1.4), else what was typed
/// there. A place past the grid is no place: nothing. A fixed spreadsheet
/// takes none of it.
fn on_change(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    // A fixed spreadsheet takes nothing typed, at a place no cell fills
    // too (a disabled one is refused before any action runs).
    if ComponentType::Spreadsheet
        .hold_prop(0)
        .is_some_and(|fixed| view.value(fixed) == 1.0)
    {
        return Vec::new();
    }
    // Its grid, or the source's for an extend that shares it (ADR 0134).
    let grid_of = |c: CompIdx| {
        view.children_of(c)
            .find(|&k| view.type_of(k) == ComponentType::SpreadsheetGrid)
    };
    let mut sheet = view.comp();
    let mut grid = grid_of(sheet);
    let mut at = view.referent();
    for _ in 0..16 {
        let (None, Some(c)) = (grid, at) else { break };
        (sheet, grid) = (c, grid_of(c));
        at = view.referent_of(c);
    }
    let Some(grid) = grid else {
        return Vec::new();
    };
    // The cells as placed, to refuse a place a disabled cell fills: its
    // `disabled` holds nothing, but stops a reader working it
    // (INHERITANCE-1.4).
    let placed = placement::place(&Tree(view), sheet);
    let disabled = ComponentType::Cell.hold_prop(crate::components::DISABLED);
    let rows: Vec<_> = view.children_of(grid).collect();
    let mut out = Vec::new();
    for change in args.chunks_exact(3) {
        let (row, col, text) = (change[0], change[1], change[2]);
        if !(row >= 0.0 && col >= 0.0) || text.is_nan() {
            continue;
        }
        let Some(&r) = rows.get(row as usize) else {
            continue;
        };
        let Some(place) = view.children_of(r).nth(col as usize) else {
            continue;
        };
        if let Some(d) = disabled
            && let Some(&cell) = placed.at.get(&(row as i64, col as i64))
            && view.value_of(cell, d) == 1.0
        {
            continue;
        }
        out.push(view.request_of(place, place::Props::AT.text, text));
    }
    out
}

/// The document's components as placed, for an action (`on_change`).
struct Tree<'v, 'a>(&'v ActionView<'a>);

impl placement::PlaceTree for Tree<'_, '_> {
    type C = CompIdx;

    fn part(&self, c: CompIdx) -> placement::Part {
        placement::part_of(self.0.type_of(c))
    }

    fn children(&self, c: CompIdx) -> Vec<CompIdx> {
        self.0.children_of(c).collect()
    }

    fn attr(&self, c: CompIdx, name: &str) -> Option<String> {
        self.0.attr_through_of(c, name)
    }
}

/// A literal `rowNum` or `colNum` of a spreadsheet's cell, row or block
/// that names no row or column (below 1, rounded a half up, or neither a
/// number nor letters): an error at it, and the element is placed as if
/// it were not written (`placement::index`).
pub(crate) fn check_places(ctx: &mut PlanCtx<'_, '_>, names: &[&str]) {
    if !ctx.within(|ty| placement::Sheet::of(ty).is_some()) {
        return;
    }
    for &name in names {
        let Some(text) = ctx.written_attr_text(name).filter(|t| !t.trim().is_empty()) else {
            continue;
        };
        if placement::index(Some(text.clone())).is_none() {
            ctx.error_not_boxing(&crate::error::Error::BadParameter {
                attr: name.into(),
                text: text.trim().into(),
                wanted: crate::error::Wanted::Place,
            });
        }
    }
}

/// Its least size, rounded, the cells' reach, and the grid's size.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let at = Props::PORTS;
    // A literal count below 0 can never be right: an error at it, read as
    // not written (spreadsheet.size-number).
    for (name, source) in [
        ("minNumRows", &attrs.minNumRows),
        ("minNumColumns", &attrs.minNumColumns),
        ("fixedRowsTop", &attrs.fixedRowsTop),
        ("fixedColumnsLeft", &attrs.fixedColumnsLeft),
    ] {
        let below = source
            .as_ref()
            .and_then(|s| ctx.source_text(s))
            .filter(|t| (t.trim().parse::<f64>()).is_ok_and(|n: f64| (n + 0.5).floor() < 0.0));
        if let Some(text) = below {
            ctx.error_not_boxing(&crate::error::Error::BadParameter {
                attr: name.into(),
                text: text.trim().into(),
                wanted: crate::error::Wanted::NotNegative,
            });
        }
    }
    // A count read from what a reader enters can be no number, read as not
    // written: an info at it, at load (DIAGNOSTICS-2.9, #5180).
    for name in ["minNumRows", "minNumColumns"] {
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Default("4"),
            &format!("`{name}` is read from what a reader enters. While that is no value it takes, `4` is used."),
        );
    }
    let mut wiring = ElemWiring::of(ctx.component_type());
    // A count: rounded, a half up; `default` when not a number or below 0,
    // as if not written (spreadsheet.size-number).
    let mut least = |source: Option<Source>, a: Attr, default: f64| {
        let raw = Wire::attr(a, source).unwrap_or_else(|| Wire::given_by(a, default));
        let raw = wiring.hidden_wire(raw);
        let rounded = wiring.hidden(Source::computed(OpSpec::Round, vec![raw]));
        let fallback = wiring.hidden(Source::constant(default));
        let number = wiring.hidden(Source::computed(OpSpec::NanTo, vec![rounded, fallback]));
        let below = wiring.hidden(Source::computed_k(OpSpec::Lt, number, 0.0));
        // A choose counts its candidates from 1.
        let below = wiring.hidden(Source::computed_k(OpSpec::Add, below, 1.0));
        Wire::computed(
            OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
            vec![below, number, fallback],
        )
    };
    let min_rows = least(attrs.minNumRows, attr::minNumRows, 4.0);
    let min_cols = least(attrs.minNumColumns, attr::minNumColumns, 4.0);
    let fixed_rows = least(attrs.fixedRowsTop, attr::fixedRowsTop, 0.0);
    let fixed_cols = least(attrs.fixedColumnsLeft, attr::fixedColumnsLeft, 0.0);
    let flag = |ctx: &mut PlanCtx<'_, '_>, source: Option<Source>, a: Attr| {
        ctx.or_default(source, Arg::Const(1.0))
            .map(|s| Wire::scalar(s, GivenId::Attr(a, 0)))
            .unwrap_or_else(|| Wire::constant(1.0))
    };
    // Not read: not made (ADR 0127).
    let px = Source::Leaf(Leaf::GivenText(Some(ctx.intern("px"))));
    let height = if !ctx.reads_prop("height") {
        Wire::absent()
    } else if ctx.written_attr_text("height").is_none()
        && let Some(nodes) = ctx.written_attr_nodes("height")
    {
        // What it names, a number in pixels (ATTRIBUTES-1.2).
        let text = super::media::text_written(ctx, &mut wiring, &nodes)?;
        match attrs.height {
            Some(OrRef::Ref(p)) if ctx.ref_kind(p) != Some(ValueKind::Text) => {
                let parts = vec![wiring.hidden(text), wiring.hidden(px)];
                Wire::computed(super::section::join_with(2, Sep::Empty), parts)
            }
            _ => text.into(),
        }
    } else if let Some(written) = super::table_layout::written_size(ctx, "height") {
        written
    } else {
        let rows = wiring.hidden(Source::computed_k(OpSpec::Mul, at.numRows, 23.0));
        let sum = wiring.hidden(Source::computed_k(OpSpec::Add, rows, 40.0));
        let parts = vec![sum, wiring.hidden(px)];
        Wire::computed(super::section::join_with(2, Sep::Empty), parts)
    };
    // A list written as numbers and references to them, read back as the
    // list of them.
    let mut hidden = |name: &str| -> Result<Wire> {
        if !ctx.reads_prop(name) {
            return Ok(Wire::absent());
        }
        let apart = |c: char| c.is_whitespace() || c == ',';
        let nodes = ctx.written_attr_nodes(name).unwrap_or_default();
        let mut entries = Vec::new();
        for (i, &n) in nodes.iter().enumerate() {
            let Some(text) = ctx.written_text(&[n]) else {
                // An entry by itself, not a part of one (`$n+1`).
                let bounded = |at: Option<usize>, end: bool| {
                    at.and_then(|at| nodes.get(at)).is_none_or(|&m| {
                        ctx.written_text(&[m]).is_some_and(|t| {
                            if end {
                                t.ends_with(apart)
                            } else {
                                t.starts_with(apart)
                            }
                        })
                    })
                };
                let whole = bounded(i.checked_sub(1), true) && bounded(Some(i + 1), false);
                let v = ctx.scalar_of(&[n])?;
                // A list whole is its entries.
                if whole && let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = v {
                    let items = ctx.list_entries(vec![ListPiece::Reference(p)], f64::INFINITY)?;
                    let (items, live, _) =
                        crate::components::operators::sort::live_operands(ctx, items);
                    if !live.is_empty() {
                        return Err(crate::Error::Unsupported(format!(
                            "<spreadsheet {name}> given by a list whose length a value gives, read back"
                        )));
                    }
                    if items.len() != 1 {
                        entries.extend(items.into_iter().filter_map(|item| match item {
                            ListEntry::Ref(q) => Some(Source::reference(q)),
                            _ => None,
                        }));
                        continue;
                    }
                }
                let number = match &v {
                    Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => matches!(
                        ctx.ref_kind(*p),
                        Some(ValueKind::Number | ValueKind::Math | ValueKind::Text)
                    ),
                    _ => false,
                };
                if !(whole && number) {
                    // The page draws it from what is written, so only what
                    // names it can't have it.
                    if !crate::compile::name_in_path(name) {
                        return Ok(Wire::absent());
                    }
                    return Err(crate::Error::Unsupported(format!(
                        "<spreadsheet {name}> written with a reference that isn't one number, read back"
                    )));
                }
                // Never a text's id read as a number.
                entries.push(ctx.number_of_text(v));
                continue;
            };
            for t in text.split(apart).filter(|t| !t.is_empty()) {
                match t.parse::<f64>() {
                    Ok(v) => entries.push(Source::constant(v)),
                    Err(_) => return Ok(Wire::absent()),
                }
            }
        }
        let mut args = Vec::new();
        for v in entries {
            // No expression: the entry is the number.
            args.push(wiring.hidden(Source::constant(NO_VALUE)));
            args.push(wiring.hidden(v));
        }
        Ok(Wire::computed(OpSpec::Sym(SymKind::ListOfMath), args))
    };
    let (hidden_rows, hidden_columns) = (hidden("hiddenRows")?, hidden("hiddenColumns")?);
    wiring.set_planned(Planned {
        hiddenRows: hidden_rows,
        hiddenColumns: hidden_columns,
        height,
        minNumRows: min_rows,
        minNumColumns: min_cols,
        fixedRowsTop: fixed_rows,
        fixedColumnsLeft: fixed_cols,
        rowHeaders: flag(ctx, attrs.rowHeaders, attr::rowHeaders),
        columnHeaders: flag(ctx, attrs.columnHeaders, attr::columnHeaders),
        numRows: Wire::computed(OpSpec::Max, vec![at.minNumRows, at.placedRows]),
        numColumns: Wire::computed(OpSpec::Max, vec![at.minNumColumns, at.placedColumns]),
    });
    // Its grid, the size it has.
    let grid = ctx.inner(0)?;
    let me = ctx.own_elem();
    let mut grid_wiring = ElemWiring::of(ComponentType::SpreadsheetGrid);
    grid_wiring.set_planned(grid::Planned {
        numRows: Source::alias(Arg::Elem(me, at.numRows)).into(),
        numColumns: Source::alias(Arg::Elem(me, at.numColumns)).into(),
    });
    ctx.plan_inner(grid, grid_wiring)?;
    Ok(wiring)
}

/// A row of the grid: its count of columns, the grid's.
fn row(ctx: &mut ItemCtx<'_>) -> grid_row::Planned {
    let evaluated = crate::compile::reads_name("evaluated");
    grid_row::Planned {
        numColumns: Wire::own(ctx.owner(grid::Props::PORTS.numColumns)),
        sheetTexts: if evaluated {
            Wire::own(ctx.owner(grid::Props::PORTS.packedTexts))
        } else {
            Wire::absent()
        },
        sheetRow: if evaluated {
            Wire::own(ctx.index_from_zero())
        } else {
            Wire::absent()
        },
        columnLength: if crate::compile::reads_name("columnLength") {
            Wire::own(ctx.owner(grid::Props::PORTS.numRows))
        } else {
            Wire::absent()
        },
    }
}

/// A place: what the reader typed, the blank at first, and its text
/// read as math.
/// Where a reference reads an evaluated cell, what it shows once its
/// formula is computed over the grid's texts (#2970).
fn place(ctx: &mut ItemCtx<'_>) -> place::Planned {
    let own = place::Props::PORTS;
    let (evaluated, evaluated_number) = if crate::compile::reads_name("evaluated") {
        let row = grid_row::Props::PORTS;
        let texts = ctx.owner(row.sheetTexts);
        let r = ctx.owner(row.sheetRow);
        let c = ctx.index_from_zero();
        (
            Wire::computed(OpSpec::Sym(SymKind::SheetEvaluated), vec![texts, r, c]),
            Wire::computed(
                OpSpec::Sym(SymKind::TextAsNumber {
                    nan: true,
                    latex: false,
                }),
                vec![own.evaluated],
            ),
        )
    } else {
        (Wire::absent(), Wire::absent())
    };
    let (point_x, point_y) = if crate::compile::reads_name("pointX") {
        // Two entries, as a tuple of two is read as a column of two.
        let rows = ctx.computed(
            OpSpec::Sym(SymKind::MatrixSize {
                cols: false,
                remembers: false,
            }),
            vec![own.math],
        );
        let two = ctx.constant(2.0);
        let is_pair = ctx.computed(OpSpec::Eq, vec![rows, two]);
        // A choose counts its candidates from 1: none, else the entry.
        let one = ctx.constant(1.0);
        let pick = ctx.computed(OpSpec::Add, vec![is_pair, one]);
        let none = ctx.constant(crate::program::MISSING);
        let mut coord = |k: f64| {
            let k = ctx.constant(k);
            let entry = ctx.computed(OpSpec::Sym(SymKind::Entry), vec![own.math, k]);
            // `q` of `(x,q)` is a symbolic number, as a point's (#3441).
            let x = ctx.computed(OpSpec::Sym(SymKind::Coordinate), vec![entry]);
            Wire::computed(
                OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
                vec![pick, none, x],
            )
        };
        (coord(1.0), coord(2.0))
    } else {
        (Wire::absent(), Wire::absent())
    };
    let (row_length, column_length) = if crate::compile::reads_name("columnLength") {
        let row = grid_row::Props::PORTS;
        (
            Wire::own(ctx.owner(row.numColumns)),
            Wire::own(ctx.owner(row.columnLength)),
        )
    } else {
        (Wire::absent(), Wire::absent())
    };
    // As a cell's: NaN where its math has no number, a blank's too.
    let number = if crate::compile::reads_name("number") {
        let read = ctx.computed(OpSpec::Sym(SymKind::Evaluate), vec![own.math]);
        let none = ctx.constant(NO_VALUE);
        Wire::computed(OpSpec::BlankTo, vec![read, none])
    } else {
        Wire::absent()
    };
    place::Planned {
        pointX: point_x,
        pointY: point_y,
        rowLength: row_length,
        columnLength: column_length,
        typed: Source::Leaf(Leaf::GivenText(None)).into(),
        math: Wire::computed(OpSpec::Sym(SymKind::TextAsMath), vec![own.text]),
        number,
        evaluated,
        evaluatedNumber: evaluated_number,
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "spreadsheet.spec.rs"]
mod spec;

/// Where a spreadsheet's cells land (ADR 0134), by the current core's rule
/// (`determineCellMapping`), over any tree: the build's, which places what
/// it stamped, and the view's. A cell goes after the one before it, a row
/// below the one before it, a column right of the one before it, a
/// `<cellBlock>` at its own place with what it holds placed from there,
/// each moved by its `rowNum` and `colNum` (a number from 1, or column
/// letters). A later cell in a place takes it.
pub(crate) mod placement {
    use std::collections::BTreeMap;

    use crate::components::ComponentType;

    /// The furthest row or column a cell is placed at, as the current
    /// core bounds a tabular's columns (`MAX_COLSPAN`).
    pub(crate) const MAX_GRID: i64 = 1000;

    /// What the build and the graph read of a spreadsheet's types (ADR
    /// 0038: the core names no type): its props that count how far the
    /// cells reach, its grid's type, a place's text and typed slots, and a
    /// cell's text.
    pub(crate) struct Sheet {
        pub rows_at: usize,
        pub cols_at: usize,
        pub grid: ComponentType,
        pub place: ComponentType,
        pub place_text: usize,
        pub place_typed: usize,
        pub place_sheet_text: usize,
        pub place_evaluated: usize,
        pub cell_text: usize,
    }

    impl Sheet {
        /// The sheet a component of type `ty` is: one that counts the
        /// cells it places; None for any other.
        pub(crate) fn of(ty: ComponentType) -> Option<Sheet> {
            use crate::components::{AggOp, Collection};
            let rows_at = ty.aggregate_prop(AggOp::PlacedRows, Collection::PlacedCells)?;
            let cols_at = ty.aggregate_prop(AggOp::PlacedColumns, Collection::PlacedCells)?;
            let place = ComponentType::SpreadsheetPlace;
            Some(Sheet {
                rows_at,
                cols_at,
                grid: ty.inner().first()?.ty,
                place,
                place_text: place.aggregate_prop(AggOp::PlaceText, Collection::PlacedCells)?,
                place_typed: place.prop_index("typed")?,
                place_sheet_text: place.prop_index(SHEET_TEXT)?,
                place_evaluated: place.prop_index("evaluated")?,
                cell_text: ComponentType::Cell.prop_index("text")?,
            })
        }
    }

    /// A place's text as its grid's formulas read it.
    pub(crate) const SHEET_TEXT: &str = "sheetText";

    /// Whether `ty` is a place of a spreadsheet's grid.
    pub(crate) fn is_place(ty: ComponentType) -> bool {
        ty == ComponentType::SpreadsheetPlace
    }

    /// What a place shows once its formula is computed (`evaluatedCellB1`):
    /// its type and that prop of it.
    pub(crate) fn evaluated() -> Option<(ComponentType, crate::components::PropSel)> {
        let place = ComponentType::SpreadsheetPlace;
        Some((place, place.resolve_prop("evaluated")?))
    }

    /// Whether `ty` is a spreadsheet's grid of places.
    pub(crate) fn is_grid(ty: ComponentType) -> bool {
        ty == ComponentType::SpreadsheetGrid
    }

    /// The type of a placing part: a `<cell>`, `<row>`, `<column>` or
    /// `<cellBlock>`; none for what places nothing.
    pub(crate) fn part_type(part: Part) -> Option<ComponentType> {
        match part {
            Part::Cell => Some(ComponentType::Cell),
            Part::Row => Some(ComponentType::Row),
            Part::Column => Some(ComponentType::Col),
            Part::Block => Some(ComponentType::CellBlock),
            _ => None,
        }
    }

    /// What a component is to the placement.
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Part {
        Cell,
        Row,
        Column,
        Block,
        /// Looked through: its children stand in its place (a group, a
        /// repeat).
        Through,
        /// Placed nowhere.
        Other,
    }

    /// The tree the placement reads.
    pub(crate) trait PlaceTree {
        type C: Copy;
        fn part(&self, c: Self::C) -> Part;
        fn children(&self, c: Self::C) -> Vec<Self::C>;
        /// Attribute `name` as written on `c` (or what it extends).
        fn attr(&self, c: Self::C, name: &str) -> Option<String>;
    }

    /// What a component of type `ty` is to a spreadsheet's placement.
    pub(crate) fn part_of(ty: ComponentType) -> Part {
        match ty {
            ComponentType::Cell => Part::Cell,
            ComponentType::Row => Part::Row,
            ComponentType::Col => Part::Column,
            ComponentType::CellBlock => Part::Block,
            ComponentType::SpreadsheetGrid => Part::Other,
            t if crate::view::kinds::is(t, crate::view::kinds::TRANSPARENT) => Part::Through,
            _ => Part::Other,
        }
    }

    /// Attribute `name` of the element at `node`, its text as written; none
    /// when it is not written.
    pub(crate) fn written_attr(
        d: &crate::dast::Dast,
        node: crate::dast::NodeId,
        name: &str,
    ) -> Option<String> {
        let a = d.attr_peek(node, name)?;
        Some(
            d.attr_children(a)
                .iter()
                .filter(|&&n| d.kind(n) == crate::dast::NodeKind::Text)
                .map(|&n| d.str(n))
                .collect::<String>(),
        )
    }

    /// The cells placed, each at its 0-based (row, column), and how many
    /// rows and columns the cells and the columns reach.
    pub(crate) struct Placed<C> {
        pub(crate) at: BTreeMap<(i64, i64), C>,
        pub(crate) rows: i64,
        pub(crate) cols: i64,
        /// The cells a later cell at their place displaced, in order.
        pub(crate) displaced: Vec<C>,
        /// Whether a component was looked through (a group, a repeat):
        /// then where a cell lands may vary from build to build.
        pub(crate) looked_through: bool,
    }

    /// A row or column as written: a number from 1, rounded a half up,
    /// or letters (`B`, `aa`), as a 0-based index; none when not written,
    /// or no place.
    pub(crate) fn index(text: Option<String>) -> Option<i64> {
        let text = text?;
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        // One below 1 is no row or column: read as not written, an error
        // at it ([`check_places`]).
        if let Ok(n) = text.parse::<f64>() {
            return (n.is_finite() && (n + 0.5).floor() >= 1.0)
                .then(|| (n + 0.5).floor() as i64 - 1);
        }
        if !text.chars().all(|ch| ch.is_ascii_alphabetic()) {
            return None;
        }
        let n = text.to_ascii_uppercase().bytes().fold(0i64, |n, b| {
            n.saturating_mul(26).saturating_add((b - b'A' + 1) as i64)
        });
        Some(n - 1)
    }

    /// The children of `c` that place: looked through those that stand as
    /// their children, noting in `through` whether one was.
    fn placing_through<T: PlaceTree + ?Sized>(
        t: &T,
        c: T::C,
        out: &mut Vec<T::C>,
        through: &mut bool,
    ) {
        for k in t.children(c) {
            match t.part(k) {
                Part::Through => {
                    *through = true;
                    placing_through(t, k, out, through)
                }
                Part::Other => {}
                _ => out.push(k),
            }
        }
    }

    /// Place the cells under `sheet`.
    pub(crate) fn place<T: PlaceTree + ?Sized>(t: &T, sheet: T::C) -> Placed<T::C> {
        let mut g = Grid {
            at: BTreeMap::new(),
            rows: 0,
            cols: 0,
            displaced: Vec::new(),
            through: false,
        };
        let mut kids = Vec::new();
        placing_through(t, sheet, &mut kids, &mut g.through);
        g.place(t, &kids, 0, 0);
        Placed {
            at: g.at,
            rows: g.rows,
            cols: g.cols,
            displaced: g.displaced,
            looked_through: g.through,
        }
    }

    struct Grid<C> {
        at: BTreeMap<(i64, i64), C>,
        rows: i64,
        cols: i64,
        displaced: Vec<C>,
        through: bool,
    }

    impl<C: Copy> Grid<C> {
        /// Place `cell` at `(row, col)`; whether that is on the grid.
        fn put(&mut self, cell: C, row: i64, col: i64) -> bool {
            if !(0..MAX_GRID).contains(&row) || !(0..MAX_GRID).contains(&col) {
                return false;
            }
            if let Some(earlier) = self.at.insert((row, col), cell) {
                self.displaced.push(earlier);
            }
            self.rows = self.rows.max(row + 1);
            self.cols = self.cols.max(col + 1);
            true
        }

        /// Place `children`, offset to `(row0, col0)`; the furthest column
        /// placed, and the lowest row a cell is placed at, if any.
        fn place<T: PlaceTree<C = C> + ?Sized>(
            &mut self,
            t: &T,
            children: &[C],
            row0: i64,
            col0: i64,
        ) -> (i64, Option<i64>) {
            let (mut next_row, mut next_col, mut next_col_bare) = (row0, col0, col0);
            let mut next_col_comp = col0;
            let mut max_col = col0;
            // The lowest row a cell is placed at so far: a row without a
            // `rowNum` goes after it (spreadsheet.rows-and-columns).
            let mut lowest: Option<i64> = None;
            let note = |placed: bool, row: i64, lowest: &mut Option<i64>| {
                if placed {
                    *lowest = Some(lowest.map_or(row, |l: i64| l.max(row)));
                }
            };
            let at = |k: C, name: &str| index(t.attr(k, name));
            for &k in children {
                match t.part(k) {
                    Part::Cell => {
                        let (row, col) = match (at(k, "rowNum"), at(k, "colNum")) {
                            (None, None) => (next_row, next_col_bare),
                            (None, Some(c)) => (next_row, c + col0),
                            (Some(r), None) => (r + row0, next_col),
                            (Some(r), Some(c)) => (r + row0, c + col0),
                        };
                        let placed = self.put(k, row, col);
                        note(placed, row, &mut lowest);
                        max_col = max_col.max(col);
                        next_row = row;
                        next_col = col;
                        next_col_bare = col + 1;
                    }
                    Part::Row => {
                        let row =
                            at(k, "rowNum").map_or(lowest.map_or(row0, |l| l + 1), |r| r + row0);
                        let mut col_next = col0;
                        let mut cells = Vec::new();
                        placing_through(t, k, &mut cells, &mut self.through);
                        for cell in cells {
                            if t.part(cell) != Part::Cell {
                                continue;
                            }
                            let col = at(cell, "colNum").map_or(col_next, |c| c + col0);
                            let placed = self.put(cell, row, col);
                            note(placed, row, &mut lowest);
                            max_col = max_col.max(col);
                            col_next = col + 1;
                        }
                        next_row = row + 1;
                        next_col = col0;
                        next_col_bare = col0;
                    }
                    Part::Column => {
                        let col = at(k, "colNum").map_or(next_col_comp, |c| c + col0);
                        // A column lands, with or without cells.
                        if (0..MAX_GRID).contains(&col) {
                            self.cols = self.cols.max(col + 1);
                        }
                        let mut row_next = row0;
                        let mut cells = Vec::new();
                        placing_through(t, k, &mut cells, &mut self.through);
                        for cell in cells {
                            if t.part(cell) != Part::Cell {
                                continue;
                            }
                            let row = at(cell, "rowNum").map_or(row_next, |r| r + row0);
                            let placed = self.put(cell, row, col);
                            note(placed, row, &mut lowest);
                            max_col = max_col.max(col);
                            row_next = row + 1;
                        }
                        next_col_comp = col + 1;
                        next_row = row0;
                        next_col = col + 1;
                        next_col_bare = next_col;
                    }
                    Part::Block => {
                        let (row, col) = match (at(k, "rowNum"), at(k, "colNum")) {
                            (None, None) => (next_row, next_col_bare),
                            (None, Some(c)) => (next_row, c + col0),
                            (Some(r), None) => (r + row0, next_col),
                            (Some(r), Some(c)) => (r + row0, c + col0),
                        };
                        let mut inner = Vec::new();
                        placing_through(t, k, &mut inner, &mut self.through);
                        let (furthest, low) = self.place(t, &inner, row, col);
                        if let Some(low) = low {
                            note(true, low, &mut lowest);
                        }
                        max_col = max_col.max(furthest);
                        next_row = row;
                        next_col = col;
                        next_col_bare = furthest + 1;
                    }
                    Part::Through | Part::Other => {}
                }
            }
            (max_col, lowest)
        }
    }
}
