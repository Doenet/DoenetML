//! `<selectRandomNumbers>`: its definition and its planner, and what the
//! samplers of random and prime numbers share ([`plan_draws`]).

use super::distributions::{self, MoreParams, Reported};
use crate::compile::api::*;
use crate::components::define::*;
use crate::components::operators::sort::MAX_LIVE_ITEMS;
use crate::error::{Error, Result};
use crate::limits::{MAX_WIDE_VEC_IN, byte};
use crate::program::{Avoid, Dist, Order, VecOp};

component! {
    /// `<selectRandomNumbers type from to step mean standardDeviation
    /// exclude numToSelect>`: a list of numbers (`numbers`, `number1`, ...)
    /// drawn at load from the document seed: `uniform` between `from` and
    /// `to` (0 and 1 by default), `discreteUniform` from `from, from +
    /// step, ..., to` less what it excludes, with replacement, or
    /// `gaussian` about `mean` with `standardDeviation`, or `logNormal`,
    /// `normalMixture`, `hypergeometric`, `binomial` or `poisson` with the
    /// current core's parameters (ADR 0079). The parameters
    /// may read any value no student can change (ADR 0037), which the
    /// check makes sure of, with every draw possible. A `numToSelect` that
    /// is no literal makes it a capped list whose live length is the count
    /// (ADR 0129).
    tags: ["selectRandomNumbers"],
    flags: [copyable],
    default_prop: numbers,
    props {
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
        numToSelect: Literal(1.0),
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
    static_count: count,
    children: None,
    planner: Plan(plan),
}

/// The distribution and parameters a random-number sampler's attributes
/// ask for, and the excludes, as [`plan_draws`] takes them.
pub(super) struct RandomParams {
    /// `type`, as written.
    pub(super) kind: Option<String>,
    pub(super) from: Option<Source>,
    pub(super) to: Option<Source>,
    pub(super) step: Option<Source>,
    pub(super) mean: Option<Source>,
    pub(super) standard_deviation: Option<Source>,
    /// A gaussian's variance, for its standard deviation when that is
    /// not given.
    pub(super) variance: Option<Source>,
    pub(super) exclude: Vec<Source>,
    /// The parameters of the distributions [`super::distributions`]
    /// plans (ADR 0079).
    pub(super) more: MoreParams,
    /// What decides the draw: every parameter, and how many are drawn.
    pub(super) on: DrawOn,
    /// A count read from elsewhere, the live length of a capped list
    /// ([`picks`]).
    pub(super) live: Option<Source>,
}

/// What a random-number sampler reports of its distribution: its moments,
/// and the parameters of a distribution that has them, each absent for one
/// that does not (ADR 0079).
pub(super) struct RandomProps {
    pub(super) mean: Wire,
    pub(super) variance: Wire,
    pub(super) standard_deviation: Wire,
    pub(super) log_mean: Wire,
    pub(super) log_standard_deviation: Wire,
    pub(super) log_variance: Wire,
    pub(super) num_total: Wire,
    pub(super) num_successes: Wire,
    pub(super) num_draws: Wire,
    pub(super) num_trials: Wire,
    pub(super) probability: Wire,
}

/// The most values a selection whose `numToSelect` is no literal holds,
/// unless the check finds its count can be more: a capped list of this
/// many, its live length the count (ADR 0129).
pub(crate) const MAX_PICKS: usize = 32;

/// How many a selection draws from its count attribute `n`, a literal
/// or a reference to a document constant (`Literal`): its count; or, for
/// a reference the record refuses (to a selection, say), [`MAX_PICKS`],
/// or as many as the check says it can be, up to `most`
/// (for a sampler, whose count may change after the load, as many as it has
/// been asked for, up to `most`)
/// and the attribute read as a value, the live length of a capped list,
/// which the check makes sure is a constant of its scope (ADR 0129).
pub(super) fn picks(
    ctx: &mut PlanCtx<'_, '_>,
    attr: &str,
    n: Result<f64>,
    sampler: bool,
    most: usize,
) -> Result<(usize, Option<Source>)> {
    match n {
        Err(error @ (Error::Banned(_) | Error::BannedFor { .. })) => {
            match ctx.written_attr_nodes(attr) {
                Some(nodes) if sampler => {
                    let held = ctx.live_cap_up_to(MAX_LIVE_ITEMS, most);
                    Ok((held, Some(ctx.scalar_of(&nodes)?)))
                }
                Some(nodes) => {
                    let held = ctx.live_cap_up_to(MAX_PICKS, most);
                    Ok((held, Some(ctx.scalar_of(&nodes)?)))
                }
                // A copy writing none follows its referent's count.
                None => match ctx.copied_live_count(attr) {
                    Some(count) if sampler => {
                        Ok((ctx.live_cap_up_to(MAX_LIVE_ITEMS, most), Some(count)))
                    }
                    Some(count) => Ok((ctx.live_cap_up_to(MAX_PICKS, most), Some(count))),
                    None => Err(error),
                },
            }
        }
        n => {
            let n = draw_count(attr, n, most)?;
            if !sampler {
                ctx.check_count(attr)?;
            }
            Ok((n, None))
        }
    }
}

/// A boolean parameter of a selection that decides how it is drawn
/// (`withReplacement`, `coprime`): known at load, or another selection's
/// pick (CHOICES-2.6), its value a port of the element.
#[derive(Debug, Clone)]
pub(super) enum Decides {
    Known(bool),
    Picked(Source),
}

impl From<bool> for Decides {
    fn from(b: bool) -> Self {
        Decides::Known(b)
    }
}

impl Decides {
    /// Selection attribute `attr`, whose value is `written`.
    pub(super) fn of(ctx: &mut PlanCtx<'_, '_>, attr: &str, written: &Source) -> Result<Self> {
        if let Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) = written {
            return Ok(Decides::Known(*v != 0.0));
        }
        Ok(match ctx.flag_param(attr)? {
            Some(b) => Decides::Known(b),
            None => Decides::Picked(written.clone()),
        })
    }

    /// Its value, or, where a pick gives it, `hardest`: the one a selection
    /// is hardest to make with, checked for both (CHOICES-2.5).
    pub(super) fn at_hardest(&self, hardest: bool) -> bool {
        match self {
            Decides::Known(b) => *b,
            Decides::Picked(_) => hardest,
        }
    }

    /// The distribution `dist` gives of its value; both, where a pick gives
    /// it, `hardest`'s first, which the check reads.
    pub(super) fn dists(self, hardest: bool, dist: impl Fn(bool) -> Dist) -> Dists {
        Dists::from(dist(self.at_hardest(hardest))).or(self, hardest, &[dist(!hardest)])
    }

    /// The distributions `dist` gives of its value and of `other`'s, as
    /// [`Self::dists`] gives those of one, each at its `hardest` first.
    pub(super) fn dists_with(
        self,
        hardest: bool,
        (other, others_hardest): (Self, bool),
        dist: impl Fn(bool, bool) -> Dist,
    ) -> Dists {
        let (a, b) = (self.at_hardest(hardest), other.at_hardest(others_hardest));
        let picked = matches!(self, Decides::Picked(_));
        let dists = Dists::from(dist(a, b)).or(self, hardest, &[dist(!hardest, b)]);
        let not = !others_hardest;
        match picked {
            true => dists.or(other, others_hardest, &[dist(a, not), dist(!a, not)]),
            false => dists.or(other, others_hardest, &[dist(a, not)]),
        }
    }
}

