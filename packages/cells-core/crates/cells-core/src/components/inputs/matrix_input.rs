//! `<matrixInput>`: a grid of math inputs the matrix input owns (ADR 0045),
//! sized `numRows` by `numColumns`, its rows a structural sequence of rows
//! and each row one of boxes (ADR 0041, decision 2), and the matrix they
//! make (ADR 0041, decision 8).

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::{AggOp, Aggregate, Collection};
use crate::error::{Error, Result};
use crate::limits::MAX_MATRIX_BOXES;
use crate::program::{Post, SymKind};

component! {
    /// `<matrixInput>`: a grid of boxes a student types into, `numRows` by
    /// `numColumns`, and `expr`, the matrix they make, whatever their size
    /// (`value` evaluates it). Its size is a structural count (ADR 0041):
    /// a change of either rebuilds the grid, and each box keeps what was
    /// typed into it by its row and column. The size is the student's:
    /// `numRows`, `numColumns` (1 by default, or the prefill's size), or
    /// what a reference names, which a request on it writes; each box
    /// starts as the `prefill`'s entry there, else `defaultEntry` (blank).
    /// With `bindValueTo` it is a bound matrix input ([`bound`]). An
    /// answer's input (its `expr`).
    tags: ["matrixInput"],
    flags: [copyable, worked],
    reads_as: Math,
    structure: Repeat { count: numRows },
    item: MatrixInputRow(row),
    response: Math(expr),
    text: Math(expr, value),
    needs: Label,
    rewrite { bindValueTo: BoundMatrixInput }
    default_prop: value,
    props {
        // Shown or not, a display setting (ADR 0071).
        hide: display,
        value: by_planner { expr_of: expr },
        expr: by_planner { rendered, expr_of: expr },
        numRows: by_planner { interactive, rendered },
        numColumns: by_planner { interactive, rendered },
        prefill: by_planner { expr_of: prefill },
        defaultEntry: by_planner { expr_of: defaultEntry },
        // Whether a student changed it: the bridge writes 1 with a
        // student's write (ADR 0094).
        valueChanged: by_planner { interactive, boolean },
        // Attributes read back as the current core shows them (ADR 0124).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        labelIsName: echo("false"),
        // Whether the reader's focus is in it: written by its
        // `focusChanged`, never saved (`Document::save_state`).
        focused: by_planner { written_by_action, boolean },
        showSizeControls: echo("true"),
        format: echo_choice(&["text", "latex"]),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        unionFromU: echo("false"),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // Its value as text, its numbers shown as its display settings
        // say, as a math input's (`text`).
        text: computed(
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false, plain: false }),
            [expr, value, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation]
        ) { text, derived },
    }
    combined_props {
        matrixSize: [numRows, numColumns],
    }
    alternate_names {
        immediateValueChanged: valueChanged,
        immediateValue: value,
        // The value as a matrix, as the current core's `matrix`.
        matrix: value,
    }
    presentation { showSizeControls, minComponentWidth }
    attributes {
        numRows: Value,
        numColumns: Value,
        prefill: Content,
        defaultEntry: Content,
        format: Text,
        // A `U` standing apart in what is typed into a box read as a
        // union, as a math input reads it (`Document::parse_math_latex_for`).
        unionFromU: Bool(false),
        // How its boxes, its prefill and its default entry read math
        // (`boxes_reading`).
        splitSymbols: Bool(true),
        functionSymbols: Text,
        parseScientificNotation: Bool(false),
    }
    actions { focusChanged: crate::components::inputs::focus_changed [Edit] }
    params { VALUE_CHANGED, FOCUSED }
    children: None,
    planner: Plan(plan),
}

/// A `<matrixInput bindValueTo>`: its size and every box read from the
/// value it is bound to.
pub(crate) mod bound {
    use super::*;

