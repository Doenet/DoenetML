//! The math the math-operators group's instructions make from their
//! inputs' handles: a `<substitute>`'s value and its inverse, a
//! `<convertSetToList>`'s list.

use std::collections::HashMap;

use math_expressions as me;
use me::Expr;
use me::expr::SeqKind;

use super::compare::CompareOpts;
use super::{Engine, Handle};

/// The name of the symbol `e` is, its subscripts read as part of its name
/// (`x_1`), as the current core's `subscripts_to_strings` reads a match.
fn flat_symbol(e: &Expr) -> Option<String> {
    match me::subscripts_to_strings(e) {
        Expr::Sym(s) => Some(s.name()),
        _ => None,
    }
}

/// Whether math text `text` is one symbol, with or without a subscript.
/// Text that is no math isn't said to be none.
pub(crate) fn is_one_symbol(text: &str) -> bool {
    let mut engine = Engine::new();
    let h = engine.math_of_text(text);
    let e = engine.expr(h);
    matches!(e, Expr::Blank) || flat_symbol(e).is_some()
}

/// `h` with the symbol `matched` holds replaced by `replacement`'s
/// expression, as `Substitute.js` substitutes (subscripts read as part of
/// a symbol's name); `h` itself when `matched` is no symbol, which the
/// current core's `substitute` never finds.
pub(crate) fn substitute(
    engine: &mut Engine,
    h: Handle,
    matched: Handle,
    replacement: Handle,
) -> Handle {
    let Some(name) = flat_symbol(engine.expr(matched)) else {
        return h;
    };
    let with = me::subscripts_to_strings(engine.expr(replacement));
    let subs = HashMap::from([(name, with)]);
    let flat = me::subscripts_to_strings(engine.expr(h));
    let e = me::strings_to_subscripts(&me::substitute(&flat, &subs));
    engine.store(e)
}

/// Whether the symbol `name` is in `e`, whose subscripts are part of its
/// symbols' names: as a variable, or as the name of a function, which a
/// substitution replaces too (substitute.change, #5372).
fn holds_symbol(e: &Expr, name: &str) -> bool {
    match e {
        Expr::Sym(s) => s.name() == name,
        Expr::Apply(head, args) => {
            holds_symbol(head, name) || args.iter().any(|x| holds_symbol(x, name))
        }
        _ => e.children().into_iter().any(|x| holds_symbol(x, name)),
    }
}

/// Whether `post` is an `<abs>`'s.
pub(crate) fn is_abs(post: crate::program::Post) -> bool {
    use crate::program::Post;
    match post {
        Post::Abs => true,
        Post::Then {
            simplify, expand, ..
        } => post == Post::Abs.then(simplify, expand),
        _ => false,
    }
}

/// What an `<abs>` holds for its value to be `desired` (abs.write-back):
/// 0 for a negative number, `y` for `|y|`, else `desired`.
pub(crate) fn held_by_abs(engine: &mut Engine, desired: Handle) -> Handle {
    if engine.evaluate(desired, None) < 0.0 {
        return engine.num(0.0);
    }
    let inside = match engine.expr(desired) {
        Expr::Apply(f, xs) if **f == Expr::sym("abs") => match &xs[..] {
            [x] => x.clone(),
            _ => return desired,
        },
        _ => return desired,
    };
    engine.store(inside)
}

/// What a `<substitute>`'s math is written for its value to be `desired`:
/// `desired` with the replacement made the match again, as the current
/// core's inverse, when both are symbols, the replacement is no symbol of
/// `original` and the match none of `desired`; else none.
pub(crate) fn unsubstitute(
    engine: &mut Engine,
    original: Handle,
    matched: Handle,
    replacement: Handle,
    desired: Handle,
) -> Option<Handle> {
    let m = flat_symbol(engine.expr(matched))?;
    let r = flat_symbol(engine.expr(replacement))?;
    if holds_symbol(&me::subscripts_to_strings(engine.expr(original)), &r) {
        return None;
    }
    let flat = me::subscripts_to_strings(engine.expr(desired));
    if holds_symbol(&flat, &m) {
        return None;
    }
    let subs = HashMap::from([(r, Expr::sym(&m))]);
    let e = me::strings_to_subscripts(&me::substitute(&flat, &subs));
    Some(engine.store(e))
}

/// A set's distinct entries, in order, as a list (two the same as written,
/// up to reordering, as the current core's `equalsViaSyntax`); anything
/// else as it is.
/// `h`'s entries as a list: those of it read as a vector
/// ([`engine::vector_entries`](crate::sym::engine::vector_entries)), a list
/// itself (a math input's `list`, #2996).
pub(crate) fn entries_list(engine: &mut Engine, h: Handle) -> Handle {
    let e = engine.expr(h);
    if matches!(e, Expr::Seq(SeqKind::List, _)) {
        return h;
    }
    let xs = crate::sym::engine::vector_entries(e);
    engine.store(Expr::Seq(SeqKind::List, xs))
}

/// Entry `k` (from 1) of each entry of the list `h` holds, as a list (a
/// function's minima's locations or values, [`SymKind::Column`]): a point
/// alone the list of its entry; the empty list for an empty list, or an
/// entry too short or no tuple.
///
/// [`SymKind::Column`]: crate::program::SymKind::Column
pub(crate) fn column(engine: &mut Engine, h: Handle, k: usize) -> Handle {
    let entry = |e: &Expr| match e {
        Expr::Seq(SeqKind::Tuple | SeqKind::Vector | SeqKind::AltVector, xs) => {
            xs.get(k - 1).cloned()
        }
        _ => None,
    };
    let items = match engine.expr(h) {
        Expr::Seq(SeqKind::List, xs) => xs.iter().filter_map(entry).collect(),
        point => entry(point).into_iter().collect(),
    };
    engine.store(Expr::Seq(SeqKind::List, items))
}