/// What a selection draws from: one distribution, or one of two for each
/// pick that says which.
pub(super) struct Dists {
    /// The one checked first. Each of `says` doubles them: those drawn from
    /// where it is not its `when`, then those where it is.
    dists: Vec<Dist>,
    says: Vec<Says>,
}

/// The pick that says, of two distributions, that it is the second: where it
/// is `when`.
struct Says {
    says: Source,
    when: bool,
}

impl From<Dist> for Dists {
    fn from(first: Dist) -> Self {
        Dists {
            dists: vec![first],
            says: Vec::new(),
        }
    }
}

impl Dists {
    /// These, or, where `decides` is a pick that is not `hardest`, `others`,
    /// one for each.
    fn or(mut self, decides: Decides, hardest: bool, others: &[Dist]) -> Self {
        if let Decides::Picked(says) = decides {
            self.dists.extend_from_slice(others);
            let when = !hardest;
            self.says.push(Says { says, when });
        }
        self
    }

    /// The values `op` draws of `args`, in hidden ports: of the one
    /// distribution, or, entry by entry, of the one its picks say.
    pub(super) fn drawn(
        &self,
        wiring: &mut ElemWiring,
        op: impl Fn(Dist) -> VecOp,
        args: Vec<Port>,
    ) -> Vec<Port> {
        let mut drawn: Vec<Vec<Port>> = (self.dists.iter())
            .map(|&dist| wiring.hidden_vector(op(dist), args.clone()))
            .collect();
        for Says { says, when } in self.says.iter().rev() {
            let says = wiring.hidden(says.clone());
            // 1 for false, 2 for true.
            let at = wiring.hidden(Source::computed_k(OpSpec::Add, says, 1.0));
            // The last pick doubled those of the picks before it.
            let others = drawn.split_off(drawn.len() / 2);
            drawn = (drawn.into_iter().zip(others))
                .map(|(first, other)| {
                    (first.into_iter().zip(other))
                        .map(|(a, b)| {
                            let (no, yes) = if *when { (a, b) } else { (b, a) };
                            wiring.hidden(Source::computed(
                                OpSpec::Vec(VecOp::Choose { n: 2 }),
                                vec![at, no, yes],
                            ))
                        })
                        .collect()
                })
                .collect();
        }
        drawn.pop().unwrap_or_default()
    }
}

/// How many values a sampler draws, from its literal count attribute
/// `attr`, up to `most`: one a reference gives is rounded as one written is (`Dast::round_counts`).
pub(super) fn draw_count(attr: &str, n: Result<f64>, most: usize) -> Result<usize> {
    let n = crate::program::js_round(n?).max(0.0);
    if n.is_nan() {
        return Err(Error::BadValue {
            attr: attr.into(),
            text: n.to_string(),
        });
    }
    if n > most as f64 {
        return Err(Error::Unsupported(format!("a `{attr}` of more than {most}")).at_attr(attr));
    }
    Ok(n as usize)
}

/// The most values one operator draws.
pub(crate) const DRAWS_AT_ONCE: usize = u8::MAX as usize;

/// The most values a sampler draws, whether its count is written or a value
/// gives it (docs/size-limits.md).
pub(super) const MAX_SAMPLES: usize = 1000;

/// The parameters of a sampler that some of its distributions read, each
/// with those that do, as `type` spells them.
const READ_BY: &[(&str, &[&str])] = &[
    ("mean", &["gaussian", "poisson"]),
    ("standardDeviation", &["gaussian"]),
    ("variance", &["gaussian"]),
    ("logMean", &["logNormal"]),
    ("logStandardDeviation", &["logNormal"]),
    ("logVariance", &["logNormal"]),
    ("means", &["normalMixture"]),
    ("standardDeviations", &["normalMixture"]),
    ("variances", &["normalMixture"]),
    ("weights", &["normalMixture"]),
    ("from", &["uniform", "discreteUniform"]),
    ("to", &["uniform", "discreteUniform"]),
    ("step", &["discreteUniform"]),
    ("exclude", &["discreteUniform"]),
    ("numTotal", &["hypergeometric"]),
    ("numSuccesses", &["hypergeometric"]),
    ("numDraws", &["hypergeometric"]),
    ("numTrials", &["binomial"]),
    ("probability", &["binomial"]),
];

