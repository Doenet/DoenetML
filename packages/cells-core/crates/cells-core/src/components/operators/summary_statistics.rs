//! `<summaryStatistics>`: twelve statistics of its children read as a
//! list (ADR 0041), each a [`Reduction::Statistic`] over the same operands.

use super::{PieceKind, operands, over_math};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::limits::byte;
use crate::program::{Post, Reduction, Statistic, SymKind, VecOp};

component! {
    /// `<summaryStatistics statisticsToDisplay="mean median">2 4 $l</summaryStatistics>`:
    /// the mean, sample standard deviation, sample variance, standard
    /// error, count, minimum, quartiles, median, maximum, range and sum of
    /// its operands' finite values, as the current core computes them: a
    /// value that is not a finite number is missing data, passed over, and
    /// a statistic of none has no value (the count and the sum are 0). Which of them a
    /// renderer shows is `statisticsShown`, a mask over them in that order
    /// (bit `k` the `k`th), from the literal `statisticsToDisplay`. A
    /// request cannot change any of them, as in the current core.
    tags: ["summaryStatistics"],
    flags: [copyable, joins_references],
    props {
        mean: by_planner { rendered },
        stdev: by_planner { rendered },
        variance: by_planner { rendered },
        stderr: by_planner { rendered },
        count: by_planner { rendered },
        minimum: by_planner { rendered },
        quartile1: by_planner { rendered },
        median: by_planner { rendered },
        quartile3: by_planner { rendered },
        maximum: by_planner { rendered },
        range: by_planner { rendered },
        sum: by_planner { rendered },
        statisticsShown: by_planner { rendered },
        // The statistics shown, by name, in their order (`mean, median`),
        // as the current core's `statisticsToDisplay` (#2866); made only
        // where read (ADR 0127).
        statisticsToDisplay: by_planner { text, derived },
        // How each statistic shows (ADR 0058).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    attributes {
        statisticsToDisplay: Text,
    }
    children: List,
    planner: Plan(plan),
}

/// The statistics `statisticsToDisplay="default"` shows.
const DEFAULT: [Statistic; 8] = [
    Statistic::Mean,
    Statistic::Stdev,
    Statistic::Count,
    Statistic::Minimum,
    Statistic::Quartile1,
    Statistic::Median,
    Statistic::Quartile3,
    Statistic::Maximum,
];

/// The statistics `statisticsToDisplay="fiveNumberSummary"` shows.
const FIVE_NUMBER_SUMMARY: [Statistic; 5] = [
    Statistic::Minimum,
    Statistic::Quartile1,
    Statistic::Median,
    Statistic::Quartile3,
    Statistic::Maximum,
];

/// The mask of the statistics `text` asks for, as the current core reads
/// `statisticsToDisplay`: lower-cased words, each a statistic or one of
/// the selections `default`, `all` and `fiveNumberSummary`, unioned, with
/// the words that are none of them. Absent, or with none it takes, the
/// default (DIAGNOSTICS-2.8, #5234).
fn shown(text: Option<&str>) -> (u32, Vec<String>) {
    let bit = |s: Statistic| {
        1u32 << Statistic::ALL
            .iter()
            .position(|&t| t == s)
            .expect("every statistic is listed")
    };
    let of = |ss: &[Statistic]| ss.iter().fold(0, |m, &s| m | bit(s));
    let Some(text) = text else {
        return (of(&DEFAULT), Vec::new());
    };
    let mut bad = Vec::new();
    let mask = text.split_whitespace().fold(0, |mask, written| {
        let word = written.to_ascii_lowercase();
        mask | match word.as_str() {
            "default" => of(&DEFAULT),
            "all" => of(&Statistic::ALL),
            "fivenumbersummary" => of(&FIVE_NUMBER_SUMMARY),
            w => match Statistic::ALL.iter().find(|s| s.name() == w) {
                Some(&s) => bit(s),
                None => {
                    bad.push(written.to_string());
                    0
                }
            },
        }
    });
    (if mask == 0 { of(&DEFAULT) } else { mask }, bad)
}

