import { codedDiagnostic } from "./diagnostics";
import { levelFromSource } from "./decidedByDoenetML";
import { fingerprint } from "./fingerprint";

/**
 * The attributes that set the parameters of each distribution whose
 * parameters can be unusable (or slow to sample), and so what the
 * diagnostics about them come from. `type` picks the distribution, so it is
 * among them for every one.
 */
const PARAMETER_ATTRIBUTES_BY_TYPE = {
    gaussian: ["mean", "standardDeviation", "variance"],
    lognormal: ["logMean", "logStandardDeviation", "logVariance"],
    normalmixture: ["means", "standardDeviations", "variances", "weights"],
    hypergeometric: ["numTotal", "numSuccesses", "numDraws"],
    binomial: ["numTrials", "probability"],
    poisson: ["mean"],
};

/**
 * One `decidedByDoenetML` dependency for each distribution of
 * `<sampleRandomNumbers>` (and `<selectRandomNumbers>`): whether its
 * parameters, and the `type` that chose it, are written in the DoenetML
 * rather than coming from values that can change (DIAGNOSTICS-2.2).
 */
export function samplingParametersDecidedDependencies() {
    return Object.fromEntries(
        Object.entries(PARAMETER_ATTRIBUTES_BY_TYPE).map(
            ([type, attributeNames]) => [
                `${type}ParametersDecidedByDoenetML`,
                {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: ["type", ...attributeNames],
                },
            ],
        ),
    );
}

/**
 * `diagnostics` that sampling from the distribution `type` gave, each a
 * warning when the parameters that caused it are written in the DoenetML and
 * an info when they come from values that can change (DIAGNOSTICS-2.2), as the
 * dependencies of {@link samplingParametersDecidedDependencies} say.
 */
export function withSamplingLevels(diagnostics, type, dependencyValues) {
    const decided = dependencyValues[`${type}ParametersDecidedByDoenetML`];
    // each diagnostic is constructed where it is raised; this sets the level
    // of one already made
    const level = levelFromSource(decided);
    return diagnostics.map((diagnostic) => ({
        ...diagnostic,
        ["type"]: level,
    }));
}

// The samplers below are exact, but each takes time linear in its parameters and runs
// synchronously on the worker thread. A warning cannot call back a loop that is already
// running, so parameters whose inner loop would exceed this many draws are refused
// outright, exactly as impossible parameters are: mistyping an extra zero or two then
// yields NaN and an explanation instead of a frozen activity. The limit sits far above
// any classroom-scale population and holds one variate to roughly a tenth of a second.
//
// This bounds the work for a single variate, not for the component as a whole:
// `numSamples` multiplies it, and is left unbounded here just as it is for the
// distributions that predate these.
const MAX_WORK_PER_VARIATE = 1e7;

// The number of distinct values a double can hold in [0, 1), and so the finest
// resolution any sampler here can draw at.
const TWO_TO_THE_53 = 0x20000000000000;

// Well below the hard limit a document is merely sluggish rather than stuck, which is
// worth saying but not worth refusing.
const WORK_PER_VARIATE_WARNING_THRESHOLD = 1e6;

/** Total of a list of numbers, e.g. the population size a partition adds up to. */
function sumOf(nums) {
    return nums.reduce((a, c) => a + c, 0);
}

/**
 * Sample a single hypergeometric variate: the number of successes obtained when drawing
 * `numDraws` items without replacement from a population of `numTotal` items, of which
 * `numSuccesses` are successes.
 *
 * Draws the items one at a time, shrinking the urn as it goes. The two symmetries of
 * the distribution are applied first so that the loop is never longer than it has to
 * be: we can draw the items left behind instead of the items taken, and we can count
 * failures instead of successes. That makes it O(min(numDraws, numTotal - numDraws)).
 */
export function sampleHypergeometric({
    numTotal,
    numSuccesses,
    numDraws,
    rng,
}) {
    // draw the smaller of the taken and left-behind groups
    const complementDraws = numDraws > numTotal - numDraws;
    const draws = complementDraws ? numTotal - numDraws : numDraws;

    // track the smaller of the successes and failures
    const complementSuccesses = numSuccesses > numTotal - numSuccesses;
    const tracked = complementSuccesses
        ? numTotal - numSuccesses
        : numSuccesses;

    let trackedLeft = tracked;
    let totalLeft = numTotal;
    let count = 0;

    for (let i = 0; i < draws; i++) {
        if (uniformBelow(rng, totalLeft) < trackedLeft) {
            count++;
            trackedLeft--;
        }
        totalLeft--;
    }

    // undo the substitutions, innermost first
    if (complementDraws) {
        count = tracked - count;
    }
    if (complementSuccesses) {
        count = numDraws - count;
    }

    return count;
}

/**
 * Sample a single multivariate hypergeometric variate: the vector of per-category
 * counts obtained when drawing `numDraws` items without replacement from a population
 * partitioned into categories of sizes `numInCategories`.
 *
 * Draws each category's count in turn as a univariate hypergeometric against the part
 * of the population not yet accounted for, which is exact rather than an approximation.
 * The last category takes whatever draws remain, so the counts always sum to `numDraws`.
 */