/// `doenet-w0217` at each parameter written on a sampler that its
/// distribution `kind` (lower case; `written` or the default) doesn't read:
/// it does nothing (DIAGNOSTICS-2.8, #3926).
fn warn_unread(ctx: &mut PlanCtx<'_, '_>, kind: &str, written: bool) {
    let Some(spelled) = READ_BY
        .iter()
        .flat_map(|(_, kinds)| *kinds)
        .find(|k| k.eq_ignore_ascii_case(kind))
    else {
        return;
    };
    let tag = ctx.component_type().tag();
    for (attr, kinds) in READ_BY {
        if kinds.contains(spelled) || ctx.written_attr_nodes(attr).is_none() {
            continue;
        }
        let values = kinds
            .iter()
            .map(|k| format!("`{k}`"))
            .collect::<Vec<_>>()
            .join(" or ");
        let default = if written { "" } else { " (the default)" };
        ctx.warn_at_attribute(
            attr,
            "doenet-w0217",
            &format!(
                "The `{attr}` attribute is ignored: a `<{tag}>` reads it only when `type` is {values}, and here `type` is `{spelled}`{default}."
            ),
            &[
                ("attribute", attr.to_string()),
                ("componentType", tag.to_string()),
                ("mode", "type".into()),
                ("values", values.clone()),
                ("value", spelled.to_string()),
                ("written", written.to_string()),
            ],
        );
    }
}

/// The distributions a `type` names, lower case.
const TYPES: &[&str] = &[
    "uniform",
    "discreteuniform",
    "gaussian",
    "lognormal",
    "normalmixture",
    "hypergeometric",
    "binomial",
    "poisson",
];

/// `source`, a parameter of a random selection, read as one number:
/// where it is a reference to a point (`mean="$n.anchor"`), no number,
/// but made of both its coordinates, so that the check finds what may
/// change them (CHOICES-2.1, #5345).
fn one_number(ctx: &PlanCtx<'_, '_>, source: Source) -> Source {
    use crate::compile::ir::Sel;
    let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = source else {
        return source;
    };
    if ctx.ref_cells(p) != Some(2) {
        return source;
    }
    let xy = [0, 1].map(|j| Arg::Ref(p, Sel::Coord(j)));
    let none = Arg::Const(NO_VALUE);
    let args = std::iter::once(none).chain(xy).collect();
    Source::op(OpSpec::Vec(VecOp::Choose { n: 2 }), args)
}

