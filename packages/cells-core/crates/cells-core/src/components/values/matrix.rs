//! `<matrix>`: a math whose value is a matrix (ADR 0041, decision 8), of
//! its rows or its columns, and those rows and columns (`<row>` and
//! `<column>` under a matrix, ADR 0055).

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::values::math::level_post;
use crate::error::{Error, Result};
use crate::limits::MAX_MATRIX_ENTRIES;
use crate::program::{Post, Simplify, SymKind};

component! {
    /// `<matrix>`: a math cell holding a matrix, of its `<row>`s (each a
    /// list of entries, as a `<mathList>`'s), else of its `<column>`s,
    /// rows and columns shorter than the longest filled with
    /// `defaultEntry` (0); `numRows` and `numColumns`, literal numbers,
    /// fill or cut it to that size. With no row or column its children
    /// are one entry (a 1 by 1 matrix), or, one reference alone, the
    /// expression it names. `numRows`, `numColumns` and `matrixSize` are
    /// its size.
    tags: ["matrix"],
    flags: [copyable, no_num_values, matrix],
    text: Math(expr, value),
    child_types { row: MatrixRow, column: MatrixColumn }
    extend_value: Expr(extended),
    default_prop: value,
    props {
        expr: by_planner { rendered, expr_of: expr },
        value: by_planner { rendered, expr_of: expr },
        numRows: by_planner { rendered },
        numColumns: by_planner { rendered },
        anchorX: anchor(0),
        anchorY: anchor(1),
        // Attributes read back as the current core shows them (ADR 0124).
        format: echo_choice(&["text", "latex"]),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        expand: echo("false"),
        renderMode: echo_choice(&["inline", "display"]),
        createVectors: echo("false"),
        createIntervals: echo("false"),
        // Its entries are ordered, whatever is written, as the current
        // core's matrix (#2866).
        unordered: computed(OpSpec::Copy, [(0.0)]) { boolean, derived },
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        displayBlanks: echo("true"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // What a full simplify assumes, as written, else the blank, as a
        // `<math>`'s (ADR 0102); made only where read.
        assumptions: by_planner { derived, expr_of: assumptions },
    }
    combined_props {
        matrixSize: [numRows, numColumns],
    }
    // Its value by the current core's name: `$A.matrix[2][3]` is the
    // entry `$A[2][3]` is (CORE-REQUESTS row 157).
    alternate_names {
        matrix: value,
    }
    // How it is typeset, inline or display: its view's, as a `<math>`'s
    // (#2866).
    presentation { renderMode }
    // Of several `<math>` children, the last (REFERENCES-1.7).
    read_once { Label, ShortDescription, Math }
    attributes {
        numRows: Value,
        numColumns: Value,
        // Math, a reference in it followed by each entry filled in with
        // it (#5362).
        defaultEntry: Math,
        simplify: Text,
        expand: On,
        createVectors: On,
        createIntervals: On,
        // What a full simplify assumes (ADR 0102).
        assumptions: Math,
        // Read only by a math's own text, which a matrix has none of, and
        // not by its rows', as the current core's: accepted and read back
        // (#2866).
        format: Text,
        // How the text of its entries is read, a row's and a column's
        // too (`PlanCtx::list_read_opts`), as a math list's items'.
        splitSymbols: Bool(true),
        functionSymbols: Text,
        parseScientificNotation: Bool(false),
    }
    // Each entry filled in: what was written to it, and whether one was
    // (#5363).
    params { FILLED, FILL_ENTERED }
    children: List,
    planner: Plan(plan),
}

/// One row or column of a matrix (`<row>` or `<column>` under a
/// `<matrix>`): its entries, as a `<mathList>`'s.
pub(crate) mod line {
    use super::*;

    component! {
        /// A list of entries, one per piece of its text and per
        /// reference, as a `<mathList>`'s.
        tags {
            /// `<row>` under a `<matrix>`.
            "matrixRow",
            /// `<column>` under a `<matrix>`.
            "matrixColumn",
        }
        flags: [copyable, internal, no_num_values, copy_replaces_entries],
        // A `<cell>` in it is one entry, a math, as in a tabular's row
        // (#3241).
        child_types { cell: Math }
        default_prop: maths,
        props {
            numComponents: by_planner,
            text: by_planner { text },
        }
        list {
            names: [maths, values],
            item: math,
            values: math of Math, entries: children,
        }
        children: List,
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        // As many coordinates as a value gives: refused, not one entry.
        let entries = ctx.list_entries(attrs.children.clone(), f64::INFINITY)?;
        if (entries.iter()).any(|e| matches!(e, ListEntry::Ref(p) if ctx.ref_list_parts(*p))) {
            return Err(Error::Unsupported(
                "the coordinates of a point in a matrix, as many as a value gives".into(),
            ));
        }
        let (mut wiring, n) = super::super::plan_list(ctx, attrs.children, f64::INFINITY)?;
        let text = super::super::joined_entries(&mut wiring, n, false);
        wiring.set_planned(Planned {
            numComponents: Wire::constant(n as f64),
            text: text.into(),
        });
        Ok(wiring)
    }
}

/// A size attribute: a literal number, None when absent or no size a
/// matrix has, an error at it (DIAGNOSTICS-2.8); a size that follows a
/// value would make the matrix's shape structural (ADR 0041, decision 2),
/// which is not done.
fn size(
    ctx: &mut PlanCtx<'_, '_>,
    name: &'static str,
    source: Option<Source>,
) -> Result<Option<usize>> {
    match source {
        None => Ok(None),
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => {
            Ok(super::whole_count(ctx, name, v, 1..=MAX_MATRIX_ENTRIES))
        }
        Some(_) => Err(Error::Unsupported(format!(
            "<matrix {name}> that follows a value: a structural matrix"
        ))),
    }
}

/// Its expression: its rows' (or columns') entries by row, made a matrix
/// in the engine (`Post::Matrix`), filled and cut to its size.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let num_rows = size(ctx, "numRows", attrs.numRows)?;
    let num_columns = size(ctx, "numColumns", attrs.numColumns)?;
    let mut rows: Vec<Vec<ExprId>> = Vec::new();
    let mut columns: Vec<Vec<ExprId>> = Vec::new();
    let mut others = Vec::new();
    // How many of `others` are `<math>` children (REFERENCES-1.7).
    let mut maths = 0;
    // A repeat of rows or of columns counted literally: each iteration's
    // one (#5093).
    let mut pieces = Vec::with_capacity(attrs.children.len());
    for piece in attrs.children {
        if let ListPiece::Element(p) = piece
            && let Some((
                ty @ (crate::components::ComponentType::MatrixRow
                | crate::components::ComponentType::MatrixColumn),
                Some(refs),
            )) = ctx.repeat_objects(p, crate::limits::MAX_VEC_IN)
        {
            pieces.extend(refs.into_iter().map(|q| (ListPiece::Element(q), Some(ty))));
        } else {
            pieces.push((piece, None));
        }
    }
    for (piece, made) in pieces {
        let kind = match &piece {
            _ if made.is_some() => made,
            // A `<math>` the matrix supersedes is not read.
            ListPiece::Element(p) if ctx.superseded_ref(*p) => continue,
            ListPiece::Element(p) => ctx.reference_type(*p)?,
            _ => None,
        };
        let lines = match kind {
            Some(crate::components::ComponentType::MatrixRow) => &mut rows,
            Some(crate::components::ComponentType::MatrixColumn) => &mut columns,
            _ => {
                maths += usize::from(kind == Some(crate::components::ComponentType::Math));
                others.push(piece);
                continue;
            }
        };
        let mut line = Vec::new();
        for entry in ctx.list_entries(vec![piece], f64::INFINITY)? {
            line.push(entry_expr(ctx, &entry)?);
        }
        lines.push(line);
    }
    // A keyword `simplify` does not take is an error at it, and the matrix
    // is made as if it were not written (DIAGNOSTICS-2.8).
    let written = attrs.simplify.as_deref();
    let simplify = match level_post(written, attrs.expand) {
        Ok(_) => written.and_then(crate::program::simplify_level),
        Err(error) => {
            ctx.error_not_boxing(&error);
            None
        }
    }
    .unwrap_or_default();
    let (vectors, intervals) = (attrs.createVectors, attrs.createIntervals);
    let post = |rows: u32, cols: u32| Post::Matrix {
        rows,
        cols,
        simplify,
        expand: attrs.expand,
        vectors,
        intervals,
    };
    // A `<math>` beside rows or columns is ignored; of several `<math>`
    // children, the last is used (REFERENCES-1.7). Each is a warning
    // (`doenet-w0194`).
    if maths > 0 && !(rows.is_empty() && columns.is_empty()) {
        ctx.warn_with(
            "doenet-w0194",
            "A <math> written beside the <row> or <column> children of a <matrix> is ignored: the rows or columns give the matrix its entries.",
            &[("reason", "rows".into())],
        );
    } else if ctx.supersedes(crate::components::ComponentType::Math) {
        ctx.warn_with(
            "doenet-w0194",
            "A `<matrix>` uses one `<math>` child, the last one written, so the others are ignored. To make one expression from several, write it in one `<math>`.",
            &[("reason", "several".into())],
        );
    }
    let mut wiring = ElemWiring::of(ctx.component_type());
    let mut ref_functions = Vec::new();
    // With no row, column or size, its value is the matrix its content, one
    // math, is read as: a matrix itself, a vector its column, a transposed
    // one its row, anything else one entry. Its size is known as it runs.
    let one = if !(rows.is_empty() && columns.is_empty())
        || num_rows.is_some()
        || num_columns.is_some()
        || others.is_empty()
    {
        None
    } else if let [ListPiece::Reference(p) | ListPiece::Element(p)] = others[..] {
        // One to a number is the one entry of a grid, below.
        match ctx.ref_kind(p) {
            Some(ValueKind::Number) => None,
            _ => Some((entry_expr(ctx, &ListEntry::Ref(p))?, Some(p))),
        }
    } else if others.iter().any(|p| matches!(p, ListPiece::Element(_))) {
        None
    } else {
        let nodes = ctx.content_nodes();
        let opts = crate::sym::ParseOpts {
            ref_functions: ctx.ref_function_symbols(&[]),
            ..ctx.list_read_opts().unwrap_or_default()
        };
        let id = ctx.reading_one_value(|ctx| ctx.math_read_with(&nodes, opts))?;
        Some((id, None))
    };
    if let Some((id, lone)) = one {
        let post = Post::normalized(simplify, attrs.expand);
        let post = match simplify {
            // A level is applied to no shapes made first: refused rather
            // than one of the two left out.
            Simplify::Level(_) if vectors || intervals => {
                return Err(Error::Unsupported(
                    "a <matrix> of one math with createVectors or createIntervals and a simplify short of full"
                        .into(),
                ));
            }
            _ => post.with_shapes(vectors, intervals),
        };
        let mut wiring = wiring_of(id, post);
        let is_matrix = lone.is_some_and(|p| {
            ctx.ref_elem_type(p) == Some(crate::components::ComponentType::Matrix)
        });
        if !is_matrix {
            // A math lowered to numbers has no handle to name: as written,
            // or read as math where it is simplified or expanded.
            let written = lone
                .filter(|_| post == Post::None)
                .and_then(|p| ctx.lowered_math(p));
            let expr = written.unwrap_or_else(|| Source::sym_expr(id, post));
            wiring.replace(Props::PORTS.expr, expr);
        }
        assuming(
            ctx,
            &mut wiring,
            simplify,
            attrs.expand,
            attrs.assumptions.as_deref(),
            (id, post),
        )?;
        if !is_matrix {
            wiring.wrap(Props::PORTS.expr, OpSpec::Sym(SymKind::AsMatrix));
        }
        return Ok(wiring);
    }
    // Its rows, by row: of its rows, its columns turned, or its children
    // as one entry.
    let mut grid: Vec<Vec<ExprId>> = if !rows.is_empty() {
        rows
    } else if !columns.is_empty() {
        let n = columns.iter().map(Vec::len).max().unwrap_or(0);
        (0..n)
            .map(|i| columns.iter().filter_map(|c| c.get(i).copied()).collect())
            .collect()
    } else if others.is_empty() {
        Vec::new()
    } else {
        // Its text, with the references its `referencesAreFunctionSymbols`
        // names function symbols (#2986); not beside an element, which this
        // reads apart.
        if !others.iter().any(|p| matches!(p, ListPiece::Element(_))) {
            ref_functions = ctx.ref_function_symbols(&[]);
        }
        let mut ids = Vec::new();
        for piece in others {
            for entry in ctx.list_entries(vec![piece], f64::INFINITY)? {
                ids.push(entry_expr(ctx, &entry)?);
            }
        }
        // Written one after another, they multiply (`2<math>x</math>`).
        vec![vec![ctx.operator_expr(&ids, |texts| texts.join(" "))]]
    };
    let width = grid.iter().map(Vec::len).max().unwrap_or(0);
    let n_rows = num_rows.unwrap_or(if grid.is_empty() && num_columns.is_some() {
        1
    } else {
        grid.len()
    });
    let n_cols = num_columns.unwrap_or(if width == 0 && num_rows.is_some() {
        1
    } else {
        width
    });
    if n_rows.saturating_mul(n_cols) > MAX_MATRIX_ENTRIES {
        return Err(Error::TooLarge(format!(
            "a <matrix> of {n_rows} rows and {n_cols} columns is larger than the core \
             builds: more than {MAX_MATRIX_ENTRIES} entries"
        )));
    }
    // `defaultEntry`, 0 where not written.
    // Literal text is read as an entry is, and is an error where it is
    // none; with a reference, as math.
    let written = attrs.defaultEntry.as_deref();
    let fill = match written.map(|nodes| (nodes, ctx.literal_text(nodes))) {
        Some((nodes, None)) => {
            let opts = ctx.list_read_opts().unwrap_or_default();
            ctx.math_read_with(nodes, opts)?
        }
        Some((_, Some(text))) => ctx
            .entry_math(&ListEntry::Text(0, text.clone()))
            .ok_or_else(|| Error::BadValue {
                attr: "defaultEntry".into(),
                text,
            })?,
        None => ctx
            .entry_math(&ListEntry::Text(0, "0".into()))
            .expect("0 is math"),
    };
    // Each entry filled in follows `defaultEntry` until a change is written
    // to it, then holds that, saved (SAVING-2.1, #5363): an entry of its
    // own, not the one all of them share.
    let mut followed = None;
    let mut filled = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, k: usize| {
        let followed =
            *followed.get_or_insert_with(|| wiring.hidden(Source::sym_expr(fill, Post::None)));
        let k = k as u32;
        let entered =
            wiring.hidden_wire(Wire::given(GivenId::ParamAt(param::FILL_ENTERED, k), 0.0));
        let held = wiring.hidden_wire(Wire::given_math(GivenId::ParamAt(param::FILLED, k), None));
        let port = wiring.hidden(Source::vector(
            crate::program::VecOp::Follow,
            vec![entered, followed, held],
        ));
        ctx.own_port_leaf(port)
    };
    grid.resize(n_rows, Vec::new());
    let mut entries = Vec::with_capacity(n_rows * n_cols);
    for mut row in grid {
        row.truncate(n_cols);
        while row.len() < n_cols {
            let k = entries.len() + row.len();
            row.push(filled(ctx, &mut wiring, k));
        }
        entries.extend(row);
    }
    if entries.is_empty() {
        entries.push(filled(ctx, &mut wiring, 0));
    }
    // A `defaultEntry` a reader sets, some entry filled with it: what they
    // enter, a blank or a value of several entries included, is that
    // entry's until a change is written to it (DIAGNOSTICS-2.9, #5180).
    if followed.is_some() && ctx.attr_reads_an_input("defaultEntry") {
        ctx.info_at_attribute(
            Some("defaultEntry"),
            "cells-default-entry-from-a-reader",
            "A reader can set this `<matrix>`'s `defaultEntry`: the entries filled in with it show what they enter, a blank while it is blank.",
            &[],
        );
    }
    let id = ctx.operator_expr(&entries, |texts| texts.join(", "));
    let opts = crate::sym::ParseOpts {
        ref_functions,
        ..ctx.list_read_opts().unwrap_or_default()
    };
    if !opts.is_default() {
        ctx.read_as(id, opts);
    }
    let post = post(n_rows as u32, n_cols as u32);
    wiring.set_planned(Planned {
        // A matrix cell whatever its entries: of numbers too (`[[0], [0]]`).
        expr: Source::sym_expr(id, post).into(),
        value: Source::value_of(Props::PORTS.expr, Props::PORTS.expr).into(),
        numRows: Wire::constant(n_rows as f64),
        numColumns: Wire::constant(n_cols as f64),
        assumptions: Wire::absent(),
    });
    assuming(
        ctx,
        &mut wiring,
        simplify,
        attrs.expand,
        attrs.assumptions.as_deref(),
        (id, post),
    )?;
    Ok(wiring)
}