export function sampleMultivariateHypergeometric({
    numInCategories,
    numDraws,
    rng,
}) {
    const counts = [];

    let remainingInPopulation = sumOf(numInCategories);
    let remainingDraws = numDraws;

    for (let i = 0; i < numInCategories.length - 1; i++) {
        const count = sampleHypergeometric({
            numTotal: remainingInPopulation,
            numSuccesses: numInCategories[i],
            numDraws: remainingDraws,
            rng,
        });

        counts.push(count);
        remainingInPopulation -= numInCategories[i];
        remainingDraws -= count;
    }

    // whatever is left must come from the final category
    counts.push(remainingDraws);

    return counts;
}

/**
 * Sample a single binomial variate: the number of successes in `numTrials` independent
 * trials that each succeed with probability `probability`. Runs the trials directly,
 * which is O(numTrials).
 */
export function sampleBinomial({ numTrials, probability, rng }) {
    let count = 0;
    for (let i = 0; i < numTrials; i++) {
        if (preciseUniform(rng) < probability) {
            count++;
        }
    }
    return count;
}

/**
 * One draw from the exponential distribution with rate 1.
 *
 * The generator's range is [0, 1), so it can return exactly zero, and `-log(0)` is
 * infinite — which would end a Poisson sample early and bias it low. Redrawing on a
 * zero is how `sampleStandardNormal` below handles the same hazard, and it leaves the
 * distribution exact: it rejects a single point, which the exponential distribution
 * gives no weight to.
 */
function sampleExponential(rng) {
    let uniform = 0;
    while (uniform === 0) {
        uniform = preciseUniform(rng);
    }
    return -Math.log(uniform);
}

/**
 * Sample a single Poisson variate with the given mean, by counting how many
 * exponential interarrival times fit within `mean`. This is Knuth's method written
 * with logarithms: accumulating `-log(rng())` until the total reaches `mean` is
 * equivalent to multiplying uniforms until the product drops below e^(-mean), but
 * the sum does not underflow the way the product does once `mean` exceeds about 745.
 * Takes O(mean) draws on average.
 */
export function samplePoisson({ mean, rng }) {
    let count = 0;
    let total = sampleExponential(rng);

    while (total < mean) {
        count++;
        total += sampleExponential(rng);
    }

    return count;
}

/**
 * One uniform draw from [0, 1) with the full 53 bits of a double, and the whole
 * number behind it.
 *
 * `seedrandom.alea`, which Core supplies, returns exact multiples of 2^-32 — only
 * about four billion distinct values. That is ample for the distributions that
 * predate these, but not for the samplers below, which compare against quantities
 * that can legitimately be far smaller: a 32-bit draw can only answer such a
 * comparison with its single zero value, so the event happens with probability
 * 2^-32 rather than the one asked for.
 *
 * Two draws are combined explicitly rather than calling the generator's own
 * `double()`, so that the result depends on nothing but the sequence `rng` yields:
 * a generator without that method produces the same numbers here, and a variant
 * stays reproducible. Both halves are exact, since 2^32 divides evenly by 2^26 and
 * 2^27, so no value is favored.
 *
 * 53 bits is where this ends, not merely where it currently stops: it is the whole
 * resolution of the number type. `uniformBelow` below sidesteps it for the
 * hypergeometric, which needs only whole numbers and so can be exact across every
 * population it accepts. `sampleBinomial` cannot, because a probability is a real
 * number: one smaller than 2^-53 is below the finest value a draw can take, so it
 * occurs at that floor rather than at its own rate. Distinguishing the two would
 * take on the order of 2^53 samples, and the smallest population the floor is
 * wrong for holds nine quadrillion items.
 *
 * Only the samplers added alongside this use it. The gaussian, uniform and
 * discrete-uniform paths keep their single 32-bit draw, because changing how many
 * values they consume would renumber every variant of every document already
 * written against them — and so, by sharing `sampleStandardNormal` with the
 * gaussian, does the log-normal.
 */
function preciseUniformInteger(rng) {
    const high = Math.floor(rng() * 0x4000000); // 26 bits
    const low = Math.floor(rng() * 0x8000000); // 27 bits
    return high * 0x8000000 + low;
}

function preciseUniform(rng) {
    return preciseUniformInteger(rng) / TWO_TO_THE_53;
}

/**
 * A whole number drawn uniformly from [0, `bound`), exactly, for any `bound` up to
 * 2^53.
 *
 * Comparing a [0, 1) draw against `successes / total` would not be exact: that
 * quotient rarely lands on the 2^53 grid, so the number of grid points below it is
 * rounded up, and one extra point out of 2^53 is a factor of two when the quotient
 * is itself near 2^-53. Drawing the integer instead removes the quotient.
 *
 * Values at or above the largest whole multiple of `bound` are rejected and redrawn
 * rather than folded back in, since folding is what would leave the low remainders
 * likelier than the high ones. How often that costs a redraw depends on the bound:
 * the discarded band is narrower than `bound` out of 2^53, so nothing of ordinary
 * size ever reaches it, but once `bound` passes 2^52 the largest whole multiple is
 * the bound itself and close to half of all draws are discarded. That is the worst
 * it gets — the accepted range is always more than half of 2^53, so this takes
 * fewer than two draws on average whatever the bound.
 */