/// A random-number sampler's list of `n` values ([`plan_draws`]), from
/// the distribution `p` names, and what it reports of it.
pub(super) fn plan_random(
    ctx: &mut PlanCtx<'_, '_>,
    n: usize,
    mut p: RandomParams,
) -> Result<(ElemWiring, RandomProps)> {
    for param in [
        &mut p.from,
        &mut p.to,
        &mut p.step,
        &mut p.mean,
        &mut p.standard_deviation,
        &mut p.variance,
    ] {
        *param = param.take().map(|source| one_number(ctx, source));
    }
    let mut kind = p.kind.as_deref().map(|t| t.trim().to_ascii_lowercase());
    let tag = ctx.component_type().tag();
    // A type naming no distribution: an error at it, read as not written,
    // a uniform (DIAGNOSTICS-2.8, #5293).
    if let Some(k) = kind.as_deref()
        && !TYPES.contains(&k)
    {
        ctx.error_not_boxing(&Error::BadKeyword {
            attr: "type".into(),
            text: p.kind.as_deref().unwrap_or_default().trim().into(),
            allowed: "uniform, discreteUniform, gaussian, logNormal, normalMixture, hypergeometric, binomial, poisson".into(),
        });
        kind = None;
    }
    let written = kind.is_some();
    warn_unread(ctx, kind.as_deref().unwrap_or("uniform"), written);
    // A default `to` is one past a literal `from`: by 1 for a uniform, by
    // the step for a discrete one.
    let one_past = |from: &Source, by: f64| match from {
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => Some(Source::constant(v + by)),
        _ => None,
    };
    let mut reported = Vec::new();
    // A parameter written as text that is no number: nothing can be drawn.
    let of = kind.as_deref().unwrap_or("uniform");
    let no_number = READ_BY
        .iter()
        .filter(|(name, kinds)| {
            !matches!(
                *name,
                "means" | "standardDeviations" | "variances" | "weights" | "exclude"
            ) && kinds.iter().any(|k| k.eq_ignore_ascii_case(of))
        })
        .find_map(|&(name, _)| Some((name, ctx.no_number_written(name)?)));
    // A selection that can't be made: its box alone, the error at the
    // attribute (DIAGNOSTICS-2.8, #5401). A sampler draws blanks.
    if let Some((_, (attr, text))) = &no_number
        && ctx.component_type().tag().starts_with("select")
    {
        return Err(Error::BadValue {
            attr: attr.clone(),
            text: text.clone(),
        }
        .at_attr(attr));
    }
    let (dist, params, excludes) = match of {
        _ if let Some((at, (attr, text))) = no_number => {
            ctx.unusable_parameters(
                "cells-bad-attribute-value",
                Some(at),
                &format!("attribute '{attr}' cannot be '{text}': it takes a number, so nothing can be drawn"),
                &[
                    ("attribute", attr.clone()),
                    ("value", text.clone()),
                    ("wanted", "other".to_string()),
                ],
            );
            (
                Dist::Uniform,
                vec![Source::absent(), Source::absent()],
                Vec::new(),
            )
        }
        "uniform" => {
            let from = p.from.unwrap_or_else(|| Source::constant(0.0));
            let to = match p.to {
                Some(to) => to,
                None => match one_past(&from, 1.0) {
                    Some(to) => to,
                    None => {
                        return Err(Error::Unsupported(format!(
                            "<{tag}> with a `from` that is no number needs a `to`"
                        )));
                    }
                },
            };
            (Dist::Uniform, vec![from, to], Vec::new())
        }
        "discreteuniform" => {
            let (from, step, to) =
                discrete_bounds(p.from, p.step, p.to, &p.exclude).ok_or_else(|| {
                    Error::Unsupported(format!(
                        "<{tag}> with a `from` or `step` that is no number needs a `to`"
                    ))
                })?;
            if let Some(at) = empty_sequence(&from, &step, &to, &p.exclude) {
                ctx.unusable_parameters(
                    "cells-choice-domain",
                    Some(at),
                    &format!(
                        "<{tag} type=\"discreteUniform\">: its from, step, to and exclude leave no value to draw, so nothing can be drawn"
                    ),
                    &[("componentType", tag.to_string())],
                );
                // Draws of no distribution: blanks (DIAGNOSTICS-2.5).
                (
                    Dist::Uniform,
                    vec![Source::absent(), Source::absent()],
                    Vec::new(),
                )
            } else {
                // A step of 0 from a `from` that is `to`: that one value
                // (#3935), as a step of 1 makes it.
                let step = match step {
                    Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) if v == 0.0 => {
                        Source::constant(1.0)
                    }
                    step => step,
                };
                let dist = Dist::Sequence {
                    replace: true,
                    order: Order::Unsorted,
                    avoid: Avoid::Nothing,
                    runs: false,
                };
                (dist, vec![from, step, to], p.exclude)
            }
        }
        "gaussian" => {
            let mean = p.mean.unwrap_or_else(|| Source::constant(0.0));
            let spread = if p.standard_deviation.is_some() || p.variance.is_none() {
                "standardDeviation"
            } else {
                "variance"
            };
            let sd = match (p.standard_deviation, p.variance) {
                (Some(sd), _) => sd,
                (None, None) => Source::constant(1.0),
                // A variance is the square of the deviation it stands for.
                (None, Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)))) => {
                    Source::constant(v.sqrt())
                }
                (None, Some(_)) => {
                    return Err(Error::Unsupported(format!(
                        "<{tag} variance> that is no number"
                    )));
                }
            };
            let literal = |s: &Source| match s {
                Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => Some(*v),
                _ => None,
            };
            if let (Some(m), Some(d)) = (literal(&mean), literal(&sd))
                && !crate::program::dists::valid_normal(m, d)
            {
                let at = if m.is_finite() { spread } else { "mean" };
                ctx.unusable_parameters(
                    "doenet-w0126",
                    Some(at),
                    &format!(
                        "Invalid mean ({m}) or standardDeviation ({d}) for a gaussian random variable. The mean must be a finite number, and the standardDeviation (or the variance it is derived from) must be finite and non-negative. No numbers can be sampled."
                    ),
                    &[("mean", m.to_string()), ("standardDeviation", d.to_string())],
                );
            }
            let params = vec![mean, sd];
            distributions::info_if_reader_decides(ctx, &params, "doenet-w0126", |ctx| {
                let m = distributions::as_written(ctx, "mean", "0");
                let d = distributions::as_written(ctx, spread, "1");
                (
                    format!(
                        "Invalid mean ({m}) or standardDeviation ({d}) for a gaussian random variable. The mean must be a finite number, and the standardDeviation (or the variance it is derived from) must be finite and non-negative. No numbers can be sampled."
                    ),
                    vec![("mean", m), ("standardDeviation", d)],
                )
            });
            (Dist::Gaussian, params, Vec::new())
        }
        other => {
            let Some(planned) = distributions::plan(ctx, other, p.more, p.mean)? else {
                return Err(Error::Unsupported(format!("<{tag} type=\"{other}\">")));
            };
            reported = planned.reported;
            (planned.dist, planned.params, Vec::new())
        }
    };
    let (mut wiring, inputs) = plan_draws(ctx, dist, n, params, excludes, p.on, p.live)?;
    let [mean, variance, sd] = moments(&mut wiring, dist, inputs.clone());
    let report = |name: &str| -> Wire {
        match reported.iter().find(|(n, _)| *n == name).map(|(_, r)| r) {
            Some(Reported::Param(k)) => Wire::own(inputs[*k]),
            Some(Reported::Value(v)) => Source::constant(*v).into(),
            Some(Reported::Square(k)) => Wire::computed(OpSpec::Mul, vec![inputs[*k], inputs[*k]]),
            None => Wire::absent(),
        }
    };
    let props = RandomProps {
        mean: Wire::own(mean),
        variance: Wire::own(variance),
        standard_deviation: Wire::own(sd),
        log_mean: report("logMean"),
        log_standard_deviation: report("logStandardDeviation"),
        log_variance: report("logVariance"),
        num_total: report("numTotal"),
        num_successes: report("numSuccesses"),
        num_draws: report("numDraws"),
        num_trials: report("numTrials"),
        probability: report("probability"),
    };
    Ok((wiring, props))
}

