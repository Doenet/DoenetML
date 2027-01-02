//! A `<piecewiseFunction>`'s formula (ADR 0104): its pieces combined into
//! cases, as the current core's `latex` of one combines them, held as one
//! expression, `piecewise((f1, c1), (f2, c2), ..)`, which math may read and
//! [`super::Display`] writes as a `cases` environment.

use math_expressions as me;
use me::expr::SeqKind;
use me::{Expr, LatexOpts};

use super::subset::Subset;
use super::{Engine, Handle};
use crate::program::PIECE_CELLS;

/// The head of a piecewise expression.
pub(crate) const HEAD: &str = "piecewise";

/// One line of the cases: a formula, where it holds, or, for the last,
/// everywhere else.
struct Line {
    formula: Expr,
    /// The conditions of its pieces whose domains have letters, as written.
    written: Vec<Expr>,
    subsets: Vec<Subset>,
    otherwise: bool,
}

/// The cases of the pieces `pieces` ([`PIECE_CELLS`] each: expression,
/// variable, domain), in the variable the math cell `var` holds. A piece
/// whose domain has a letter for an end (its two ends then math cells, its
/// closedness 2 or 3, [`WRITTEN_END`]) is a line of its own with the domain
/// as written, which joins only the line before it, and no piece after it
/// joins a line before it (#5272); one whose end is otherwise no number is
/// left out, as its evaluation leaves it out; each other takes what of its domain no
/// earlier piece took (the current core's
/// `find_effective_domains_piecewise_children`, the function's own domain
/// ignored), and one that takes nothing is dropped. A piece on the whole
/// line is the last line, `otherwise`, taking over an earlier line of its
/// formula; pieces of one formula share a line. The blank when no piece
/// has a formula. `drawn`, a piece with no formula to write is a blank on
/// its line; else the whole is one.
pub(crate) fn cases(engine: &mut Engine, var: f64, pieces: &[f64], drawn: bool) -> Handle {
    let var = handle(var);
    let var_expr = var.map(|v| engine.expr(v).clone());
    let mut unused = Subset::whole_line();
    let mut lines: Vec<Line> = Vec::new();
    // The first line a later piece may join.
    let mut open = 0;
    for piece in pieces.as_chunks::<PIECE_CELLS>().0 {
        let written = piece[4] >= WRITTEN_END;
        let closed = |k: usize| piece[k] == 1.0 || piece[k] == WRITTEN_END + 1.0;
        let (lo_in, hi_in) = (closed(4), closed(5));
        let (lo, hi) = if written {
            let mut end =
                |k: usize| handle(piece[k]).map_or(f64::NAN, |h| engine.evaluate(h, None));
            (end(2), end(3))
        } else {
            (piece[2], piece[3])
        };
        if written && (lo.is_nan() || hi.is_nan()) {
            let (Some(a), Some(b)) = (handle(piece[2]), handle(piece[3])) else {
                continue;
            };
            let formula = match formula(engine, piece[0], piece[1], var) {
                Some(formula) => formula,
                None if drawn => blank(engine),
                None => continue,
            };
            let x = var_expr.clone().unwrap_or_else(|| Expr::sym("x"));
            let (a, b) = (engine.expr(a).clone(), engine.expr(b).clone());
            let condition = condition(x, (a, lo, lo_in), (b, hi, hi_in));
            match lines.last_mut().filter(|l| l.formula == formula) {
                Some(line) => line.written.push(condition),
                None => lines.push(Line {
                    formula,
                    written: vec![condition],
                    subsets: Vec::new(),
                    otherwise: false,
                }),
            }
            open = lines.len() - 1;
            continue;
        }
        if lo.is_nan() || hi.is_nan() || hi < lo || (hi == lo && !(lo_in && hi_in)) {
            continue;
        }
        let domain = Subset::interval(lo, hi, lo_in, hi_in);
        let taken = domain.clone().and(unused.clone());
        unused = unused.minus(domain);
        if taken.intervals().is_empty() {
            continue;
        }
        // An interpolated piece (its pieces, a list) has no formula to
        // write, so the whole has none, as the current core's.
        let interpolated =
            handle(piece[0]).is_some_and(|h| matches!(engine.expr(h), Expr::Seq(SeqKind::List, _)));
        if interpolated && !drawn {
            return engine.blank();
        }
        let formula = match formula(engine, piece[0], piece[1], var) {
            Some(formula) => formula,
            None if drawn => blank(engine),
            None => continue,
        };
        let at = (lines.iter().rposition(|l| l.formula == formula)).filter(|&i| i >= open);
        if lo == f64::NEG_INFINITY && hi == f64::INFINITY {
            if lines.is_empty() {
                return engine.store(formula);
            }
            if let Some(i) = at {
                lines.remove(i);
            }
            lines.push(Line {
                formula,
                written: Vec::new(),
                subsets: Vec::new(),
                otherwise: true,
            });
            break;
        }
        match at {
            Some(i) => lines[i].subsets.push(taken),
            None => lines.push(Line {
                formula,
                written: Vec::new(),
                subsets: vec![taken],
                otherwise: false,
            }),
        }
    }
    if lines.is_empty() {
        return engine.blank();
    }
    let var_expr = var_expr.unwrap_or_else(|| Expr::sym("x"));
    let rows = lines
        .into_iter()
        .map(|line| {
            let condition = if line.otherwise {
                Expr::Bool(true)
            } else {
                let taken = (line.subsets.into_iter().reduce(Subset::union))
                    .map(|s| s.expr(&var_expr, true));
                let mut any = line.written;
                match taken {
                    Some(Expr::Or(xs)) => any.extend(xs),
                    Some(x) => any.push(x),
                    None => {}
                }
                match any.len() {
                    1 => any.remove(0),
                    _ => Expr::Or(any),
                }
            };
            Expr::Seq(SeqKind::Tuple, vec![line.formula, condition])
        })
        .collect();
    engine.store(Expr::OtherOp(me::Sym::new(HEAD), rows))
}