function uniformBelow(rng, bound) {
    // the largest multiple of `bound` that fits, so every remainder is equally likely
    const limit = Math.floor(TWO_TO_THE_53 / bound) * bound;

    let drawn = preciseUniformInteger(rng);
    while (drawn >= limit) {
        drawn = preciseUniformInteger(rng);
    }

    return drawn % bound;
}

/**
 * One draw from the standard normal distribution, by the Box-Muller transform.
 *
 * Keeps the two 32-bit draws the gaussian has always consumed, rather than the
 * `preciseUniform` pair the newer samplers use: changing how much randomness this
 * takes would renumber every variant of every document already written against it.
 * A draw of exactly zero is rejected and redrawn, since `log(0)` is infinite and
 * `cos(0)` would fix the sign of every value that reached it.
 */
function sampleStandardNormal(rng) {
    let u = 0,
        v = 0;
    while (u === 0) {
        u = rng();
    }
    while (v === 0) {
        v = rng();
    }
    return Math.sqrt(-2.0 * Math.log(u)) * Math.cos(2.0 * Math.PI * v);
}

/**
 * Whether `mean` and `standardDeviation` describe a gaussian distribution that can
 * be sampled from. An infinite spread passes a bare `>= 0` test but produces
 * infinite or NaN values, so finiteness is checked on both.
 *
 * Shared with the component, so that the reported moments are NaN for exactly the
 * parameters whose samples are NaN — the same guarantee the discrete distributions
 * give.
 */
export function validGaussianParameters({ mean, standardDeviation }) {
    return (
        Number.isFinite(mean) &&
        Number.isFinite(standardDeviation) &&
        standardDeviation >= 0
    );
}

/**
 * Whether `logMean` and `logStandardDeviation` describe a log-normal distribution
 * that can be sampled from. They are the center and spread of the underlying normal
 * distribution, so the same conditions apply as to the gaussian's own pair.
 *
 * Shared with the component, as above.
 */
export function validLogNormalParameters({ logMean, logStandardDeviation }) {
    return validGaussianParameters({
        mean: logMean,
        standardDeviation: logStandardDeviation,
    });
}

/**
 * One per-component value for each of `numComponents` components, or `null` for a
 * list that is neither that long nor a single value to repeat.
 */
function perComponent(list, numComponents) {
    if (!Array.isArray(list)) {
        return null;
    }
    if (list.length === numComponents) {
        return list;
    }
    if (list.length === 1) {
        return Array(numComponents).fill(list[0]);
    }
    return null;
}

/**
 * The per-component parameters of a normal mixture --- a distribution whose values
 * come from one of several normal distributions, each chosen with a fixed
 * probability --- expanded to one value per component, with the weights turned into
 * the proportions they stand for. `null` for parameters that describe no
 * distribution.
 *
 * `means` is what says how many components there are: a mixture is a list of normal
 * distributions and nothing else here supplies that count. The spreads and the
 * weights are then given either one per component or as a single value standing for
 * every one of them, which is what makes `standardDeviations="2"` beside three means
 * mean what it looks like, and what lets the defaults --- a spread of 1, and equal
 * weights --- be the one-element lists they are rather than something the caller has
 * to size against `means` before it can pass them.
 *
 * The `normalmixture` branch of `sampleFromRandomNumbers` and `normalMixtureMoments`,
 * which the component reports, both go through here, so that the reported moments are
 * NaN for exactly the parameters whose samples are NaN --- the same guarantee the
 * other distributions give.
 */
function normalMixtureComponents({ means, standardDeviations, weights }) {
    if (
        !Array.isArray(means) ||
        means.length === 0 ||
        !means.every((mean) => Number.isFinite(mean))
    ) {
        return null;
    }

    const spreads = perComponent(standardDeviations, means.length);
    if (
        spreads === null ||
        !spreads.every((spread) => Number.isFinite(spread) && spread >= 0)
    ) {
        return null;
    }

    const mixingWeights = perComponent(weights, means.length);
    if (
        mixingWeights === null ||
        !mixingWeights.every((weight) => Number.isFinite(weight) && weight >= 0)
    ) {
        return null;
    }

    // Weights are relative, so what matters is each one's share of the total --- and
    // a total that overflows leaves every share 0, a mean of 0, and no component ever
    // chosen, for a mixture whose parts may each be perfectly ordinary. Refusing it
    // costs the author nothing, since the same distribution written with weights
    // small enough to add up is accepted.
    const total = sumOf(mixingWeights);
    if (!Number.isFinite(total) || total <= 0) {
        return null;
    }

    return {
        means,
        standardDeviations: spreads,
        // the share of the values that comes from each component, which is what the
        // weights say and the form both the sampler and the moments want
        proportions: mixingWeights.map((weight) => weight / total),
    };
}

