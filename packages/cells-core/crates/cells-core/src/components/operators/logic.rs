//! `<and>`, `<or>`, `<xor>`, `<iff>` and `<implies>`, which share their
//! table: a boolean over their children read as a list (ADR 0041), one
//! operand per text piece (`true`, `false`) and per reference.

use super::{PieceKind, condition_piece, conditions, operands};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{OpSpec, Reduction, VecOp};

component! {
    /// A boolean connective over its operands, each tag with its own.
    tags {
        /// `<and>true $b</and>`: true when every operand is. A blank operand
        /// (an empty input, an entry past a list's end) is not true, and a
        /// request cannot change it (VALUES-1.3).
        "and" => Reduction::All,
        /// `<or>`: true when some operand is.
        "or" => Reduction::Any,
        /// `<xor>`: true when exactly one operand is.
        "xor" => Reduction::Xor,
        /// `<iff>`: true when every operand is as the first is.
        "iff" => Reduction::Iff,
        /// `<implies>`: true when the first operand implies the second; of one
        /// operand, its negation; of none, true; of more than two, false.
        "implies" => Reduction::Implies,
    }
    flags: [copyable, compares_nothing, joins_references],
    value: Boolean,
    props {
        value: by_planner { rendered },
    }
    children: List,
    planner: Plan(plan),
}

/// Connective `op` of operands `args` joined two by two, so that it runs
/// backward to the one that changes where the others, fixed, leave it or
/// its `not` (INTERACTION-2.2, #3208). None for one that joins more than two
/// another way, or too many to be worth a cell each.
fn of_two(wiring: &mut ElemWiring, op: Reduction, args: &[Port]) -> Option<Source> {
    let (&last, rest) = args.split_last()?;
    let (&first, between) = rest.split_first()?;
    let spec = match op {
        Reduction::All => OpSpec::And,
        Reduction::Any => OpSpec::Or,
        _ if !between.is_empty() => return None,
        Reduction::Iff | Reduction::Xor => OpSpec::SameTruth,
        Reduction::Implies => OpSpec::Or,
        _ => return None,
    };
    if args.len() > 8 {
        return None;
    }
    // A blank is as false (VALUES-1.3): `not` of each is what compares.
    let mut not = |p| wiring.hidden(Source::computed(OpSpec::Not, vec![p]));
    let (first, last) = match op {
        Reduction::Implies => (not(first), last),
        Reduction::Iff | Reduction::Xor => (not(first), not(last)),
        _ => (first, last),
    };
    let joined = (between.iter()).fold(first, |a, &b| {
        wiring.hidden(Source::computed(spec, vec![a, b]))
    });
    let value = Source::computed(spec, vec![joined, last]);
    Some(match op {
        Reduction::Xor => {
            let same = wiring.hidden(value);
            Source::computed(OpSpec::Not, vec![same])
        }
        _ => value,
    })
}