/// Added to a piece's closedness cells for [`cases`] where its ends are math
/// cells: a domain with a letter for an end.
pub(crate) const WRITTEN_END: f64 = 2.0;

/// The condition that `x` is between ends `lo` and `hi`, each its
/// expression, its number (NaN for a letter) and whether it is in.
fn condition(x: Expr, lo: (Expr, f64, bool), hi: (Expr, f64, bool)) -> Expr {
    use me::expr::RelOp;
    let op = |closed: bool, strict, loose| if closed { loose } else { strict };
    let (operands, ops) = if lo.1 == f64::NEG_INFINITY {
        (vec![x, hi.0], vec![op(hi.2, RelOp::Lt, RelOp::Le)])
    } else if hi.1 == f64::INFINITY {
        (vec![x, lo.0], vec![op(lo.2, RelOp::Gt, RelOp::Ge)])
    } else if lo.0 == hi.0 && lo.2 && hi.2 {
        (vec![x, hi.0], vec![RelOp::Eq])
    } else {
        let ops = vec![
            op(lo.2, RelOp::Lt, RelOp::Le),
            op(hi.2, RelOp::Lt, RelOp::Le),
        ];
        (vec![lo.0, x, hi.0], ops)
    };
    Expr::Relation { operands, ops }
}

/// The formula a piece's expression cell `expr` holds, its variable (the
/// math cell `piece_var`) replaced by `var`; none for no expression or an
/// interpolated function's pieces.
fn formula(engine: &mut Engine, expr: f64, piece_var: f64, var: Option<Handle>) -> Option<Expr> {
    let h = handle(expr)?;
    if matches!(engine.expr(h), Expr::Seq(SeqKind::List, _)) {
        return None;
    }
    let name = handle(piece_var).and_then(|v| engine.symbol(v));
    let h = match (name, var) {
        (Some(name), Some(var)) => engine.substitute(h, &name, var),
        _ => h,
    };
    Some(engine.expr(h).clone())
}