/**
 * The mean and variance of the values a normal mixture produces, or NaN for both
 * when its parameters describe no distribution.
 *
 * Exported for the component, which reports these: they are moments of the mixture
 * as a whole, and no component's own mean or spread is one of them.
 */
export function normalMixtureMoments(parameters) {
    const components = normalMixtureComponents(parameters);
    if (components === null) {
        return { mean: NaN, variance: NaN };
    }

    const { means, standardDeviations, proportions } = components;

    // A convex combination of the component means, so it lies between the smallest
    // and the largest of them and cannot overflow whatever they are --- which is why
    // each mean is scaled by its proportion before being added rather than after.
    let mean = 0;
    for (let i = 0; i < means.length; i++) {
        mean += proportions[i] * means[i];
    }

    // The law of total variance: the spread within the components, plus the spread
    // of the components' own centers about the mixture's.
    //
    // Written as E[X^2] - E[X]^2 instead, two narrow components far from the origin
    // lose the entire answer to cancellation --- at means of 1e8 and 1e8 + 1 the two
    // terms agree to the sixteenth digit and their difference is noise --- and this
    // form never forms the square of a mean at all. It is also what makes the
    // degenerate cases exact: components that share a center, with no spread, give 0
    // rather than a small difference of large numbers.
    //
    // Each squared factor is multiplied by its proportion before the second factor
    // rather than after, so that a wide component carrying a tiny share reports the
    // small number it contributes instead of the Infinity its square alone is.
    let variance = 0;
    for (let i = 0; i < means.length; i++) {
        const spread = standardDeviations[i];
        const offset = means[i] - mean;
        variance +=
            proportions[i] * spread * spread + proportions[i] * offset * offset;
    }

    return { mean, variance };
}

/**
 * One draw from a normal mixture: choose a component in proportion to its weight,
 * then draw from that component's normal distribution.
 *
 * The choice takes a `preciseUniform` draw rather than the single 32-bit one the
 * gaussian keeps, since a proportion can legitimately be smaller than 2^-32. A
 * coarser draw can only take values 2^-32 apart, so such a component would be given
 * that whole floor where one of those values happens to fall inside its slice of the
 * cumulative range below, and nothing at all where none does. Nothing was written
 * against this distribution before it existed, so unlike the gaussian there is no
 * variant numbering that changing the draw would renumber.
 */
function sampleNormalMixture({ means, standardDeviations, proportions, rng }) {
    const chosen = preciseUniform(rng);

    // The last component takes whatever is left over, so proportions that add up a
    // hair below 1 cannot leave a draw unassigned. A component of proportion 0 is
    // never reached, since the running total already equals whatever could select it.
    let index = 0;
    let cumulative = proportions[0];
    while (index < proportions.length - 1 && chosen >= cumulative) {
        index++;
        cumulative += proportions[index];
    }

    return means[index] + standardDeviations[index] * sampleStandardNormal(rng);
}

/** How many draws `sampleHypergeometric` makes for one variate. */
function hypergeometricWork({ numTotal, numDraws }) {
    // it draws whichever of the taken and left-behind groups is smaller
    return Math.min(numDraws, numTotal - numDraws);
}

/**
 * How a parameter is written into a diagnostic: the number the author gave, or the
 * sentinel `"not-set"` for one they left off.
 *
 * The hypergeometric parameters, and the multivariate `numDraws`, have no default,
 * so an omitted one reaches a message as `null` — a word out of the implementation
 * rather than anything the author typed, and omitting one is the first way most
 * authors reach those messages. The catalog selects on the
 * sentinel and says "not set" in the reader's language instead.
 */
function reportedValue(value) {
    return value == null ? "not-set" : value;
}

/**
 * How a per-component list is written into a diagnostic: the values the author gave,
 * or the same `not-set` sentinel a missing scalar uses. An omitted `numberList`
 * attribute arrives as an empty list rather than as null, so emptiness is what
 * "the author left it off" looks like here.
 */
function reportedList(list) {
    return Array.isArray(list) && list.length > 0 ? list.join(", ") : "not-set";
}

/**
 * The result for parameters nothing can be sampled from: a full-length run of NaN,
 * so that a caller never has to special-case the failure, alongside the reason.
 */
function unsampleable(numSamples, problem) {
    return {
        sampledValues: Array(numSamples).fill(NaN),
        diagnostics: [problem],
    };
}

/**
 * Why `numTotal`, `numSuccesses`, and `numDraws` cannot be sampled from, or `null` if
 * they can. A usable set describes a population of at least one item, split into a
 * non-negative number of successes and failures, from which a non-negative number of
 * items is drawn few enough times to finish promptly.
 */
