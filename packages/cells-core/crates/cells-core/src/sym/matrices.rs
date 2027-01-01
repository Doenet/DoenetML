//! Arithmetic on matrices, tuples and vectors that the math engine leaves,
//! or does where DoenetML wants none (math.simplify, math.expand, #4327).

use math_expressions as me;
use me::Expr;
use me::expr::SeqKind;

/// Each operand of `e` made what `f` makes it, where it makes it anything:
/// whether any was.
fn each(e: &mut Expr, f: &mut dyn FnMut(&mut Expr) -> bool) -> bool {
    match e {
        Expr::Add(xs) | Expr::Mul(xs) | Expr::Seq(_, xs) | Expr::Apply(_, xs) => {
            xs.iter_mut().fold(false, |any, x| f(x) | any)
        }
        Expr::And(xs) | Expr::Or(xs) | Expr::Relation { operands: xs, .. } => {
            xs.iter_mut().fold(false, |any, x| f(x) | any)
        }
        Expr::Div(a, b) | Expr::Pow(a, b) => f(a) | f(b),
        Expr::Neg(x) | Expr::Not(x) => f(x),
        _ => false,
    }
}

/// Whether some expression in `e` is one `f` is true of. By hand for the
/// common leaves: most math holds no matrix.
fn any(e: &Expr, f: fn(&Expr) -> bool) -> bool {
    match e {
        Expr::Num(_) | Expr::Sym(_) | Expr::Const(_) | Expr::Blank => false,
        Expr::Add(xs) | Expr::Mul(xs) | Expr::Apply(_, xs) => xs.iter().any(|x| any(x, f)),
        _ => f(e) || e.children().into_iter().any(|x| any(x, f)),
    }
}

/// The entries of a tuple or a vector.
fn entries(e: &Expr) -> Option<(SeqKind, &Vec<Expr>)> {
    match e {
        Expr::Seq(kind @ (SeqKind::Tuple | SeqKind::Vector | SeqKind::AltVector), xs) => {
            Some((*kind, xs))
        }
        _ => None,
    }
}

/// `a` times `b`, a matrix and a tuple or a vector on either side of it, as
/// a tuple or a vector: a row on its left, a column on its right. None for
/// any other two, or where the sizes don't fit.
fn product(a: &Expr, b: &Expr) -> Option<Expr> {
    let sum = |n: u32, of: &dyn Fn(u32) -> Option<(Expr, Expr)>| {
        let terms: Option<Vec<Expr>> = (0..n)
            .map(|i| of(i).map(|(x, y)| Expr::Mul(vec![x, y])))
            .collect();
        terms.map(Expr::Add)
    };
    let (kind, out): (_, Option<Vec<Expr>>) = match (a, b) {
        (Expr::Matrix(m), b) => {
            let (kind, xs) = entries(b).filter(|(_, xs)| xs.len() == m.cols() as usize)?;
            let entry = |r| {
                sum(m.cols(), &|c| {
                    Some((m.get(r, c)?.clone(), xs[c as usize].clone()))
                })
            };
            (kind, (0..m.rows()).map(entry).collect())
        }
        (a, Expr::Matrix(m)) => {
            let (kind, xs) = entries(a).filter(|(_, xs)| xs.len() == m.rows() as usize)?;
            let entry = |c| {
                sum(m.rows(), &|r| {
                    Some((xs[r as usize].clone(), m.get(r, c)?.clone()))
                })
            };
            (kind, (0..m.cols()).map(entry).collect())
        }
        _ => return None,
    };
    Some(Expr::Seq(kind, out?))
}

/// `e` with each product of a matrix and the tuple or the vector beside it
/// worked out, and each tuple or vector divided by a number divided entry by
/// entry. None where it has none.
pub(super) fn multiplied(e: &Expr) -> Option<Expr> {
    fn go(e: &mut Expr) -> bool {
        let mut changed = each(e, &mut go);
        if let Expr::Mul(xs) = e {
            while let Some((i, p)) =
                (1..xs.len()).find_map(|i| Some((i, product(&xs[i - 1], &xs[i])?)))
            {
                xs[i - 1] = p;
                xs.remove(i);
                changed = true;
            }
            if let [_] = xs.as_slice() {
                let only = xs.swap_remove(0);
                *e = only;
            }
        } else if let Expr::Div(a, b) = e
            && let Some((kind, xs)) = entries(a)
            && !any(b, |e| matches!(e, Expr::Matrix(_) | Expr::Seq(..)))
        {
            let of = |x: &Expr| Expr::Div(Box::new(x.clone()), b.clone());
            *e = Expr::Seq(kind, xs.iter().map(of).collect());
            changed = true;
        }
        changed
    }
    if !any(e, |e| entries(e).is_some()) {
        return None;
    }
    let mut out = e.clone();
    go(&mut out).then_some(out)
}

/// `f` of `e` with no arithmetic done on its matrices: the engine does none
/// on vectors there, so each is one while `f` works, and each tuple beside
/// it, which keeps a product in the order written: of its entries after a
/// first that says its place and what it was.
pub(super) fn left_whole(e: &Expr, f: impl Fn(&Expr) -> Expr) -> Expr {
    const WHOLE: &str = "\u{0}whole ";
    fn hide(e: &mut Expr, met: &mut usize) -> bool {
        let was = match &*e {
            Expr::Matrix(m) => Some((m.cols().to_string(), m.entries().to_vec())),
            e => entries(e).map(|(kind, xs)| (format!("{kind:?}"), xs.clone())),
        };
        if let Some((was, xs)) = was {
            *met += 1;
            let first = Expr::sym(&format!("{WHOLE}{met:08} {was}"));
            *e = Expr::Seq(SeqKind::Vector, std::iter::once(first).chain(xs).collect());
        }
        each(e, &mut |x| hide(x, met));
        true
    }
    fn show(e: &mut Expr) -> bool {
        each(e, &mut show);
        if let Expr::Seq(SeqKind::Vector, xs) = e
            && let [Expr::Sym(s), rest @ ..] = xs.as_slice()
            && let Some(at) = s.name().strip_prefix(WHOLE)
            && let Some((_, was)) = at.split_once(' ')
        {
            let rest = rest.to_vec();
            let kind = [SeqKind::Tuple, SeqKind::Vector, SeqKind::AltVector]
                .into_iter()
                .find(|kind| format!("{kind:?}") == was);
            *e = match (kind, was.parse()) {
                (Some(kind), _) => Expr::Seq(kind, rest),
                (None, Ok(cols)) => me::Mat::new(rest.len() as u32 / cols, cols, rest)
                    .map_or(Expr::Blank, Expr::Matrix),
                _ => return true,
            };
        }
        true
    }
    if !any(e, |e| matches!(e, Expr::Matrix(_))) {
        return f(e);
    }
    let mut hidden = e.clone();
    hide(&mut hidden, &mut 0);
    let mut out = f(&hidden);
    show(&mut out);
    out
}
