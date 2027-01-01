//! `<matrixInput>`: a grid of math inputs the matrix input owns (ADR 0045),
//! sized `numRows` by `numColumns`, its rows a structural sequence of rows
//! and each row one of boxes (ADR 0041, decision 2), and the matrix they
//! make (ADR 0041, decision 8).

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::{AggOp, Aggregate, Collection};
use crate::document::NO_EDIT;
use crate::error::{Error, Result};
use crate::limits::MAX_MATRIX_BOXES;
use crate::program::{Post, SymKind, VecOp};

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
    flags: [copyable, worked, derived_items],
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
        // What a `copyWithState`'s boxes start as: its source's matrix,
        // edits not entered included, as it is when the copy is made
        // (COPIES-1.2, `Planning::seed_matrix`, #5826).
        copiedEntries: by_planner { private, expr_of: copiedEntries },
        defaultEntry: by_planner { expr_of: defaultEntry },
        // Whether a student changed it: the bridge writes 1 with a
        // student's write (ADR 0094).
        valueChanged: by_planner { interactive, boolean },
        // Whether a student changed or typed in it (INTERACTION-1.8,
        // #5820); `boxTyped`, whether they typed in a box.
        immediateValueChanged: by_planner { boolean },
        boxTyped: by_planner { private, written_by_action, boolean },
        immediateValue: by_planner { expr_of: immediateValue },
        // Attributes read back as the current core shows them (ADR 0124).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        labelIsName: echo("false"),
        // Whether the reader's focus is in it: written by its
        // `focusChanged`, never saved (`Document::save_state`).
        focused: by_planner { written_by_action, boolean },
        showSizeControls: echo("true"),
        // The least width of each box, a size
        // (`super::min_component_width`).
        minComponentWidth: by_planner { text, rendered },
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
        // The value as a matrix, as the current core's `matrix`.
        matrix: value,
    }
    presentation { showSizeControls }
    attributes {
        numRows: Value,
        numColumns: Value,
        minComponentWidth: Content,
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
    params { VALUE_CHANGED, BOX_TYPED, FOCUSED, ROWS_ENTERED, COLUMNS_ENTERED, COPIED_ENTRIES }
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
        /// with that entry replaced; an entry a resize adds is
        /// `defaultEntry` (#5249). `numRows`, `numColumns` and `prefill`
        /// are read and ignored, as in the current core.
        tags: ["matrixInput"],
        flags: [copyable, internal, worked, derived_items],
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
            // Whether it is bound to a `<vector>` or a `<matrix>`, whose
            // size can't change: its size controls aren't drawn (#5249).
            sizeFixed: by_planner { private, rendered, boolean },
            // Whether a student changed it: the bridge writes 1 with a
            // student's write (ADR 0094).
            valueChanged: by_planner { interactive, boolean },
            // Whether a student changed or typed in it (INTERACTION-1.8,
            // #5820); `boxTyped`, whether they typed in a box.
            immediateValueChanged: by_planner { boolean },
            boxTyped: by_planner { private, written_by_action, boolean },
            immediateValue: by_planner { expr_of: immediateValue },
            // Attributes read back as the current core shows them (ADR 0124).
            labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
            // Its label as text (INHERITANCE-1.9; `plan_label`).
            label: display { text },
            labelIsName: echo("false"),
            // Whether the reader's focus is in it: written by its
            // `focusChanged`, never saved (`Document::save_state`).
            focused: by_planner { written_by_action, boolean },
            showSizeControls: echo("true"),
            // As the matrix input's (`super::min_component_width`).
            minComponentWidth: by_planner { text, rendered },
            format: echo_choice(&["text", "latex"]),
            splitSymbols: echo("true"),
            parseScientificNotation: echo("false"),
            unionFromU: echo("false"),
            // How its numbers show, and its value as text, as the matrix
            // input's.
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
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
            // The value as a matrix, as the current core's `matrix`.
            matrix: value,
        }
        presentation { showSizeControls }
        attributes {
            bindValueTo: Ref,
            minComponentWidth: Content,
            numRows: Written,
            numColumns: Written,
            prefill: Written,
            // As the matrix input's, read for what an entry a resize adds
            // holds (#5249).
            defaultEntry: Content,
            format: Text,
            // As the matrix input's (`Document::parse_math_latex_for`).
            unionFromU: Written,
            splitSymbols: Bool(true),
            functionSymbols: Text,
            parseScientificNotation: Bool(false),
        }
        actions { focusChanged: crate::components::inputs::focus_changed [Edit] }
        params { VALUE_CHANGED, BOX_TYPED, MEMORY, FOCUSED }
        children: None,
        planner: Plan(plan),
    }

    /// Its size and its boxes read from the value it is bound to.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        if ctx.writes_beside(super::BESIDE).0 {
            super::super::item_slider::warn_text(ctx);
        }
        let attrs = Attrs::of(ctx.record());
        let p = attrs.bindValueTo.ok_or_else(|| {
            Error::Unsupported("<matrixInput bindValueTo> with no reference".into())
        })?;
        let at = Props::PORTS;
        let mut wiring = ElemWiring::of(ctx.component_type());
        let value = Source::reference(p);
        // The math it names; where the type pass finds a number there, the
        // math that number is, which an entry writes as its number
        // (INTERACTION-1.1, #4937).
        let id = (ctx.operand_expr(&value)).expect("a reference has an expression");
        let math = Source::Flow(Flow::MathHandle(id, Post::None));
        let kind = ctx.ref_kind(p);
        let bound = if matches!(kind, Some(ValueKind::Number | ValueKind::Math))
            && ctx.expr_is_numeric(id)
        {
            let number = wiring.hidden(Source::op(
                OpSpec::Sym(SymKind::NumberAsMath {
                    writes: true,
                    symbolic: kind == Some(ValueKind::Math),
                }),
                vec![Arg::Ref(p, crate::compile::ir::Sel::Whole)],
            ));
            let math = wiring.hidden(math);
            Source::held_of(math, number)
        } else {
            math
        };
        // The largest grid it has had (ADR 0094): a student's state, which
        // a resize fills the entries it adds from, as the current core's
        // boxes keep what was typed into them.
        let memory = wiring.hidden_wire(Wire::given_math(GivenId::Param(param::MEMORY), None));
        // What an entry a resize adds holds where that grid has none (#5249).
        let opts = super::super::boxes_reading(
            attrs.format.as_deref(),
            attrs.splitSymbols,
            attrs.functionSymbols.as_deref(),
            attrs.parseScientificNotation,
        );
        let default_entry =
            super::given_math(ctx, attrs.defaultEntry.as_ref(), &opts, "defaultEntry")?;
        let default_entry = wiring.hidden(Source::Leaf(Leaf::given_math(default_entry)));
        let size = |cols| {
            Wire::computed(
                OpSpec::Sym(SymKind::MatrixSize {
                    cols,
                    remembers: true,
                }),
                vec![at.bound, memory, default_entry],
            )
        };
        // Bound to a vector or a matrix, it keeps their size, so its size
        // controls aren't drawn (matrixInput.bound-fixed-size).
        let fixed = ctx.matrix_input_fixed_bound();
        let none_asked = ctx
            .attr_fixed_text("showSizeControls")
            .is_some_and(|t| t.trim().eq_ignore_ascii_case("false"));
        if let Some(tag) = fixed.filter(|_| !none_asked) {
            // One written in the input has no name of the author's.
            let written = Some(ctx.ref_written(p)).filter(|w| !w.starts_with("$..="));
            let written = written.unwrap_or_else(|| format!("<{tag}>"));
            ctx.info_at_attribute(
                None,
                "cells-matrix-size-controls",
                &format!(
                    "This `<matrixInput>` is bound to `{written}`, whose size can't change, so its size controls aren't drawn. Write `showSizeControls=\"false\"` to say so."
                ),
                &[("reference", written)],
            );
        }
        let min_width =
            super::super::min_component_width(ctx, &mut wiring, attrs.minComponentWidth.as_ref())?;
        super::super::Defaults::of(ctx).plan(&mut wiring, at.displayDigits, at.displaySmallAsZero);
        let touched = super::super::changed_or_typed(&mut wiring, at.valueChanged, at.boxTyped);
        wiring.set_planned(Planned {
            immediateValueChanged: touched,
            boxTyped: Wire::param(param::BOX_TYPED, 0.0),
            immediateValue: Source::aggregate(super::grid(at.numRows, at.numColumns, true)).into(),
            minComponentWidth: min_width,
            valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
            focused: Wire::param(param::FOCUSED, 0.0),
            value: Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]),
            expr: Source::aggregate(super::grid(at.numRows, at.numColumns, false)).into(),
            numRows: size(false),
            numColumns: size(true),
            bound: bound.into(),
            sizeFixed: Source::constant(if fixed.is_some() { 1.0 } else { 0.0 }).into(),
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
            // What is typed in it and not entered, as a math input's
            // (`super::super::update_box_edit`, #5820): the value being
            // typed, and, state of the reader's, the expression typed,
            // what it was typed over and its LaTeX as typed.
            immediateValue: by_planner { rendered, expr_of: immediateValue },
            immediateEdit: by_planner { private, written_by_action, expr_of: immediateEdit },
            immediateBase: by_planner { private, written_by_action },
            typedLatex: by_planner { private, text, written_by_action },
        }
        actions {
            updateImmediateValue: crate::components::inputs::update_box_edit [Edit],
            updateValue: crate::components::inputs::enter_box_edit,
        }
        params { ENTERED, IMMEDIATE_EDIT, IMMEDIATE_BASE, TYPED_LATEX }
        children: None,
    }
}