function hypergeometricProblem({ numTotal, numSuccesses, numDraws }) {
    if (
        // Safe integers, not merely whole ones: `Number.isInteger(1e308)` is true,
        // but nothing about a count that large works. Adjacent whole numbers stop
        // being distinguishable, so the sampler's `totalLeft--` changes nothing, and
        // far enough out `numDraws * numSuccesses` overflows and the reported mean
        // becomes Infinity.
        //
        // Capping at 2^53 is what makes the counts themselves exact, which is what
        // the sampler needs. It does not make their products exact — multiplying two
        // values near the cap already rounds — but it does keep them finite, which
        // is all the moment formulas need. Nine quadrillion is no real limit on a
        // population.
        !Number.isSafeInteger(numTotal) ||
        !Number.isSafeInteger(numSuccesses) ||
        !Number.isSafeInteger(numDraws) ||
        numTotal < 1 ||
        numSuccesses < 0 ||
        numDraws < 0 ||
        numSuccesses > numTotal ||
        numDraws > numTotal
    ) {
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0127",
            args: {
                numTotal: reportedValue(numTotal),
                numSuccesses: reportedValue(numSuccesses),
                numDraws: reportedValue(numDraws),
            },
        });
    }

    if (hypergeometricWork({ numTotal, numDraws }) > MAX_WORK_PER_VARIATE) {
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0128",
            args: { numTotal, numDraws, maxDraws: MAX_WORK_PER_VARIATE },
        });
    }

    return null;
}

/**
 * Whether `numTotal`, `numSuccesses`, and `numDraws` describe a hypergeometric
 * distribution this can actually sample from.
 *
 * Shared with the components so that the reported mean and variance are NaN for
 * exactly the parameters whose samples are NaN.
 */
export function validHypergeometricParameters(parameters) {
    return hypergeometricProblem(parameters) === null;
}

/**
 * Why `numTrials` and `probability` cannot be sampled from, or `null` if they can. A
 * usable set is a non-negative whole number of trials, each succeeding with a
 * probability in [0, 1], few enough to finish promptly.
 */
function binomialProblem({ numTrials, probability }) {
    if (
        // safe integers, for the reason given on the hypergeometric above
        !Number.isSafeInteger(numTrials) ||
        numTrials < 0 ||
        !(probability >= 0) ||
        !(probability <= 1)
    ) {
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0129",
            args: { numTrials, probability },
        });
    }

    if (numTrials > MAX_WORK_PER_VARIATE) {
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0130",
            args: { numTrials, maxDraws: MAX_WORK_PER_VARIATE },
        });
    }

    return null;
}

/**
 * Whether `numTrials` and `probability` describe a binomial distribution this can
 * actually sample from. Shared with the components, as above.
 */
export function validBinomialParameters(parameters) {
    return binomialProblem(parameters) === null;
}

/**
 * Why `mean` cannot be sampled from as a Poisson rate, or `null` if it can. A usable
 * rate is finite, non-negative, and small enough to finish promptly — `samplePoisson`
 * makes about `mean` draws, and an infinite mean would never terminate at all.
 */
function poissonMeanProblem(mean) {
    if (!Number.isFinite(mean) || mean < 0) {
        // the rate as the author wrote it, which is what reaches here — the reported
        // `mean` is already NaN for anything unusable and could not be echoed back
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0131",
            args: { mean },
        });
    }

    if (mean > MAX_WORK_PER_VARIATE) {
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0132",
            args: { mean, maxDraws: MAX_WORK_PER_VARIATE },
        });
    }

    return null;
}

/**
 * Whether `mean` describes a Poisson distribution this can actually sample from.
 * Shared with the components, as above.
 */
export function validPoissonMean(mean) {
    return poissonMeanProblem(mean) === null;
}

/**
 * An upper bound on the draws one multivariate variate costs. Every category but the
 * last is a univariate hypergeometric draw against the part of the population not yet
 * accounted for; neither the draws remaining nor the items left behind ever grows as
 * that part shrinks, so no such draw costs more than one against the whole population.
 */
function multivariateHypergeometricWork({ numInCategories, numDraws }) {
    const numTotal = sumOf(numInCategories);
    return (
        (numInCategories.length - 1) * Math.min(numDraws, numTotal - numDraws)
    );
}

/**
 * Why `numInCategories` and `numDraws` cannot be sampled from, or `null` if they can.
 * A usable set is a population split into at least one category of a non-negative
 * whole number of items, counting exactly both category by category and in total,
 * from which a non-negative whole number of items no larger than the whole population
 * is drawn few enough times to finish promptly.
 *
 * Insisting on at least one category also keeps `sampleMultivariateHypergeometric`
 * from being handed an empty partition, which has no final category to absorb the
 * remaining draws.
 */