/// The attribute at fault when a discrete uniform's `from`, `step`, `to`
/// and excludes, all literals, leave no value to draw; None when they
/// leave one, or are not all literals.
fn empty_sequence(
    from: &Source,
    step: &Source,
    to: &Source,
    excludes: &[Source],
) -> Option<&'static str> {
    let literal = |s: &Source| match s {
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => Some(*v),
        _ => None,
    };
    let (f, s, t) = (literal(from)?, literal(step)?, literal(to)?);
    let excluded: Vec<f64> = excludes.iter().map(literal).collect::<Option<_>>()?;
    if !f.is_finite() {
        return Some("from");
    }
    if !t.is_finite() {
        return Some(if s.is_finite() { "to" } else { "step" });
    }
    // A step of 0 makes the one value `from` when `to` is it (#3935).
    if !s.is_finite() || (s == 0.0 && (f != t || excluded.contains(&f))) {
        return Some("step");
    }
    if s == 0.0 {
        return None;
    }
    let count = crate::program::sequence_count(f, s, t);
    if count.is_nan() || count < 1.0 {
        return Some("to");
    }
    if count <= excluded.len() as f64 {
        let left = (0..count as u64).any(|k| !excluded.contains(&(f + s * k as f64)));
        if !left {
            return Some("exclude");
        }
    }
    None
}

/// A discrete uniform sampler's `from`, `step` and `to`, defaulted as the
/// current core defaults them from literals: with no `to`, the first two
/// values from `from` (0 by default) that it does not exclude; with no
/// `from`, the values below `to` down to 0, ending at `to`. None when `to`
/// is missing and `from`, `step` or an exclude is no literal.
fn discrete_bounds(
    from: Option<Source>,
    step: Option<Source>,
    to: Option<Source>,
    excludes: &[Source],
) -> Option<(Source, Source, Source)> {
    let literal = |s: &Source| match s {
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => Some(*v),
        _ => None,
    };
    let step = step.unwrap_or_else(|| Source::constant(1.0));
    let s = literal(&step);
    match (from, to) {
        (from, None) => {
            let from = from.unwrap_or_else(|| Source::constant(0.0));
            let (mut f, s) = (literal(&from)?, s?);
            let excluded: Vec<f64> = excludes.iter().map(literal).collect::<Option<_>>()?;
            // Bounded, so a step of 0 among excludes cannot loop; the
            // check refuses what is left.
            let mut k = 0;
            while excluded.contains(&f) && k < excluded.len() {
                f += s;
                k += 1;
            }
            let mut i = 1.0;
            while excluded.contains(&(f + i * s)) && i <= excluded.len() as f64 {
                i += 1.0;
            }
            Some((Source::constant(f), step, Source::constant(f + i * s)))
        }
        (None, Some(to)) => match (literal(&to), s) {
            (Some(t), Some(s)) if s != 0.0 => {
                let count = (t / s + 1.0).floor();
                let f = if count >= 1.0 {
                    t - (count - 1.0) * s
                } else {
                    0.0
                };
                Some((Source::constant(f), step, to))
            }
            _ => Some((Source::constant(0.0), step, to)),
        },
        (Some(from), Some(to)) => Some((from, step, to)),
    }
}

/// The wiring of a sampler's list of `n` values drawn from `dist`: one
/// instruction (`VecOp::Draws`) over hidden ports, a draw (a scope
/// constant), the parameters and the excludes, whose outputs are the
/// entries. A literal parameter is a constant, never state, as no request
/// passes a draw. Whether the parameters are constants, and the
/// distribution never too small to draw from, is the check's (ADR 0037).
/// A copy shares the draw unless it gives something in `on` (ADR 0059).
/// The caller sets the table's props; it is given the ports holding the
/// parameters and the excludes, in order, which the moments read.
pub(super) fn plan_draws(
    ctx: &mut PlanCtx<'_, '_>,
    dist: impl Into<Dists>,
    n: usize,
    params: Vec<Source>,
    excludes: Vec<Source>,
    on: DrawOn,
    live: Option<Source>,
) -> Result<(ElemWiring, Vec<Port>)> {
    plan_draws_avoiding(ctx, dist, n, params, excludes, Vec::new(), on, live)
}

/// As [`plan_draws`], the draw also reading, after the excludes, the
/// combinations its values avoid (`combos`, as many as `dist` declares,
/// ADR 0079), which the ports given back leave out.
#[allow(clippy::too_many_arguments)]
pub(super) fn plan_draws_avoiding(
    ctx: &mut PlanCtx<'_, '_>,
    dist: impl Into<Dists>,
    n: usize,
    params: Vec<Source>,
    excludes: Vec<Source>,
    combos: Vec<Source>,
    on: DrawOn,
    live: Option<Source>,
) -> Result<(ElemWiring, Vec<Port>)> {
    plan_draws_with(ctx, dist, n, |_| params, excludes, combos, on, live)
}