/// What a matrix input holds beside what it is bound to.
const BESIDE: &[&str] = &["label", "shortDescription", "description"];

/// The grid of the boxes' expressions, `rows` by `cols` (ADR 0045); with
/// `immediate`, of what is being typed in each (#5820).
fn grid(rows: Port, cols: Port, immediate: bool) -> Aggregate {
    Aggregate {
        op: AggOp::Grid {
            rows: rows.index() as u8,
            cols: cols.index() as u8,
            immediate,
        },
        over: Collection::Boxes,
    }
}

/// Its size, what its boxes start as, and its matrix, the grid of the
/// boxes' expressions.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // One reference, or one `<math>`, as its child is its `bindValueTo`
    // (`Dast::write_matrix_input_children`, #4937); text is no child of
    // its; anything else written in it is refused rather than left out.
    let (text, other) = ctx.writes_beside(BESIDE);
    if other {
        return Err(Error::Unsupported(
            "a <matrixInput> holding other than one reference: write the reference, or bindValueTo"
                .into(),
        ));
    }
    if text {
        super::item_slider::warn_text(ctx);
    }
    let attrs = Attrs::of(ctx.record());
    let opts = super::boxes_reading(
        attrs.format.as_deref(),
        attrs.splitSymbols,
        attrs.functionSymbols.as_deref(),
        attrs.parseScientificNotation,
    );
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(ctx.component_type());
    // A prefill with references in it (`prefill="$A"`) is followed, its size
    // and each entry until the reader enters one (ADR 0012, amended;
    // INTERACTION-1.2).
    let followed = match &attrs.prefill {
        Some(v) => match &v.value {
            ChildValue::Reference(p) => ctx.operand_expr(&Source::reference(*p)),
            ChildValue::Math if v.references > 0 => {
                Some(ctx.math_read_with(&v.nodes, opts.clone())?)
            }
            _ => None,
        },
        None => None,
    };
    if followed.is_some() && ctx.copies_state() {
        return Err(Error::Unsupported(
            "copyWithState of a <matrixInput> whose prefill has a reference".into(),
        ));
    }
    let prefill = match followed {
        Some(_) => None,
        None => given_math(ctx, attrs.prefill.as_ref(), &opts, "prefill")?,
    };
    let default_entry = given_math(ctx, attrs.defaultEntry.as_ref(), &opts, "defaultEntry")?;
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
            let n = crate::components::values::whole_count(ctx, name, v, 0..=MAX_MATRIX_BOXES);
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
        return Err(crate::limits::too_many_boxes(boxes));
    }
    let mut size = |source: Option<Source>, a: Attr, v: u32, cols: bool| {
        let follows = followed.is_some() && source.is_none();
        let raw = Wire::attr(a, source).unwrap_or_else(|| Wire::given_by(a, f64::from(v)));
        // The size of the prefill it follows, until it is changed.
        let raw = if follows {
            let entered = if cols {
                param::COLUMNS_ENTERED
            } else {
                param::ROWS_ENTERED
            };
            let entered = wiring.param(entered, 0.0);
            let of_prefill = wiring.hidden(Source::op(
                OpSpec::Sym(SymKind::MatrixSize {
                    cols,
                    remembers: true,
                }),
                vec![
                    Arg::Own(at.prefill),
                    Arg::Const(crate::program::MISSING),
                    Arg::Const(crate::program::MISSING),
                ],
            ));
            let held = wiring.hidden_wire(raw);
            Source::vector(VecOp::Follow, vec![entered, of_prefill, held]).into()
        } else {
            raw
        };
        let raw = wiring.hidden_wire(raw);
        let rounded = wiring.hidden(Source::computed(OpSpec::Round, vec![raw]));
        let zero = wiring.hidden(Source::constant(0.0));
        Wire::computed(OpSpec::NanTo, vec![rounded, zero])
    };
    let num_rows = size(rows, attr::numRows, prefill_size.0, false);
    let num_columns = size(columns, attr::numColumns, prefill_size.1, true);
    let min_width = super::min_component_width(ctx, &mut wiring, attrs.minComponentWidth.as_ref())?;
    super::Defaults::of(ctx).plan(&mut wiring, at.displayDigits, at.displaySmallAsZero);
    let touched = super::changed_or_typed(&mut wiring, at.valueChanged, at.boxTyped);
    wiring.set_planned(Planned {
        immediateValueChanged: touched,
        boxTyped: Wire::param(param::BOX_TYPED, 0.0),
        immediateValue: Source::aggregate(grid(at.numRows, at.numColumns, true)).into(),
        minComponentWidth: min_width,
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        focused: Wire::param(param::FOCUSED, 0.0),
        value: Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]),
        expr: Source::aggregate(grid(at.numRows, at.numColumns, false)).into(),
        numRows: num_rows,
        numColumns: num_columns,
        prefill: match followed {
            Some(id) => Source::sym_expr(id, Post::None).into(),
            None => Source::Leaf(Leaf::given_math(prefill)).into(),
        },
        copiedEntries: Source::Leaf(Leaf::given_math(None)).into(),
        defaultEntry: Source::Leaf(Leaf::given_math(default_entry)).into(),
    });
    Ok(wiring)
}