function multivariateHypergeometricProblem({ numInCategories, numDraws }) {
    const numTotal = sumOf(numInCategories);

    if (
        numInCategories.length === 0 ||
        // safe integers, for the reason given on the univariate hypergeometric
        // above: `numDraws * numInCategories[i]` backs the reported means, and a
        // merely-whole population large enough overflows it to Infinity
        !numInCategories.every(
            (num) => Number.isSafeInteger(num) && num >= 0,
        ) ||
        // and the total as well as each category, since that total — not any
        // one category — is the largest population a draw is ever made against:
        // the first category's is made against it, and each later one against a
        // part of it. Past 2^53 it has no whole multiple of itself left below
        // 2^53, so `uniformBelow` rejects every draw it makes and never returns
        !Number.isSafeInteger(numTotal) ||
        !Number.isSafeInteger(numDraws) ||
        numDraws < 0 ||
        numDraws > numTotal
    ) {
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0135",
            args: {
                numInCategories: reportedList(numInCategories),
                numDraws: reportedValue(numDraws),
            },
        });
    }

    if (
        multivariateHypergeometricWork({ numInCategories, numDraws }) >
        MAX_WORK_PER_VARIATE
    ) {
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0136",
            args: {
                numDraws,
                numTotal,
                numCategories: numInCategories.length,
                maxDraws: MAX_WORK_PER_VARIATE,
            },
        });
    }

    return null;
}

/**
 * Whether `numInCategories` and `numDraws` describe a multivariate hypergeometric
 * distribution this can actually sample from. Shared with the component, as above.
 */
export function validMultivariateHypergeometricParameters(parameters) {
    return multivariateHypergeometricProblem(parameters) === null;
}

/**
 * A notice that a document will be sluggish, or nothing when it will not. Below the
 * hard limit the samples are still drawn; this only tells the author why the page
 * feels slow, which they cannot learn from anywhere else.
 */
function slowSamplingDiagnostics(distribution, workPerVariate) {
    // Inclusive at the threshold: both reference pages describe the notice as
    // starting *from* a million draws per value.
    if (workPerVariate < WORK_PER_VARIATE_WARNING_THRESHOLD) {
        return [];
    }

    return [
        codedDiagnostic({
            type: "warning",
            code: "doenet-w0133",
            args: { distribution, draws: Math.round(workPerVariate) },
        }),
    ];
}

/**
 * Whether `diagnostic`, one {@link sampleFromRandomNumbers} gave, only says
 * that drawing will be slow (`doenet-w0133`), rather than why it can't draw
 * at all (its values are then NaN).
 */
export function isSlowSamplingNotice(diagnostic) {
    return diagnostic.code === "doenet-w0133";
}

/**
 * Draw `numSamples` independent values from the distribution named by `type`.
 *
 * Returns the samples alongside any diagnostics they raised, rather than logging
 * them: a browser console is not somewhere an author looks, so a caller in a state
 * variable definition passes these on as `sendDiagnostics` and they reach whoever
 * is reading the document. Unusable parameters give a full-length run of NaN, so a
 * caller never has to special-case the failure.
 */
