//! `<selectPrimeNumbers>`: its definition and its planner, and what
//! `<samplePrimeNumbers>` shares with it ([`plan_primes`]).

use super::combinations::{self, ComboEntry};
use super::select_random_numbers::{Decides, draw_count, picks, plan_draws_avoiding};
use crate::compile::api::*;
use crate::components::OrRef;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Avoid, Dist, Order, primes_between};

component! {
    /// `<selectPrimeNumbers from to exclude numToSelect withReplacement
    /// sort>`: a list of primes (`numbers`, `number1`, ...) from `from` to
    /// `to` (2 and 100 by default) less what it excludes, drawn at load
    /// from the document seed, no prime twice unless `withReplacement`,
    /// in the order drawn unless `sort` is `increasing` (or `true`) or
    /// `decreasing`. The parameters may read any value no student can
    /// change (ADR 0037), which the check makes sure of, with every draw
    /// possible. A `numToSelect` that is no literal makes it a capped list
    /// whose live length is the count (ADR 0129). Several primes avoid the combinations
    /// `excludeCombinations` names (`(2 _)`, `_` any prime), drawn again
    /// until they do (ADR 0079).
    tags: ["selectPrimeNumbers"],
    flags: [copyable],
    default_prop: numbers,
    props {
        // How many it picks: `numItems`, the one name a collection's count
        // has (LISTS-2.3).
        numItems: list_len { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    list {
        names: [numbers, values],
        item: number,
        values: number of Number,
        rendered: true,
        live: numItems,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        from: Scalar,
        to: Scalar,
        exclude: Scalars,
        numToSelect: Literal(1.0),
        withReplacement: Flag(false),
        sort: TextOrRef,
        excludeCombinations: Entries,
    }
    static_count: count,
    children: None,
    planner: Plan(plan),
}

/// The order `sort` asks for, as the current core reads it: absent,
/// `unsorted` or `false` as drawn, `increasing` or `true` least first,
/// `decreasing` greatest first. One reference to a boolean or a text known
/// at load is read as what it holds (CHOICES-2.6, ATTRIBUTES-1.4, #5710): a
/// text of none of the words is a warning at it, read as not written.
pub(super) fn order(ctx: &mut PlanCtx<'_, '_>, sort: Option<OrRef<String>>) -> Result<Order> {
    const WORDS: &[&str] = &[
        "unsorted",
        "increasing",
        "decreasing",
        "true=increasing",
        "false=unsorted",
        "=increasing",
    ];
    let text = match sort {
        None => return Ok(Order::Unsorted),
        Some(OrRef::Literal(text)) => text,
        Some(OrRef::Ref(p)) => {
            let known = ctx.known_text(p);
            match (ctx.ref_kind(p), known) {
                (Some(ValueKind::Boolean), Some(text)) => text,
                (Some(ValueKind::Text), Some(text)) if is_setting_word(&text, WORDS) => text,
                (Some(ValueKind::Text | ValueKind::Boolean), None) => {
                    return Err(Error::AttributeWrittenAsReference {
                        attr: "sort".into(),
                    });
                }
                _ => {
                    crate::components::values::math::told_word(ctx, "sort", p, WORDS);
                    return Ok(Order::Unsorted);
                }
            }
        }
    };
    match text.trim().to_ascii_lowercase().as_str() {
        "" | "true" | "increasing" => Ok(Order::Increasing),
        "false" | "unsorted" => Ok(Order::Unsorted),
        "decreasing" => Ok(Order::Decreasing),
        _ => Err(Error::BadValue {
            attr: "sort".into(),
            text,
        }),
    }
}

/// A prime sampler's list of `n` primes from `from` to `to` less the
/// excludes ([`plan_draws_avoiding`]), avoiding the combinations `combos`
/// (ADR 0079): refused, as the current core refuses them before it draws,
/// when the parameters are literals and the combinations leave no draw,
/// or exclude over 70% of more draws than are searched (`doenet-e0051`).
#[allow(clippy::too_many_arguments)]
pub(super) fn plan_primes(
    ctx: &mut PlanCtx<'_, '_>,
    n: usize,
    (from, to, exclude): (Option<Source>, Option<Source>, Vec<Source>),
    replace: Decides,
    order: Order,
    combos: Vec<Vec<ComboEntry>>,
    on: DrawOn,
    live: Option<Source>,
) -> Result<ElemWiring> {
    let from = from.unwrap_or_else(|| Source::constant(2.0));
    let to = to.unwrap_or_else(|| Source::constant(100.0));
    let lit = Source::literal;
    let number = |t: &str| t.parse::<f64>().ok();
    let excluded: Option<Vec<f64>> = exclude.iter().map(lit).collect();
    if let (Some(lits), Some(f), Some(t), Some(ex)) = (
        combinations::literal(&combos, number),
        lit(&from),
        lit(&to),
        excluded,
    ) && let Some(primes) = primes_between(f, t)
    {
        let left: Vec<f64> = (primes.iter())
            .map(|&p| p as f64)
            .filter(|p| !ex.contains(p))
            .collect();
        if combinations::none_left(lits, left.len() as f64, &left, replace.at_hardest(false), n) {
            return Err(combinations::refused(
                "doenet-e0051",
                "Excluded over 70% of combinations in selectPrimeNumbers",
            ));
        }
    }
    let avoid = if combos.is_empty() {
        Avoid::Nothing
    } else {
        Avoid::Combinations {
            m: byte(combos.len()),
        }
    };
    let combos = combinations::sources(&combos, number)?;
    plan_draws_avoiding(
        ctx,
        replace.dists(false, |replace| Dist::Primes {
            replace,
            order,
            avoid,
        }),
        n,
        vec![from, to],
        exclude,
        combos,
        on,
        live,
    )
    .map(|(wiring, _)| wiring)
}

/// Its list: `numToSelect` primes ([`plan_primes`]).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    let n = std::mem::replace(&mut attrs.numToSelect, Ok(1.0));
    let (n, live) = picks(
        ctx,
        "numToSelect",
        n,
        false,
        super::select_random_numbers::DRAWS_AT_ONCE,
    )?;
    let written = std::mem::take(&mut attrs.excludeCombinations);
    if live.is_some() && !written.is_empty() {
        return Err(Error::Unsupported(
            "<selectPrimeNumbers excludeCombinations> with a numToSelect that is no literal".into(),
        ));
    }
    let combos = combinations::parse(ctx, written, n)?;
    let order = order(ctx, attrs.sort)?;
    let range = (attrs.from, attrs.to, attrs.exclude);
    // The order is not the draw's: a copy sorting what its referent drew
    // shares the draw.
    let on = DrawOn {
        attrs: &[
            attr::from,
            attr::to,
            attr::exclude,
            attr::numToSelect,
            attr::withReplacement,
            attr::excludeCombinations,
        ],
        children: false,
        resample: None,
    };
    let replace = Decides::of(ctx, "withReplacement", &attrs.withReplacement)?;
    let mut wiring = plan_primes(ctx, n, range, replace, order, combos, on, live)?;
    super::select_random_numbers::written_over_if_fixed(ctx, &mut wiring);
    wiring.set_planned(Planned {});
    Ok(wiring)
}

#[cfg(test)]
#[path = "select_prime_numbers.spec.rs"]
mod spec;

/// How many numbers its record draws (`numToSelect`): a reference to it among
/// a list's children contributes as many (ADR 0041).
fn count(record: &Record) -> Option<usize> {
    draw_count(
        "numToSelect",
        Attrs::of(record).numToSelect,
        super::select_random_numbers::DRAWS_AT_ONCE,
    )
    .ok()
}
