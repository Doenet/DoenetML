//! `<matrix>`: a math whose value is a matrix (ADR 0041, decision 8), of
//! its rows or its columns, and those rows and columns (`<row>` and
//! `<column>` under a matrix, ADR 0055).

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::components::operators::sort::{live_count, live_operands_of};
use crate::components::values::math::level_post;
use crate::error::{Error, Result};
use crate::limits::MAX_MATRIX_ENTRIES;
use crate::program::{MatrixBy, Post, Simplify, SymKind, VecOp};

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
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // Its text shows no blank where it is false (#5364).
        displayBlanks: display,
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
        expand: OnOrRef,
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
        // So is a collection whose count a value gives, but in a line written
        // in its matrix itself, which counts it.
        if !ctx.parent_plays_matrix() && !live_operands_of(ctx, entries, true).1.is_empty() {
            return Err(Error::Unsupported(
                "a row or a column of a <matrix>, of a length a value gives".into(),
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

/// A row's or a column's entries, some of them of a collection whose count
/// a value gives (`<row><sequence length="$n"/> 5</row>`): as many of each as
/// are read, where those start, and the counts (LISTS-2.2, #5988).
struct Counted {
    entries: Vec<ListEntry>,
    at: Vec<usize>,
    counts: Vec<LiveCount>,
    /// Whether the one collection is last, so nothing follows it.
    last: bool,
}

/// The entries of the row or column `piece` written in the matrix, where a
/// value says how many.
fn counted(ctx: &mut PlanCtx<'_, '_>, piece: &ListPiece) -> Result<Option<Counted>> {
    let &(ListPiece::Element(p) | ListPiece::Reference(p)) = piece else {
        return Ok(None);
    };
    // One in another template reads what is there.
    if !ctx.is_beside(p) {
        return Ok(None);
    }
    let Some((_, line)) = ctx.target_record(p)? else {
        return Ok(None);
    };
    let pieces = line.child_list();
    // Any other line is read, and what is wrong in it told of, by itself.
    let named = (pieces.iter())
        .filter_map(|piece| match piece {
            ListPiece::Reference(p) | ListPiece::Element(p) => Some(ListEntry::Ref(*p)),
            _ => None,
        })
        .collect();
    if live_operands_of(ctx, named, true).1.is_empty() {
        return Ok(None);
    }
    let entries = ctx.list_entries(pieces, f64::INFINITY)?;
    let (entries, counts, last, at) = live_operands_of(ctx, entries, true);
    Ok((!counts.is_empty()).then_some(Counted {
        entries,
        at,
        counts,
        last,
    }))
}

/// How many entries a row or column of `counted` has and one more, and the
/// entries, those after a collection moved up to follow its last.
fn counted_line(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    counted: Counted,
) -> Result<(Port, Vec<Port>)> {
    let cap = ctx.live_cap();
    let Counted {
        entries,
        at,
        counts,
        last,
    } = counted;
    let others = entries.len() - counts.len() * cap;
    let mut wires = Vec::with_capacity(entries.len());
    for entry in &entries {
        let id = entry_expr(ctx, entry)?;
        wires.push(Source::sym_expr(id, Post::None).into());
    }
    let wires = match last {
        true => wires,
        false => super::packed_entries(wiring, cap, wires, &at, &counts)?,
    };
    let count = live_count(wiring, cap, others, &counts);
    let count = wiring.hidden(Source::computed_k(OpSpec::Add, count, 1.0));
    let entries = wires.into_iter().map(|w| wiring.hidden_wire(w)).collect();
    Ok((count, entries))
}

/// The row or column `p`, that is in `cases` where it isn't written in the
/// matrix itself: how many entries it has and one more, 0 while it isn't
/// there, and the entries.
fn live_line(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
    cases: Option<(bool, Vec<(RefId, usize)>)>,
) -> Result<(Port, Vec<ExprId>)> {
    let mut there = Vec::new();
    let entries = match cases {
        None => ctx.list_entries(vec![ListPiece::Element(p)], f64::INFINITY)?,
        Some((picked, cases)) => {
            for (shown, case) in cases {
                let shown = wiring.hidden(Source::reference(shown));
                there.push(wiring.hidden(Source::computed_k(OpSpec::Eq, shown, case as f64)));
            }
            if picked {
                // Missing, and so not more, where it isn't picked.
                let count = ctx.with_prop(p, "numComponents")?;
                let count = wiring.hidden(Source::reference(count));
                let least = wiring.hidden(Source::constant(-1.0));
                there.push(wiring.hidden(Source::computed(OpSpec::Lt, vec![least, count])));
            }
            ctx.placed_entries(p).ok_or_else(|| {
                Error::Unsupported(
                    "a row or a column of a <matrix>, of a length a value gives, in a <select> or a <conditionalContent>".into(),
                )
            })?
        }
    };
    let mut count = wiring.hidden(Source::constant(entries.len() as f64 + 1.0));
    for shown in there {
        count = wiring.hidden(Source::computed(OpSpec::Mul, vec![count, shown]));
    }
    let entries: Result<Vec<ExprId>> = entries.iter().map(|e| entry_expr(ctx, e)).collect();
    Ok((count, entries?))
}

/// Refused: a level of `simplify` is applied to no shapes made first.
const SHAPES_AND_LEVEL: &str =
    "a <matrix> of one math with createVectors or createIntervals and a simplify short of full";

/// A size attribute: a literal number, None when absent or no size a
/// matrix has, an error at it (DIAGNOSTICS-2.8); and, beside it, the source
/// of one that follows a value (ATTRIBUTES-1.2, #2965).
fn size(
    ctx: &mut PlanCtx<'_, '_>,
    name: &'static str,
    source: Option<Source>,
) -> (Option<usize>, Option<Source>) {
    match source {
        None => (None, None),
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => (
            super::whole_count(ctx, name, v, 1..=MAX_MATRIX_ENTRIES),
            None,
        ),
        Some(follows) => {
            // A reader can make it no size, as if it were not written
            // meanwhile (DIAGNOSTICS-2.9, #5180).
            ctx.info_if_reader_decides(
                name,
                crate::diagnostics::Meanwhile::Unwritten,
                &format!(
                    "`{name}` is read from what a reader enters: while that isn't a whole number a <matrix> may have, it is read as not written"
                ),
            );
            (None, Some(follows))
        }
    }
}

/// A reference to a `<row>` outside a matrix, a tabular's, is ignored, with
/// a warning at it (matrix.entries, DIAGNOSTICS-2.1, #5861).
fn warn_row_of_tabular(ctx: &mut PlanCtx<'_, '_>, p: RefId) {
    let (Some(at), shown) = ctx.ref_mark(p) else {
        return;
    };
    let rows = format!("`{shown}`");
    ctx.warn_at_attribute_of(
        at,
        None,
        "doenet-w0107",
        &format!(
            "{rows} is a `<row>` of a `<tabular>`, by where it is written, so this `<matrix>` leaves it out. To write a row of a matrix in a `<setup>`, write it in a `<matrix>` there, as `<matrix name=\"mx\"><row>1 2</row></matrix>`, and use `$mx`."
        ),
        &[
            ("componentType", "matrix".into()),
            ("children", rows.clone()),
            ("rowOfTabular", "true".into()),
            ("rows", rows),
            ("numRows", "1".into()),
        ],
    );
}

/// Its expression: its rows' (or columns') entries by row, made a matrix
/// in the engine (`Post::Matrix`), filled and cut to its size.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let (num_rows, rows_follow) = size(ctx, "numRows", attrs.numRows);
    let (num_columns, columns_follow) = size(ctx, "numColumns", attrs.numColumns);
    let follows = rows_follow.is_some() || columns_follow.is_some();
    let mut rows: Vec<Vec<ExprId>> = Vec::new();
    let mut columns: Vec<Vec<ExprId>> = Vec::new();
    let mut others = Vec::new();
    // How many of `others` are `<math>` children (REFERENCES-1.7).
    let mut maths = 0;
    // Where each is written.
    let mut maths_at = Vec::new();
    // A repeat of rows or of columns counted literally: each iteration's
    // one (#5093).
    let mut pieces = Vec::with_capacity(attrs.children.len());
    // Text beside `<math>`s makes one math of them all (`1+<math>2</math>`):
    // none is superseded (matrix.entries, #5384).
    let text_beside =
        (attrs.children.iter()).any(|p| matches!(p, ListPiece::Text(_) | ListPiece::Math(_)));
    for piece in attrs.children {
        if let ListPiece::Element(p) = piece
            && let Some((ty @ (ComponentType::MatrixRow | ComponentType::MatrixColumn), Some(refs))) =
                ctx.repeat_objects(p, crate::limits::MAX_VEC_IN)
        {
            pieces.extend(
                refs.into_iter()
                    .map(|q| (ListPiece::Element(q), Some(ty), None)),
            );
        } else if let ListPiece::Element(p) = piece
            && let Some(placed) = ctx.placed_lines(p)?
        {
            // What a group, a select or a conditional holds (#5381).
            pieces.extend(placed.into_iter().map(|placed| {
                let live = placed.picked || !placed.cases.is_empty();
                let (piece, line) = (ListPiece::Element(placed.piece), placed.line);
                (piece, line, live.then_some((placed.picked, placed.cases)))
            }));
        } else {
            pieces.push((piece, None, None));
        }
    }
    let mut lines_there = Vec::new();
    let mut live = false;
    for (piece, made, cases) in pieces {
        let kind = match &piece {
            _ if made.is_some() => made,
            // A `<math>` the matrix supersedes is not read.
            ListPiece::Element(p) if !text_beside && ctx.superseded_ref(*p) => continue,
            ListPiece::Element(p) => ctx.reference_type(*p)?,
            // A reference to a row or a column of a matrix, this one's setup's
            // or another's, is that row or column (matrix.entries, #5861).
            ListPiece::Reference(p) if !text_beside => match ctx.reference_type(*p)? {
                Some(ComponentType::Row) => {
                    warn_row_of_tabular(ctx, *p);
                    continue;
                }
                ty => ty.filter(|ty| {
                    matches!(ty, ComponentType::MatrixRow | ComponentType::MatrixColumn)
                }),
            },
            _ => None,
        };
        let mut one_there = false;
        let lines = match kind {
            Some(ComponentType::MatrixRow) => &mut rows,
            Some(ComponentType::MatrixColumn) => &mut columns,
            _ => {
                if kind == Some(ComponentType::Math) {
                    maths += 1;
                    if let ListPiece::Reference(p) | ListPiece::Element(p) = &piece {
                        maths_at.extend(ctx.piece_written(*p).map(|w| w.0));
                    }
                }
                others.push(piece);
                continue;
            }
        };
        if let (Some(ty), ListPiece::Reference(p) | ListPiece::Element(p)) = (kind, &piece) {
            live |= cases.is_some();
            let counted = match &cases {
                None => counted(ctx, &piece)?,
                Some(_) => None,
            };
            live |= counted.is_some();
            one_there = counted.is_some();
            lines_there.push((ty, *p, cases.clone(), counted));
        }
        // One that may not be there, or of a length a value gives, is read
        // whole, below.
        if cases.is_some() || one_there {
            lines.push(Vec::new());
            continue;
        }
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
    // A `<math>` beside rows or columns is ignored, a warning
    // at it (`doenet-w0194`, #5232). Of several `<math>` children, the last is used,
    // an info at each other, at load (REFERENCES-1.7, #5444).
    if maths > 0 && !(rows.is_empty() && columns.is_empty()) {
        for at in maths_at {
            ctx.warn_at_attribute_of(
                at,
                None,
                "doenet-w0194",
                "A <math> written beside the <row> or <column> children of a <matrix> is ignored: the rows or columns give the matrix its entries.",
                &[("reason", "rows".into())],
            );
        }
    }
    // So is a column beside a row (matrix.entries, #6018).
    if !rows.is_empty() && !columns.is_empty() {
        for (ty, p, ..) in &lines_there {
            if *ty == ComponentType::MatrixColumn
                && let Some((at, _)) = ctx.piece_written(*p)
            {
                ctx.warn_at_attribute_of(
                    at,
                    None,
                    "doenet-w0194",
                    "A <column> written beside the <row> children of a <matrix> is ignored: the rows give the matrix its entries.",
                    &[("reason", "columns".into())],
                );
            }
        }
    }
    // Rows or columns that come and go (#5381), and one math that may be a
    // matrix, cut or filled out to the size written (#5373): the matrix of
    // those there, its size known as it runs.
    let sized = num_rows.is_some() || num_columns.is_some();
    let one_number = match others[..] {
        [ListPiece::Reference(p) | ListPiece::Element(p)] => {
            ctx.ref_kind(p) == Some(ValueKind::Number)
        }
        _ => false,
    };
    let content = rows.is_empty() && columns.is_empty() && !others.is_empty();
    if live || follows || content && sized && !one_number {
        let fill = default_entry(ctx, attrs.defaultEntry.as_deref())?;
        let post = Post::normalized(simplify, attrs.expand);
        if matches!(simplify, Simplify::Level(_)) && (vectors || intervals) {
            return Err(Error::Unsupported(SHAPES_AND_LEVEL.into()));
        }
        let post = match simplify {
            Simplify::Level(_) => post,
            _ => post.with_shapes(vectors, intervals),
        };
        let mut wiring = wiring_of(fill, post);
        let mut own_entries = Filled::default();
        let mut args = vec![wiring.hidden(Source::sym_expr(fill, Post::None))];
        let size = |n: Option<usize>| n.unwrap_or(0) as u32;
        let (n_rows, n_cols) = (size(num_rows), size(num_columns));
        // A size that follows a value is two inputs more, the other the
        // number written or none; what it fills in no change is written to.
        let asked_ports = follows.then(|| {
            [(rows_follow, num_rows), (columns_follow, num_columns)].map(|(follows, n)| {
                let written = || Source::constant(n.map_or(NO_VALUE, |n| n as f64));
                wiring.hidden(follows.unwrap_or_else(written))
            })
        });
        let (n_rows, n_cols) = if follows { (0, 0) } else { (n_rows, n_cols) };
        let kind = if live || !content {
            // Rows, where there are some, as below.
            let (by, ty) = match rows.is_empty() {
                true => (MatrixBy::Columns, ComponentType::MatrixColumn),
                false => (MatrixBy::Rows, ComponentType::MatrixRow),
            };
            let mut lines = Vec::new();
            for (_, p, cases, counted) in lines_there.into_iter().filter(|(of, ..)| *of == ty) {
                lines.push(match counted {
                    Some(counted) => {
                        let (count, entries) = counted_line(ctx, &mut wiring, counted)?;
                        (count, entries, true)
                    }
                    None => {
                        let (count, entries) = live_line(ctx, &mut wiring, p, cases)?;
                        let port = |id| wiring.hidden(Source::sym_expr(id, Post::None));
                        (count, entries.into_iter().map(port).collect(), false)
                    }
                });
            }
            let asked = match by {
                MatrixBy::Columns => num_rows,
                _ => num_columns,
            };
            let longest = lines.iter().map(|(_, entries, _)| entries.len()).max();
            let width = asked.unwrap_or(longest.unwrap_or(0));
            if lines.len().saturating_mul(width) > MAX_MATRIX_ENTRIES {
                return Err(too_large(lines.len(), width));
            }
            args.extend(lines.iter().map(|(there, ..)| *there));
            for (k, (there, entries, counted)) in lines.iter().enumerate() {
                for i in 0..width {
                    let mut filled = || own_entries.port(&mut wiring, fill, k * width + i);
                    args.push(match entries.get(i) {
                        // Filled in past as many as its count says.
                        Some(&entry) if *counted => {
                            let filled = filled();
                            let past = Source::computed_k(OpSpec::Sub, *there, i as f64 + 1.0);
                            let past = wiring.hidden(past);
                            let least = wiring.hidden(Source::constant(0.0));
                            let here =
                                wiring.hidden(Source::computed(OpSpec::Lt, vec![least, past]));
                            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, here, 1.0));
                            let op = OpSpec::Vec(VecOp::Choose { n: 2 });
                            wiring.hidden(Source::computed(op, vec![pick, filled, entry]))
                        }
                        Some(&entry) => entry,
                        None => filled(),
                    });
                }
            }
            SymKind::MatrixFit {
                by,
                rows: n_rows,
                cols: n_cols,
                lines: lines.len() as u32,
                width: width as u32,
                sized: follows,
            }
        } else {
            let id = match content_text(ctx, &others) {
                Some(tree) => own_content(ctx, &mut wiring, tree),
                None => one_math(ctx, &others, text_beside)?,
            };
            args.push(wiring.hidden(Source::sym_expr(id, Post::None)));
            let (rows, cols) = match follows {
                true => (1, 1),
                false => (num_rows.unwrap_or(1), num_columns.unwrap_or(1)),
            };
            if rows.saturating_mul(cols) > MAX_MATRIX_ENTRIES {
                return Err(too_large(rows, cols));
            }
            for k in 0..rows * cols {
                args.push(own_entries.port(&mut wiring, fill, k));
            }
            SymKind::MatrixFit {
                by: MatrixBy::Whole,
                rows: n_rows,
                cols: n_cols,
                lines: 0,
                width: 0,
                sized: follows,
            }
        };
        args.extend(asked_ports.into_iter().flatten());
        let made = wiring.hidden(Source::computed(OpSpec::Sym(kind), args));
        let id = ctx.own_port_leaf(made);
        wiring.replace(Props::PORTS.expr, Source::sym_expr(id, post));
        if let (Some(r), Some(c)) = (num_rows, num_columns) {
            wiring.replace(Props::PORTS.numRows, Source::constant(r as f64));
            wiring.replace(Props::PORTS.numColumns, Source::constant(c as f64));
        }
        told_of_a_readers_default(ctx);
        assuming(
            ctx,
            &mut wiring,
            simplify,
            attrs.expand,
            attrs.assumptions.as_deref(),
            (id, post),
        )?;
        return Ok(wiring);
    }
    let mut wiring = ElemWiring::of(ctx.component_type());
    // With no row, column or size, its value is the matrix its content, one
    // math, is read as: a matrix itself, a vector its column, a transposed
    // one its row, anything else one entry. Its size is known as it runs.
    let one = if !content || sized || one_number {
        None
    } else {
        let lone = match others[..] {
            [ListPiece::Reference(p) | ListPiece::Element(p)] => Some(p),
            _ => None,
        };
        Some((one_math(ctx, &others, text_beside)?, lone))
    };
    if let Some((id, lone)) = one {
        let post = Post::normalized(simplify, attrs.expand);
        let post = match simplify {
            // A level is applied to no shapes made first: refused rather
            // than one of the two left out.
            Simplify::Level(_) if vectors || intervals => {
                return Err(Error::Unsupported(SHAPES_AND_LEVEL.into()));
            }
            _ => post.with_shapes(vectors, intervals),
        };
        let mut wiring = wiring_of(id, post);
        // Its text is its own, a change to an entry kept (#5374).
        let id = match content_text(ctx, &others) {
            Some(tree) => own_content(ctx, &mut wiring, tree),
            None => id,
        };
        let is_matrix = lone.is_some_and(|p| ctx.ref_elem_type(p) == Some(ComponentType::Matrix));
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
    let mut grid: Vec<Vec<Option<ExprId>>> = if !rows.is_empty() {
        rows.into_iter()
            .map(|row| row.into_iter().map(Some).collect())
            .collect()
    } else if !columns.is_empty() {
        // One shorter than the others is filled in where it ends.
        let n = columns.iter().map(Vec::len).max().unwrap_or(0);
        (0..n)
            .map(|i| columns.iter().map(|c| c.get(i).copied()).collect())
            .collect()
    } else if others.is_empty() {
        Vec::new()
    } else {
        vec![vec![Some(one_math(ctx, &others, text_beside)?)]]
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
        return Err(too_large(n_rows, n_cols));
    }
    let fill = default_entry(ctx, attrs.defaultEntry.as_deref())?;
    let mut filled = Filled::default();
    let mut entry = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, k: usize| {
        let port = filled.port(wiring, fill, k);
        ctx.own_port_leaf(port)
    };
    grid.resize(n_rows, Vec::new());
    let mut entries = Vec::with_capacity(n_rows * n_cols);
    for mut row in grid {
        row.resize(n_cols, None);
        for id in row {
            let k = entries.len();
            entries.push(match id {
                Some(id) => id,
                None => entry(ctx, &mut wiring, k),
            });
        }
    }
    if entries.is_empty() {
        entries.push(entry(ctx, &mut wiring, 0));
    }
    if filled.any() {
        told_of_a_readers_default(ctx);
    }
    let id = ctx.operator_expr(&entries, |texts| texts.join(", "));
    if let Some(opts) = ctx.list_read_opts().filter(|opts| !opts.is_default()) {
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

/// What fills an entry nothing gives: `defaultEntry`, 0 where not written.
/// Literal text is read as an entry is, and is an error where it is none;
/// with a reference, as math.
fn default_entry(
    ctx: &mut PlanCtx<'_, '_>,
    written: Option<&[crate::dast::NodeId]>,
) -> Result<ExprId> {
    Ok(
        match written.map(|nodes| (nodes, ctx.literal_text(nodes))) {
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
        },
    )
}

/// The entries filled in. Each follows `defaultEntry` until a change is
/// written to it, then holds that, saved (SAVING-2.1, #5363): an entry of
/// its own, not the one all of them share.
#[derive(Default)]
struct Filled {
    /// `defaultEntry`, made with the first of them.
    followed: Option<Port>,
}

impl Filled {
    /// The cell of the one at place `k`, of what `fill` gives.
    fn port(&mut self, wiring: &mut ElemWiring, fill: ExprId, k: usize) -> Port {
        let followed = *self
            .followed
            .get_or_insert_with(|| wiring.hidden(Source::sym_expr(fill, Post::None)));
        let k = k as u32;
        let entered =
            wiring.hidden_wire(Wire::given(GivenId::ParamAt(param::FILL_ENTERED, k), 0.0));
        let held = wiring.hidden_wire(Wire::given_math(GivenId::ParamAt(param::FILLED, k), None));
        wiring.hidden(Source::vector(
            crate::program::VecOp::Follow,
            vec![entered, followed, held],
        ))
    }

    /// Whether there is one.
    fn any(&self) -> bool {
        self.followed.is_some()
    }
}

/// Where a reader sets the `defaultEntry` some entry is filled with: what
/// they enter, a blank or a value of several entries included, is that
/// entry's until a change is written to it (DIAGNOSTICS-2.9, #5180).
fn told_of_a_readers_default(ctx: &mut PlanCtx<'_, '_>) {
    if ctx.attr_reads_an_input("defaultEntry") {
        ctx.info_at_attribute(
            Some("defaultEntry"),
            "cells-default-entry-from-a-reader",
            "A reader can set this `<matrix>`'s `defaultEntry`: the entries filled in with it show what they enter, a blank while it is blank.",
            &[],
        );
    }
}

fn too_large(rows: usize, columns: usize) -> Error {
    Error::TooLarge(format!(
        "a <matrix> of {rows} rows and {columns} columns is larger than the core \
         builds: more than {MAX_MATRIX_ENTRIES} entries"
    ))
}

/// Its content `pieces`, no rows or columns, as the one math they are: one
/// reference, what it names; with an element among them, one after another,
/// joined with the text there (#5384); else as text.
fn one_math(ctx: &mut PlanCtx<'_, '_>, pieces: &[ListPiece], text_beside: bool) -> Result<ExprId> {
    if let [ListPiece::Reference(p) | ListPiece::Element(p)] = pieces[..] {
        return entry_expr(ctx, &ListEntry::Ref(p));
    }
    if !pieces.iter().any(|p| matches!(p, ListPiece::Element(_))) {
        // With the references its `referencesAreFunctionSymbols` names
        // function symbols (#2986).
        let nodes = ctx.content_nodes_of(None);
        let opts = crate::sym::ParseOpts {
            ref_functions: ctx.ref_function_symbols(&[]),
            ..ctx.list_read_opts().unwrap_or_default()
        };
        return ctx.reading_one_value(|ctx| ctx.math_read_with(&nodes, opts));
    }
    if text_beside {
        return joined_content(ctx, pieces);
    }
    let mut ids = Vec::new();
    for piece in pieces {
        for entry in ctx.list_entries(vec![piece.clone()], f64::INFINITY)? {
            ids.push(entry_expr(ctx, &entry)?);
        }
    }
    // Written one after another, they multiply (`$x<math>y</math>`).
    Ok(ctx.operator_expr(&ids, |texts| texts.join(" ")))
}

/// Its content `pieces` read as math where it is text alone, as its
/// settings read it.
fn content_text(ctx: &PlanCtx<'_, '_>, pieces: &[ListPiece]) -> Option<crate::sym::Tree<RefId>> {
    let texts: Option<Vec<&str>> = (pieces.iter())
        .map(|piece| match piece {
            ListPiece::Text(text) => Some(&**text),
            _ => None,
        })
        .collect();
    let text = texts.filter(|texts| !texts.is_empty())?.join(" ");
    let opts = ctx.list_read_opts().unwrap_or_default();
    crate::components::inputs::literal_math(&text, &opts).ok()
}

/// A leaf of a cell of its own that starts as `tree` and takes a change:
/// the one entry it writes as text (matrix.change, #5374).
fn own_content(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    tree: crate::sym::Tree<RefId>,
) -> ExprId {
    let port = wiring.hidden_wire(Wire::given_math(GivenId::Children(0), Some(tree)));
    ctx.own_port_leaf(port)
}

/// Its content, text and the elements and references beside it, read as one
/// math, as a `<math>`'s is (#5384).
fn joined_content(ctx: &mut PlanCtx<'_, '_>, pieces: &[ListPiece]) -> Result<ExprId> {
    let mut frags = Vec::new();
    for piece in pieces {
        match piece {
            ListPiece::Text(text) => frags.push(PieceFrag::Text(format!(" {text} "))),
            ListPiece::Math(inner) => frags.extend(inner.iter().cloned()),
            ListPiece::Reference(p) | ListPiece::Element(p) => frags.push(PieceFrag::Ref(*p)),
        }
    }
    let entries = ctx.list_entries(vec![ListPiece::Math(frags)], f64::INFINITY)?;
    entry_expr(ctx, &entries[0])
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
    let mut wiring = ElemWiring::of(ComponentType::Matrix);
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
