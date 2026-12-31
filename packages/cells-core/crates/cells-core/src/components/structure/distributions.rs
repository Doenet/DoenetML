//! The distributions a random-number sampler draws from beside the
//! uniform, the discrete uniform and the gaussian (ADR 0079): `logNormal`,
//! `normalMixture`, `hypergeometric`, `binomial` and `poisson`, with the
//! current core's parameters and defaults (`SampleRandomNumbers.js`).
//! Their values and moments are `VecOp::Draws` and `VecOp::Moments` of a
//! [`Dist`] ([`crate::program::dists`]); parameters written as literals
//! that describe no distribution are an error at the attribute at fault,
//! with the current core's code, and the values and moments blanks
//! (#3938).

use crate::compile::api::*;
use crate::error::{Error, Result};
use crate::limits::MAX_VEC_IN;
use crate::program::dists;
use crate::program::{Dist, OpSpec};

/// The attributes of the distributions this module plans, as a sampler's
/// record gives them.
#[derive(Default)]
pub(crate) struct MoreParams {
    pub(crate) log_mean: Option<Source>,
    pub(crate) log_standard_deviation: Option<Source>,
    pub(crate) log_variance: Option<Source>,
    pub(crate) means: Vec<Source>,
    pub(crate) standard_deviations: Vec<Source>,
    pub(crate) variances: Vec<Source>,
    pub(crate) weights: Vec<Source>,
    pub(crate) num_total: Option<Source>,
    pub(crate) num_successes: Option<Source>,
    pub(crate) num_draws: Option<Source>,
    pub(crate) num_trials: Option<Source>,
    pub(crate) probability: Option<Source>,
}

/// How a parameter of a distribution this module plans is reported as a
/// prop: the parameter's port among those [`super::select_random_numbers::plan_draws`] gives
/// (by its position), or a value of its own.
#[derive(Clone)]
pub(crate) enum Reported {
    /// The parameter at this position.
    Param(usize),
    /// A literal the planner computed (a variance given for a deviation).
    Value(f64),
    /// The square of the parameter at this position.
    Square(usize),
}