/// The blank, as an expression.
fn blank(engine: &mut Engine) -> Expr {
    let h = engine.blank();
    engine.expr(h).clone()
}

/// The pieces `e` lists, each its expression, its domain's endpoints and
/// their closedness, when it is an interpolated or a piecewise function's
/// `evalExpr`: `None` for any other expression.
pub(crate) fn rows_of_pieces(e: &Expr) -> Option<Vec<Vec<Expr>>> {
    let Expr::Seq(SeqKind::List, pieces) = e else {
        return None;
    };
    if pieces.is_empty() {
        return None;
    }
    pieces
        .iter()
        .map(|piece| match piece {
            Expr::Seq(SeqKind::Tuple, parts)
                if parts.len() == PIECE_CELLS - 1 || parts.len() == PIECE_CELLS =>
            {
                Some(parts.clone())
            }
            _ => None,
        })
        .collect()
}

/// The `xScale` of each piece `e` lists ([`pieces`]), which the search for
/// its extrema goes by in a piecewise function it is a piece of: none for a
/// piece that gives none.
pub(crate) fn scales_of_pieces(e: &Expr) -> Vec<Option<f64>> {
    let rows = rows_of_pieces(e).unwrap_or_default();
    rows.iter()
        .map(|parts| match parts.get(PIECE_CELLS - 1) {
            Some(Expr::Num(n)) => Some(n.to_f64()),
            _ => None,
        })
        .collect()
}

/// A piecewise function's pieces as [`crate::program::eval_function`]
/// reads an interpolated function's as one piece (`spline_pieces`): a
/// list of a tuple per piece, its expression in the variable the math
/// cell `var` holds (its pieces, when it is an interpolated function's)
/// and its domain's endpoints and closedness, then the `xScale` it is
/// sought to, where that is a finite number. The blank without a variable,
/// or where it has no piece now (each in a case not shown), as at any
/// number no piece holds (#5268).
pub(crate) fn pieces(engine: &mut Engine, var: f64, pieces: &[f64]) -> Handle {
    let Some(var) = handle(var) else {
        return engine.blank();
    };
    let mut list = Vec::new();
    for piece in pieces.as_chunks::<{ PIECE_CELLS + 1 }>().0 {
        let Some(h) = handle(piece[0]) else {
            continue;
        };
        let name = handle(piece[1]).and_then(|v| engine.symbol(v));
        let h = match name {
            Some(name) => engine.substitute(h, &name, var),
            None => h,
        };
        let mut tuple = vec![engine.expr(h).clone()];
        let n = if piece[PIECE_CELLS].is_finite() { 1 } else { 0 };
        tuple.extend(
            piece[2..PIECE_CELLS + n]
                .iter()
                .map(|&v| super::engine::number(v)),
        );
        list.push(Expr::Seq(SeqKind::Tuple, tuple));
    }
    if list.is_empty() {
        return engine.blank();
    }
    engine.store(Expr::Seq(SeqKind::List, list))
}

fn handle(v: f64) -> Option<Handle> {
    (!v.is_nan()).then_some(Handle::from_value(v))
}

/// The formula of the first row of piecewise expression `e` whose
/// condition holds, with `var` bound: Ok(None) where no row's holds (the
/// function has no value there), Err where a condition can't be decided
/// (a free symbol in it). Not piecewise: Err.
pub(crate) fn chosen<'a>(e: &'a Expr, var: Option<(&str, f64)>) -> Result<Option<&'a Expr>, ()> {
    for row in rows(e).ok_or(())? {
        let Expr::Seq(SeqKind::Tuple, pair) = row else {
            return Err(());
        };
        let [formula, condition] = &pair[..] else {
            return Err(());
        };
        if holds(condition, var).ok_or(())? {
            return Ok(Some(formula));
        }
    }
    Ok(None)
}