export function sampleFromRandomNumbers({
    type,
    numSamples,
    standardDeviation,
    mean,
    logStandardDeviation,
    logMean,
    means,
    standardDeviations,
    weights,
    to,
    from,
    step,
    exclude,
    numDiscreteValues,
    numTotal,
    numSuccesses,
    numDraws,
    numTrials,
    probability,
    poissonMean,
    rng,
}) {
    // `numSamples` is declared as a number, not an integer, so it can arrive
    // fractional or NaN. The long-standing loops here take the ceiling of a
    // fractional count, and `Array(1.5)` throws outright rather than rounding, so
    // settle on one whole count up front and use it in every branch. Anything below
    // one draws nothing, which is what the callers' `numSamples < 1` short-circuit
    // already does for the values that reach them; a count that is not a finite
    // number draws nothing too, rather than throwing or looping forever.
    const numToSample =
        Number.isFinite(numSamples) && numSamples >= 1
            ? Math.ceil(numSamples)
            : 0;

    if (type === "gaussian") {
        if (!validGaussianParameters({ mean, standardDeviation })) {
            return unsampleable(
                numToSample,
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0126",
                    args: { mean, standardDeviation },
                }),
            );
        }

        let sampledValues = [];

        for (let i = 0; i < numToSample; i++) {
            // transform a standard normal variate to the correct parameters
            sampledValues.push(
                mean + standardDeviation * sampleStandardNormal(rng),
            );
        }

        return { sampledValues, diagnostics: [] };
    } else if (type === "lognormal") {
        if (!validLogNormalParameters({ logMean, logStandardDeviation })) {
            return unsampleable(
                numToSample,
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0165",
                    args: { logMean, logStandardDeviation },
                }),
            );
        }

        let sampledValues = [];

        for (let i = 0; i < numToSample; i++) {
            // a log-normal variate is the exponential of a normal one, so the
            // parameters describe the normal distribution behind it rather than
            // the values themselves
            sampledValues.push(
                Math.exp(
                    logMean + logStandardDeviation * sampleStandardNormal(rng),
                ),
            );
        }

        return { sampledValues, diagnostics: [] };
    } else if (type === "normalmixture") {
        const components = normalMixtureComponents({
            means,
            standardDeviations,
            weights,
        });

        if (components === null) {
            return unsampleable(
                numToSample,
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0166",
                    args: {
                        means: reportedList(means),
                        standardDeviations: reportedList(standardDeviations),
                        weights: reportedList(weights),
                    },
                }),
            );
        }

        // the components are worked out once rather than per draw: expanding the
        // lists and turning the weights into proportions does not depend on the
        // randomness, and `numSamples` can be large
        return {
            sampledValues: Array.from({ length: numToSample }, () =>
                sampleNormalMixture({ ...components, rng }),
            ),
            diagnostics: [],
        };
    } else if (type === "uniform") {
        let sampledValues = [];

        let diff = to - from;

        for (let i = 0; i < numToSample; i++) {
            sampledValues.push(from + rng() * diff);
        }

        return { sampledValues, diagnostics: [] };
    } else if (type === "hypergeometric") {
        const problem = hypergeometricProblem({
            numTotal,
            numSuccesses,
            numDraws,
        });
        if (problem) {
            return unsampleable(numToSample, problem);
        }

        return {
            sampledValues: Array.from({ length: numToSample }, () =>
                sampleHypergeometric({ numTotal, numSuccesses, numDraws, rng }),
            ),
            diagnostics: slowSamplingDiagnostics(
                "hypergeometric",
                hypergeometricWork({ numTotal, numDraws }),
            ),
        };
    } else if (type === "binomial") {
        const problem = binomialProblem({ numTrials, probability });
        if (problem) {
            return unsampleable(numToSample, problem);
        }

        return {
            sampledValues: Array.from({ length: numToSample }, () =>
                sampleBinomial({ numTrials, probability, rng }),
            ),
            diagnostics: slowSamplingDiagnostics("binomial", numTrials),
        };
    } else if (type === "poisson") {
        // the rate as the author gave it, not the reported `mean`, which is already
        // NaN for anything unusable and so cannot say what was wrong with it
        const problem = poissonMeanProblem(poissonMean);
        if (problem) {
            return unsampleable(numToSample, problem);
        }

        return {
            sampledValues: Array.from({ length: numToSample }, () =>
                samplePoisson({ mean: poissonMean, rng }),
            ),
            diagnostics: slowSamplingDiagnostics("poisson", poissonMean),
        };
    } else {
        // discreteuniform
        let sampledValues = [];

        if (numDiscreteValues > 0) {
            let indexMap = [...Array(numDiscreteValues).keys()];

            if (exclude.length > 0) {
                indexMap = [];
                let numOrigValues = Math.round((to - from) / step + 1);
                for (let i = 0; i < numOrigValues; i++) {
                    let val = from + i * step;
                    if (!exclude.includes(val)) {
                        indexMap.push(i);
                    }
                }
            }

            for (let i = 0; i < numToSample; i++) {
                // random integer from 0 to numDiscreteValues-1
                let ind = Math.floor(rng() * numDiscreteValues);

                // adjust for excludes
                ind = indexMap[ind];

                sampledValues.push(from + step * ind);
            }
        }

        return { sampledValues, diagnostics: [] };
    }
}

/**
 * The multivariate distributions that can be sampled from, each mapped to the function
 * that draws one vector-valued variate from it.
 *
 * A name in this map but not in the `type` attribute's `validValues`, or the reverse,
 * refuses to sample rather than quietly drawing from whichever distribution happened to
 * be first. That refusal is all this map buys, and registering a second distribution
 * takes considerably more than adding it to the two lists: everything below is still
 * written for the hypergeometric alone. The parameters describe an urn rather than any
 * multivariate distribution — a joint gaussian would be given means and covariances,
 * not `numInCategories` and `numDraws` — and the validity check, the cost estimate, and
 * the two diagnostics reporting on them are all specific to that urn, down to the
 * message text, which names the multivariate hypergeometric outright. A second
 * distribution needs its own parameters, validation, cost estimate, and messages; what
 * it inherits from here is only that forgetting them cannot pass for a working draw.
 */
const MULTIVARIATE_SAMPLERS = {
    hypergeometric: sampleMultivariateHypergeometric,
};

/**
 * What these parameters have to say for themselves, drawing nothing: whether they can
 * be sampled from at all, and either the reason they cannot or a notice that sampling
 * them will be slow.
 *
 * Both the draw and the diagnostics-only entry point below read this one answer, so
 * the decision to sample and the explanation given to the author cannot drift apart.
 */
function inspectMultivariateParameters({ type, numInCategories, numDraws }) {
    // A name no sampler answers to is treated exactly as no name at all, which is
    // what the `type` attribute already does with one: it rejects the value and falls
    // back to its `null` default. Matching that here keeps a direct caller of this
    // helper from getting a draw that a document with the same `type` would refuse.
    if (type == null || !Object.hasOwn(MULTIVARIATE_SAMPLERS, type)) {
        return {
            sampleable: false,
            diagnostics: [
                codedDiagnostic({ type: "warning", code: "doenet-w0137" }),
            ],
        };
    }

    // Hypergeometric-specific, as is the cost estimate below — see the note on
    // MULTIVARIATE_SAMPLERS for what a second distribution would have to bring.
    const problem = multivariateHypergeometricProblem({
        numInCategories,
        numDraws,
    });
    if (problem) {
        return { sampleable: false, diagnostics: [problem] };
    }

    return {
        sampleable: true,
        diagnostics: slowSamplingDiagnostics(
            `multivariate ${type}`,
            multivariateHypergeometricWork({ numInCategories, numDraws }),
        ),
    };
}