/// Each statistic a `VecOp::Reduce` of its [`Statistic`] over one hidden
/// port per operand ([`operands`]); with none, the count and the sum 0 and no value
/// for the rest.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ty);
    if attrs.children.is_empty() {
        ctx.warn_content_needed(
            "items",
            "`<summaryStatistics>` has no items, so its count and its sum are 0 and its other statistics are blank. Write its data in it.",
        );
    }
    // An item that isn't a number is left out (summaryStatistics.missing).
    const LEFT_OUT: &str = "`<summaryStatistics>` leaves out an item that is not a finite number.";
    let code = "cells-statistics-item-left-out";
    for node in super::bin_counts::written_items(ctx, &attrs.children, |x| x.is_none()) {
        super::bin_counts::warn_at(ctx, node, code, LEFT_OUT);
    }
    for (node, _) in ctx.content_refs_reading_an_input() {
        ctx.info_at_attribute_of(node, None, code, LEFT_OUT, &[]);
    }
    let pieces = ctx.list_entries(attrs.children, f64::INFINITY)?;
    // Items a reader can leave none: an info at load (DIAGNOSTICS-2.9,
    // #3798).
    super::info_if_items_may_be_none_then(
        ctx,
        &pieces,
        "statistics",
        "its count and its sum are 0 and its other statistics are blank",
    );
    // The items of a repeat or a collect among them are data each.
    let joined = over_math::joined_items(ctx, &mut wiring, &pieces)?;
    let args = match joined {
        Some(_) => Vec::new(),
        // A text is data when it reads as a number (LISTS-2.5).
        None => operands(ctx, &mut wiring, pieces, PieceKind::Math, false)?,
    };
    let mut stat = |s: Statistic| -> Wire {
        if let Some(items) = joined {
            let post = over_math::reduce_post(Reduction::Statistic(s), false, Post::None);
            let held = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::Normalize { post }),
                vec![items],
            ));
            return Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![held]);
        }
        if args.is_empty() {
            return match s {
                Statistic::Count | Statistic::Sum => Wire::constant(0.0),
                _ => Wire::missing(),
            };
        }
        let op = VecOp::Reduce {
            op: Reduction::Statistic(s),
            n: byte(args.len()),
        };
        Source::vector(op, args.clone()).into()
    };
    let (mask, bad) = shown(attrs.statisticsToDisplay.as_deref());
    // A word that names no statistic, or none written: an error at the
    // attribute, the others shown, else the default ones (#5234).
    if let Some(text) = attrs.statisticsToDisplay.as_deref()
        && (!bad.is_empty() || text.trim().is_empty())
    {
        let names: Vec<&str> = Statistic::ALL.iter().map(|s| s.name()).collect();
        let message = if bad.is_empty() {
            "`statisticsToDisplay` is empty, so the default statistics are shown. It takes the names of statistics.".to_string()
        } else {
            format!(
                "`statisticsToDisplay` can't name `{}`, so it is ignored. It takes the names of statistics ({}), `default`, `all` and `fiveNumberSummary`.",
                bad.join("`, `"),
                names.join(", ")
            )
        };
        let args = [
            ("attribute", "statisticsToDisplay".to_string()),
            ("value", bad.join(" ")),
            ("wanted", "statistic".to_string()),
        ];
        ctx.error_at_attribute(
            "statisticsToDisplay",
            "cells-bad-attribute-value",
            &message,
            &args,
        );
    }
    let planned = Planned {
        mean: stat(Statistic::Mean),
        stdev: stat(Statistic::Stdev),
        variance: stat(Statistic::Variance),
        stderr: stat(Statistic::Stderr),
        count: stat(Statistic::Count),
        minimum: stat(Statistic::Minimum),
        quartile1: stat(Statistic::Quartile1),
        median: stat(Statistic::Median),
        quartile3: stat(Statistic::Quartile3),
        maximum: stat(Statistic::Maximum),
        range: stat(Statistic::Range),
        sum: stat(Statistic::Sum),
        statisticsShown: Wire::constant(f64::from(mask)),
        statisticsToDisplay: match ctx.reads_prop("statisticsToDisplay") {
            false => Wire::absent(),
            true => {
                let names: Vec<&str> = Statistic::ALL
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| mask & (1 << k) != 0)
                    .map(|(_, s)| s.name())
                    .collect();
                let id = ctx.intern(&names.join(", "));
                Wire::from(Source::Leaf(Leaf::GivenText(Some(id))))
            }
        },
    };
    wiring.set_planned(planned);
    Ok(wiring)
}

#[cfg(test)]
#[path = "summary_statistics.spec.rs"]
mod spec;