/// `h` with its entries those of list `d`, its inverse of [`entries_list`]
/// (#2987): a list `d` itself, a tuple, a vector, one transposed or a matrix
/// of one row or column the same kind of `d`'s entries, as many, and
/// anything else `d`'s one entry. None for a `d` that is no list or another
/// count of entries.
pub(crate) fn with_entries_list(engine: &mut Engine, h: Handle, d: Handle) -> Option<Handle> {
    let items = match engine.expr(d) {
        Expr::Seq(SeqKind::List, xs) => xs.clone(),
        _ => return None,
    };
    let e = match engine.expr(h) {
        Expr::Seq(SeqKind::List, _) => Expr::Seq(SeqKind::List, items),
        e if crate::sym::engine::vector_entries(e).len() > 1 || items.len() > 1 => {
            crate::sym::engine::with_vector_entries(e, items)?
        }
        _ => match <[Expr; 1]>::try_from(items) {
            Ok([x]) => x,
            Err(_) => return None,
        },
    };
    Some(engine.store(e))
}

/// `h` read as a vector ([`engine::vector_entries`](crate::sym::engine::vector_entries)): the tuple of its
/// entries, one entry alone itself.
pub(crate) fn entries_vector(engine: &mut Engine, h: Handle) -> Handle {
    let mut xs = crate::sym::engine::vector_entries(engine.expr(h));
    let e = if xs.len() == 1 {
        xs.pop().expect("one entry")
    } else {
        Expr::Seq(SeqKind::Tuple, xs)
    };
    engine.store(e)
}

/// `h` with its entries as a vector those of `d`, the inverse of
/// [`entries_vector`]: a tuple's or a list's entries (an entry written
/// through an index), anything else one entry. None
/// for another count of entries.
pub(crate) fn with_entries_vector(engine: &mut Engine, h: Handle, d: Handle) -> Option<Handle> {
    let items = match engine.expr(d) {
        Expr::Seq(SeqKind::Tuple | SeqKind::List, xs) => xs.clone(),
        x => vec![x.clone()],
    };
    let e = crate::sym::engine::with_vector_entries(engine.expr(h), items)?;
    Some(engine.store(e))
}

/// The point `h` holds with `dims` coordinates, each evaluated as a
/// point's is, 0 for one past those it has; blanks where it holds none.
pub(crate) fn point_in_space(engine: &mut Engine, h: Handle, dims: f64) -> Handle {
    let n = if dims == 3.0 { 3 } else { 2 };
    // Arithmetic on tuples is the tuple it gives (#5745).
    let h = engine.as_tuple(h);
    let xs = crate::sym::engine::vector_entries(engine.expr(h));
    let xs: Vec<Expr> = (0..n)
        .map(|k| match xs.get(k) {
            _ if xs.len() < 2 => {
                let blank = engine.blank();
                engine.expr(blank).clone()
            }
            None => {
                let zero = engine.num(0.0);
                engine.expr(zero).clone()
            }
            Some(x) => {
                let x = engine.store(x.clone());
                let value = engine.evaluate(x, None);
                let x = match value.is_nan() {
                    true if engine.is_blank(x) => x,
                    true => engine.simplify(x),
                    false => engine.num(value),
                };
                engine.expr(x).clone()
            }
        })
        .collect();
    engine.store(Expr::Seq(SeqKind::Tuple, xs))
}

/// `h` with the coordinates of `d` that are not those
/// [`point_in_space`] shows, the inverse of it: one past those `h` has is
/// left out. `d` itself where `h` holds no point, None where `d` holds
/// none.
pub(crate) fn with_point_in_space(
    engine: &mut Engine,
    h: Handle,
    dims: f64,
    d: Handle,
) -> Option<Handle> {
    let new = crate::sym::engine::vector_entries(engine.expr(d));
    let mut xs = crate::sym::engine::vector_entries(engine.expr(h));
    if new.len() < 2 {
        return None;
    }
    if xs.len() < 2 {
        return Some(d);
    }
    let shown = point_in_space(engine, h, dims);
    let shown = crate::sym::engine::vector_entries(engine.expr(shown));
    for ((x, new), shown) in xs.iter_mut().zip(new).zip(shown) {
        if new != shown {
            *x = new;
        }
    }
    let e = crate::sym::engine::with_vector_entries(engine.expr(h), xs)?;
    Some(engine.store(e))
}

pub(crate) fn set_to_list(engine: &mut Engine, h: Handle) -> Handle {
    let Expr::Seq(SeqKind::Set, xs) = engine.expr(h) else {
        return h;
    };
    let xs = xs.clone();
    let opts = CompareOpts {
        syntactic: true,
        ..CompareOpts::default()
    };
    let mut kept: Vec<Handle> = Vec::new();
    let mut distinct: Vec<Expr> = Vec::new();
    for x in xs {
        let hx = engine.store(x.clone());
        if !kept.iter().any(|&k| engine.compare(k, hx, opts) == 1.0) {
            kept.push(hx);
            distinct.push(x);
        }
    }
    engine.store(Expr::Seq(SeqKind::List, distinct))
}
