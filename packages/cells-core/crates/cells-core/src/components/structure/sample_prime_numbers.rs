//! `<samplePrimeNumbers>`: its definition and its planner.

use super::select_prime_numbers::plan_primes;
use super::select_random_numbers::{MAX_SAMPLES, draw_count, picks};
use crate::compile::api::*;
use crate::components::define::*;
use crate::components::values::structural_sequence::{exclude_info, may_empty};
use crate::error::Result;
use crate::program::Order;

component! {
    /// `<samplePrimeNumbers from to exclude numSamples>`: a list of
    /// `numSamples` primes from `from` to `to` (2 and 100 by default)
    /// less what it excludes, each drawn independently, so a prime may
    /// come twice. The samples are drawn from the document seed, so a
    /// fresh build of the same document under the same seed draws them
    /// again, and their parameters must be constants (ADR 0037); the
    /// current core's `resample` action is not supported.
    tags: ["samplePrimeNumbers"],
    flags: [copyable],
    default_prop: numbers,
    props {
        // How many times `resample` drew again (#3011): its draws are its
        // draw drawn again this many times, saved and restored.
        resampleCount: by_planner { private, written_by_action },
        // How many it picks: `numItems`, the one name a collection's count
        // has (LISTS-2.3).
        numItems: list_len { rendered },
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
        numSamples: Literal(1.0),
    }
    // `resample` draws again from the same parameters (CHOICES-1.1, #3011).
    actions { resample: resample }
    params { RESAMPLES }
    static_count: count,
    children: None,
    planner: Plan(plan),
}

/// `resample`: one more redraw.
fn resample(view: &crate::document::ActionView<'_>, _args: &[f64]) -> Vec<crate::tick::Request> {
    let at = Props::AT.resampleCount;
    vec![view.request(at, view.value(at) + 1.0)]
}

/// Its list: `numSamples` primes, with replacement ([`plan_primes`]).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    // A count read from a value is a capped list's live length (ADR 0129).
    let n = std::mem::replace(&mut attrs.numSamples, Ok(1.0));
    let (n, live) = picks(ctx, "numSamples", n, true, MAX_SAMPLES)?;
    // A parameter read from what a reader enters may leave nothing to
    // draw: an info at it, at the load and kept (DIAGNOSTICS-2.9, #5180).
    let number: fn(f64) -> bool = f64::is_finite;
    let count: fn(f64) -> bool = |v| v.is_finite() && v >= 0.0 && v.fract() == 0.0;
    for (name, source, valid) in [
        ("from", attrs.from.as_ref(), number),
        ("to", attrs.to.as_ref(), number),
        ("numSamples", live.as_ref(), count),
    ] {
        if let Some(source) = source
            && ctx.written_attr_nodes(name).is_some()
            && ctx.input_may_leave_invalid(source, valid).is_some()
        {
            may_empty(ctx, name, "samplePrimeNumbers");
        }
    }
    exclude_info(ctx, &attrs.exclude, |_| false);
    let range = (attrs.from, attrs.to, attrs.exclude);
    let on = DrawOn {
        attrs: &[attr::from, attr::to, attr::exclude, attr::numSamples],
        children: false,
        resample: Some(Props::PORTS.resampleCount),
    };
    let mut wiring = plan_primes(
        ctx,
        n,
        range,
        true.into(),
        Order::Unsorted,
        Vec::new(),
        on,
        live,
    )?;
    super::select_random_numbers::written_over_if_fixed(ctx, &mut wiring);
    wiring.set_planned(Planned {
        resampleCount: Wire::param(param::RESAMPLES, 0.0),
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "sample_prime_numbers.spec.rs"]
mod spec;

/// How many numbers its record draws (`numSamples`): a reference to it among
/// a list's children contributes as many (ADR 0041).
fn count(record: &Record) -> Option<usize> {
    draw_count("numSamples", Attrs::of(record).numSamples, MAX_SAMPLES).ok()
}