/// A prefill or default entry: literal math, read as `opts` say
/// (`boxes_reading`), as a constant expression; none when not given.
fn given_math(
    ctx: &mut PlanCtx<'_, '_>,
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
    let read = super::literal_math(&text, opts)
        .map(Some)
        .map_err(|reason| Error::BadMath { text, reason });
    // Math it can't read is an error at the attribute, which is read as not
    // written (DIAGNOSTICS-2.8, #5234).
    match read {
        Err(error @ Error::BadMath { .. }) => {
            ctx.error_at_attribute(name, error.code(), &error.to_string(), &error.args());
            Ok(None)
        }
        read => read,
    }
}

/// A row of an unbound grid: its count of columns, and what its boxes
/// start as: the prefill, or, of one followed, its row there; of a
/// `copyWithState`, its row of what the source held.
fn row(ctx: &mut ItemCtx<'_>) -> row::Planned {
    let at = Props::PORTS;
    let copied = ctx.maker_copies_state();
    let prefill = ctx.owner(if copied { at.copiedEntries } else { at.prefill });
    row::Planned {
        numColumns: Wire::own(ctx.owner(at.numColumns)),
        prefill: if copied || ctx.maker_reads("prefill") {
            let row = ctx.index();
            Wire::computed(OpSpec::Sym(SymKind::Entry), vec![prefill, row])
        } else {
            Wire::own(prefill)
        },
        defaultEntry: Wire::own(ctx.owner(at.defaultEntry)),
    }
}