    component! {
        /// `<matrixInput bindValueTo="$m">`: the value `$m` names, as the
        /// expression it stands for, is `bound`; its size is `bound`'s
        /// read as a matrix (a tuple or vector a column, a transposed one
        /// a row), and each box its entry there. A request on the size
        /// writes `bound` resized, and typing into a box writes `bound`
        /// with that entry replaced. `numRows`, `numColumns`, `prefill`
        /// and `defaultEntry` are read and ignored, as in the current
        /// core.
        tags: ["matrixInput"],
        flags: [copyable, internal, worked],
        reads_as: Math,
        structure: Repeat { count: numRows },
        item: BoundMatrixInputRow(super::bound_row),
        response: Math(expr),
        text: Math(expr, value),
        needs: Label,
        default_prop: value,
        props {
            value: by_planner { expr_of: expr },
            expr: by_planner { rendered, expr_of: expr },
            numRows: by_planner { interactive, rendered },
            numColumns: by_planner { interactive, rendered },
            bound: by_planner { expr_of: bound },
            // Whether a student changed it: the bridge writes 1 with a
            // student's write (ADR 0094).
            valueChanged: by_planner { interactive, boolean },
            // Attributes read back as the current core shows them (ADR 0124).
            labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
            // Its label as text (INHERITANCE-1.9; `plan_label`).
            label: display { text },
            labelIsName: echo("false"),
            // Whether the reader's focus is in it: written by its
            // `focusChanged`, never saved (`Document::save_state`).
            focused: by_planner { written_by_action, boolean },
            showSizeControls: echo("true"),
            format: echo_choice(&["text", "latex"]),
            splitSymbols: echo("true"),
            parseScientificNotation: echo("false"),
            unionFromU: echo("false"),
        }
        combined_props {
            matrixSize: [numRows, numColumns],
        }
        alternate_names {
            immediateValueChanged: valueChanged,
            immediateValue: value,
            // The value as a matrix, as the current core's `matrix`.
            matrix: value,
        }
        presentation { showSizeControls, minComponentWidth }
        attributes {
            bindValueTo: Ref,
            numRows: Written,
            numColumns: Written,
            prefill: Written,
            defaultEntry: Written,
            format: Written,
            // As the matrix input's (`Document::parse_math_latex_for`).
            unionFromU: Written,
            splitSymbols: Written,
            functionSymbols: Written,
            parseScientificNotation: Written,
        }
        actions { focusChanged: crate::components::inputs::focus_changed [Edit] }
        params { VALUE_CHANGED, MEMORY, FOCUSED }
        children: None,
        planner: Plan(plan),
    }

    /// Its size and its boxes read from the value it is bound to.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let p = attrs.bindValueTo.ok_or_else(|| {
            Error::Unsupported("<matrixInput bindValueTo> with no reference".into())
        })?;
        let at = Props::PORTS;
        let id = ctx
            .operand_expr(&Source::reference(p))
            .expect("a reference has an expression");
        let mut wiring = ElemWiring::of(ctx.component_type());
        // The largest grid it has had (ADR 0094): a student's state, which
        // a resize fills the entries it adds from, as the current core's
        // boxes keep what was typed into them.
        let memory = wiring.hidden_wire(Wire::given_math(GivenId::Param(param::MEMORY), None));
        let size = |cols| {
            Wire::computed(
                OpSpec::Sym(SymKind::MatrixSize {
                    cols,
                    remembers: true,
                }),
                vec![at.bound, memory],
            )
        };
        wiring.set_planned(Planned {
            valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
            focused: Wire::param(param::FOCUSED, 0.0),
            value: Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]),
            expr: Source::aggregate(super::grid(at.numRows, at.numColumns)).into(),
            numRows: size(false),
            numColumns: size(true),
            bound: Source::Flow(Flow::MathHandle(id, Post::None)).into(),
        });
        Ok(wiring)
    }
}

/// A row of an unbound matrix input's grid: a repeat over its columns,
/// whose item is a box.
pub(crate) mod row {
    use super::*;