/// The parameters a sampler reports beside its moments, each by name.
pub(crate) type ReportedParams = Vec<(&'static str, Reported)>;

/// A distribution this module plans: its [`Dist`], its parameters in the
/// order the draw reads them, and what the sampler reports of them.
pub(crate) struct Planned {
    pub(crate) dist: Dist,
    pub(crate) params: Vec<Source>,
    pub(crate) reported: ReportedParams,
}

/// The literal values of `params`, when every one is a literal (a missing
/// one NaN, as [`Source::absent`] is).
fn literals(params: &[Source]) -> Option<Vec<f64>> {
    params.iter().map(Source::literal).collect()
}

/// Where `params` aren't all literals and a reader decides one, read from
/// what they enter ([`PlanCtx::input_read_by`]): the words the literals
/// would give where they describe no distribution, as an info at the tag,
/// at the load and kept (DIAGNOSTICS-2.9, #5180). `message` and `args`
/// are made only then.
pub(crate) fn info_if_reader_decides(
    ctx: &mut PlanCtx<'_, '_>,
    params: &[Source],
    code: &'static str,
    words: impl FnOnce(&PlanCtx<'_, '_>) -> (String, Vec<(&'static str, String)>),
) {
    if literals(params).is_some() || !params.iter().any(|s| ctx.input_read_by(s).is_some()) {
        return;
    }
    let (message, args) = words(ctx);
    ctx.info_at_attribute(None, code, &message, &args);
}

/// Parameter `attr` as a message shows it where a reader decides one: as
/// written (`$m`), else `otherwise` (its default).
pub(crate) fn as_written(ctx: &PlanCtx<'_, '_>, attr: &str, otherwise: &str) -> String {
    ctx.written_attr_text(attr)
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| otherwise.to_string())
}

/// A deviation given as a variance: its square root, of a literal. A
/// variance that is no literal is refused: the root would be an operator
/// over a draw's parameter, which a draw reads as written.
fn root(tag: &str, attr: &str, variance: &Source) -> Result<(Source, f64)> {
    match variance.literal() {
        Some(v) => Ok((Source::constant(v.sqrt()), v)),
        None => Err(Error::Unsupported(format!(
            "<{tag} {attr}> that is no number"
        ))),
    }
}

/// Plans the distribution `kind` names (lower case), when this module
/// knows it; None for another. An error at the attribute at fault when
/// its parameters, all literals, describe no distribution.
pub(crate) fn plan(
    ctx: &mut PlanCtx<'_, '_>,
    kind: &str,
    p: MoreParams,
    mean: Option<Source>,
) -> Result<Option<Planned>> {
    let tag = ctx.component_type().tag();
    Ok(Some(match kind {
        "lognormal" => {
            let mu = p.log_mean.unwrap_or_else(|| Source::constant(0.0));
            let spread = if p.log_variance.is_some() {
                "logVariance"
            } else {
                "logStandardDeviation"
            };
            let (sigma, log_variance) = match (p.log_variance, p.log_standard_deviation) {
                (Some(v), _) => {
                    let (sd, v) = root(tag, "logVariance", &v)?;
                    (sd, Reported::Value(v))
                }
                (None, Some(sd)) => (sd, Reported::Square(1)),
                (None, None) => (Source::constant(1.0), Reported::Value(1.0)),
            };
            let params = vec![mu, sigma];
            if let Some([mu, sigma]) = literals(&params).as_deref().map(|v| [v[0], v[1]])
                && !dists::valid_normal(mu, sigma)
            {
                let at = if mu.is_finite() { spread } else { "logMean" };
                ctx.unusable_parameters(
                    "doenet-w0165",
                    Some(at),
                    &format!(
                        "Invalid logMean ({mu}) or logStandardDeviation ({sigma}) for a lognormal random variable. These describe the normal distribution the values are the exponential of: the logMean must be a finite number, and the logStandardDeviation (or the logVariance it is derived from) must be finite and non-negative. No numbers can be sampled."
                    ),
                    &[
                        ("logMean", mu.to_string()),
                        ("logStandardDeviation", sigma.to_string()),
                    ],
                );
            }
            info_if_reader_decides(ctx, &params, "doenet-w0165", |ctx| {
                let mu = as_written(ctx, "logMean", "0");
                let sigma = as_written(ctx, spread, "1");
                (
                    format!(
                        "Invalid logMean ({mu}) or logStandardDeviation ({sigma}) for a lognormal random variable. These describe the normal distribution the values are the exponential of: the logMean must be a finite number, and the logStandardDeviation (or the logVariance it is derived from) must be finite and non-negative. No numbers can be sampled."
                    ),
                    vec![("logMean", mu), ("logStandardDeviation", sigma)],
                )
            });
            Planned {
                dist: Dist::LogNormal,
                params,
                reported: vec![
                    ("logMean", Reported::Param(0)),
                    ("logStandardDeviation", Reported::Param(1)),
                    ("logVariance", log_variance),
                ],
            }
        }
        "normalmixture" => mixture(ctx, p)?,
        "hypergeometric" => {
            let params: Vec<Source> = [p.num_total, p.num_successes, p.num_draws]
                .into_iter()
                .map(|s| s.unwrap_or_else(Source::absent))
                .collect();
            if let Some(v) = literals(&params) {
                let (total, successes, draws) = (v[0], v[1], v[2]);
                let shown = |x: f64| {
                    if x.is_nan() {
                        "not set".to_string()
                    } else {
                        x.to_string()
                    }
                };
                // As the current core sends a parameter not written.
                let sent = |x: f64| {
                    if x.is_nan() {
                        "not-set".to_string()
                    } else {
                        x.to_string()
                    }
                };
                if !dists::valid_hypergeometric(total, successes, draws) {
                    if draws.min(total - draws) > dists::MAX_WORK
                        && dists::valid_hypergeometric(total, successes, 0.0)
                    {
                        ctx.unusable_parameters(
                            "doenet-w0128",
                            Some("numDraws"),
                            &format!(
                                "Drawing {draws} items from a population of {total} would need more than {} random draws for each sample, which would stop the page from responding. Reduce numDraws, or bring it closer to numTotal.",
                                dists::MAX_WORK
                            ),
                            &[
                                ("numDraws", draws.to_string()),
                                ("numTotal", total.to_string()),
                                ("maxDraws", dists::MAX_WORK.to_string()),
                            ],
                        );
                    } else {
                        let at = if total.is_nan() || successes.is_nan() || draws.is_nan() {
                            None
                        } else if !(dists::safe_integer(total) && total >= 1.0) {
                            Some("numTotal")
                        } else if !(dists::safe_integer(successes)
                            && successes >= 0.0
                            && successes <= total)
                        {
                            Some("numSuccesses")
                        } else {
                            Some("numDraws")
                        };
                        ctx.unusable_parameters(
                            "doenet-w0127",
                            at,
                            &format!(
                                "Invalid numTotal ({}), numSuccesses ({}), or numDraws ({}) for a hypergeometric random variable. numTotal must be a positive whole number, and numSuccesses and numDraws must be non-negative whole numbers no larger than numTotal. All three must also stay below about nine quadrillion, past which whole numbers can no longer be counted exactly.",
                                shown(total),
                                shown(successes),
                                shown(draws)
                            ),
                            &[
                                ("numTotal", sent(total)),
                                ("numSuccesses", sent(successes)),
                                ("numDraws", sent(draws)),
                            ],
                        );
                    }
                }
            }
            info_if_reader_decides(ctx, &params, "doenet-w0127", |ctx| {
                let [total, successes, draws] =
                    ["numTotal", "numSuccesses", "numDraws"].map(|a| as_written(ctx, a, "not set"));
                (
                    format!(
                        "Invalid numTotal ({total}), numSuccesses ({successes}), or numDraws ({draws}) for a hypergeometric random variable. numTotal must be a positive whole number, and numSuccesses and numDraws must be non-negative whole numbers no larger than numTotal. All three must also stay below about nine quadrillion, past which whole numbers can no longer be counted exactly."
                    ),
                    vec![
                        ("numTotal", total),
                        ("numSuccesses", successes),
                        ("numDraws", draws),
                    ],
                )
            });
            Planned {
                dist: Dist::Hypergeometric,
                params,
                reported: vec![
                    ("numTotal", Reported::Param(0)),
                    ("numSuccesses", Reported::Param(1)),
                    ("numDraws", Reported::Param(2)),
                ],
            }
        }
        "binomial" => {
            let params = vec![
                p.num_trials.unwrap_or_else(|| Source::constant(1.0)),
                p.probability.unwrap_or_else(|| Source::constant(0.5)),
            ];
            if let Some(v) = literals(&params) {
                let (trials, probability) = (v[0], v[1]);
                if !dists::valid_binomial(trials, probability) {
                    if trials > dists::MAX_WORK && dists::valid_binomial(0.0, probability) {
                        if trials.fract() == 0.0 && trials <= 9_007_199_254_740_991.0 {
                            ctx.unusable_parameters(
                                "doenet-w0130",
                                Some("numTrials"),
                                &format!(
                                    "Running {trials} trials would need more than {} random draws for each sample, which would stop the page from responding. Reduce numTrials.",
                                    dists::MAX_WORK
                                ),
                                &[
                                    ("numTrials", trials.to_string()),
                                    ("maxDraws", dists::MAX_WORK.to_string()),
                                ],
                            );
                        } else {
                            binomial_invalid(ctx, trials, probability);
                        }
                    } else {
                        binomial_invalid(ctx, trials, probability);
                    }
                }
            }
            info_if_reader_decides(ctx, &params, "doenet-w0129", |ctx| {
                let trials = as_written(ctx, "numTrials", "1");
                let probability = as_written(ctx, "probability", "0.5");
                (
                    format!(
                        "Invalid numTrials ({trials}) or probability ({probability}) for a binomial random variable. numTrials must be a non-negative whole number below about nine quadrillion, past which whole numbers can no longer be counted exactly, and probability must be between 0 and 1."
                    ),
                    vec![("numTrials", trials), ("probability", probability)],
                )
            });
            Planned {
                dist: Dist::Binomial,
                params,
                reported: vec![
                    ("numTrials", Reported::Param(0)),
                    ("probability", Reported::Param(1)),
                ],
            }
        }
        "poisson" => {
            let params = vec![mean.unwrap_or_else(|| Source::constant(1.0))];
            if let Some(v) = literals(&params) {
                let mean = v[0];
                if !(mean.is_finite() && mean >= 0.0) {
                    ctx.unusable_parameters(
                        "doenet-w0131",
                        Some("mean"),
                        &format!(
                            "Invalid mean ({mean}) for a poisson random variable. The mean must be a finite, non-negative number."
                        ),
                        &[("mean", mean.to_string())],
                    );
                } else if mean > dists::MAX_WORK {
                    ctx.unusable_parameters(
                        "doenet-w0132",
                        Some("mean"),
                        &format!(
                            "A poisson mean of {mean} would need more than {} random draws for each sample, which would stop the page from responding. Reduce the mean.",
                            dists::MAX_WORK
                        ),
                        &[
                            ("mean", mean.to_string()),
                            ("maxDraws", dists::MAX_WORK.to_string()),
                        ],
                    );
                }
            }
            info_if_reader_decides(ctx, &params, "doenet-w0131", |ctx| {
                let mean = as_written(ctx, "mean", "1");
                (
                    format!(
                        "Invalid mean ({mean}) for a poisson random variable. The mean must be a finite, non-negative number."
                    ),
                    vec![("mean", mean)],
                )
            });
            Planned {
                dist: Dist::Poisson,
                params,
                reported: Vec::new(),
            }
        }
        _ => return Ok(None),
    }))
}

/// The error for a binomial's parameters, with the current core's code
/// (`doenet-w0129`).
fn binomial_invalid(ctx: &mut PlanCtx<'_, '_>, trials: f64, probability: f64) {
    let at = if dists::safe_integer(trials) && trials >= 0.0 {
        "probability"
    } else {
        "numTrials"
    };
    ctx.unusable_parameters(
        "doenet-w0129",
        Some(at),
        &format!(
            "Invalid numTrials ({trials}) or probability ({probability}) for a binomial random variable. numTrials must be a non-negative whole number below about nine quadrillion, past which whole numbers can no longer be counted exactly, and probability must be between 0 and 1."
        ),
        &[
            ("numTrials", trials.to_string()),
            ("probability", probability.to_string()),
        ],
    );
}

/// The most components a normal mixture's draw reads: three parameters
/// each, after the draw.
const MAX_COMPONENTS: usize = (MAX_VEC_IN - 1) / 3;

/// A normal mixture: one component per mean, its spread and weight each
/// given one per component or once for all (`standardDeviations` from
/// `variances` when those are given; a spread of 1 and equal weights by
/// default). Lists of other lengths, or no means, describe no
/// distribution: the error, and the values and moments blanks.
fn mixture(ctx: &mut PlanCtx<'_, '_>, p: MoreParams) -> Result<Planned> {
    let tag = ctx.component_type().tag();
    let k = p.means.len();
    if k > MAX_COMPONENTS {
        return Err(Error::Unsupported(format!(
            "<{tag} type=\"normalMixture\"> of more than {MAX_COMPONENTS} components"
        )));
    }
    let sds: Vec<Source> = if !p.variances.is_empty() {
        p.variances
            .iter()
            .map(|v| root(tag, "variances", v).map(|(sd, _)| sd))
            .collect::<Result<_>>()?
    } else if !p.standard_deviations.is_empty() {
        p.standard_deviations.clone()
    } else {
        vec![Source::constant(1.0)]
    };
    let weights = if p.weights.is_empty() {
        vec![Source::constant(1.0)]
    } else {
        p.weights.clone()
    };
    let each = |list: Vec<Source>| -> Option<Vec<Source>> {
        match list.len() {
            n if n == k => Some(list),
            1 => Some(vec![list[0].clone(); k]),
            _ => None,
        }
    };
    let shown = |list: &[Source]| -> String {
        if list.is_empty() {
            return "not set".into();
        }
        list.iter()
            .map(|s| s.literal().map_or("?".into(), |v| v.to_string()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let spread = if p.variances.is_empty() {
        "standardDeviations"
    } else {
        "variances"
    };
    // As the current core sends a list not written.
    let sent = |shown: String| {
        if shown == "not set" {
            "not-set".to_string()
        } else {
            shown
        }
    };
    let warn = |ctx: &mut PlanCtx<'_, '_>, at: Option<&str>| {
        let sds_written = if p.variances.is_empty() {
            shown(&sds)
        } else {
            shown(&p.variances)
        };
        ctx.unusable_parameters(
            "doenet-w0166",
            at,
            &format!(
                "Invalid means ({}), standardDeviations ({}), or weights ({}) for a normal mixture random variable. means must list at least one component and give a finite number for each. standardDeviations (or the variances they are derived from) and weights must each give either one finite, non-negative value per component or a single value standing for all of them, and the weights must add up to a total that is positive and finite. No numbers can be sampled.",
                shown(&p.means),
                sds_written,
                shown(&weights)
            ),
            &[
                ("means", sent(shown(&p.means))),
                ("standardDeviations", sent(sds_written.clone())),
                ("weights", sent(shown(&weights))),
            ],
        );
    };
    if k == 0 {
        warn(ctx, None);
        return Ok(no_mixture());
    }
    let (Some(sd_each), Some(weight_each)) = (each(sds.clone()), each(weights.clone())) else {
        let at = if each(sds.clone()).is_none() {
            spread
        } else {
            "weights"
        };
        warn(ctx, Some(at));
        return Ok(no_mixture());
    };
    let mut params = p.means.clone();
    params.extend(sd_each);
    params.extend(weight_each);
    if let Some(v) = literals(&params)
        && dists::normal_mixture_moments(&v, k).0.is_nan()
    {
        let (means, rest) = v.split_at(k);
        let sds = &rest[..k];
        let at = if means.iter().any(|m| !m.is_finite()) {
            "means"
        } else if sds.iter().any(|d| !(d.is_finite() && *d >= 0.0)) {
            spread
        } else {
            "weights"
        };
        warn(ctx, Some(at));
    }
    info_if_reader_decides(ctx, &params, "doenet-w0166", |ctx| {
        let means = as_written(ctx, "means", "not set");
        let sds = as_written(ctx, spread, "1");
        let weights = as_written(ctx, "weights", "1");
        (
            format!(
                "Invalid means ({means}), standardDeviations ({sds}), or weights ({weights}) for a normal mixture random variable. means must list at least one component and give a finite number for each. standardDeviations (or the variances they are derived from) and weights must each give either one finite, non-negative value per component or a single value standing for all of them, and the weights must add up to a total that is positive and finite. No numbers can be sampled."
            ),
            vec![
                ("means", means),
                ("standardDeviations", sds),
                ("weights", weights),
            ],
        )
    });
    Ok(Planned {
        dist: Dist::NormalMixture { k: k as u8 },
        params,
        reported: Vec::new(),
    })
}

/// A normal mixture's `means`, `standardDeviations`, `variances` and
/// `weights` as read back (#3915), from those written (in that order):
/// each list joined as text (`0, 10`), a deviation the root of a variance
/// written and a variance the square of a deviation, as the current
/// core's; where none is written, `1` for a deviation, a variance or a
/// weight (the current core's default list `[1]`) and blank for `means`.
/// Each made only where read (ADR 0127).
pub(crate) fn mixture_lists(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    written: [Vec<Source>; 4],
) -> [Wire; 4] {
    let [means, sds, variances, weights] = written;
    let mut list = |ctx: &mut PlanCtx<'_, '_>,
                    name: &str,
                    list: &[Source],
                    derive: Option<(&[Source], bool)>,
                    default: Option<f64>|
     -> Wire {
        if !ctx.reads_prop(name) {
            return Wire::absent();
        }
        let ports: Vec<Port> = match (list.is_empty(), derive) {
            (false, _) | (true, None) => list.iter().map(|s| wiring.hidden(s.clone())).collect(),
            (true, Some((from, root))) => from
                .iter()
                .map(|s| {
                    let x = wiring.hidden(s.clone());
                    let op = if root {
                        Source::computed(OpSpec::Sqrt, vec![x])
                    } else {
                        Source::computed(OpSpec::Mul, vec![x, x])
                    };
                    wiring.hidden(op)
                })
                .collect(),
        };
        let ports = match (ports.is_empty(), default) {
            (true, Some(x)) => vec![wiring.hidden_wire(Wire::constant(x))],
            (true, None) => {
                return Wire::from(Source::Leaf(Leaf::GivenText(Some(ctx.intern("")))));
            }
            (false, _) => ports,
        };
        crate::components::values::join(ports, false).into()
    };
    [
        list(ctx, "means", &means, None, None),
        list(
            ctx,
            "standardDeviations",
            &sds,
            Some((&variances, true)),
            Some(1.0),
        ),
        list(ctx, "variances", &variances, Some((&sds, false)), Some(1.0)),
        list(ctx, "weights", &weights, None, Some(1.0)),
    ]
}

/// A normal mixture that is no distribution: one component of no values.
fn no_mixture() -> Planned {
    Planned {
        dist: Dist::NormalMixture { k: 1 },
        params: vec![Source::absent(), Source::absent(), Source::absent()],
        reported: Vec::new(),
    }
}
