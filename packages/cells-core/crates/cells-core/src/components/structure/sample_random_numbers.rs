//! `<sampleRandomNumbers>`: its definition and its planner.

use super::select_random_numbers::{
    MAX_SAMPLES, RandomParams, draw_count, picks, plan_random, plan_random_sampler,
};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<sampleRandomNumbers type from to step mean standardDeviation
    /// exclude numSamples>`: as `<selectRandomNumbers>`, `numSamples`
    /// values, of the same distributions (ADR 0079). The samples are drawn
    /// from the document seed, so a fresh build of the same document under
    /// the same seed draws them again, and their parameters must be
    /// constants (ADR 0037); the current core's `resample` action and
    /// samples that follow a changing parameter are not supported.
    tags: ["sampleRandomNumbers"],
    flags: [copyable],
    default_prop: numbers,
    props {
        // How many times `resample` drew again (#3011): its draws are its
        // draw drawn again this many times, saved and restored.
        resampleCount: by_planner { private, written_by_action },
        // How many it picks: `numItems`, the one name a collection's count
        // has (LISTS-2.3).
        numItems: list_len { rendered },
        // The distribution's, from its parameters.
        mean: by_planner,
        variance: by_planner,
        standardDeviation: by_planner,
        // The parameters of a distribution that has them (ADR 0079).
        logMean: by_planner,
        logStandardDeviation: by_planner,
        logVariance: by_planner,
        numTotal: by_planner,
        numSuccesses: by_planner,
        numDraws: by_planner,
        numTrials: by_planner,
        probability: by_planner,
        // A normal mixture's parameters as lists (`0, 10`), as written,
        // a deviation from a variance or the reverse, as the current
        // core's (#3915); made only where read (ADR 0127).
        means: by_planner { text, derived },
        standardDeviations: by_planner { text, derived },
        variances: by_planner { text, derived },
        weights: by_planner { text, derived },
        // Attributes read back as the current core shows them (ADR 0124).
        // The range of a uniform distribution, as the current core reads
        // it back: a description of the distribution as a whole (LISTS-2.3).
        from: echo("0"),
        to: echo("1"),
        step: echo("1"),
        r#type: echo_choice(&["uniform", "discreteuniform=discreteUniform", "gaussian", "lognormal=logNormal", "normalmixture=normalMixture", "hypergeometric", "binomial", "poisson"]),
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
        r#type: Text,
        from: Scalar,
        to: Scalar,
        step: Scalar,
        mean: Scalar,
        standardDeviation: Scalar,
        variance: Scalar,
        exclude: Scalars,
        numSamples: Literal(1.0),
        logMean: Scalar,
        logStandardDeviation: Scalar,
        logVariance: Scalar,
        means: Scalars,
        standardDeviations: Scalars,
        variances: Scalars,
        weights: Scalars,
        numTotal: Scalar,
        numSuccesses: Scalar,
        numDraws: Scalar,
        numTrials: Scalar,
        probability: Scalar,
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

/// Its list: `numSamples` values from the distribution its `type` names
/// ([`plan_random`]).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    // A count read from a value is a capped list's live length (ADR 0129).
    let n = std::mem::replace(&mut attrs.numSamples, Ok(1.0));
    let (n, live) = picks(ctx, "numSamples", n, true, MAX_SAMPLES)?;
    // A count read from what a reader enters may draw nothing: an info at
    // it, at the load and kept (DIAGNOSTICS-2.9, #5180), as a prime
    // sampler's.
    let count = |v: f64| v.is_finite() && v >= 0.0 && v.fract() == 0.0;
    if let Some(source) = live.as_ref()
        && ctx.written_attr_nodes("numSamples").is_some()
        && ctx.input_may_leave_invalid(source, count).is_some()
    {
        crate::components::values::structural_sequence::may_empty(
            ctx,
            "numSamples",
            "sampleRandomNumbers",
        );
    }
    crate::components::values::structural_sequence::exclude_info(ctx, &attrs.exclude, |_| false);
    plan_random_sampler!(ctx, attrs, n, live, numSamples, Some(Props::PORTS.resampleCount), resampleCount: Wire::param(param::RESAMPLES, 0.0))
}

#[cfg(test)]
#[path = "sample_random_numbers.spec.rs"]
mod spec;

/// How many numbers its record draws (`numSamples`): a reference to it among
/// a list's children contributes as many (ADR 0041).
fn count(record: &Record) -> Option<usize> {
    draw_count("numSamples", Attrs::of(record).numSamples, MAX_SAMPLES).ok()
}