    component! {
        /// A row of a `<matrixInput>`'s grid: `numColumns` boxes, made by
        /// the matrix input, and what its boxes start as.
        tags: ["_matrixInputRow"],
        flags: [internal],
        structure: Repeat { count: numColumns },
        item: MatrixInputCell(super::cell),
        props {
            numColumns: by_planner,
            prefill: by_planner { expr_of: prefill },
            defaultEntry: by_planner { expr_of: defaultEntry },
        }
        children: None,
    }
}

/// A row of a bound matrix input's grid.
pub(crate) mod bound_row {
    use super::*;

    component! {
        /// A row of a bound `<matrixInput>`'s grid: `numColumns` boxes,
        /// its position among the rows `rowIndex`, and the bound value.
        tags: ["_matrixInputRow"],
        flags: [internal],
        structure: Repeat { count: numColumns },
        item: MatrixInputCell(super::bound_cell),
        props {
            numColumns: by_planner,
            rowIndex: by_planner,
            bound: by_planner { expr_of: bound },
        }
        children: None,
    }
}

/// A box of a matrix input's grid: a math input its matrix input plans.
pub(crate) mod cell {
    use crate::components::define::*;

    component! {
        /// A box of a `<matrixInput>`'s grid, the current core's
        /// `_matrixComponentInput`: a math input whose `expr` a student
        /// types into, `value` evaluating it.
        tags: ["_matrixComponentInput"],
        flags: [internal, worked],
        default_prop: value,
        props {
            value: by_planner { interactive, rendered, expr_of: expr },
            expr: by_planner { interactive, rendered, expr_of: expr },
        }
        children: None,
    }
}

/// The grid of the boxes' expressions, `rows` by `cols` (ADR 0045).
fn grid(rows: Port, cols: Port) -> Aggregate {
    Aggregate {
        op: AggOp::Grid {
            rows: rows.index() as u8,
            cols: cols.index() as u8,
        },
        over: Collection::Boxes,
    }
}

/// Its size, what its boxes start as, and its matrix, the grid of the
/// boxes' expressions.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let opts = super::boxes_reading(
        attrs.format.as_deref(),
        attrs.splitSymbols,
        attrs.functionSymbols.as_deref(),
        attrs.parseScientificNotation,
    );
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(ctx.component_type());
    let prefill = given_math(attrs.prefill.as_ref(), &opts, "prefill")?;
    let default_entry = given_math(attrs.defaultEntry.as_ref(), &opts, "defaultEntry")?;
    // The size the author gave, else the prefill's, the student's to
    // change; one that is no whole number counts none.
    let prefill_size = prefill.as_ref().map_or((1, 1), |tree| {
        let mut engine = crate::sym::Engine::new();
        let h = engine.import(tree);
        engine.matrix_size(h)
    });
    // A size written is one its boxes can be read in (DIAGNOSTICS-2.8).
    let mut written = |name: &'static str, source: Option<Source>| match source {
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => {
            let n = crate::components::values::whole_count(
                ctx,
                name,
                v,
                0..=MAX_MATRIX_BOXES,
                "a whole number from 0 to 253",
            );
            (source.filter(|_| n.is_some()), n)
        }
        source => (source, None),
    };
    let (rows, n_rows) = written("numRows", attrs.numRows);
    let (columns, n_columns) = written("numColumns", attrs.numColumns);
    let boxes =
        n_rows.unwrap_or(prefill_size.0 as usize) * n_columns.unwrap_or(prefill_size.1 as usize);
    if (n_rows.is_some() || rows.is_none())
        && (n_columns.is_some() || columns.is_none())
        && boxes > MAX_MATRIX_BOXES
    {
        return Err(Error::TooLarge(format!(
            "a <matrixInput> of {boxes} boxes is larger than the core builds: more than \
             {MAX_MATRIX_BOXES} boxes"
        )));
    }
    let mut size = |source: Option<Source>, a: Attr, v: u32| {
        let raw = Wire::attr(a, source).unwrap_or_else(|| Wire::given_by(a, f64::from(v)));
        let raw = wiring.hidden_wire(raw);
        let rounded = wiring.hidden(Source::computed(OpSpec::Round, vec![raw]));
        let zero = wiring.hidden(Source::constant(0.0));
        Wire::computed(OpSpec::NanTo, vec![rounded, zero])
    };
    let num_rows = size(rows, attr::numRows, prefill_size.0);
    let num_columns = size(columns, attr::numColumns, prefill_size.1);
    wiring.set_planned(Planned {
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        focused: Wire::param(param::FOCUSED, 0.0),
        value: Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]),
        expr: Source::aggregate(grid(at.numRows, at.numColumns)).into(),
        numRows: num_rows,
        numColumns: num_columns,
        prefill: Source::Leaf(Leaf::given_math(prefill)).into(),
        defaultEntry: Source::Leaf(Leaf::given_math(default_entry)).into(),
    });
    Ok(wiring)
}