/// As [`plan_draws_avoiding`], the parameters made by `params` in the
/// wiring, before anything else: ones worked out from what is written (a
/// sequence's `to` from its `length`).
#[allow(clippy::too_many_arguments)]
pub(super) fn plan_draws_with(
    ctx: &mut PlanCtx<'_, '_>,
    dist: impl Into<Dists>,
    n: usize,
    params: impl FnOnce(&mut ElemWiring) -> Vec<Source>,
    excludes: Vec<Source>,
    combos: Vec<Source>,
    on: DrawOn,
    live: Option<Source>,
) -> Result<(ElemWiring, Vec<Port>)> {
    let dists = dist.into();
    let ty = ctx.component_type();
    let mut wiring = ElemWiring::with_list(ty, n);
    let params = params(&mut wiring);
    // A multivariate hypergeometric's "excludes" are its categories'
    // counts, one per value it draws, which its planner counts as
    // written: no list among them is spliced here.
    let excludes = if dists.dists[0] == Dist::MultivariateHypergeometric {
        excludes
    } else {
        list_excludes(ctx, &mut wiring, excludes)?
    };
    // Its draw reads a seed, the parameters, the excludes, the
    // combinations' entries and a count read from elsewhere, gathered as
    // a wide vector operator's are (#4638).
    let fixed = 1 + params.len() + usize::from(live.is_some());
    if fixed + excludes.len() + combos.len() > MAX_WIDE_VEC_IN {
        return Err(Error::Unsupported(format!(
            "<{}> excluding more than {} values and combinations' entries",
            ty.tag(),
            MAX_WIDE_VEC_IN - fixed
        )));
    }
    let param = |source: Source| match source {
        Source::Leaf(Leaf::Given(v, _)) => Source::constant(v),
        source => source,
    };
    let n_exclude = byte(excludes.len());
    let draw = (n > 0).then(|| wiring.draw(on));
    // Which of them a sampler draws again for when they change (#3011):
    // those not written as a constant.
    let read: Vec<bool> = params
        .iter()
        .chain(&excludes)
        .map(|s| !s.gives_document_constant())
        .collect();
    // A parameter or an exclude read from a text is the number it writes,
    // never the text's own cell (VALUES-1.4, #5342, #5426).
    let text_as_number = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, s: Source| match s {
        Source::Flow(Flow::Alias(Arg::Ref(p, _))) if ctx.ref_kind(p) == Some(ValueKind::Text) => {
            let text = wiring.hidden(s);
            Some(Source::computed(
                OpSpec::Sym(crate::program::SymKind::TextAsNumber {
                    nan: false,
                    latex: false,
                }),
                vec![text],
            ))
        }
        _ => None,
    };
    let excludes: Vec<Source> = excludes
        .into_iter()
        .map(|s| match text_as_number(ctx, &mut wiring, s.clone()) {
            Some(number) => number,
            None => ctx.as_number(&mut wiring, s),
        })
        .collect();
    let params: Vec<Source> = params
        .into_iter()
        .map(|s| text_as_number(ctx, &mut wiring, s.clone()).unwrap_or(s))
        .collect();
    let inputs: Vec<Port> = params
        .into_iter()
        .chain(excludes)
        .map(|s| wiring.hidden(param(s)))
        .collect();
    // A combination's entry, as an exclude, read from a text or a list's
    // entry is the number it is (#3892).
    let avoided: Vec<Port> = combos
        .into_iter()
        .map(|s| {
            let s = ctx.as_number(&mut wiring, s);
            wiring.hidden(param(s))
        })
        .collect();
    // A count read from elsewhere: the live length of a capped list of
    // `n` (ADR 0129), how many it draws, each past it missing and its row
    // hidden.
    // A count read from a math (a math input's) is the number it holds.
    // A boolean is no count (VALUES-1.4): the selection selects nothing,
    // an error at the reference (#5426).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &live
        && ctx.ref_kind(*p) == Some(ValueKind::Boolean)
    {
        let (mark, shown) = ctx.ref_mark(*p);
        let error = Error::BooleanAsCount { shown };
        return Err(match mark {
            Some(mark) => Error::AtNode {
                mark,
                error: Box::new(error),
            },
            None => error,
        });
    }
    let live = live.map(|source| {
        let source = match text_as_number(ctx, &mut wiring, source.clone()) {
            Some(number) => number,
            None => ctx.as_number(&mut wiring, source),
        };
        let count = wiring.hidden(source);
        // Rounded as a written one is (`draw_count`), as the current core
        // reads it as an `<integer>` (#5393).
        let whole = wiring.hidden(Source::computed(OpSpec::Round, vec![count]));
        if on.resample.is_none() {
            return whole;
        }
        // A sampler's none where it is no number.
        let some = wiring.hidden(Source::computed_k(OpSpec::Max, whole, 0.0));
        wiring.hidden(Source::computed_k(OpSpec::FiniteTo, some, 0.0))
    });
    if let Some(live) = live {
        wiring.set_live(live);
        // More values than it holds, and it is compiled to hold them, or
        // the change that asked for them (of a selection, by one more
        // iteration around it) is refused.
        let most = match on.resample {
            Some(_) => MAX_SAMPLES,
            None => DRAWS_AT_ONCE,
        };
        wiring.caps(live, n, most);
    }
    if let Some(draw) = draw {
        let mut inputs = inputs.clone();
        inputs.extend(avoided);
        // A sampler's draw drawn again as many times as it was resampled
        // (#3011).
        let mut draw = match on.resample {
            Some(count) => wiring.hidden(Source::computed(OpSpec::Reseed, vec![draw, count])),
            None => draw,
        };
        // A sampler draws again when what it reads changes (#3011).
        if on.resample.is_some() {
            for (&input, _) in inputs.iter().zip(&read).filter(|(_, r)| **r) {
                draw = wiring.hidden(Source::computed(OpSpec::Remix, vec![draw, input]));
            }
            // And when how many it draws changes: every draw is fresh, the
            // same again for the same count (ADR 0129, amended; #3011).
            if let Some(live) = live {
                draw = wiring.hidden(Source::computed(OpSpec::Remix, vec![draw, live]));
            }
        }
        // As many at a time as one operator draws, each further lot from a
        // seed of its own.
        let mut entries = Vec::with_capacity(n);
        for first in (0..n).step_by(DRAWS_AT_ONCE) {
            let here = DRAWS_AT_ONCE.min(n - first);
            let mut args = vec![match first {
                0 => draw,
                _ => {
                    let k = first as f64;
                    wiring.hidden(Source::computed_k(OpSpec::Remix, draw, k))
                }
            }];
            args.extend(&inputs);
            // How many of the lot are drawn.
            args.extend(live.map(|live| {
                if n <= DRAWS_AT_ONCE {
                    return live;
                }
                let left = Source::computed_k(OpSpec::Sub, live, first as f64);
                let left = wiring.hidden(left);
                let some = wiring.hidden(Source::computed_k(OpSpec::Max, left, 0.0));
                wiring.hidden(Source::computed_k(OpSpec::Min, some, here as f64))
            }));
            let op = |dist| VecOp::Draws {
                dist,
                n: byte(here),
                n_exclude,
                counted: live.is_some(),
            };
            if !dists.says.is_empty() {
                let drawn = dists.drawn(&mut wiring, op, args);
                entries.extend(drawn.into_iter().map(Wire::own));
                continue;
            }
            let op = op(dists.dists[0]);
            let head = wiring.entry(first);
            entries.extend(ElemWiring::vector_from(head, op, args, &[]));
        }
        wiring.set_entries(entries);
    }
    Ok((wiring, inputs))
}