/// A box of an unbound grid: an essential expression that starts as the
/// prefill's entry at its row and column, else the default entry; of a
/// prefill followed, that entry until one is entered, and of a
/// `copyWithState`, the entry its source held there. An extend's box is
/// its source's there, which typing writes.
fn cell(ctx: &mut ItemCtx<'_>) -> cell::Planned {
    let at = row::Props::PORTS;
    let own = cell::Props::PORTS;
    let expr: Wire = if let Some(source) = ctx.source_item("expr") {
        source.into()
    } else if ctx.maker_copies_state() || ctx.maker_reads("prefill") {
        let (line, default, col) = (
            ctx.owner(at.prefill),
            ctx.owner(at.defaultEntry),
            ctx.index(),
        );
        let entry = ctx.computed(OpSpec::Sym(SymKind::Entry), vec![line, col]);
        let entry = ctx.computed(OpSpec::NanTo, vec![entry, default]);
        ctx.following(cell::param::ENTERED, entry).into()
    } else {
        ctx.seed_entry(at.prefill, at.defaultEntry).into()
    };
    let value = Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![own.expr]);
    typed_cell(ctx, value, expr)
}

/// A row of a bound grid: its count of columns, its position, and the
/// bound value.
fn bound_row(ctx: &mut ItemCtx<'_>) -> bound_row::Planned {
    let at = bound::Props::PORTS;
    bound_row::Planned {
        numColumns: Wire::own(ctx.owner(at.numColumns)),
        rowIndex: Wire::own(ctx.index()),
        // As the matrix its boxes are of: an entry of a tuple is a row of
        // one box, whatever it holds (`(1, 2)` of `((1, 2), 3)`).
        bound: Wire::computed(OpSpec::Sym(SymKind::AsMatrix), vec![ctx.owner(at.bound)]),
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
    let value = Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![own.expr]);
    let expr = Wire::computed(OpSpec::Sym(SymKind::Entry), vec![line, col]);
    typed_cell(ctx, value, expr)
}