/// Its `value`: its connective, its tag's, over a hidden port per
/// operand ([`operands`]), each read two-valued, a blank as false, so the
/// boolean is never blank (VALUES-1.3); with none, what the connective
/// gives of none. A list is its items (LISTS-2.5): one whose length only
/// the run knows (a cobweb's `correctVertices`, a repeat's booleans) is
/// its first [`PlanCtx::live_cap`], each past its length no operand.
fn plan(ctx: &mut PlanCtx<'_, '_>, &op: &Reduction) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let children = Attrs::of(ctx.record()).children;
    let children: Vec<ListPiece> = children.into_iter().map(condition_piece).collect();
    let mut wiring = ElemWiring::of(ty);
    let mut compared = conditions(ctx, &mut wiring, &children)?.into_iter();
    let pieces = ctx.list_entries(children, f64::INFINITY)?;
    let mut entries = Vec::with_capacity(pieces.len());
    // Per operand, the count of the list it is one of and its place there.
    let mut places: Vec<Option<(usize, usize)>> = Vec::with_capacity(pieces.len());
    let mut counts = Vec::new();
    for piece in pieces {
        let (items, count, _) = super::sort::live_operands(ctx, vec![piece]);
        places.extend((1..=items.len()).map(|k| (!count.is_empty()).then_some((counts.len(), k))));
        entries.extend(items);
        counts.extend(count);
    }
    // Those written as conditions are planned as such, the others read.
    let is_condition: Vec<bool> = (entries.iter())
        .map(|e| matches!(e, ListEntry::Math(_)))
        .collect();
    entries.retain(|e| !matches!(e, ListEntry::Math(_)));
    let mut read = operands(ctx, &mut wiring, entries, PieceKind::Boolean, false)?.into_iter();
    let args: Vec<Port> = (is_condition.into_iter())
        .filter_map(|c| if c { compared.next() } else { read.next() })
        .collect();
    if counts.is_empty()
        && let Some(value) = of_two(&mut wiring, op, &args)
    {
        wiring.set_planned(Planned {
            value: value.into(),
        });
        return Ok(wiring);
    }
    let args: Vec<Port> = (args.into_iter())
        .map(|p| wiring.hidden(Source::computed(OpSpec::Truthy, vec![p])))
        .collect();
    let reduce = |op: Reduction, args: Vec<Port>| {
        let n = byte(args.len());
        Source::vector(VecOp::Reduce { op, n }, args)
    };
    if args.is_empty() {
        wiring.set_planned(Planned {
            value: Wire::constant(op.eval(&[])),
        });
        return Ok(wiring);
    }
    // There is no one reading of `a ⇒ b ⇒ c` (implies.operands).
    if op == Reduction::Implies && counts.is_empty() && args.len() > 2 {
        return Err(Error::Banned(format!(
            "an <implies> of {} operands: it takes two, as in <implies>$a $b</implies>",
            args.len()
        )));
    }
    if counts.is_empty() {
        wiring.set_planned(Planned {
            value: reduce(op, args).into(),
        });
        return Ok(wiring);
    }
    let written = places.iter().filter(|p| p.is_none()).count();
    let live = super::sort::live_count(&mut wiring, ctx.live_cap(), written, &counts);
    let counts: Vec<Port> = counts.into_iter().map(|q| q.port(&mut wiring)).collect();
    // Each operand, true past its list's length: what `and` leaves alone.
    // One past it is missing, so false: what `or` and `xor` leave alone.
    let or_past = |wiring: &mut ElemWiring, args: &[Port]| -> Vec<Port> {
        args.iter()
            .zip(&places)
            .map(|(&a, place)| match *place {
                None => a,
                Some((c, k)) => {
                    let k = wiring.hidden(Source::constant(k as f64));
                    let past = wiring.hidden(Source::computed(OpSpec::Lt, vec![counts[c], k]));
                    wiring.hidden(reduce(Reduction::Any, vec![a, past]))
                }
            })
            .collect()
    };
    let value = match op {
        Reduction::All => {
            let args = or_past(&mut wiring, &args);
            reduce(op, args)
        }
        // All true, or all false.
        Reduction::Iff => {
            let not: Vec<Port> = args
                .iter()
                .map(|&a| wiring.hidden(Source::computed(OpSpec::Not, vec![a])))
                .collect();
            let (yes, no) = (or_past(&mut wiring, &args), or_past(&mut wiring, &not));
            let yes = wiring.hidden(reduce(Reduction::All, yes));
            let no = wiring.hidden(reduce(Reduction::All, no));
            reduce(Reduction::Any, vec![yes, no])
        }
        // Each operand that holds adds its place among those there are:
        // false where only the first of two does (1), or the one of one,
        // or where there are more than two.
        Reduction::Implies => {
            let mut before = wiring.hidden(Source::constant(0.0));
            let mut held = Vec::with_capacity(args.len());
            for (i, (&a, place)) in args.iter().zip(&places).enumerate() {
                let k = place.map_or(1, |(_, k)| k);
                let at = wiring.hidden(Source::computed_k(OpSpec::Add, before, k as f64));
                held.push(wiring.hidden(Source::computed(OpSpec::Mul, vec![a, at])));
                // Past the last operand of a piece, what it held.
                before = match *place {
                    None => at,
                    Some((c, _))
                        if places.get(i + 1).is_none_or(|p| p.is_none_or(|p| p.0 != c)) =>
                    {
                        wiring.hidden(Source::computed(OpSpec::Add, vec![before, counts[c]]))
                    }
                    Some(_) => before,
                };
            }
            let sum = wiring.hidden(reduce(Reduction::Sum, held));
            let only_first = wiring.hidden(Source::computed_k(OpSpec::Eq, sum, 1.0));
            let holds = wiring.hidden(Source::computed(OpSpec::Not, vec![only_first]));
            let two = wiring.hidden(Source::constant(2.0));
            let few = wiring.hidden(Source::computed(OpSpec::Le, vec![live, two]));
            reduce(Reduction::All, vec![holds, few])
        }
        _ => reduce(op, args),
    };
    // A list longer than is read leaves it unknown: a blank, not a guess.
    let value = wiring.hidden(value);
    let zero = wiring.hidden(Source::computed(OpSpec::Sub, vec![live, live]));
    wiring.set_planned(Planned {
        value: Source::computed(OpSpec::Add, vec![value, zero]).into(),
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "logic.spec.rs"]
mod spec;