/// Excludes with each reference to a list whole (`exclude="$l"`) read as
/// its entries (#3011): a list of a static length spliced into them, and
/// one math value holding a list (a list input's, whose length can
/// change) read as its first [`PlanCtx::live_cap`] items, the missing value
/// past its end, which excludes nothing. A longer one is read whole at load,
/// and refused as the document runs, never cut.
fn list_excludes(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    excludes: Vec<Source>,
) -> Result<Vec<Source>> {
    let cap = ctx.live_cap();
    let mut out = Vec::with_capacity(excludes.len());
    for s in excludes {
        let Source::Flow(Flow::Alias(Arg::Ref(p, crate::compile::ir::Sel::Whole))) = s else {
            out.push(s);
            continue;
        };
        // A list a module attribute gives, fixed at the load, each entry
        // a number (#4944).
        if let Some(texts) = ctx.known_list_texts(p) {
            for text in texts {
                let v = text.trim().parse::<f64>().map_err(|_| Error::BadValue {
                    attr: "exclude".into(),
                    text: text.trim().into(),
                })?;
                out.push(Source::given(v));
            }
            continue;
        }
        let entries = ctx.list_entries(vec![ListPiece::Reference(p)], f64::INFINITY)?;
        match entries.as_slice() {
            [ListEntry::Ref(q)] if ctx.ref_kind(*q) == Some(ValueKind::Math) => {
                // Its value as a math, a handle whatever the cell is
                // lowered to (a math input of one number's is that number).
                let id = ctx
                    .entry_math(&ListEntry::Ref(*q))
                    .expect("a reference is math");
                let held = wiring.hidden(Source::sym_expr(id, crate::program::Post::None));
                let count = wiring.hidden(Source::computed(
                    OpSpec::Sym(crate::program::SymKind::ListCount),
                    vec![held],
                ));
                wiring.caps(
                    count,
                    cap,
                    crate::components::operators::sort::MAX_READ_ITEMS,
                );
                for k in 1..=cap {
                    let at = wiring.hidden(Source::constant(k as f64));
                    let mut item = wiring.hidden(Source::computed(
                        OpSpec::Sym(crate::program::SymKind::ListItem),
                        vec![held, at],
                    ));
                    // The first reads the count too, missing where there is
                    // none: a count nothing reads is no cell, and one past
                    // what is read would go unseen.
                    if k == 1 {
                        let any = wiring.hidden(Source::computed(OpSpec::Le, vec![at, count]));
                        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, any, 1.0));
                        let missing = wiring.hidden(Source::constant(crate::program::MISSING));
                        item = wiring.hidden(Source::computed(
                            OpSpec::Vec(VecOp::Choose { n: 2 }),
                            vec![pick, missing, item],
                        ));
                    }
                    out.push(Source::value_of(item, item));
                }
            }
            entries if entries.iter().all(|e| matches!(e, ListEntry::Ref(_))) => {
                out.extend(entries.iter().map(|e| match e {
                    ListEntry::Ref(q) => Source::reference(*q),
                    _ => unreachable!("a reference"),
                }));
            }
            _ => out.push(s),
        }
    }
    Ok(out)
}

/// Numbers with each reference to a list of a fixed length whole
/// (`numInCategories="$g[1].list"`) spliced into its entries (#2987), as a
/// list's children are, and each to a collection or a list input, as many of
/// its items as an operator reads; any other kept.
pub(crate) fn spliced_numbers(
    ctx: &mut PlanCtx<'_, '_>,
    sources: Vec<Source>,
) -> Result<Vec<Source>> {
    let mut out = Vec::with_capacity(sources.len());
    for s in sources {
        let Source::Flow(Flow::Alias(Arg::Ref(p, crate::compile::ir::Sel::Whole))) = s else {
            out.push(s);
            continue;
        };
        // A list a module attribute gives, fixed at the load, each entry
        // a number (#4944).
        if let Some(texts) = ctx.known_list_texts(p) {
            for text in texts {
                let v = text.trim().parse::<f64>().map_err(|_| Error::BadValue {
                    attr: "exclude".into(),
                    text: text.trim().into(),
                })?;
                out.push(Source::given(v));
            }
            continue;
        }
        let entries = ctx.list_entries(vec![ListPiece::Reference(p)], f64::INFINITY)?;
        let (entries, ..) = crate::components::operators::sort::live_operands(ctx, entries);
        if entries.len() != 1 && entries.iter().all(|e| matches!(e, ListEntry::Ref(_))) {
            out.extend(entries.iter().map(|e| match e {
                ListEntry::Ref(q) => Source::reference(*q),
                _ => unreachable!("a reference"),
            }));
        } else {
            out.push(s);
        }
    }
    Ok(out)
}