/// A box holding `expr`, and what is typed in it and not entered (#5820),
/// as a math input's: an extend's box shares its source's edit.
fn typed_cell(ctx: &mut ItemCtx<'_>, value: Wire, expr: Wire) -> cell::Planned {
    let at = cell::Props::PORTS;
    let over = ctx.computed(OpSpec::Same, vec![at.immediateBase, at.expr]);
    let one = ctx.constant(1.0);
    let pick = ctx.computed(OpSpec::Add, vec![over, one]);
    let empty = ctx.empty_text();
    let mut shared = |name: &str, own: Wire| ctx.source_item(name).map_or(own, Wire::from);
    cell::Planned {
        value,
        expr,
        immediateValue: Source::vector(
            VecOp::Choose { n: 2 },
            vec![pick, at.expr, at.immediateEdit],
        )
        .into(),
        immediateEdit: shared(
            "immediateEdit",
            Wire::given_math(GivenId::Param(cell::param::IMMEDIATE_EDIT), None),
        ),
        immediateBase: shared(
            "immediateBase",
            Wire::param(cell::param::IMMEDIATE_BASE, NO_EDIT),
        ),
        typedLatex: shared(
            "typedLatex",
            Wire::given_text(GivenId::Param(cell::param::TYPED_LATEX), empty),
        ),
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "matrix_input.spec.rs"]
mod spec;
