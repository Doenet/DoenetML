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
    let variables = |e: &Expr| me::variables(&me::subscripts_to_strings(e));
    if variables(engine.expr(original)).contains(&r) {
        return None;
    }
    let flat = me::subscripts_to_strings(engine.expr(desired));
    if me::variables(&flat).contains(&m) {
        return None;
    }
    let subs = HashMap::from([(r, Expr::sym(&m))]);
    let e = me::strings_to_subscripts(&me::substitute(&flat, &subs));
    Some(engine.store(e))
}

/// A set's distinct entries, in order, as a list (two the same as written,
/// up to reordering, as the current core's `equalsViaSyntax`); anything
/// else as it is.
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