/// Number `k` that attribute `at` is given, among [`spliced_numbers`]: a
/// list's entry is math, read as its number.
pub(crate) fn spliced_number(wiring: &mut ElemWiring, at: Attr, k: u32, s: Source) -> Wire {
    match s {
        Source::Flow(Flow::Alias(_)) => {
            let held = wiring.hidden(s);
            Source::value_of(held, held).into()
        }
        s => Wire::scalar(s, GivenId::Attr(at, k)),
    }
}

/// The mean, variance and standard deviation of the distribution a
/// sampler draws from (`VecOp::Moments`), over the ports [`plan_draws`]
/// gave: hidden ports, which the sampler's props alias.
fn moments(wiring: &mut ElemWiring, dist: Dist, inputs: Vec<Port>) -> [Port; 3] {
    let n_exclude = byte(inputs.len() - dist.n_params());
    let ports = wiring.hidden_vector(VecOp::Moments { dist, n_exclude }, inputs);
    [ports[0], ports[1], ports[2]]
}

/// With `fixed` written (`fixed="false"`, `fixed="$f"`), each number a
/// sampler draws takes a write, which its hold decides, as a
/// `<selectFromSequence>`'s does (INHERITANCE-2.3, #3892, #4848).
pub(crate) fn written_over_if_fixed(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) {
    if ctx.fixed_written() {
        wiring.written_over_entries(Leaf::Given(
            crate::compile::api::NO_VALUE,
            crate::dast::StrId::NONE,
        ));
    }
}

/// A random-number sampler's planner after its count `n`: its record's
/// parameters ([`RandomParams`]), every one deciding its draw with the
/// count attribute `$count`, planned by [`plan_random`], and its table's
/// props from what that reports. Each sampler's `Attrs`, `attr` and
/// `Planned` are its own, so this is a macro over their names.
macro_rules! plan_random_sampler {
    ($ctx:ident, $attrs:ident, $n:ident, $live:expr, $count:ident, $resample:expr $(, $extra:ident: $val:expr)*) => {{
        let written = [
            $attrs.means.clone(),
            $attrs.standardDeviations.clone(),
            $attrs.variances.clone(),
            $attrs.weights.clone(),
        ];
        let more = $crate::components::structure::distributions::MoreParams {
            log_mean: $attrs.logMean,
            log_standard_deviation: $attrs.logStandardDeviation,
            log_variance: $attrs.logVariance,
            means: $attrs.means,
            standard_deviations: $attrs.standardDeviations,
            variances: $attrs.variances,
            weights: $attrs.weights,
            num_total: $attrs.numTotal,
            num_successes: $attrs.numSuccesses,
            num_draws: $attrs.numDraws,
            num_trials: $attrs.numTrials,
            probability: $attrs.probability,
        };
        let params = RandomParams {
            kind: $attrs.r#type,
            from: $attrs.from,
            to: $attrs.to,
            step: $attrs.step,
            mean: $attrs.mean,
            standard_deviation: $attrs.standardDeviation,
            variance: $attrs.variance,
            exclude: $attrs.exclude,
            more,
            on: DrawOn {
                attrs: &[
                    attr::r#type,
                    attr::from,
                    attr::to,
                    attr::step,
                    attr::mean,
                    attr::standardDeviation,
                    attr::variance,
                    attr::exclude,
                    attr::$count,
                    attr::logMean,
                    attr::logStandardDeviation,
                    attr::logVariance,
                    attr::means,
                    attr::standardDeviations,
                    attr::variances,
                    attr::weights,
                    attr::numTotal,
                    attr::numSuccesses,
                    attr::numDraws,
                    attr::numTrials,
                    attr::probability,
                ],
                children: false,
                resample: $resample,
            },
            live: $live,
        };
        let (mut wiring, p) = plan_random($ctx, $n, params)?;
        $crate::components::structure::select_random_numbers::written_over_if_fixed($ctx, &mut wiring);
        let [means, standard_deviations, variances, weights] =
            $crate::components::structure::distributions::mixture_lists($ctx, &mut wiring, written);
        wiring.set_planned(Planned {
            means,
            standardDeviations: standard_deviations,
            variances,
            weights,
            mean: p.mean,
            variance: p.variance,
            standardDeviation: p.standard_deviation,
            logMean: p.log_mean,
            logStandardDeviation: p.log_standard_deviation,
            logVariance: p.log_variance,
            numTotal: p.num_total,
            numSuccesses: p.num_successes,
            numDraws: p.num_draws,
            numTrials: p.num_trials,
            probability: p.probability,
            $($extra: $val,)*
        });
        Ok(wiring)
    }};
}
pub(super) use plan_random_sampler;

/// Its list: `numToSelect` values from the distribution its `type`
/// names ([`plan_random`]).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    let n = std::mem::replace(&mut attrs.numToSelect, Ok(1.0));
    let (n, live) = picks(ctx, "numToSelect", n, false, DRAWS_AT_ONCE)?;
    plan_random_sampler!(ctx, attrs, n, live, numToSelect, None)
}

#[cfg(test)]
#[path = "select_random_numbers.spec.rs"]
mod spec;

/// How many numbers its record draws (`numToSelect`): a reference to it among
/// a list's children contributes as many (ADR 0041).
fn count(record: &Record) -> Option<usize> {
    draw_count("numToSelect", Attrs::of(record).numToSelect, DRAWS_AT_ONCE).ok()
}