/// Whether a condition of the cases holds, with `var` bound: an
/// inequality or equation chain over numbers, `true`, an `or` of them, or
/// membership of the real line or the empty set. None when it can't be
/// decided.
fn holds(e: &Expr, var: Option<(&str, f64)>) -> Option<bool> {
    use me::expr::RelOp;
    match e {
        Expr::Bool(b) => Some(*b),
        Expr::Or(xs) => {
            let mut all = Some(false);
            for x in xs {
                match holds(x, var) {
                    Some(true) => return Some(true),
                    Some(false) => {}
                    None => all = None,
                }
            }
            all
        }
        Expr::Relation { operands, ops } => {
            if let ([v, Expr::Sym(set)], [RelOp::In]) = (&operands[..], &ops[..]) {
                let x = super::workarounds::evaluate_f64(v, var);
                return match set.name().as_str() {
                    _ if x.is_nan() => None,
                    "R" => Some(true),
                    "emptyset" => Some(false),
                    _ => None,
                };
            }
            let xs: Vec<f64> = operands
                .iter()
                .map(|x| super::workarounds::evaluate_f64(x, var))
                .collect();
            if xs.iter().any(|x| x.is_nan()) {
                return None;
            }
            let mut all = true;
            for (op, pair) in ops.iter().zip(xs.windows(2)) {
                let (a, b) = (pair[0], pair[1]);
                all &= match op {
                    RelOp::Lt => a < b,
                    RelOp::Le => a <= b,
                    RelOp::Gt => a > b,
                    RelOp::Ge => a >= b,
                    RelOp::Eq => a == b,
                    RelOp::Ne => a != b,
                    _ => return None,
                };
            }
            Some(all)
        }
        _ => None,
    }
}

/// The rows of `e` when it is a piecewise expression.
pub(crate) fn rows(e: &Expr) -> Option<&[Expr]> {
    match e {
        Expr::OtherOp(head, rows) if head.name() == HEAD => Some(rows),
        _ => None,
    }
}

/// A piecewise expression's rows as LaTeX, each formula and condition
/// written by `latex`: a `cases` environment, a line per row, as the current
/// core's `latex` of a `<piecewiseFunction>` (`\text{if } x > 0`, several
/// pieces of a condition joined by `\text{ or }`, `\text{otherwise}`).
pub(crate) fn cases_latex(rows: &[Expr], latex: &dyn Fn(&Expr) -> String) -> String {
    cases_latex_in(rows, latex, &["if".into(), "or".into(), "otherwise".into()])
}

/// [`cases_latex`] with the words `if`, `or` and `otherwise` of a
/// document's language (`piecewise-condition-*`, #5573).
pub(crate) fn cases_latex_in(
    rows: &[Expr],
    latex: &dyn Fn(&Expr) -> String,
    [if_, or, otherwise]: &[String; 3],
) -> String {
    let lines: Vec<String> = rows
        .iter()
        .map(|row| {
            let (formula, condition) = match row {
                Expr::Seq(SeqKind::Tuple, xs) if xs.len() == 2 => (&xs[0], &xs[1]),
                _ => return latex(row),
            };
            let condition = match condition {
                Expr::Bool(true) => format!("\\text{{{otherwise}}}"),
                Expr::Or(xs) => format!(
                    "\\text{{{if_} }} {}",
                    xs.iter()
                        .map(latex)
                        .collect::<Vec<_>>()
                        .join(&format!(" \\text{{ {or} }}"))
                ),
                c => format!("\\text{{{if_} }} {}", latex(c)),
            };
            format!("{} & {}", latex(formula), condition)
        })
        .collect();
    format!(
        "\\begin{{cases}}\n    {}\n\\end{{cases}}",
        lines.join("\\\\\n    ")
    )
}

/// `e` as LaTeX with the options `opts`, a piecewise expression as its
/// cases.
pub(crate) fn to_latex(e: &Expr, opts: &LatexOpts) -> String {
    match rows(e) {
        Some(rows) => cases_latex(rows, &|x| me::to_latex(x, opts)),
        None => me::to_latex(e, opts),
    }
}