/// A prefill or default entry: literal math, read as `opts` say
/// (`boxes_reading`), as a constant expression; none when not given.
fn given_math(
    v: Option<&ValueChildren>,
    opts: &crate::sym::ParseOpts,
    name: &str,
) -> Result<Option<crate::sym::Tree<RefId>>> {
    let text = match v.map(|v| &v.value) {
        None | Some(ChildValue::Blank) => return Ok(None),
        Some(ChildValue::Text { text, .. }) => text.trim().to_string(),
        Some(_) => {
            return Err(Error::Unsupported(format!(
                "a <matrixInput> {name} other than literal math"
            )));
        }
    };
    if text.is_empty() {
        return Ok(None);
    }
    super::literal_math(&text, opts)
        .map(Some)
        .map_err(|reason| Error::BadMath {
            text: text.clone(),
            reason,
        })
}

/// A row of an unbound grid: its count of columns, and what its boxes
/// start as.
fn row(ctx: &mut ItemCtx<'_>) -> row::Planned {
    let at = Props::PORTS;
    row::Planned {
        numColumns: Wire::own(ctx.owner(at.numColumns)),
        prefill: Wire::own(ctx.owner(at.prefill)),
        defaultEntry: Wire::own(ctx.owner(at.defaultEntry)),
    }
}

/// A box of an unbound grid: an essential expression that starts as the
/// prefill's entry at its row and column, else the default entry.
fn cell(ctx: &mut ItemCtx<'_>) -> cell::Planned {
    let at = row::Props::PORTS;
    let own = cell::Props::PORTS;
    cell::Planned {
        value: Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![own.expr]),
        expr: ctx.seed_entry(at.prefill, at.defaultEntry).into(),
    }
}

/// A row of a bound grid: its count of columns, its position, and the
/// bound value.
fn bound_row(ctx: &mut ItemCtx<'_>) -> bound_row::Planned {
    let at = bound::Props::PORTS;
    bound_row::Planned {
        numColumns: Wire::own(ctx.owner(at.numColumns)),
        rowIndex: Wire::own(ctx.index()),
        bound: Wire::own(ctx.owner(at.bound)),
    }
}

/// A box of a bound grid: entry (row, column) of the bound value, two
/// entries inside its handle (`SymKind::Entry`, ADR 0041 decision 3: a
/// matrix read by rows, a transposed vector as its one row, a vector's
/// entry its own one), which typing writes back (ADR 0060).
fn bound_cell(ctx: &mut ItemCtx<'_>) -> cell::Planned {
    let at = bound_row::Props::PORTS;
    let own = cell::Props::PORTS;
    let bound = ctx.owner(at.bound);
    let row = ctx.owner(at.rowIndex);
    let col = ctx.index();
    let line = ctx.computed(OpSpec::Sym(SymKind::Entry), vec![bound, row]);
    cell::Planned {
        value: Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![own.expr]),
        expr: Wire::computed(OpSpec::Sym(SymKind::Entry), vec![line, col]),
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "matrix_input.spec.rs"]
mod spec;