/// Its `assumptions` (ADR 0102): its expression `held` simplified under
/// them where it simplifies fully, as a `<math>`'s, and the prop.
fn assuming(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    simplify: Simplify,
    expand: bool,
    assumptions: Option<&[crate::dast::NodeId]>,
    held: crate::components::operators::over_math::Held,
) -> Result<()> {
    let full = simplify == Simplify::Full;
    let (expr, prop) = crate::components::operators::over_math::assuming(
        ctx,
        wiring,
        assumptions,
        full.then_some(held),
        expand,
        Wire::absent(),
    )?;
    if full && assumptions.is_some() {
        wiring.replace(Props::PORTS.expr, expr.source);
    }
    wiring.set_planned([(Props::PORTS.assumptions, prop)]);
    Ok(())
}

/// A matrix holding the expression `id` as it is, `post` applied: its
/// size read from the value (`SymKind::MatrixSize`), as a matrix input
/// reads one.
fn wiring_of(id: ExprId, post: Post) -> ElemWiring {
    let at = Props::PORTS;
    let size = |cols| {
        Wire::computed(
            OpSpec::Sym(SymKind::MatrixSize {
                cols,
                remembers: false,
            }),
            vec![at.expr],
        )
    };
    let mut wiring = ElemWiring::of(crate::components::ComponentType::Matrix);
    wiring.set_planned(Planned {
        expr: Source::Flow(Flow::MathHandle(id, post)).into(),
        value: Source::value_of(at.expr, at.expr).into(),
        numRows: size(false),
        numColumns: size(true),
        assumptions: Wire::absent(),
    });
    wiring
}

/// A matrix that `extend="$x.prop"` makes of the value: the expression it
/// names, a leaf of it, unsimplified.
fn extended(id: ExprId, _: crate::program::Post) -> Vec<Source> {
    wiring_of(id, Post::None).finish().0
}

/// An entry as the engine reads it: a piece of text as written, math text,
/// or a reference's leaf.
fn entry_expr(ctx: &mut PlanCtx<'_, '_>, entry: &ListEntry) -> Result<ExprId> {
    ctx.entry_math(entry).ok_or_else(|| {
        Error::Unsupported(match entry {
            ListEntry::Text(_, text) => format!("a matrix entry that is no math: {text}"),
            _ => "a matrix entry that is no math".into(),
        })
    })
}

#[cfg(test)]
#[path = "matrix.spec.rs"]
mod spec;