/**
 * The diagnostics these parameters raise, drawing nothing: the reason they cannot be
 * sampled from, or a notice that sampling them will be slow, or neither.
 *
 * Separate from the draw so that a component reusing values it already has — from
 * saved state, or from a resample — can still tell the author why they are NaN,
 * without consuming any randomness and so without disturbing a variant.
 */
export function multivariateSamplingDiagnostics(parameters) {
    return inspectMultivariateParameters(parameters).diagnostics;
}

/**
 * Draw one vector-valued sample from the multivariate distribution named by `type`,
 * returning one number per category alongside any diagnostics it raised — or one NaN
 * per category when the parameters describe no distribution this can sample from.
 *
 * As with `sampleFromRandomNumbers`, the diagnostics come back rather than being
 * logged, so the state variable that calls this can pass them on to the reader.
 */
export function sampleFromMultivariateDistribution({
    type,
    numInCategories,
    numDraws,
    rng,
}) {
    const { sampleable, diagnostics } = inspectMultivariateParameters({
        type,
        numInCategories,
        numDraws,
    });

    // anything that stopped it being sampled leaves one NaN per category, so a
    // caller never has to special-case the failure
    if (!sampleable) {
        return {
            sampledValues: Array(numInCategories.length).fill(NaN),
            diagnostics,
        };
    }

    return {
        sampledValues: MULTIVARIATE_SAMPLERS[type]({
            numInCategories,
            numDraws,
            rng,
        }),
        diagnostics,
    };
}

export function sampleFromNumberList({
    possibleValues,
    numUniqueRequired = 1,
    numSamples = 1,
    rng,
}) {
    let numPossibleValues = possibleValues.length;

    if (numUniqueRequired === 1) {
        let sampledValues = [];
        for (let ind = 0; ind < numSamples; ind++) {
            // random number in [0, 1)
            let rand = rng();
            // random integer from 0 to numPossibleValues-1
            let ind = Math.floor(rand * numPossibleValues);

            sampledValues.push(possibleValues[ind]);
        }

        return sampledValues;
    }

    // need to select more than one value without replacement
    // shuffle array and choose first elements
    // https://stackoverflow.com/a/12646864
    let shuffledValues = [...possibleValues];
    for (let i = shuffledValues.length - 1; i > 0; i--) {
        const rand = rng();
        const j = Math.floor(rand * (i + 1));
        [shuffledValues[i], shuffledValues[j]] = [
            shuffledValues[j],
            shuffledValues[i],
        ];
    }

    let sampledValues = shuffledValues.slice(0, numSamples);

    return sampledValues;
}

/**
 * Whether a sampler (`<sampleRandomNumbers>`, `<samplePrimeNumbers>`,
 * `<sampleMultivariateRandomNumber>`) evaluating its draws for the first time
 * already has them: carried by a `copyWithState` from its source, which
 * shows the same draws (COPIES-1.3). It keeps them rather than drawing again.
 * Draws restored from saved state are kept the same way
 * (`justUpdatedForNewComponent`), so they are made once and never again
 * (CHOICES-1.1); a `copy` carries none and draws its own (COPIES-1.1).
 *
 * Carried draws are kept only if they were made from the parameters the
 * sampler has now (`drawnFrom`, which the source records with its draws and
 * a `copyWithState` carries with them). The source can have made them
 * before what it draws from was all there, as when a parameter comes from a
 * composite written after both, and then they were drawn from something
 * else (too few, NaN, or ignoring an `exclude` or `type` not yet there): the
 * copy draws its own, as the source does again once that composite is
 * there.
 */
export function drawsCarried({ essentialValues, previousValues, drawnFrom }) {
    return (
        previousValues?.sampledValues === undefined &&
        Array.isArray(essentialValues?.sampledValues) &&
        essentialValues?.drawnFrom === drawnFrom
    );
}

/**
 * What a sampler's draws are made from, as `drawsCarried` compares it: a
 * fingerprint of its `sampledValues` dependencies, without the random
 * number generator, whether each parameter is written in the DoenetML, and
 * what core adds for itself (`__determine_dependencies`, which names the
 * component), none of which decide which values can be drawn or how many.
 */
export function drawnFromParameters(dependencyValues) {
    const parameters = {};
    for (const [name, value] of Object.entries(dependencyValues)) {
        if (
            name === "rng" ||
            name.startsWith("__") ||
            name.toLowerCase().endsWith("parametersdecidedbydoenetml")
        ) {
            continue;
        }
        parameters[name] = value;
    }
    return fingerprint(parameters);
}
