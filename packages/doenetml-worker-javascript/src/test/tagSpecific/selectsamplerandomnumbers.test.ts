import { describe, expect, it, vi } from "vitest";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import {
    callAction,
    triggerActions,
    updateMathInputValue,
    updateTextInputValue,
    updateValue,
} from "../utils/actions";
import me from "math-expressions";
import seedrandom from "seedrandom";
import {
    sampleBinomial,
    sampleFromRandomNumbers,
    sampleHypergeometric,
    samplePoisson,
} from "../../utils/randomNumbers";
import { PublicDoenetMLCore } from "../../CoreWorker";
import type { mean as MeanType, variance as VarianceType } from "mathjs";
import {
    childrenAsPresented,
    componentOrListEntry,
    entriesOrReplacements,
} from "../utils/list-entries";
import { principle } from "../principles/principle";
const { mean, variance } = me.math as {
    mean: MeanType;
    variance: VarianceType;
};

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

describe("SelectRandomNumbers and SampleRandomNumbers tag tests @group4", async () => {
    async function test_combined_statistics({
        doenetML,
        name,
        numSamplesPerComponent,
        numRepetitions,
        from,
        strictMin = true,
        to,
        strictMax = true,
        validValues,
        allowedMeanMid,
        allowedMeanSpread,
        allowedVarianceMid,
        allowedVarianceSpread,
        expectedMean,
        expectedVariance,
    }: {
        doenetML: string;
        name: string;
        numSamplesPerComponent: number;
        numRepetitions: number;
        from?: number;
        strictMin?: boolean;
        to?: number;
        strictMax?: boolean;
        validValues?: number[];
        allowedMeanMid?: number;
        allowedMeanSpread?: number;
        allowedVarianceMid?: number;
        allowedVarianceSpread?: number;
        expectedMean?: number;
        expectedVariance?: number;
    }) {
        let samples: number[] = [];

        const nGroups = 100;

        for (let group = 0; group < nGroups; group++) {
            for (let i = 0; i < numRepetitions; i++) {
                let { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                    requestedVariantIndex: i + group * numRepetitions,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                const componentIdx = await resolvePathToNodeIdx(name);

                samples.push(
                    ...entriesOrReplacements(
                        core,
                        stateVariables,
                        componentIdx,
                    ).map((x) => x.stateValues.value),
                );

                if (expectedMean !== undefined && i == 0 && group === 0) {
                    expect(
                        stateVariables[componentIdx].stateValues.mean,
                    ).closeTo(expectedMean, 1e-10);
                }

                if (expectedVariance !== undefined && i == 0 && group === 0) {
                    expect(
                        stateVariables[componentIdx].stateValues.variance,
                    ).closeTo(expectedVariance, 1e-10);
                    expect(
                        stateVariables[componentIdx].stateValues
                            .standardDeviation,
                    ).closeTo(Math.sqrt(expectedVariance), 1e-10);
                }
            }

            expect(samples.length).eq(
                numSamplesPerComponent * numRepetitions * (group + 1),
            );

            if (group < nGroups) {
                // After each group, check if the summary criteria are satisfied.
                // If so, break as we're close enough

                let failedCriteria = false;

                if (
                    allowedMeanMid !== undefined &&
                    allowedMeanSpread !== undefined
                ) {
                    let meanX = mean(samples);
                    if (Math.abs(meanX - allowedMeanMid) >= allowedMeanSpread) {
                        failedCriteria = true;
                    }
                }

                if (
                    allowedVarianceMid !== undefined &&
                    allowedVarianceSpread !== undefined
                ) {
                    let varX = variance(samples, "uncorrected");
                    if (
                        Math.abs(varX - allowedVarianceMid) >=
                        allowedVarianceSpread
                    ) {
                        failedCriteria = true;
                    }
                }

                if (!failedCriteria) {
                    // no need to get more samples
                    //console.log(`satisfied at group ${group}`);
                    break;
                } else {
                    //console.log(`failed at group ${group}`);
                }
            }
        }

        if (from !== undefined) {
            for (let sample of samples) {
                if (strictMin) {
                    expect(sample).gt(from);
                } else {
                    expect(sample).gte(from);
                }
            }
        }

        if (to !== undefined) {
            for (let sample of samples) {
                if (strictMax) {
                    expect(sample).lt(to);
                } else {
                    expect(sample).lte(to);
                }
            }
        }

        if (validValues !== undefined) {
            for (let sample of samples) {
                expect(validValues.includes(sample)).eq(true);
            }
        }

        if (allowedMeanMid !== undefined && allowedMeanSpread !== undefined) {
            let meanX = mean(samples);
            expect(meanX).closeTo(allowedMeanMid, allowedMeanSpread);
        }

        if (
            allowedVarianceMid !== undefined &&
            allowedVarianceSpread !== undefined
        ) {
            let varX = variance(samples, "uncorrected");
            expect(varX).closeTo(allowedVarianceMid, allowedVarianceSpread);
        }
    }

    it(
        "no parameters, single uniform random number from 0 to 1",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s"/>`,
                `<sampleRandomNumbers name="s"/>`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 1,
                    numRepetitions: 10,
                    from: 0,
                    strictMin: true,
                    to: 1,
                    strictMax: false,
                    allowedMeanMid: 0.5,
                    allowedMeanSpread: 0.05,
                    allowedVarianceMid: 1 / 12,
                    allowedVarianceSpread: 0.015,
                    expectedMean: 0.5,
                    expectedVariance: 1 / 12,
                });
            }
        },
    );

    it(
        "five uniform random numbers from 0 to 8, only to specified",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="uniform" numToSelect="5" to="8"/>`,
                `<sampleRandomNumbers name="s" type="uniform" numSamples="5" to="8"/>`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 5,
                    numRepetitions: 10,
                    from: 0,
                    strictMin: true,
                    to: 8,
                    strictMax: false,
                    allowedMeanMid: 4,
                    allowedMeanSpread: 0.5,
                    allowedVarianceMid: 8 ** 2 / 12,
                    allowedVarianceSpread: 0.8,
                    expectedMean: 4,
                    expectedVariance: 8 ** 2 / 12,
                });
            }
        },
    );

    it(
        "five uniform random numbers from -5 to -4, only from specified",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="uniform" numToSelect="5" from="-5" />`,
                `<sampleRandomNumbers name="s" type="uniform" numSamples="5" from="-5" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 5,
                    numRepetitions: 10,
                    from: -5,
                    strictMin: true,
                    to: -4,
                    strictMax: false,
                    allowedMeanMid: -4.5,
                    allowedMeanSpread: 0.05,
                    allowedVarianceMid: 1 / 12,
                    allowedVarianceSpread: 0.015,
                    expectedMean: -4.5,
                    expectedVariance: 1 / 12,
                });
            }
        },
    );

    it(
        "select ten uniform random numbers from -4 to -2",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="uniform" numToSelect="10" from="-4" to="-2" />`,
                `<sampleRandomNumbers name="s" type="uniform" numSamples="10" from="-4" to="-2" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 10,
                    numRepetitions: 5,
                    from: -4,
                    strictMin: true,
                    to: -2,
                    strictMax: false,
                    allowedMeanMid: -3,
                    allowedMeanSpread: 0.5,
                    allowedVarianceMid: 2 ** 2 / 12,
                    allowedVarianceSpread: 0.5,
                    expectedMean: -3,
                    expectedVariance: 2 ** 2 / 12,
                });
            }
        },
    );

    it(
        "ten uniform random numbers from -2 to -4",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="uniform" numToSelect="10" from="-2" to="-4" />`,
                `<sampleRandomNumbers name="s" type="uniform" numSamples="10" from="-2" to="-4" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 10,
                    numRepetitions: 5,
                    from: -4,
                    strictMin: true,
                    to: -2,
                    strictMax: false,
                    allowedMeanMid: -3,
                    allowedMeanSpread: 0.5,
                    allowedVarianceMid: 2 ** 2 / 12,
                    allowedVarianceSpread: 0.5,
                    expectedMean: -3,
                    expectedVariance: 2 ** 2 / 12,
                });
            }
        },
    );

    it(
        "twenty continuous standard normals, no parameters",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="gaussian" numToSelect="20" />`,
                `<sampleRandomNumbers name="s" type="gaussian" numSamples="20" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 20,
                    numRepetitions: 5,
                    allowedMeanMid: 0,
                    allowedMeanSpread: 0.2,
                    allowedVarianceMid: 1,
                    allowedVarianceSpread: 0.3,
                    expectedMean: 0,
                    expectedVariance: 1,
                });
            }
        },
    );

    it(
        "five continuous standard normals, unspecified mean 0, standard deviation 10",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="gaussian" numToSelect="5" standardDeviation="10" />`,
                `<sampleRandomNumbers name="s" type="gaussian" numSamples="5" standardDeviation="10" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 5,
                    numRepetitions: 10,
                    allowedMeanMid: 0,
                    allowedMeanSpread: 2,
                    allowedVarianceMid: 100,
                    allowedVarianceSpread: 25,
                    expectedMean: 0,
                    expectedVariance: 100,
                });
            }
        },
    );

    it(
        "single continuous standard normal, mean -50, unspecified standard deviation 1",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="gaussian" mean="-50" />`,
                `<sampleRandomNumbers name="s" type="gaussian" mean="-50" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 1,
                    numRepetitions: 40,
                    allowedMeanMid: -50,
                    allowedMeanSpread: 0.2,
                    allowedVarianceMid: 1,
                    allowedVarianceSpread: 0.3,
                    expectedMean: -50,
                    expectedVariance: 1,
                });
            }
        },
    );

    it(
        "twenty continuous standard normals, mean -3, variance 0.01",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="gaussian" numToSelect="20" mean="-3" variance="0.01" />`,
                `<sampleRandomNumbers name="s" type="gaussian" numSamples="20" mean="-3" variance="0.01" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 20,
                    numRepetitions: 1,
                    allowedMeanMid: -3,
                    allowedMeanSpread: 0.1,
                    allowedVarianceMid: 0.01,
                    allowedVarianceSpread: 0.004,
                    expectedMean: -3,
                    expectedVariance: 0.01,
                });
            }
        },
    );

    it(
        "twenty standard log-normals, no parameters",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="logNormal" numToSelect="20" />`,
                `<sampleRandomNumbers name="s" type="logNormal" numSamples="20" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 20,
                    numRepetitions: 5,
                    // every value is an exponential, so none can be zero or below
                    from: 0,
                    strictMin: true,
                    allowedMeanMid: Math.exp(0.5),
                    allowedMeanSpread: 0.2,
                    expectedMean: Math.exp(0.5),
                    // the variance of the samples themselves is checked below, at a
                    // spread where the estimate settles: at this one the fourth moment
                    // is e^8, so a sample variance wanders far enough that any bound
                    // loose enough to pass would not be testing anything
                    expectedVariance: Math.expm1(1) * Math.E,
                });
            }
        },
    );

    it(
        "ten log-normals, logMean 1 and logStandardDeviation 0.25",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="logNormal" numToSelect="10" logMean="1" logStandardDeviation="0.25" />`,
                `<sampleRandomNumbers name="s" type="logNormal" numSamples="10" logMean="1" logStandardDeviation="0.25" />`,
            ];

            const expectedMean = Math.exp(1 + 0.0625 / 2);
            const expectedVariance = Math.expm1(0.0625) * Math.exp(2 + 0.0625);

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 10,
                    numRepetitions: 5,
                    from: 0,
                    strictMin: true,
                    allowedMeanMid: expectedMean,
                    allowedMeanSpread: 0.1,
                    allowedVarianceMid: expectedVariance,
                    allowedVarianceSpread: 0.1,
                    expectedMean,
                    expectedVariance,
                });
            }
        },
    );

    it(
        "ten log-normals, logMean 1 and logVariance 0.0625",
        { tags: ["internal"] },
        async () => {
            // the same distribution written the other way round, as for the gaussian's
            // `variance` and `standardDeviation` pair
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="logNormal" numToSelect="10" logMean="1" logVariance="0.0625" />`,
                `<sampleRandomNumbers name="s" type="logNormal" numSamples="10" logMean="1" logVariance="0.0625" />`,
            ];

            const expectedMean = Math.exp(1 + 0.0625 / 2);
            const expectedVariance = Math.expm1(0.0625) * Math.exp(2 + 0.0625);

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 10,
                    numRepetitions: 5,
                    from: 0,
                    strictMin: true,
                    allowedMeanMid: expectedMean,
                    allowedMeanSpread: 0.1,
                    allowedVarianceMid: expectedVariance,
                    allowedVarianceSpread: 0.1,
                    expectedMean,
                    expectedVariance,
                });
            }
        },
    );

    it(
        "twenty normal mixtures of two separated components",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="normalMixture" numToSelect="20" means="0 10" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" numSamples="20" means="0 10" />`,
            ];

            // equal weights by default, and the default spread of 1 standing for both
            // components: the law of total variance gives 1 within the components plus
            // 25 between their centers and the mixture's
            const expectedMean = 5;
            const expectedVariance = 26;

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 20,
                    numRepetitions: 5,
                    allowedMeanMid: expectedMean,
                    allowedMeanSpread: 0.5,
                    allowedVarianceMid: expectedVariance,
                    allowedVarianceSpread: 3,
                    expectedMean,
                    expectedVariance,
                });
            }
        },
    );

    it(
        "ten normal mixtures with unequal weights and spreads",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="normalMixture" numToSelect="10" means="-4 6" standardDeviations="1 2" weights="1 3" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" numSamples="10" means="-4 6" standardDeviations="1 2" weights="1 3" />`,
            ];

            // weights of 1 and 3 are proportions of 1/4 and 3/4, so the mean is
            // -4/4 + 18/4 = 3.5, and the variance is the within-component
            // 1/4 + 3 * 4/4 = 3.25 plus the between-component
            // (7.5^2)/4 + 3 * (2.5^2)/4 = 18.75
            const expectedMean = 3.5;
            const expectedVariance = 22;

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 10,
                    numRepetitions: 5,
                    allowedMeanMid: expectedMean,
                    allowedMeanSpread: 0.5,
                    allowedVarianceMid: expectedVariance,
                    allowedVarianceSpread: 3,
                    expectedMean,
                    expectedVariance,
                });
            }
        },
    );

    it(
        "ten normal mixtures given variances instead of standardDeviations",
        { tags: ["internal"] },
        async () => {
            // the same distribution written the other way round, as for the gaussian's
            // and the log-normal's own pairs
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="normalMixture" numToSelect="10" means="-4 6" variances="1 4" weights="1 3" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" numSamples="10" means="-4 6" variances="1 4" weights="1 3" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 10,
                    numRepetitions: 5,
                    allowedMeanMid: 3.5,
                    allowedMeanSpread: 0.5,
                    allowedVarianceMid: 22,
                    allowedVarianceSpread: 3,
                    expectedMean: 3.5,
                    expectedVariance: 22,
                });
            }
        },
    );

    it(
        "single discrete uniform, no parameters, integer from 0 to 1",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 1,
                    numRepetitions: 40,
                    validValues: [0, 1],
                    allowedMeanMid: 0.5,
                    allowedMeanSpread: 0.1,
                    allowedVarianceMid: (2 ** 2 - 1) / 12,
                    allowedVarianceSpread: 0.1,
                    expectedMean: 0.5,
                    expectedVariance: (2 ** 2 - 1) / 12,
                });
            }
        },
    );

    it(
        "single discrete uniform, from 0.5 to 5.5, only to specified",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" to="5.5" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" to="5.5" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 1,
                    numRepetitions: 40,
                    validValues: [0.5, 1.5, 2.5, 3.5, 4.5, 5.5],
                    allowedMeanMid: 3,
                    allowedMeanSpread: 0.3,
                    allowedVarianceMid: (6 ** 2 - 1) / 12,
                    allowedVarianceSpread: 0.5,
                    expectedMean: 3,
                    expectedVariance: (6 ** 2 - 1) / 12,
                });
            }
        },
    );

    it(
        "single discrete uniform, from 8.5 to 9.5, only from specified",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" from="8.5" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="8.5" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 1,
                    numRepetitions: 40,
                    validValues: [8.5, 9.5],
                    allowedMeanMid: 9,
                    allowedMeanSpread: 0.1,
                    allowedVarianceMid: (2 ** 2 - 1) / 12,
                    allowedVarianceSpread: 0.05,
                    expectedMean: 9,
                    expectedVariance: (2 ** 2 - 1) / 12,
                });
            }
        },
    );

    it("five integers from -3 to 5", { tags: ["internal"] }, async () => {
        const doenetMLs = [
            `<selectRandomNumbers name="s" type="discreteUniform" numToSelect="5" from="-3" to="5" />`,
            `<sampleRandomNumbers name="s" type="discreteUniform" numSamples="5" from="-3" to="5" />`,
        ];

        for (let doenetML of doenetMLs) {
            await test_combined_statistics({
                doenetML,
                name: "s",
                numSamplesPerComponent: 5,
                numRepetitions: 10,
                validValues: [-3, -2, -1, 0, 1, 2, 3, 4, 5],
                allowedMeanMid: 1,
                allowedMeanSpread: 0.5,
                allowedVarianceMid: (9 ** 2 - 1) / 12,
                allowedVarianceSpread: 1,
                expectedMean: 1,
                expectedVariance: (9 ** 2 - 1) / 12,
            });
        }
    });

    it(
        "five integers from 5 to -3 gives nothing",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" numToSelect="5" from="5" to="-3" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" numSamples="5" from="5" to="-3" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 0,
                    numRepetitions: 5,
                });
            }
        },
    );

    it(
        "discrete uniform values that would be counted without end are none, and don't freeze the document",
        { tags: ["internal"] },
        async () => {
            // A step of 0 to a `to`, or a step of 0 or a `from` or step that
            // isn't a finite number past an excluded value (an excluded `NaN`
            // or `Infinity` matches one), or a step that no longer changes an
            // excluded value, counted values without end. The
            // sampler draws nothing, with no diagnostic, as with no value.
            for (const doenetML of [
                `<sampleRandomNumbers name="s" type="discreteUniform" from="1" to="5" step="0" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" to="5" step="0" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="3" step="0" exclude="3" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="1" step="x" exclude="1 x" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="1" step="x" exclude="x" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="1/0" exclude="1/0" />`,
                // a step too small to change a large excluded `from`, or one
                // stepping past the largest number to an excluded `Infinity`
                `<sampleRandomNumbers name="s" type="discreteUniform" from="1e17" exclude="1e17" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="1e308" step="1e308" exclude="1e308 1/0" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="1e308" step="1e308" exclude="1/0" />`,
            ]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const s =
                    stateVariables[await resolvePathToNodeIdx("s")].stateValues;
                expect(s.sampledValues, doenetML).eqls([]);
                expect(s.numDiscreteValues, doenetML).eq(0);
                expect(getDiagnosticsByType(core).errors, doenetML).eqls([]);
            }

            // a step of 0 from a `from` not excluded, with no `to`, is that
            // value twice, as before
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="discreteUniform" from="3" step="0" numSamples="2" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("s")].stateValues
                    .sampledValues,
            ).eqls([3, 3]);
        },
    );

    it("10 odd integers from -3 to 5", { tags: ["internal"] }, async () => {
        const doenetMLs = [
            `<selectRandomNumbers name="s" type="discreteUniform" numToSelect="10" from="-3" to="5" step="2" />`,
            `<sampleRandomNumbers name="s" type="discreteUniform" numSamples="10" from="-3" to="5" step="2" />`,
        ];

        for (let doenetML of doenetMLs) {
            await test_combined_statistics({
                doenetML,
                name: "s",
                numSamplesPerComponent: 10,
                numRepetitions: 5,
                validValues: [-3, -1, 1, 3, 5],
                allowedMeanMid: 1,
                allowedMeanSpread: 0.5,
                allowedVarianceMid: ((5 ** 2 - 1) * 2 ** 2) / 12,
                allowedVarianceSpread: 1,
                expectedMean: 1,
                expectedVariance: ((5 ** 2 - 1) * 2 ** 2) / 12,
            });
        }
    });

    it(
        "single discrete uniform, no parameters except exclude, get first two non-negative integers",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" exclude="0 2" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" exclude="0 2" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 1,
                    numRepetitions: 40,
                    validValues: [1, 3],
                    allowedMeanMid: 2,
                    allowedMeanSpread: 0.2,
                    allowedVarianceMid: ((2 ** 2 - 1) * 2 ** 2) / 12,
                    allowedVarianceSpread: 0.2,
                    expectedMean: 2,
                    expectedVariance: ((2 ** 2 - 1) * 2 ** 2) / 12,
                });
            }
        },
    );

    it(
        "single discrete uniform, from 0.5 to 4.5, exclude 1.5, 3.5, only to and exclude specified",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" to="4.5" exclude="1.5 3.5" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" to="4.5" exclude="1.5 3.5" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 1,
                    numRepetitions: 40,
                    validValues: [0.5, 2.5, 4.5],
                    allowedMeanMid: 2.5,
                    allowedMeanSpread: 0.3,
                    allowedVarianceMid: ((3 ** 2 - 1) * 2 ** 2) / 12,
                    allowedVarianceSpread: 0.5,
                    expectedMean: 2.5,
                    expectedVariance: ((3 ** 2 - 1) * 2 ** 2) / 12,
                });
            }
        },
    );

    it(
        "single discrete uniform, from 6.5 to 9.5 exclude 6.5, 8.6, only from and exclude specified",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" from="6.5" exclude="6.5 8.5" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="6.5" exclude="6.5 8.5" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 1,
                    numRepetitions: 40,
                    validValues: [7.5, 9.5],
                    allowedMeanMid: 8.5,
                    allowedMeanSpread: 0.2,
                    allowedVarianceMid: ((2 ** 2 - 1) * 2 ** 2) / 12,
                    allowedVarianceSpread: 0.5,
                    expectedMean: 8.5,
                    expectedVariance: ((2 ** 2 - 1) * 2 ** 2) / 12,
                });
            }
        },
    );

    it(
        "five integers from -3 to 5, excluding -2 and 0",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" from="-3" to="5" exclude="-2 0" numToSelect="5" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="-3" to="5" exclude="-2 0" numSamples="5" />`,
            ];

            let vals = [-3, -1, 1, 2, 3, 4, 5];
            const computedMean = mean(vals);
            const computedVariance = variance(vals, "uncorrected");

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 5,
                    numRepetitions: 5,
                    validValues: vals,
                    allowedMeanMid: computedMean,
                    allowedMeanSpread: 0.6,
                    allowedVarianceMid: computedVariance,
                    allowedVarianceSpread: 1,
                    expectedMean: computedMean,
                    expectedVariance: computedVariance,
                });
            }
        },
    );

    it(
        "10 odd integers from -3 to 5, excluding 3",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="discreteUniform" from="-3" to="5" exclude="3" step="2" numToSelect="10" />`,
                `<sampleRandomNumbers name="s" type="discreteUniform" from="-3" to="5" exclude="3" step="2" numSamples="10" />`,
            ];

            let vals = [-3, -1, 1, 5];
            const computedMean = mean(vals);
            const computedVariance = variance(vals, "uncorrected");

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 10,
                    numRepetitions: 5,
                    validValues: vals,
                    allowedMeanMid: computedMean,
                    allowedMeanSpread: 0.5,
                    allowedVarianceMid: computedVariance,
                    allowedVarianceSpread: 1,
                    expectedMean: computedMean,
                    expectedVariance: computedVariance,
                });
            }
        },
    );

    // The numbers a sampling component currently holds, read off its replacements.
    async function current_values(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
        name: string,
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const componentIdx = await resolvePathToNodeIdx(name);
        return entriesOrReplacements(core, stateVariables, componentIdx).map(
            (x) => x.stateValues.value,
        );
    }

    // A helper for the discrete distributions whose edge cases have a single
    // determined answer, where drawing statistics would be beside the point.
    async function get_sampled_values(doenetML: string, name: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        return await current_values(core, resolvePathToNodeIdx, name);
    }

    // Parameters that describe no distribution: every sample and every reported
    // moment must come back NaN, so that a document never shows a plausible-looking
    // mean or variance alongside samples that could not be drawn.
    async function expect_nan_distribution(
        doenetML: string,
        numSamples: number,
    ) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const componentIdx = await resolvePathToNodeIdx("s");
        const stateValues = stateVariables[componentIdx].stateValues;

        for (const property of ["mean", "variance", "standardDeviation"]) {
            expect(Number.isNaN(stateValues[property]), property).eq(true);
        }

        const values = entriesOrReplacements(
            core,
            stateVariables,
            componentIdx,
        ).map((x) => x.stateValues.value);
        expect(values.length).eq(numSamples);
        for (const value of values) {
            expect(Number.isNaN(value), `sample ${value}`).eq(true);
        }
    }

    it(
        "parameters too large to sample promptly are refused, not attempted",
        { tags: ["internal"] },
        async () => {
            // These samplers are exact but linear in their parameters and run
            // synchronously on the worker, so a warning alone cannot keep a mistyped
            // extra zero or two from freezing the activity. Anything whose inner loop
            // would exceed 1e7 draws per sample is refused the same way an impossible
            // population is. Each case below would otherwise run for minutes or hours.
            for (const doenetML of [
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="1000000000" numSuccesses="1" numDraws="500000000" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="binomial" numTrials="1000000000" probability="0.5" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="poisson" mean="1000000000" numSamples="3" />`,
            ]) {
                await expect_nan_distribution(doenetML, 3);
            }

            // The bound is on the draws actually made, not on the population size: the
            // hypergeometric sampler draws whichever of the taken and left-behind groups
            // is smaller, so a huge population is fine as long as few items are drawn.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="1000000000" numSuccesses="400000000" numDraws="10" numSamples="3" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            expect(stateVariables[componentIdx].stateValues.mean).closeTo(
                4,
                1e-10,
            );
            for (const replacement of entriesOrReplacements(
                core,
                stateVariables,
                componentIdx,
            )) {
                const value = replacement.stateValues.value;
                expect(Number.isInteger(value)).eq(true);
                expect(value).gte(0);
                expect(value).lte(10);
            }
        },
    );

    it("unusable parameters are reported to the author, not just the console", async () => {
        // A console warning is invisible to someone authoring a document, so each of
        // these has to arrive as a diagnostic that the surrounding tooling can show,
        // carrying the offending values so the message can name them.
        const cases: [string, string, Record<string, unknown>][] = [
            [
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4" />`,
                "doenet-w0127",
                { numTotal: 10, numSuccesses: 11, numDraws: 4 },
            ],
            [
                // the three hypergeometric attributes have no default, so leaving
                // them off is the commonest way to reach that message; each one is
                // reported as not set rather than as the implementation's `null`
                `<sampleRandomNumbers name="s" type="hypergeometric" />`,
                "doenet-w0127",
                {
                    numTotal: "not-set",
                    numSuccesses: "not-set",
                    numDraws: "not-set",
                },
            ],
            [
                `<sampleRandomNumbers name="s" type="binomial" numTrials="6" probability="1.5" />`,
                "doenet-w0129",
                { numTrials: 6, probability: 1.5 },
            ],
            [
                `<sampleRandomNumbers name="s" type="logNormal" logMean="4" logStandardDeviation="-2" />`,
                "doenet-w0165",
                { logMean: 4, logStandardDeviation: -2 },
            ],
            [
                // the mixture's parameters are lists, written into the message as
                // the author gave them; `means` has no default, so an omitted one
                // is reported as not set just as the hypergeometric's are
                `<sampleRandomNumbers name="s" type="normalMixture" />`,
                "doenet-w0166",
                {
                    means: "not-set",
                    standardDeviations: "1",
                    weights: "1",
                },
            ],
            [
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" standardDeviations="1 -2" weights="2 3" />`,
                "doenet-w0166",
                {
                    means: "0, 5",
                    standardDeviations: "1, -2",
                    weights: "2, 3",
                },
            ],
            [
                `<sampleRandomNumbers name="s" type="poisson" mean="-1" />`,
                "doenet-w0131",
                // the rate as written, not the reported `mean`, which is NaN here
                { mean: -1 },
            ],
            [
                `<sampleRandomNumbers name="s" type="binomial" numTrials="1000000000" probability="0.5" />`,
                "doenet-w0130",
                { numTrials: 1000000000, maxDraws: 1e7 },
            ],
            [
                `<sampleRandomNumbers name="s" type="poisson" mean="1000000000" />`,
                "doenet-w0132",
                { mean: 1000000000, maxDraws: 1e7 },
            ],
            [
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="1000000000" numSuccesses="1" numDraws="500000000" />`,
                "doenet-w0128",
                { numTotal: 1000000000, numDraws: 500000000, maxDraws: 1e7 },
            ],
        ];

        for (const [doenetML, code, args] of cases) {
            const { core } = await createTestCore({ doenetML });
            await core.returnAllStateVariables(false, true);

            const warnings = getDiagnosticsByType(core).warnings;
            const matching = warnings.filter((w) => w.code === code);
            expect(matching.length, `${code} for ${doenetML}`).eq(1);
            expect(matching[0].args).eqls(args);
            // the message an author reads should name the problem, not be empty,
            // and should never show them a value they did not write
            expect(matching[0].message.length).greaterThan(20);
            expect(matching[0].message).not.toContain("null");
        }
    });

    it(
        "the hypergeometric is exact at the top of the population range",
        { tags: ["internal"] },
        async () => {
            // Comparing a [0, 1) draw against numSuccesses / numTotal rounds the number
            // of representable draws below that quotient up to a whole one, which is a
            // factor of two when the quotient is itself near the finest value a draw can
            // take. Drawing the whole number directly removes the quotient, so a
            // population at the very top of the accepted range is still drawn exactly.
            const rng = seedrandom.alea("top-of-range");
            const numTotal = Number.MAX_SAFE_INTEGER;
            const trials = 200000;

            // half the population are successes, so each draw is a fair coin; a rounding
            // artifact anywhere in the comparison would show up as a biased one
            let successes = 0;
            for (let i = 0; i < trials; i++) {
                successes += sampleHypergeometric({
                    numTotal,
                    numSuccesses: (numTotal - 1) / 2,
                    numDraws: 1,
                    rng,
                });
            }
            expect(successes / trials).closeTo(0.5, 0.01);

            // and a population with no successes never yields one, however large
            for (let i = 0; i < 1000; i++) {
                expect(
                    sampleHypergeometric({
                        numTotal,
                        numSuccesses: 0,
                        numDraws: 1,
                        rng,
                    }),
                ).eq(0);
            }
        },
    );

    it(
        "a population in the worst band for redraws is still drawn correctly",
        { tags: ["internal"] },
        async () => {
            // Drawing a whole number rejects the values above the largest whole multiple
            // of the bound. Just past 2^52 that multiple is the bound itself, so about
            // half of all draws are discarded — far more than for a population of any
            // ordinary size, and the point at which the loop is worked hardest.
            const rng = seedrandom.alea("worst-band");
            const numTotal = 2 ** 52 + 1;
            const trials = 100000;

            let successes = 0;
            for (let i = 0; i < trials; i++) {
                successes += sampleHypergeometric({
                    numTotal,
                    numSuccesses: (numTotal - 1) / 2,
                    numDraws: 1,
                    rng,
                });
            }

            // half the population are successes, so rejecting the wrong band — or
            // folding it back in instead of redrawing — would show up as a biased coin
            expect(successes / trials).closeTo(0.5, 0.01);
        },
    );

    it("each refusal message states a condition the value actually fails", async () => {
        // A message that lists only conditions the author already satisfies leaves
        // them no way to find the real one. Every value below is refused, so each
        // message has to name the requirement it breaks.
        const cases: [string, string][] = [
            [
                // Infinity is non-negative, so saying only "non-negative" explains nothing
                `<sampleRandomNumbers name="s" type="gaussian" standardDeviation="Infinity" numSamples="2" />`,
                "finite",
            ],
            [
                `<sampleRandomNumbers name="s" type="gaussian" variance="Infinity" numSamples="2" />`,
                "finite",
            ],
            [
                // a positive whole number, and still past the exactly-countable range
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="1e16" numSuccesses="10" numDraws="5" numSamples="2" />`,
                "quadrillion",
            ],
            [
                `<sampleRandomNumbers name="s" type="binomial" numTrials="1e16" probability="0.5" numSamples="2" />`,
                "quadrillion",
            ],
        ];

        for (const [doenetML, mustExplain] of cases) {
            const { core } = await createTestCore({ doenetML });
            await core.returnAllStateVariables(false, true);

            const warnings = getDiagnosticsByType(core).warnings;
            expect(warnings.length, doenetML).eq(1);
            expect(warnings[0].message.toLowerCase(), doenetML).toContain(
                mustExplain,
            );
        }
    });

    it(
        "a population too large to count exactly is refused",
        { tags: ["internal"] },
        async () => {
            // `Number.isInteger(1e308)` is true, and a small `numDraws` keeps the work
            // bound satisfied, so such a population would otherwise be accepted — and
            // then `numDraws * numSuccesses` overflows, reporting a mean of Infinity
            // while the sampler's urn never actually shrinks.
            await expect_nan_distribution(
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="1e308" numSuccesses="5e307" numDraws="10" numSamples="3" />`,
                3,
            );

            // just past the safe-integer boundary
            await expect_nan_distribution(
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="9007199254740993" numSuccesses="10" numDraws="10" numSamples="3" />`,
                3,
            );

            // ...while a population right at the boundary is still sampled, and its
            // reported mean is a number rather than Infinity
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="9007199254740991" numSuccesses="4503599627370496" numDraws="10" numSamples="3" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            const reportedMean = stateVariables[componentIdx].stateValues.mean;
            expect(Number.isFinite(reportedMean)).eq(true);
            expect(reportedMean).closeTo(5, 1e-6);
        },
    );

    it(
        "a gaussian that describes no distribution reports NaN moments",
        { tags: ["internal"] },
        async () => {
            // The three discrete distributions report NaN moments for exactly the
            // parameters whose samples are NaN; the gaussian now does the same, rather
            // than reporting a plausible spread beside NaN samples.
            for (const doenetML of [
                `<sampleRandomNumbers name="s" type="gaussian" variance="-1" numSamples="3" />`,
                // Infinity passes a bare `>= 0` test but samples to Infinity or NaN
                `<sampleRandomNumbers name="s" type="gaussian" variance="Infinity" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="gaussian" standardDeviation="Infinity" numSamples="3" />`,
                // squaring this into the variance and rooting it back out would lose
                // the sign, sampling it as 2 while the warning says it must be positive
                `<sampleRandomNumbers name="s" type="gaussian" standardDeviation="-2" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="gaussian" mean="Infinity" numSamples="3" />`,
            ]) {
                const { core } = await createTestCore({ doenetML });
                await expect_nan_distribution(doenetML, 3);

                const warnings = getDiagnosticsByType(core).warnings;
                expect(warnings.length, doenetML).eq(1);
                expect(warnings[0].code).eq("doenet-w0126");
            }

            // a gaussian that does describe a distribution is untouched
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="gaussian" mean="10" variance="4" numSamples="3" />`,
            });
            const stateValues = (
                await core.returnAllStateVariables(false, true)
            )[await resolvePathToNodeIdx("s")].stateValues;
            expect(stateValues.mean).closeTo(10, 1e-10);
            expect(stateValues.variance).closeTo(4, 1e-10);
            expect(stateValues.standardDeviation).closeTo(2, 1e-10);
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
        },
    );

    it(
        "a log-normal's values are the exponential of a normal distribution",
        { tags: ["internal"] },
        async () => {
            // The reported moments are of the log-normal's own values; the parameters
            // are of the normal distribution behind them. Taking logs recovers that
            // distribution, which is what makes the two sets of numbers different
            // things rather than a mistake.
            const logMean = -1.5;
            const logStandardDeviation = 0.75;

            const { sampledValues } = sampleFromRandomNumbers({
                type: "lognormal",
                numSamples: 20000,
                logMean,
                logStandardDeviation,
                rng: seedrandom.alea("lognormal"),
            });

            const logs = sampledValues.map(Math.log);
            expect(mean(logs)).closeTo(logMean, 0.02);
            expect(variance(logs, "uncorrected")).closeTo(
                logStandardDeviation ** 2,
                0.02,
            );

            // and every value is positive, which a normal's are not
            for (const value of sampledValues) {
                expect(value).greaterThan(0);
            }
        },
    );

    it(
        "a log-normal with no spread is a single value repeated",
        { tags: ["internal"] },
        async () => {
            // A spread of exactly zero is answered outright rather than by the
            // variance formula, whose logarithmic factor is then -Infinity: a center
            // large enough that four times half of it is Infinity too would cancel
            // the two and report NaN for a distribution that is perfectly
            // determined. A spread that is merely very small is not answered here
            // but by the formula, which keeps it --- see the underflow test below.
            for (const [logMean, expectedValue] of [
                [0, 1],
                [2, Math.exp(2)],
                [1000, Infinity],
                // large enough that the formula's 4 * (logMean / 2) overflows,
                // which is where it would need answering for
                [1e308, Infinity],
                // and at the other end, the only way a log-normal value can fail to
                // be strictly positive: a center far enough below the underflow
                // point that e^logMean rounds to 0. With no spread every value is
                // that same number, so this is exact rather than overwhelmingly
                // likely.
                [-800, 0],
            ] as [number, number][]) {
                const doenetML = `<sampleRandomNumbers name="s" type="logNormal" logMean="${logMean}" logStandardDeviation="0" numSamples="3" />`;
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const componentIdx = await resolvePathToNodeIdx("s");

                // an exact equality, not an approximate one: with no spread the
                // reported mean and every sample are the same `Math.exp(logMean)`,
                // and a center past the overflow point is Infinity in both, as one
                // past the underflow point is 0 in both
                expect(
                    stateVariables[componentIdx].stateValues.mean,
                    doenetML,
                ).eq(expectedValue);
                expect(
                    stateVariables[componentIdx].stateValues.variance,
                    doenetML,
                ).eq(0);
                expect(
                    stateVariables[componentIdx].stateValues.standardDeviation,
                    doenetML,
                ).eq(0);

                for (const value of await current_values(
                    core,
                    resolvePathToNodeIdx,
                    "s",
                )) {
                    expect(value, doenetML).eq(expectedValue);
                }

                expect(getDiagnosticsByType(core).warnings.length, doenetML).eq(
                    0,
                );
            }
        },
    );

    it(
        "a log-normal's variance survives a large spread beside a small center",
        { tags: ["internal"] },
        async () => {
            // Written as (e^(sigma^2) - 1) e^(2 mu + sigma^2), the first factor
            // overflows to Infinity once sigma^2 passes about 710 while a center far
            // enough below it underflows the second to zero, and the product is NaN
            // for a distribution whose variance is an ordinary number.
            for (const [logMean, logVariance] of [
                // e^-200, with every sample underflowing to 0
                [-1000, 900],
                // and a spread where the samples are nonzero denormals
                [-730, 713],
            ] as [number, number][]) {
                // E[X^2] - E[X]^2 written out, which needs neither `expm1` nor any
                // rearrangement and so does not repeat the definition's own arithmetic
                const expectedVariance =
                    Math.exp(2 * logMean + 2 * logVariance) -
                    Math.exp(2 * logMean + logVariance);
                const expectedMean = Math.exp(logMean + logVariance / 2);

                const doenetML = `<sampleRandomNumbers name="s" type="logNormal" logMean="${logMean}" logVariance="${logVariance}" numSamples="5" />`;
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const stateValues =
                    stateVariables[await resolvePathToNodeIdx("s")].stateValues;

                expect(stateValues.variance, doenetML).closeTo(
                    expectedVariance,
                    expectedVariance * 1e-10,
                );
                expect(stateValues.standardDeviation, doenetML).closeTo(
                    Math.sqrt(expectedVariance),
                    Math.sqrt(expectedVariance) * 1e-10,
                );
                // the mean these parameters report is finite, so a NaN variance
                // beside it would be the one moment contradicting the other two
                expect(stateValues.mean, doenetML).closeTo(
                    expectedMean,
                    expectedMean * 1e-10,
                );

                // and the samples are numbers, so NaN moments would not be the
                // "unusable parameters" the component reports them for
                for (const value of await current_values(
                    core,
                    resolvePathToNodeIdx,
                    "s",
                )) {
                    expect(Number.isNaN(value), doenetML).eq(false);
                }
                expect(getDiagnosticsByType(core).warnings.length, doenetML).eq(
                    0,
                );
            }
        },
    );

    it(
        "a log-normal's variance survives a large center beside a small spread",
        { tags: ["internal"] },
        async () => {
            // The mirror of the case above. Between about e^355 and e^709 a value is
            // an ordinary number but its square is not, so E[X^2] overflows while the
            // variance --- which is a fraction of it --- is still a number a double
            // holds. Evaluating (1 - e^(-sigma^2)) e^(2 mu + 2 sigma^2) as a product
            // overflows the right factor and reports Infinity for it.
            for (const [logMean, logStandardDeviation] of [
                // 1.7e307, with every sample about 4e154
                [356, 0.1],
                // and the same at the far edge, where the variance is 1.4e308 and
                // only just representable
                [354, 1],
            ] as [number, number][]) {
                const logVariance = logStandardDeviation ** 2;

                // (1 - e^(-sigma^2)) e^(2 mu + 2 sigma^2), bracketed so that the two
                // halves of the exponential are taken separately and the small left
                // factor is applied to the first of them. That overflows nowhere in
                // this range and shares no `log` with the definition's own arithmetic.
                const expectedVariance =
                    -Math.expm1(-logVariance) *
                    Math.exp(logMean) *
                    Math.exp(logMean + 2 * logVariance);
                const expectedMean = Math.exp(logMean + logVariance / 2);

                const doenetML = `<sampleRandomNumbers name="s" type="logNormal" logMean="${logMean}" logStandardDeviation="${logStandardDeviation}" numSamples="5" />`;
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const stateValues =
                    stateVariables[await resolvePathToNodeIdx("s")].stateValues;

                expect(stateValues.variance, doenetML).closeTo(
                    expectedVariance,
                    expectedVariance * 1e-10,
                );
                expect(stateValues.standardDeviation, doenetML).closeTo(
                    Math.sqrt(expectedVariance),
                    Math.sqrt(expectedVariance) * 1e-10,
                );
                // as before, the mean is finite and the samples are ordinary
                // numbers, so an infinite variance beside them would be the one
                // moment contradicting the rest of what the component reports
                expect(stateValues.mean, doenetML).closeTo(
                    expectedMean,
                    expectedMean * 1e-10,
                );

                for (const value of await current_values(
                    core,
                    resolvePathToNodeIdx,
                    "s",
                )) {
                    expect(Number.isFinite(value), doenetML).eq(true);
                }
                expect(getDiagnosticsByType(core).warnings.length, doenetML).eq(
                    0,
                );
            }
        },
    );

    it(
        "a log-normal's moments survive a spread whose square is not a number",
        { tags: ["internal"] },
        async () => {
            // sigma^2 is an intermediate here, not an answer: it is Infinity for a
            // spread past about 1.3e154, while 2 sigma^2 is Infinity from 9.5e153
            // and 2 mu is Infinity from a center of 9e307. All three happen at
            // parameters whose moments a double still holds, and an Infinity that
            // meets the other sign's Infinity in a sum is NaN. So the exponents are
            // formed at half scale in the mean and at a quarter scale in the
            // variance, where nothing overflows that the answer does not.
            for (const [logMean, logStandardDeviation, expectedVariance] of [
                // sigma^2 overflows while sigma^2/2 does not, so the mean's exponent
                // is -1e308 + 9.8e307 = -2e306 and every value underflows to 0.
                // Its variance is a genuine overflow: 2 mu + 2 sigma^2 is 1.9e308.
                [-1e308, 1.4e154, Infinity],
                // sigma^2 is an ordinary 9.0e307 but twice it is not, and twice the
                // center is -Infinity: the exponent 2 mu + 2 sigma^2 = 1.1e305 was
                // reported as NaN
                [-9e307, 9.49e153, Infinity],
                // the same spread against the most negative center there is, where
                // 2 mu + 2 sigma^2 = -1.8e308 and the variance underflows to 0
                [-1.7976931348623157e308, 9.49e153, 0],
            ] as [number, number, number][]) {
                const doenetML = `<sampleRandomNumbers name="s" type="logNormal" logMean="${logMean}" logStandardDeviation="${logStandardDeviation}" numSamples="3" />`;
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const stateValues =
                    stateVariables[await resolvePathToNodeIdx("s")].stateValues;

                // in every row the center is far enough below the underflow point
                // that a spread of at most 6.7 sigma cannot lift a value back over
                // it, so the mean and every sample are exactly 0
                expect(stateValues.mean, doenetML).eq(0);
                expect(stateValues.variance, doenetML).eq(expectedVariance);
                expect(stateValues.standardDeviation, doenetML).eq(
                    Math.sqrt(expectedVariance),
                );
                for (const value of await current_values(
                    core,
                    resolvePathToNodeIdx,
                    "s",
                )) {
                    expect(value, doenetML).eq(0);
                }
                expect(getDiagnosticsByType(core).warnings.length, doenetML).eq(
                    0,
                );
            }
        },
    );

    it(
        "a log-normal's variance survives a spread whose square underflows",
        { tags: ["internal"] },
        async () => {
            // The other end of the same intermediate: sigma^2 falls into the
            // subnormals below a spread of about 1.5e-154 and is 0 below about
            // 1e-162, at spreads whose variance is an ordinary number once the
            // center is large. Taking the logarithm of sigma^2 as 2 ln(sigma) keeps
            // it, where reading it off the square reported a variance too small by
            // a factor of 1e-5, or 0.
            for (const [logMean, logStandardDeviation] of [
                // 1.97e34, where the square is 1e-400 and so exactly 0
                [500, 1e-200],
                // 6.75e215, at the largest center whose values are still numbers
                [709, 1e-200],
                // 1.65e-31, where the square is a subnormal 1e-340 and keeps only a
                // handful of bits
                [356, 1e-170],
                // and a center small enough that the variance really does underflow,
                // which reported 0 before and after --- the row is here to say that
                // the change did not turn every tiny spread into a nonzero answer
                [0, 1e-200],
            ] as [number, number][]) {
                // sigma^2 e^(2 mu), which is the variance to within the sigma^2/2
                // of the next term of the series --- itself below 1e-308 here --- and
                // is formed as a square of an ordinary number rather than through
                // any logarithm, so it shares no arithmetic with the definition
                const expectedVariance =
                    (logStandardDeviation * Math.exp(logMean)) ** 2;

                const doenetML = `<sampleRandomNumbers name="s" type="logNormal" logMean="${logMean}" logStandardDeviation="${logStandardDeviation}" numSamples="3" />`;
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const stateValues =
                    stateVariables[await resolvePathToNodeIdx("s")].stateValues;

                expect(stateValues.variance, doenetML).closeTo(
                    expectedVariance,
                    expectedVariance * 1e-10,
                );
                expect(stateValues.standardDeviation, doenetML).closeTo(
                    Math.sqrt(expectedVariance),
                    Math.sqrt(expectedVariance) * 1e-10,
                );

                // a spread this far below the center leaves no room in a double for
                // the values to differ, so the mean and every sample are the same
                // e^logMean --- which is why reporting 0 for the variance looked
                // defensible, and why it is not: the component reports the variance
                // of the distribution the author named, as the reference pages'
                // formula does, and does so continuously rather than switching to 0
                // at the spread where a square stops being representable
                expect(stateValues.mean, doenetML).eq(Math.exp(logMean));
                for (const value of await current_values(
                    core,
                    resolvePathToNodeIdx,
                    "s",
                )) {
                    expect(value, doenetML).eq(Math.exp(logMean));
                }
                expect(getDiagnosticsByType(core).warnings.length, doenetML).eq(
                    0,
                );
            }
        },
    );

    it(
        "a log-normal that describes no distribution reports NaN moments",
        { tags: ["internal"] },
        async () => {
            // The log-normal's parameters are the gaussian's under another name, so the
            // same values are unusable and for the same reasons.
            for (const doenetML of [
                `<sampleRandomNumbers name="s" type="logNormal" logVariance="-1" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="logNormal" logVariance="Infinity" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="logNormal" logStandardDeviation="Infinity" numSamples="3" />`,
                // kept as written rather than squared and rooted back, so the sign
                // survives to be refused
                `<sampleRandomNumbers name="s" type="logNormal" logStandardDeviation="-2" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="logNormal" logMean="Infinity" numSamples="3" />`,
            ]) {
                const { core } = await createTestCore({ doenetML });
                await expect_nan_distribution(doenetML, 3);

                const warnings = getDiagnosticsByType(core).warnings;
                expect(warnings.length, doenetML).eq(1);
                expect(warnings[0].code, doenetML).eq("doenet-w0165");
            }

            // a log-normal that does describe a distribution is untouched
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="logNormal" logMean="2" logVariance="4" numSamples="3" />`,
            });
            const stateValues = (
                await core.returnAllStateVariables(false, true)
            )[await resolvePathToNodeIdx("s")].stateValues;
            expect(stateValues.logMean).eq(2);
            expect(stateValues.logStandardDeviation).closeTo(2, 1e-10);
            expect(stateValues.logVariance).closeTo(4, 1e-10);
            expect(stateValues.mean).closeTo(Math.exp(4), 1e-10);
            expect(stateValues.variance).closeTo(
                Math.expm1(4) * Math.exp(8),
                1e-4,
            );
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
        },
    );

    it(
        "a normal mixture draws each value from one of its components",
        { tags: ["internal"] },
        async () => {
            // What makes this a mixture rather than a distribution in its own right:
            // every value belongs to one component, so with the components far enough
            // apart the values fall into distinguishable clusters, and each cluster
            // holds its component's share of them.
            const { sampledValues } = sampleFromRandomNumbers({
                type: "normalmixture",
                numSamples: 20000,
                means: [-20, 20],
                standardDeviations: [1, 2],
                weights: [1, 3],
                rng: seedrandom.alea("normalmixture"),
            });

            // ten spreads apart, so no value is plausibly from the other component
            const lower = sampledValues.filter((value) => value < 0);
            const upper = sampledValues.filter((value) => value >= 0);
            expect(lower.length + upper.length).eq(sampledValues.length);

            expect(lower.length / sampledValues.length).closeTo(0.25, 0.02);
            expect(mean(lower)).closeTo(-20, 0.1);
            expect(variance(lower, "uncorrected")).closeTo(1, 0.2);

            expect(upper.length / sampledValues.length).closeTo(0.75, 0.02);
            expect(mean(upper)).closeTo(20, 0.1);
            expect(variance(upper, "uncorrected")).closeTo(4, 0.4);
        },
    );

    it("a single spread or weight stands for every component", async () => {
        // The lists are given either one value per component or one value for all of
        // them, which is also how the defaults --- a spread of 1, and equal weights
        // --- are written. All four spellings below are the same distribution.
        const doenetMLs = [
            `<sampleRandomNumbers name="s" type="normalMixture" means="0 4 8" numSamples="3" />`,
            `<sampleRandomNumbers name="s" type="normalMixture" means="0 4 8" standardDeviations="1" numSamples="3" />`,
            `<sampleRandomNumbers name="s" type="normalMixture" means="0 4 8" weights="2" numSamples="3" />`,
            `<sampleRandomNumbers name="s" type="normalMixture" means="0 4 8" standardDeviations="1 1 1" weights="5 5 5" numSamples="3" />`,
        ];

        for (const doenetML of doenetMLs) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateValues = (
                await core.returnAllStateVariables(false, true)
            )[await resolvePathToNodeIdx("s")].stateValues;

            // 4, and 1 within the components plus (16 + 0 + 16)/3 between them
            expect(stateValues.mean, doenetML).closeTo(4, 1e-10);
            expect(stateValues.variance, doenetML).closeTo(1 + 32 / 3, 1e-10);
            expect(getDiagnosticsByType(core).warnings.length, doenetML).eq(0);
        }
    });

    it("a normal mixture reports its parameters as they were written", async () => {
        // The reported `mean` and `variance` are of the mixture as a whole, so the
        // component parameters are the only description of the parts, and they come
        // back as the author gave them rather than expanded to one value each or
        // scaled to add up to 1.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<sampleRandomNumbers name="s" type="normalMixture" means="-4 6" variances="1 4" weights="1 3" numSamples="3" />`,
        });
        const stateValues = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("s")
        ].stateValues;

        expect(stateValues.means).eqls([-4, 6]);
        expect(stateValues.variances).eqls([1, 4]);
        expect(stateValues.standardDeviations).eqls([1, 2]);
        // as written: the weights are relative, and 1 and 3 are not 0.25 and 0.75
        expect(stateValues.weights).eqls([1, 3]);

        // and the other way round, the pair is derived from the spreads
        const { core: core2, resolvePathToNodeIdx: resolve2 } =
            await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="normalMixture" means="-4 6" standardDeviations="1 2" numSamples="3" />`,
            });
        const stateValues2 = (await core2.returnAllStateVariables(false, true))[
            await resolve2("s")
        ].stateValues;
        expect(stateValues2.standardDeviations).eqls([1, 2]);
        expect(stateValues2.variances).eqls([1, 4]);
        // the default, which stands for every component
        expect(stateValues2.weights).eqls([1]);
    });

    it(
        "a normal mixture with no spread is its component means repeated",
        { tags: ["internal"] },
        async () => {
            // With every spread zero the values are the component means themselves, so
            // the within-component term of the variance drops out and only the spread
            // between the centers is left --- which is exactly 1 for centers of 0 and 2
            // taken half the time each.
            const doenetML = `<sampleRandomNumbers name="s" type="normalMixture" means="0 2" standardDeviations="0" numSamples="20" />`;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const stateValues =
                stateVariables[await resolvePathToNodeIdx("s")].stateValues;

            expect(stateValues.mean).eq(1);
            expect(stateValues.variance).eq(1);
            expect(stateValues.standardDeviation).eq(1);

            for (const value of await current_values(
                core,
                resolvePathToNodeIdx,
                "s",
            )) {
                expect([0, 2].includes(value), `sample ${value}`).eq(true);
            }
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
        },
    );

    it("components sharing a center leave only the spread within them", async () => {
        // The other degenerate direction from the no-spread case above: with every
        // center the same, the between-component term drops out and the variance is
        // the weighted average of the component variances alone --- which is
        // smaller than the widest component's, not larger than it.
        const doenetML = `<sampleRandomNumbers name="s" type="normalMixture" means="0 0" standardDeviations="1 3" numSamples="3" />`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateValues = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("s")
        ].stateValues;

        expect(stateValues.mean).eq(0);
        // (1 + 9)/2, below the second component's 9
        expect(stateValues.variance).eq(5);
        expect(getDiagnosticsByType(core).warnings.length).eq(0);
    });

    it("a component of weight zero is never drawn from", async () => {
        // A weight of zero is a component that contributes nothing, which the
        // moments already say; the sampler has to agree, and a cumulative total
        // compared with `>=` is what makes it agree at a draw of exactly 0.
        const { sampledValues } = sampleFromRandomNumbers({
            type: "normalmixture",
            numSamples: 2000,
            means: [-50, 0, 50],
            standardDeviations: [0, 0, 0],
            weights: [0, 1, 0],
            rng: seedrandom.alea("zero-weight"),
        });

        for (const value of sampledValues) {
            expect(value).eq(0);
        }

        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<sampleRandomNumbers name="s" type="normalMixture" means="-50 0 50" standardDeviations="0" weights="0 1 0" numSamples="3" />`,
        });
        const stateValues = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("s")
        ].stateValues;
        expect(stateValues.mean).eq(0);
        expect(stateValues.variance).eq(0);
    });

    it("a normal mixture's variance survives components far from the origin", async () => {
        // Computed as E[X^2] - E[X]^2, two narrow components a unit apart at 1e8
        // lose the whole answer: both terms are about 1e16, where a double's steps
        // are 2, so their difference is noise rather than the 0.25 the centers are
        // actually spread by. The law of total variance never forms either square.
        const doenetML = `<sampleRandomNumbers name="s" type="normalMixture" means="100000000 100000001" standardDeviations="0" numSamples="3" />`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateValues = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("s")
        ].stateValues;

        expect(stateValues.mean).eq(100000000.5);
        // exactly, not approximately: each center is half a unit from the mean
        expect(stateValues.variance).eq(0.25);
        expect(stateValues.standardDeviation).eq(0.5);
        expect(getDiagnosticsByType(core).warnings.length).eq(0);
    });

    it("a normal mixture's variance survives a wide component of tiny weight", async () => {
        // A spread of 1e200 squares to Infinity on its own, so a component carrying
        // a proportion of 1e-300 would contribute Infinity rather than the 1e100 it
        // is actually worth. Each factor is scaled by the proportion before the
        // second is applied, which keeps both ends in range.
        const doenetML = `<sampleRandomNumbers name="s" type="normalMixture" means="0 0" standardDeviations="1 1e200" weights="1 1e-300" numSamples="3" />`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateValues = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("s")
        ].stateValues;

        expect(stateValues.mean).eq(0);
        expect(stateValues.variance).closeTo(1e100, 1e90);
        expect(getDiagnosticsByType(core).warnings.length).eq(0);
    });

    it(
        "a normal mixture that describes no distribution reports NaN moments",
        { tags: ["internal"] },
        async () => {
            for (const doenetML of [
                // `means` is the only one of the three with no default, and its length
                // is what says how many components there are, so a mixture without it
                // has none at all
                `<sampleRandomNumbers name="s" type="normalMixture" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 Infinity" numSamples="3" />`,
                // a list that is neither one value per component nor a single value
                // standing for all of them fits no mixture the means describe
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" standardDeviations="1 2 3" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" weights="1 2 3" numSamples="3" />`,
                // as for the gaussian, a spread kept as written so its sign survives
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" standardDeviations="1 -2" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" variances="1 -4" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" standardDeviations="1 Infinity" numSamples="3" />`,
                // no component can be chosen when nothing has any weight
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" weights="0 0" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" weights="1 -1" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" weights="1 Infinity" numSamples="3" />`,
                // each weight is finite, but their total is not, which would leave every
                // proportion 0 and no component ever chosen
                `<sampleRandomNumbers name="s" type="normalMixture" means="0 5" weights="1e308 1e308" numSamples="3" />`,
            ]) {
                const { core } = await createTestCore({ doenetML });
                await expect_nan_distribution(doenetML, 3);

                const warnings = getDiagnosticsByType(core).warnings;
                expect(warnings.length, doenetML).eq(1);
                expect(warnings[0].code, doenetML).eq("doenet-w0166");
            }
        },
    );

    it("a mixture of one component is a gaussian", async () => {
        // Nothing stops an author writing one, and it should behave as the
        // distribution it is rather than as a special case to refuse.
        const doenetML = `<sampleRandomNumbers name="s" type="normalMixture" means="7" standardDeviations="3" numSamples="3" />`;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateValues = (await core.returnAllStateVariables(false, true))[
            await resolvePathToNodeIdx("s")
        ].stateValues;

        expect(stateValues.mean).eq(7);
        expect(stateValues.variance).eq(9);
        expect(stateValues.standardDeviation).eq(3);
        expect(getDiagnosticsByType(core).warnings.length).eq(0);
    });

    it(
        "the mixture's parameters and the gaussian's do not reach across types",
        { tags: principle("DIAGNOSTICS-2.8") },
        async () => {
            // The two components share one attribute list, so every type now takes the
            // plural names as well as the singular ones, and a parameter written for the
            // wrong type is accepted and ignored, with a warning saying so (`w0217`,
            // DIAGNOSTICS-2.8), as is `numTrials` on a gaussian. Worth pinning in both directions, because the
            // plural and singular names differ by one letter.
            const gaussian = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="gaussian" mean="3" standardDeviations="2" numSamples="3" />`,
            });
            const gaussianValues = (
                await gaussian.core.returnAllStateVariables(false, true)
            )[await gaussian.resolvePathToNodeIdx("s")].stateValues;

            // the mixture's list is read back as written, and the gaussian keeps its
            // own default spread of 1
            expect(gaussianValues.standardDeviations).eqls([2]);
            expect(gaussianValues.mean).eq(3);
            expect(gaussianValues.variance).eq(1);
            expect(
                getDiagnosticsByType(gaussian.core).warnings.map((w) => [
                    w.code,
                    w.args?.attribute,
                ]),
            ).eqls([["doenet-w0217", "standardDeviations"]]);
            expect(getDiagnosticsByType(gaussian.core).errors.length).eq(0);

            const mixture = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="normalMixture" means="0 10" standardDeviation="7" numSamples="3" />`,
            });
            const mixtureValues = (
                await mixture.core.returnAllStateVariables(false, true)
            )[await mixture.resolvePathToNodeIdx("s")].stateValues;

            // the singular spread is ignored, so each component keeps the default of 1:
            // a within-component 1 plus a between-component 25
            expect(mixtureValues.mean).eq(5);
            expect(mixtureValues.variance).eq(26);
            expect(
                getDiagnosticsByType(mixture.core).warnings.map((w) => [
                    w.code,
                    w.args?.attribute,
                ]),
            ).eqls([["doenet-w0217", "standardDeviation"]]);
            expect(getDiagnosticsByType(mixture.core).errors.length).eq(0);
        },
    );

    it(
        "a sampled normal mixture's parameters follow a reference",
        { tags: ["internal"] },
        async () => {
            // `<sampleRandomNumbers>` freezes nothing, so the same document reports the
            // new distribution --- which is the difference between the two components.
            const doenetML = `
    <mathInput name="ni" prefill="10" />
    <sampleRandomNumbers name="s" type="normalMixture" numSamples="4" means="0 $ni" standardDeviations="0" />
    `;
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");
            expect(stateVariables[componentIdx].stateValues.mean).eq(5);

            await updateMathInputValue({
                latex: "100",
                componentIdx: await resolvePathToNodeIdx("ni"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[componentIdx].stateValues.means).eqls([
                0, 100,
            ]);
            expect(stateVariables[componentIdx].stateValues.mean).eq(50);
            expect(stateVariables[componentIdx].stateValues.variance).eq(2500);

            for (const value of await current_values(
                core,
                resolvePathToNodeIdx,
                "s",
            )) {
                expect([0, 100].includes(value), `sample ${value}`).eq(true);
            }
        },
    );

    it(
        "resampling and reloading keep reporting why the parameters are unusable",
        { tags: ["internal"] },
        async () => {
            // Reusing values rather than drawing them — after a resample, or when saved
            // values are loaded back — takes a branch that never reached the sampler, so
            // the explanation used to disappear while the NaN it explained remained.
            const doenetML = `
    <p><sampleRandomNumbers name="s" type="binomial" numTrials="-1" probability="0.5" numSamples="3" /></p>
    <callAction name="again" target="$s" actionName="resample"><label>Resample</label></callAction>
    `;
            function numExplanations(core: PublicDoenetMLCore) {
                return getDiagnosticsByType(core).warnings.filter(
                    (w) => w.code === "doenet-w0129",
                ).length;
            }

            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(numExplanations(core)).eq(1);

            await callAction({
                core,
                componentIdx: await resolvePathToNodeIdx("again"),
            });
            stateVariables = await core.returnAllStateVariables(false, true);

            // still explained, and still not doubled up
            expect(numExplanations(core)).eq(1);

            // A core accumulates its diagnostics and dedupes them, so the count above
            // would survive the reuse branch reporting nothing at all. A reload starts
            // with none, which is where an unexplained NaN would actually reach an
            // author: the values come back from saved state without the sampler ever
            // being asked for them.
            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            stateVariables = await core.returnAllStateVariables(false, true);

            expect(numExplanations(core)).eq(1);
            for (const replacement of entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("s"),
            )) {
                expect(Number.isNaN(replacement.stateValues.value)).eq(true);
            }
        },
    );

    it(
        "a sampled distribution's exclusions still follow a reference",
        { tags: ["internal"] },
        async () => {
            // The control for the freezing above: `<sampleRandomNumbers>` freezes
            // nothing, so its moments and its values both move to the new exclusion set.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="e" prefill="3" />
    <sampleRandomNumbers name="s" type="discreteUniform" from="1" to="5" exclude="$e" numSamples="6" />
    `,
            });

            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("e"),
                core,
            });

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            // the moments of {1, 2, 3, 4}, which is what excluding 5 leaves
            expect(stateVariables[componentIdx].stateValues.mean).closeTo(
                2.5,
                1e-10,
            );
            expect(stateVariables[componentIdx].stateValues.variance).closeTo(
                1.25,
                1e-10,
            );

            for (const value of await current_values(
                core,
                resolvePathToNodeIdx,
                "s",
            )) {
                expect([1, 2, 3, 4].includes(value), `sample ${value}`).eq(
                    true,
                );
            }
        },
    );

    it(
        "a selected distribution's parameter from an input is an error at load",
        { tags: principle("CHOICES-2.1") },
        async () => {
            // A selected distribution used to freeze the parameters its values
            // came from when an input changed them. What a selection draws from
            // can't come from an input now (D39, CHOICES-2.1), so each of these is an
            // error at load, and nothing is selected. A sampler still follows
            // its parameters (the "sampled" tests here).
            for (const doenetML of [
                `<mathInput name="ni" prefill="10" />
    <selectRandomNumbers name="s" type="normalMixture" numToSelect="4"
        means="0 $ni" standardDeviations="0 $ni" weights="1 $ni" />`,
                `<mathInput name="m" prefill="10" />
    <selectRandomNumbers name="s" type="gaussian" mean="$m" numToSelect="4" />`,
                `<mathInput name="m" prefill="10" />
    <selectRandomNumbers name="s" type="poisson" mean="$m" numToSelect="4" />`,
                `<mathInput name="sd" prefill="2" />
    <selectRandomNumbers name="s" type="gaussian" standardDeviation="$sd" numToSelect="4" />`,
                `<mathInput name="e" prefill="3" />
    <selectRandomNumbers name="s" type="discreteUniform" from="1" to="5" exclude="$e" numToSelect="6" />`,
                `<mathInput name="m" prefill="1" />
    <mathInput name="sd" prefill="0.5" />
    <selectRandomNumbers name="s" type="logNormal" logMean="$m" logStandardDeviation="$sd" numToSelect="4" />`,
                `<mathInput name="n" prefill="10" />
    <selectRandomNumbers name="s" type="binomial" numTrials="$n" probability="0.5" numToSelect="4" />`,
            ]) {
                const { core } = await createTestCore({ doenetML });
                expect(
                    getDiagnosticsByType(core).errors.map((e) => e.code),
                    doenetML,
                ).eqls(["doenet-e0070"]);
            }
        },
    );

    it("a sampled log-normal's parameters follow a reference", async () => {
        // `<sampleRandomNumbers>` freezes nothing, so it follows the reference
        const sampled = await createTestCore({
            doenetML: `
    <mathInput name="m" prefill="1" />
    <sampleRandomNumbers name="s" type="logNormal" logMean="$m" numSamples="4" />
    `,
        });
        await updateMathInputValue({
            latex: "4",
            componentIdx: await sampled.resolvePathToNodeIdx("m"),
            core: sampled.core,
        });
        const sampledStateValues = (
            await sampled.core.returnAllStateVariables(false, true)
        )[await sampled.resolvePathToNodeIdx("s")].stateValues;
        expect(sampledStateValues.logMean).eq(4);
        expect(sampledStateValues.mean).closeTo(Math.exp(4.5), 1e-10);
    });

    it("a sampled distribution's parameters still follow a reference", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="n" prefill="10" />
    <sampleRandomNumbers name="s" type="binomial" numTrials="$n" probability="0.5" numSamples="4" />
    `,
        });
        const componentIdx = await resolvePathToNodeIdx("s");

        await updateMathInputValue({
            latex: "40",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[componentIdx].stateValues.numTrials).eq(40);
        expect(stateVariables[componentIdx].stateValues.mean).closeTo(
            20,
            1e-10,
        );
    });

    it(
        "selectRandomNumbers forwards its diagnostics too",
        { tags: ["internal"] },
        async () => {
            // `<selectRandomNumbers>` defines its own `selectedValues` rather than
            // inheriting `sampledValues`, so it forwards diagnostics by a separate path
            // that the `<sampleRandomNumbers>` cases above never exercise.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<selectRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4" numToSelect="3" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            // it can't select as written, which is an error (D39)
            const warnings = getDiagnosticsByType(core).errors.filter(
                (w) => w.code === "doenet-w0127",
            );
            expect(warnings.length).eq(1);
            expect(warnings[0].args).eqls({
                numTotal: 10,
                numSuccesses: 11,
                numDraws: 4,
            });

            for (const replacement of entriesOrReplacements(
                core,
                stateVariables,
                componentIdx,
            )) {
                expect(Number.isNaN(replacement.stateValues.value)).eq(true);
            }
        },
    );

    it(
        "a fractional or unreadable numSamples does not break the sampler",
        { tags: ["internal"] },
        async () => {
            // `numSamples` is a number rather than an integer, so it can arrive
            // fractional; `Array(1.5)` throws, which would take the whole document down.
            for (const [numSamples, expected] of [
                ["1.5", 2],
                ["2.7", 3],
                ["3", 3],
            ] as [string, number][]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<sampleRandomNumbers name="s" type="binomial" numTrials="4" probability="0.5" numSamples="${numSamples}" />`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const componentIdx = await resolvePathToNodeIdx("s");
                // the count matches what the long-standing loops produce, i.e. the ceiling
                expect(
                    entriesOrReplacements(core, stateVariables, componentIdx)
                        .length,
                    `numSamples="${numSamples}"`,
                ).eq(expected);
            }

            // the same holds on the refusal path, which builds the run of NaN a
            // different way; the `gaussian` case is the one that predates this feature
            for (const parameters of [
                `type="binomial" numTrials="-1" probability="0.5"`,
                `type="gaussian" variance="-1"`,
                `type="logNormal" logVariance="-1"`,
            ]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `<sampleRandomNumbers name="s" ${parameters} numSamples="1.5" />`,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const componentIdx = await resolvePathToNodeIdx("s");
                const values = entriesOrReplacements(
                    core,
                    stateVariables,
                    componentIdx,
                ).map((x) => x.stateValues.value);
                expect(values.length, parameters).eq(2);
                for (const value of values) {
                    expect(Number.isNaN(value)).eq(true);
                }
            }

            // a count under one samples nothing, before and after a `resample`, which
            // reaches the sampler without the `numSamples < 1` short-circuit that
            // `sampledValues` applies
            {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <sampleRandomNumbers name="s" type="binomial" numTrials="4" probability="0.5" numSamples="0.5" />
    <callAction name="again" target="$s" actionName="resample"><label>Resample</label></callAction>
    `,
                });
                const componentIdx = await resolvePathToNodeIdx("s");
                expect(
                    entriesOrReplacements(
                        core,
                        await core.returnAllStateVariables(false, true),
                        componentIdx,
                    ).length,
                ).eq(0);

                await callAction({
                    core,
                    componentIdx: await resolvePathToNodeIdx("again"),
                });

                expect(
                    entriesOrReplacements(
                        core,
                        await core.returnAllStateVariables(false, true),
                        componentIdx,
                    ).length,
                ).eq(0);
            }
        },
    );

    it(
        "a gaussian with an impossible spread reports it",
        { tags: ["internal"] },
        async () => {
            // A supplied `standardDeviation` is kept as written, so a negative one is
            // refused rather than squared back to positive; a negative `variance`
            // reaches the sampler as an impossible spread the same way.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="gaussian" variance="-1" numSamples="3" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            const warnings = getDiagnosticsByType(core).warnings.filter(
                (w) => w.code === "doenet-w0126",
            );
            expect(warnings.length).eq(1);
            expect(warnings[0].args).eqls({ mean: 0, standardDeviation: NaN });

            for (const replacement of entriesOrReplacements(
                core,
                stateVariables,
                componentIdx,
            )) {
                expect(Number.isNaN(replacement.stateValues.value)).eq(true);
            }
        },
    );

    it("valid parameters raise no diagnostics", async () => {
        for (const doenetML of [
            `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="20" numSuccesses="7" numDraws="5" numSamples="4" />`,
            `<sampleRandomNumbers name="s" type="binomial" numTrials="10" probability="0.3" numSamples="4" />`,
            `<sampleRandomNumbers name="s" type="poisson" mean="4" numSamples="4" />`,
            `<selectRandomNumbers name="s" type="poisson" mean="4" numToSelect="4" />`,
            `<sampleRandomNumbers name="s" type="logNormal" logMean="1" logStandardDeviation="0.5" numSamples="4" />`,
            `<selectRandomNumbers name="s" type="logNormal" logMean="1" logVariance="0.25" numToSelect="4" />`,
        ]) {
            const { core } = await createTestCore({ doenetML });
            await core.returnAllStateVariables(false, true);

            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.warnings.length, doenetML).eq(0);
            expect(diagnostics.errors.length, doenetML).eq(0);
        }
    });

    it(
        "parameters below the limit but slow to draw are still sampled, with a notice",
        { tags: ["internal"] },
        async () => {
            // Between the point where a document turns sluggish and the point where it
            // is refused, the samples are drawn as asked and the author is told why the
            // page feels slow — something no other part of the document can tell them.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="binomial" numTrials="2000000" probability="0.5" numSamples="2" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            const warnings = getDiagnosticsByType(core).warnings;
            expect(warnings.length).eq(1);
            expect(warnings[0].code).eq("doenet-w0133");
            expect(warnings[0].args).eqls({
                distribution: "binomial",
                draws: 2000000,
            });

            expect(stateVariables[componentIdx].stateValues.mean).closeTo(
                1000000,
                1e-10,
            );
            for (const replacement of entriesOrReplacements(
                core,
                stateVariables,
                componentIdx,
            )) {
                const value = replacement.stateValues.value;
                expect(Number.isInteger(value)).eq(true);
                expect(value).closeTo(1000000, 20000);
            }
        },
    );

    /** log of "n choose k" */
    function logBinomial(n: number, k: number) {
        let result = 0;
        for (let i = 0; i < k; i++) {
            result += Math.log(n - i) - Math.log(i + 1);
        }
        return result;
    }

    /** exact hypergeometric pmf: C(K, k) * C(N - K, n - k) / C(N, n) */
    function hypergeometricPmf(
        numTotal: number,
        numSuccesses: number,
        numDraws: number,
    ) {
        return (k: number) => {
            // the support runs from max(0, n - (N - K)) to min(n, K); outside it
            // one of the binomial coefficients is zero
            if (
                k < 0 ||
                k > numSuccesses ||
                k > numDraws ||
                numDraws - k > numTotal - numSuccesses
            ) {
                return 0;
            }
            return Math.exp(
                logBinomial(numSuccesses, k) +
                    logBinomial(numTotal - numSuccesses, numDraws - k) -
                    logBinomial(numTotal, numDraws),
            );
        };
    }

    /** exact binomial pmf: C(n, k) * p^k * (1 - p)^(n - k) */
    function binomialPmf(numTrials: number, probability: number) {
        return (k: number) => {
            if (k < 0 || k > numTrials) {
                return 0;
            }
            // the k = 0 and k = numTrials terms are skipped rather than
            // evaluated, so that probability 0 or 1 gives 0 rather than NaN
            let logProbability = logBinomial(numTrials, k);
            if (k > 0) {
                logProbability += k * Math.log(probability);
            }
            if (k < numTrials) {
                logProbability += (numTrials - k) * Math.log(1 - probability);
            }
            return Math.exp(logProbability);
        };
    }

    /** exact Poisson pmf: e^(-mean) * mean^k / k! */
    function poissonPmf(mean: number) {
        return (k: number) => {
            if (k < 0) {
                return 0;
            }
            let logProbability = -mean;
            for (let i = 1; i <= k; i++) {
                logProbability += Math.log(mean) - Math.log(i);
            }
            return Math.exp(logProbability);
        };
    }

    /**
     * Draw many variates from `sample` and compare the frequency of each outcome
     * with its exact probability. Matching the pmf outcome by outcome is a much
     * stronger check than matching a mean and a variance, which any number of
     * wrong distributions could also do.
     */
    function check_against_pmf({
        label,
        sample,
        pmf,
        trials = 100000,
        allowedDeviation = 0.01,
    }: {
        label: string;
        sample: () => number;
        pmf: (k: number) => number;
        trials?: number;
        allowedDeviation?: number;
    }) {
        const observed = new Map<number, number>();
        let brokenInvariant: string | null = null;

        for (let i = 0; i < trials; i++) {
            const value = sample();

            // Checked with plain conditionals rather than expect() so the
            // assertion machinery doesn't dominate a 100k-iteration loop.
            if (
                brokenInvariant === null &&
                (!Number.isInteger(value) || !(pmf(value) > 0))
            ) {
                brokenInvariant = `${label} produced ${value}, which is outside its support`;
            }

            observed.set(value, (observed.get(value) ?? 0) + 1);
        }

        expect(brokenInvariant).eq(null);

        let massObserved = 0;
        let worstDeviation = 0;
        for (const [value, count] of observed) {
            const exact = pmf(value);
            worstDeviation = Math.max(
                worstDeviation,
                Math.abs(count / trials - exact),
            );
            massObserved += exact;
        }

        expect(worstDeviation, `worst pmf deviation for ${label}`).lessThan(
            allowedDeviation,
        );
        // Every outcome seen carries real probability (checked above) and together
        // they account for essentially all of it, so no part of the support was
        // systematically missed. Outcomes rarer than about 1e-5 can legitimately
        // go unseen in 100k trials, hence the 1e-4 slack.
        expect(
            massObserved,
            `probability mass covered by ${label}`,
        ).greaterThan(1 - 1e-4);
    }

    // The first four cases cover every combination of the two symmetries the
    // sampler uses to keep its loop short: drawing the items left behind instead
    // of the items taken, and counting failures instead of successes. The last
    // two pin down degenerate populations.
    const hypergeometricCases: [number, number, number][] = [
        [20, 7, 5], // few draws, few successes: no substitution
        [20, 7, 16], // many draws: the left-behind items are drawn instead
        [20, 15, 5], // many successes: failures are counted instead
        [20, 15, 16], // both substitutions at once
        [10, 0, 4], // a population with no successes
        [1, 1, 1], // a population of one item
    ];

    for (const [numTotal, numSuccesses, numDraws] of hypergeometricCases) {
        it(
            `hypergeometric pmf for numTotal=${numTotal}, numSuccesses=${numSuccesses}, numDraws=${numDraws}`,
            { tags: ["internal"] },
            () => {
                const rng = seedrandom.alea(
                    `hyper-${numTotal}-${numSuccesses}-${numDraws}`,
                );
                check_against_pmf({
                    label: `hypergeometric(${numTotal}, ${numSuccesses}, ${numDraws})`,
                    sample: () =>
                        sampleHypergeometric({
                            numTotal,
                            numSuccesses,
                            numDraws,
                            rng,
                        }),
                    pmf: hypergeometricPmf(numTotal, numSuccesses, numDraws),
                });
            },
        );
    }

    const binomialCases: [number, number][] = [
        [10, 0.3],
        [1, 0.5], // a single fair trial, the default parameters
        [5, 0.9], // heavily skewed toward success
        [0, 0.5], // no trials at all
    ];

    for (const [numTrials, probability] of binomialCases) {
        it(
            `binomial pmf for numTrials=${numTrials}, probability=${probability}`,
            { tags: ["internal"] },
            () => {
                const rng = seedrandom.alea(
                    `binom-${numTrials}-${probability}`,
                );
                check_against_pmf({
                    label: `binomial(${numTrials}, ${probability})`,
                    sample: () =>
                        sampleBinomial({ numTrials, probability, rng }),
                    pmf: binomialPmf(numTrials, probability),
                });
            },
        );
    }

    // named poissonMean rather than mean so as not to shadow the mathjs `mean`
    for (const poissonMean of [4, 0.5, 0]) {
        it(
            `poisson pmf for mean=${poissonMean}`,
            { tags: ["internal"] },
            () => {
                const rng = seedrandom.alea(`pois-${poissonMean}`);
                check_against_pmf({
                    label: `poisson(${poissonMean})`,
                    sample: () => samplePoisson({ mean: poissonMean, rng }),
                    pmf: poissonPmf(poissonMean),
                });
            },
        );
    }

    it(
        "poisson stays centered for a mean too large for e^(-mean)",
        { tags: ["internal"] },
        () => {
            // e^(-1000) underflows to 0, so a sampler that multiplied uniforms until
            // the product dropped below it would stall around 745 whatever the mean.
            // Enumerating the pmf out here is impractical, so check the moments: the
            // standard deviation is about 32, and over 5000 draws the sample mean has
            // a standard error of about 0.45.
            const rng = seedrandom.alea("pois-1000");
            const values = Array.from({ length: 5000 }, () =>
                samplePoisson({ mean: 1000, rng }),
            );

            expect(mean(values), "sample mean").closeTo(1000, 3);
            expect(variance(values), "sample variance").closeTo(1000, 100);
        },
    );

    it(
        "hypergeometric, 5 draws from 20 items with 7 successes",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="hypergeometric" numTotal="20" numSuccesses="7" numDraws="5" numToSelect="20" />`,
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="20" numSuccesses="7" numDraws="5" numSamples="20" />`,
            ];

            // mean = n*K/N; variance = n*(K/N)*((N-K)/N)*(N-n)/(N-1)
            const expectedMean = (5 * 7) / 20;
            const expectedVariance = (5 * (7 / 20) * (13 / 20) * 15) / 19;

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 20,
                    numRepetitions: 10,
                    validValues: [0, 1, 2, 3, 4, 5],
                    allowedMeanMid: expectedMean,
                    allowedMeanSpread: 0.1,
                    allowedVarianceMid: expectedVariance,
                    allowedVarianceSpread: 0.15,
                    expectedMean,
                    expectedVariance,
                });
            }
        },
    );

    // The shape of this distribution is already pinned down exactly by the pmf
    // tests above; what is checked here is that the component reports the right
    // moments and stays inside the support when the population is lopsided.
    it(
        "hypergeometric, drawing most of a mostly-successful population",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="20" numSuccesses="15" numDraws="16" numSamples="20" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            expect(stateVariables[componentIdx].stateValues.mean).closeTo(
                (16 * 15) / 20,
                1e-10,
            );
            expect(stateVariables[componentIdx].stateValues.variance).closeTo(
                (16 * (15 / 20) * (5 / 20) * 4) / 19,
                1e-10,
            );

            // support is max(0, n - (N - K)) to min(n, K), i.e. 11 to 15
            for (let value of await current_values(
                core,
                resolvePathToNodeIdx,
                "s",
            )) {
                expect(value).gte(11);
                expect(value).lte(15);
            }
        },
    );

    it(
        "degenerate hypergeometric parameters",
        { tags: ["internal"] },
        async () => {
            // drawing the whole population always yields every success
            expect(
                await get_sampled_values(
                    `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="10" numSamples="5" />`,
                    "s",
                ),
            ).eqls([4, 4, 4, 4, 4]);

            // drawing nothing always yields no successes
            expect(
                await get_sampled_values(
                    `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="0" numSamples="5" />`,
                    "s",
                ),
            ).eqls([0, 0, 0, 0, 0]);

            // a population with no successes yields no successes
            expect(
                await get_sampled_values(
                    `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="0" numDraws="4" numSamples="5" />`,
                    "s",
                ),
            ).eqls([0, 0, 0, 0, 0]);

            // a population that is all successes yields all successes
            expect(
                await get_sampled_values(
                    `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="10" numDraws="4" numSamples="5" />`,
                    "s",
                ),
            ).eqls([4, 4, 4, 4, 4]);
        },
    );

    it(
        "a one-item hypergeometric population has zero variance",
        { tags: ["internal"] },
        async () => {
            // the finite population correction divides by numTotal - 1, but with a
            // single item the draw is determined, so the variance is 0 rather than NaN
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="1" numSuccesses="1" numDraws="1" numSamples="3" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            expect(stateVariables[componentIdx].stateValues.mean).closeTo(
                1,
                1e-10,
            );
            expect(stateVariables[componentIdx].stateValues.variance).closeTo(
                0,
                1e-10,
            );
            expect(
                stateVariables[componentIdx].stateValues.standardDeviation,
            ).closeTo(0, 1e-10);

            expect(await current_values(core, resolvePathToNodeIdx, "s")).eqls([
                1, 1, 1,
            ]);
        },
    );

    it(
        "invalid hypergeometric parameters give NaN",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                // unspecified population
                `<sampleRandomNumbers name="s" type="hypergeometric" numSamples="3" />`,
                // more successes than items
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="11" numDraws="4" numSamples="3" />`,
                // more draws than items
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="4" numDraws="11" numSamples="3" />`,
                // negative count
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10" numSuccesses="-1" numDraws="4" numSamples="3" />`,
                // non-integer count
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="10.5" numSuccesses="4" numDraws="4" numSamples="3" />`,
                // an empty population has no distribution to report
                `<sampleRandomNumbers name="s" type="hypergeometric" numTotal="0" numSuccesses="0" numDraws="0" numSamples="3" />`,
            ];

            for (let doenetML of doenetMLs) {
                await expect_nan_distribution(doenetML, 3);
            }
        },
    );

    it(
        "binomial, 10 trials with probability 0.3",
        { tags: ["internal"] },
        async () => {
            const doenetMLs = [
                `<selectRandomNumbers name="s" type="binomial" numTrials="10" probability="0.3" numToSelect="20" />`,
                `<sampleRandomNumbers name="s" type="binomial" numTrials="10" probability="0.3" numSamples="20" />`,
            ];

            for (let doenetML of doenetMLs) {
                await test_combined_statistics({
                    doenetML,
                    name: "s",
                    numSamplesPerComponent: 20,
                    numRepetitions: 10,
                    validValues: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
                    allowedMeanMid: 3,
                    allowedMeanSpread: 0.15,
                    allowedVarianceMid: 2.1,
                    allowedVarianceSpread: 0.3,
                    expectedMean: 3,
                    expectedVariance: 2.1,
                });
            }
        },
    );

    it(
        "binomial defaults to a single fair trial",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<sampleRandomNumbers name="s" type="binomial" numSamples="20" />`,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const componentIdx = await resolvePathToNodeIdx("s");

            expect(stateVariables[componentIdx].stateValues.mean).closeTo(
                0.5,
                1e-10,
            );
            expect(stateVariables[componentIdx].stateValues.variance).closeTo(
                0.25,
                1e-10,
            );

            for (let replacement of entriesOrReplacements(
                core,
                stateVariables,
                componentIdx,
            )) {
                const value = replacement.stateValues.value;
                expect([0, 1].includes(value)).eq(true);
            }
        },
    );

    it(
        "degenerate and invalid binomial parameters",
        { tags: ["internal"] },
        async () => {
            // probability 0 never succeeds, probability 1 always succeeds
            expect(
                await get_sampled_values(
                    `<sampleRandomNumbers name="s" type="binomial" numTrials="6" probability="0" numSamples="4" />`,
                    "s",
                ),
            ).eqls([0, 0, 0, 0]);

            expect(
                await get_sampled_values(
                    `<sampleRandomNumbers name="s" type="binomial" numTrials="6" probability="1" numSamples="4" />`,
                    "s",
                ),
            ).eqls([6, 6, 6, 6]);

            expect(
                await get_sampled_values(
                    `<sampleRandomNumbers name="s" type="binomial" numTrials="0" probability="0.5" numSamples="4" />`,
                    "s",
                ),
            ).eqls([0, 0, 0, 0]);

            for (let doenetML of [
                `<sampleRandomNumbers name="s" type="binomial" numTrials="6" probability="1.5" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="binomial" numTrials="6" probability="-0.5" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="binomial" numTrials="6.5" probability="0.5" numSamples="3" />`,
                `<sampleRandomNumbers name="s" type="binomial" numTrials="-1" probability="0.5" numSamples="3" />`,
            ]) {
                await expect_nan_distribution(doenetML, 3);
            }
        },
    );

    it("poisson with mean 4", { tags: ["internal"] }, async () => {
        const doenetMLs = [
            `<selectRandomNumbers name="s" type="poisson" mean="4" numToSelect="20" />`,
            `<sampleRandomNumbers name="s" type="poisson" mean="4" numSamples="20" />`,
        ];

        // The support is unbounded, but with mean 4 the chance of exceeding 30
        // is below 10^(-16), so this doubles as an integrality check.
        const validValues = [...Array(31).keys()];

        for (let doenetML of doenetMLs) {
            await test_combined_statistics({
                doenetML,
                name: "s",
                numSamplesPerComponent: 20,
                numRepetitions: 10,
                validValues,
                allowedMeanMid: 4,
                allowedMeanSpread: 0.2,
                allowedVarianceMid: 4,
                allowedVarianceSpread: 0.5,
                expectedMean: 4,
                expectedVariance: 4,
            });
        }
    });

    it("an unspecified mean takes the default of its own distribution", async () => {
        // The `mean` attribute declares no default, because the two distributions
        // that use it do not share one — declaring either would publish a wrong
        // default to the editor and the reference docs for the other.
        async function reported_mean(doenetML: string) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("s")].stateValues
                .mean;
        }

        expect(
            await reported_mean(
                `<sampleRandomNumbers name="s" type="gaussian" numSamples="3" />`,
            ),
        ).closeTo(0, 1e-10);

        expect(
            await reported_mean(
                `<sampleRandomNumbers name="s" type="poisson" numSamples="3" />`,
            ),
        ).closeTo(1, 1e-10);

        // an explicit zero is still an explicit zero, not "unspecified" — a poisson
        // written that way is degenerate, which is the author's business
        expect(
            await reported_mean(
                `<sampleRandomNumbers name="s" type="poisson" mean="0" numSamples="3" />`,
            ),
        ).closeTo(0, 1e-10);

        expect(
            await reported_mean(
                `<sampleRandomNumbers name="s" type="gaussian" mean="0" numSamples="3" />`,
            ),
        ).closeTo(0, 1e-10);
    });

    it("poisson mean defaults to 1, not to the shared default of 0", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `<sampleRandomNumbers name="s" type="poisson" numSamples="20" />`,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const componentIdx = await resolvePathToNodeIdx("s");

        expect(stateVariables[componentIdx].stateValues.mean).closeTo(1, 1e-10);
        expect(stateVariables[componentIdx].stateValues.variance).closeTo(
            1,
            1e-10,
        );
        expect(
            stateVariables[componentIdx].stateValues.standardDeviation,
        ).closeTo(1, 1e-10);
    });

    it(
        "degenerate and invalid poisson parameters",
        { tags: ["internal"] },
        async () => {
            // a Poisson distribution with mean 0 is deterministic
            expect(
                await get_sampled_values(
                    `<sampleRandomNumbers name="s" type="poisson" mean="0" numSamples="4" />`,
                    "s",
                ),
            ).eqls([0, 0, 0, 0]);

            await expect_nan_distribution(
                `<sampleRandomNumbers name="s" type="poisson" mean="-1" numSamples="3" />`,
                3,
            );
        },
    );

    it(
        "resample the discrete distributions",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p><sampleRandomNumbers name="hyper" type="hypergeometric" numTotal="50" numSuccesses="25" numDraws="20" numSamples="20" /></p>
    <p><sampleRandomNumbers name="binom" type="binomial" numTrials="20" probability="0.5" numSamples="20" /></p>
    <p><sampleRandomNumbers name="pois" type="poisson" mean="10" numSamples="20" /></p>

    <callAction name="resampleHyper" target="$hyper" actionName="resample"><label>Resample</label></callAction>
    <callAction name="resampleBinom" target="$binom" actionName="resample"><label>Resample</label></callAction>
    <callAction name="resamplePois" target="$pois" actionName="resample"><label>Resample</label></callAction>
    `,
            });

            for (let [name, button] of [
                ["hyper", "resampleHyper"],
                ["binom", "resampleBinom"],
                ["pois", "resamplePois"],
            ]) {
                const before = await current_values(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(before.length).eq(20);

                await callAction({
                    core,
                    componentIdx: await resolvePathToNodeIdx(button),
                });

                const after = await current_values(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(after.length).eq(20);
                // 20 samples from these distributions repeating exactly is
                // vanishingly unlikely, so the values must have changed
                expect(after).not.eqls(before);
                for (let value of after) {
                    expect(Number.isInteger(value)).eq(true);
                }
            }
        },
    );

    it(
        "resample the continuous distributions",
        { tags: ["internal"] },
        async () => {
            // `resample` assembles its own argument list rather than reusing the one
            // `sampledValues` was computed from, so every distribution's parameters
            // have to be named there as well; one left out reaches the sampler as
            // `undefined` and the whole draw comes back NaN.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p><sampleRandomNumbers name="gauss" type="gaussian" mean="10" standardDeviation="2" numSamples="20" /></p>
    <p><sampleRandomNumbers name="logn" type="logNormal" logMean="3" logStandardDeviation="0.5" numSamples="20" /></p>

    <callAction name="resampleGauss" target="$gauss" actionName="resample"><label>Resample</label></callAction>
    <callAction name="resampleLogN" target="$logn" actionName="resample"><label>Resample</label></callAction>
    `,
            });

            for (let [name, button, positive] of [
                ["gauss", "resampleGauss", false],
                ["logn", "resampleLogN", true],
            ] as [string, string, boolean][]) {
                const before = await current_values(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(before.length, name).eq(20);

                await callAction({
                    core,
                    componentIdx: await resolvePathToNodeIdx(button),
                });

                const after = await current_values(
                    core,
                    resolvePathToNodeIdx,
                    name,
                );
                expect(after.length, name).eq(20);
                // 20 continuous samples repeating exactly is vanishingly unlikely,
                // so the values must have changed
                expect(after, name).not.eqls(before);
                for (let value of after) {
                    expect(Number.isFinite(value), name).eq(true);
                    if (positive) {
                        expect(value > 0, name).eq(true);
                    }
                }
            }

            expect(getDiagnosticsByType(core).warnings.length).eq(0);
        },
    );

    it(
        "selectRandomNumbers has no resample action",
        { tags: ["internal"] },
        async () => {
            // A selection is made once and is the variant's, so `resample` is not
            // an action `<selectRandomNumbers>` offers. Asking for it anyway used
            // to reach `<sampleRandomNumbers>`'s action, which writes a state
            // variable this component does not have: the button threw a stack
            // trace into the console and told the author nothing. Now it warns.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p><selectRandomNumbers name="s" type="gaussian" mean="3" standardDeviation="1" numToSelect="5" /></p>
    <callAction name="again" target="$s" actionName="resample"><label>Resample</label></callAction>
    <number name="n">1</number>
    <updateValue name="bump" target="$n" newValue="$n+1"><label>Bump</label></updateValue>
    `,
            });

            const before = await current_values(
                core,
                resolvePathToNodeIdx,
                "s",
            );
            expect(before.length).eq(5);

            await callAction({
                core,
                componentIdx: await resolvePathToNodeIdx("again"),
            });

            expect(await current_values(core, resolvePathToNodeIdx, "s")).eqls(
                before,
            );

            const warnings = getDiagnosticsByType(core).warnings;
            expect(warnings.length).eq(1);
            expect(warnings[0].message).contain("Cannot call resample");
            expect(warnings[0].message).contain("$s");

            // the page is still live: an unrelated update afterwards takes effect
            await updateValue({
                core,
                componentIdx: await resolvePathToNodeIdx("bump"),
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("n")].stateValues
                    .value,
            ).eq(2);
        },
    );

    it("actions sharing a trigger with an unavailable resample still run", async () => {
        // The throw used to abandon everything the same button was still
        // going to do: the rest of a `<triggerSet>` and anything chained with
        // `triggerWith` never ran. An unavailable action is now reported and
        // stepped over, so the siblings are unaffected.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <selectRandomNumbers name="s" from="1" to="10" numToSelect="3" />
    <number name="inSet">1</number>
    <number name="chained">1</number>
    <triggerSet name="ts"><label>Go</label>
      <callAction name="again" target="$s" actionName="resample" />
      <updateValue name="alongside" target="$inSet" newValue="5" />
    </triggerSet>
    <updateValue name="after" target="$chained" newValue="7" triggerWith="$again" />
    `,
        });

        await triggerActions({
            core,
            componentIdx: await resolvePathToNodeIdx("ts"),
        });

        const warnings = getDiagnosticsByType(core).warnings;
        expect(warnings.length).eq(1);
        expect(warnings[0].message).contain("Cannot call resample");

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("inSet")].stateValues
                .value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("chained")].stateValues
                .value,
        ).eq(7);
    });

    it(
        "same discrete samples for given variant if variantDeterminesSeed",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <sampleRandomNumbers name="hyper" type="hypergeometric" numTotal="50" numSuccesses="25" numDraws="20" numSamples="10" variantDeterminesSeed />
    <sampleRandomNumbers name="binom" type="binomial" numTrials="20" probability="0.3" numSamples="10" variantDeterminesSeed />
    <sampleRandomNumbers name="pois" type="poisson" mean="6" numSamples="10" variantDeterminesSeed />
    `;

            async function values_for_variant(requestedVariantIndex: number) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                    requestedVariantIndex,
                });
                const result: Record<string, number[]> = {};
                for (let name of ["hyper", "binom", "pois"]) {
                    result[name] = await current_values(
                        core,
                        resolvePathToNodeIdx,
                        name,
                    );
                }
                return result;
            }

            const first = await values_for_variant(1);
            const firstAgain = await values_for_variant(1);
            const second = await values_for_variant(2);

            expect(firstAgain).eqls(first);
            expect(second).not.eqls(first);
        },
    );

    it("asList", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="p1"><selectRandomNumbers name="s" from="175" to="205" numToSelect="5" /></p>
    <p name="p2"><selectRandomNumbers extend="$s" name="s2" asList="false" /></p>
    <p name="p3"><sampleRandomNumbers name="s3" from="175" to="205" numSamples="5" /></p>
    <p name="p4"><sampleRandomNumbers extend="$s3" name="s4" asList="false" /></p>
    `,
        });

        let results: number[] = [];
        let results2: number[] = [];

        let stateVariables = await core.returnAllStateVariables(false, true);

        results.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s[1]",
                )
            ).stateValues.value,
        );
        results.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s[2]",
                )
            ).stateValues.value,
        );
        results.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s[3]",
                )
            ).stateValues.value,
        );
        results.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s[4]",
                )
            ).stateValues.value,
        );
        results.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s[5]",
                )
            ).stateValues.value,
        );
        results2.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s3[1]",
                )
            ).stateValues.value,
        );
        results2.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s3[2]",
                )
            ).stateValues.value,
        );
        results2.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s3[3]",
                )
            ).stateValues.value,
        );
        results2.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s3[4]",
                )
            ).stateValues.value,
        );
        results2.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "s3[5]",
                )
            ).stateValues.value,
        );

        for (let num of results) {
            expect(num).gte(175).lte(205);
        }
        for (let num of results2) {
            expect(num).gte(175).lte(205);
        }

        let roundedResults = results.map((x) => Math.round(x * 100) / 100);
        expect(
            stateVariables[await resolvePathToNodeIdx("p1")].stateValues.text,
        ).eq(roundedResults.join(", "));
        expect(
            stateVariables[await resolvePathToNodeIdx("p2")].stateValues.text,
        ).eq(roundedResults.join(""));
        let roundedResults2 = results2.map((x) => Math.round(x * 100) / 100);
        expect(
            stateVariables[await resolvePathToNodeIdx("p3")].stateValues.text,
        ).eq(roundedResults2.join(", "));
        expect(
            stateVariables[await resolvePathToNodeIdx("p4")].stateValues.text,
        ).eq(roundedResults2.join(""));
    });

    it(
        "numToSelect and the range from an input are an error at load",
        { tags: principle("CHOICES-2.1") },
        async () => {
            // What a selection chooses from can't come from an input (D39,
            // CHOICES-2.1): an error at load in every variant, and nothing is selected.
            const { core } = await createTestCore({
                doenetML: `
    <mathInput prefill="20" name="numToSelect"/>
    <mathInput prefill="10" name="maxNum"/>
    <p>
    <selectRandomNumbers name="sample1" to="$maxNum" numToSelect="$numToSelect" />
    </p>

    <mathInput prefill="10" name="numToSelect2"/>
    <mathInput prefill="4" name="maxNum2"/>
    <p>
    <selectRandomNumbers type="discreteUniform" name="sample2" to="$maxNum2" numToSelect="$numToSelect2" />
    </p>
    `,
            });
            expect(getDiagnosticsByType(core).errors.map((e) => e.code)).eqls([
                "doenet-e0070",
                "doenet-e0070",
            ]);
        },
    );

    it(
        "sampled number does change dynamically",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput prefill="50" name="numSamples"/>
    <mathInput prefill="10" name="maxNum"/>
    <p>
    <sampleRandomNumbers name="sample1" to="$maxNum" numSamples="$numSamples" />
    </p>

    <mathInput prefill="180" name="numSamples2"/>
    <mathInput prefill="4" name="standardDeviation"/>
    <p>
    <sampleRandomNumbers type="gaussian" name="sample2" standardDeviation="$standardDeviation" numSamples="$numSamples2" />
    </p>
    `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let sample1replacements = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("sample1"),
            );
            let sample2replacements = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("sample2"),
            );
            expect(sample1replacements.length).eq(50);
            expect(sample2replacements.length).eq(180);
            let sample1numbers = sample1replacements.map(
                (x) => x.stateValues.value,
            );
            let sample2numbers = sample2replacements.map(
                (x) => x.stateValues.value,
            );

            for (let num of sample1numbers) {
                expect(num).gte(0);
                expect(num).lt(10);
            }

            expect(mean(sample1numbers)).closeTo(5, 2);
            expect(variance(sample1numbers, "uncorrected")).closeTo(
                10 ** 2 / 12,
                4,
            );

            expect(mean(sample2numbers)).closeTo(0, 1.5);
            expect(variance(sample2numbers, "uncorrected")).closeTo(16, 8);

            // Get new samples when change number of samples
            await updateMathInputValue({
                latex: "70",
                componentIdx: await resolvePathToNodeIdx("numSamples"),
                core,
            });
            await updateMathInputValue({
                latex: "160",
                componentIdx: await resolvePathToNodeIdx("numSamples2"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            let sample1numbersb = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("sample1"),
            ).map((x) => x.stateValues.value);
            let sample2numbersb = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("sample2"),
            ).map((x) => x.stateValues.value);
            expect(sample1numbersb.length).eq(70);
            expect(sample2numbersb.length).eq(160);

            for (let num of sample1numbersb) {
                expect(num).gte(0);
                expect(num).lt(10);
            }

            expect(mean(sample1numbersb)).closeTo(5, 2);
            expect(variance(sample1numbersb, "uncorrected")).closeTo(
                10 ** 2 / 12,
                4,
            );

            expect(mean(sample2numbersb)).closeTo(0, 1.5);
            expect(variance(sample2numbersb, "uncorrected")).closeTo(16, 8);

            for (let ind = 0; ind < 10; ind++) {
                expect(sample1numbersb[ind]).not.eq(sample1numbers[ind]);
            }
            for (let ind = 0; ind < 10; ind++) {
                expect(sample2numbersb[ind]).not.eq(sample2numbers[ind]);
            }

            // Get new samples when sample parameters
            await updateMathInputValue({
                latex: "4",
                componentIdx: await resolvePathToNodeIdx("maxNum"),
                core,
            });
            await updateMathInputValue({
                latex: "18",
                componentIdx: await resolvePathToNodeIdx("standardDeviation"),
                core,
            });

            stateVariables = await core.returnAllStateVariables(false, true);
            let sample1numbersc = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("sample1"),
            ).map((x) => x.stateValues.value);
            let sample2numbersc = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("sample2"),
            ).map((x) => x.stateValues.value);
            expect(sample1numbersc.length).eq(70);
            expect(sample2numbersc.length).eq(160);

            for (let num of sample1numbersc) {
                expect(num).gte(0);
                expect(num).lt(4);
            }
            expect(mean(sample1numbersc)).closeTo(2, 1);
            expect(variance(sample1numbersc, "uncorrected")).closeTo(
                4 ** 2 / 12,
                1,
            );

            expect(mean(sample2numbersc)).closeTo(0, 6);
            expect(variance(sample2numbersc, "uncorrected")).closeTo(
                18 ** 2,
                150,
            );

            for (let ind = 0; ind < 10; ind++) {
                expect(sample1numbersc[ind]).not.eq(sample1numbersb[ind]);
            }
            for (let ind = 0; ind < 10; ind++) {
                expect(sample2numbersc[ind]).not.eq(sample2numbersb[ind]);
            }
        },
    );

    async function test_no_resample(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        async function check_sampled_numbers(sampledNumbers: number[]) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(
                childrenAsPresented(
                    core,
                    stateVariables,
                    await resolvePathToNodeIdx("p1"),
                ).map((child) => child.stateValues.value),
            ).eqls(sampledNumbers);

            expect(
                childrenAsPresented(
                    core,
                    stateVariables,
                    await resolvePathToNodeIdx("p2"),
                ).map((child) => child.stateValues.value),
            ).eqls(sampledNumbers);

            expect(
                childrenAsPresented(
                    core,
                    stateVariables,
                    await resolvePathToNodeIdx("p3"),
                ).map((child) => child.stateValues.value),
            ).eqls(sampledNumbers);

            expect(
                childrenAsPresented(
                    core,
                    stateVariables,
                    await resolvePathToNodeIdx("p4"),
                ).map((child) => child.stateValues.value),
            ).eqls(sampledNumbers);

            expect(
                childrenAsPresented(
                    core,
                    stateVariables,
                    await resolvePathToNodeIdx("p5"),
                ).map((child) => child.stateValues.value),
            ).eqls(sampledNumbers);

            expect(
                childrenAsPresented(
                    core,
                    stateVariables,
                    await resolvePathToNodeIdx("p6"),
                ).map((child) => child.stateValues.value),
            ).eqls(sampledNumbers);
        }

        let sampledNumbers: number[] = [];

        // initially nothing
        await check_sampled_numbers([]);

        // sample one variable
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        sampledNumbers.push(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "repeat1[1].n[1]",
                )
            ).stateValues.value,
        );
        await check_sampled_numbers(sampledNumbers);

        // go back to nothing
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await check_sampled_numbers([]);

        // get same number back
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await check_sampled_numbers(sampledNumbers);

        // get two more samples
        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        let n1 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[1].n[1]",
            )
        ).stateValues.value;
        let n2 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[2].n[1]",
            )
        ).stateValues.value;
        let n3 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[3].n[1]",
            )
        ).stateValues.value;
        expect(n1).eq(sampledNumbers[0]);
        sampledNumbers.push(n2);
        sampledNumbers.push(n3);
        await check_sampled_numbers(sampledNumbers);

        // go back to nothing
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await check_sampled_numbers([]);

        // get first two numbers back
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await check_sampled_numbers(sampledNumbers.slice(0, 2));

        // get six total samples
        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        n1 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[1].n[1]",
            )
        ).stateValues.value;
        n2 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[2].n[1]",
            )
        ).stateValues.value;
        n3 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[3].n[1]",
            )
        ).stateValues.value;
        let n4 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[4].n[1]",
            )
        ).stateValues.value;
        let n5 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[5].n[1]",
            )
        ).stateValues.value;
        let n6 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "repeat1[6].n[1]",
            )
        ).stateValues.value;
        expect(n1).eq(sampledNumbers[0]);
        expect(n2).eq(sampledNumbers[1]);
        expect(n3).eq(sampledNumbers[2]);
        sampledNumbers.push(n4);
        sampledNumbers.push(n5);
        sampledNumbers.push(n6);
        await check_sampled_numbers(sampledNumbers);

        // go back to nothing
        await updateMathInputValue({
            latex: "0",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await check_sampled_numbers([]);

        // get all six back
        await updateMathInputValue({
            latex: "6",
            componentIdx: await resolvePathToNodeIdx("mi1"),
            core,
        });
        await check_sampled_numbers(sampledNumbers);
    }

    it(
        "select doesn't resample in dynamic repeat",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    How many numbers do you want? <mathInput name="mi1" />
    <setup>
        <sequence name="seq" length="$mi1" />
    </setup>
    <p name="p1"><repeat for="$seq" name="repeat1">
      <selectRandomNumbers name="n" />
    </repeat></p>
    
    <p name="p2">$repeat1</p>

    <p extend="$p1" name="p3" />
    <p extend="$p2" name="p4" />

    <p extend="$p3" name="p5" />
    <p extend="$p4" name="p6" />
    `,
            });

            await test_no_resample(core, resolvePathToNodeIdx);
        },
    );

    it(
        "random number doesn't resample in dynamic repeat",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    How many numbers do you want? <mathInput name="mi1" />
    <setup>
        <sequence name="seq" length="$mi1" />
    </setup>
    <p name="p1"><repeat for="$seq" name="repeat1">
      <sampleRandomNumbers name="n" />
    </repeat></p>
    
    <p name="p2">$repeat1</p>

    <p extend="$p1" name="p3" />
    <p extend="$p2" name="p4" />

    <p extend="$p3" name="p5" />
    <p extend="$p4" name="p6" />
    `,
            });

            await test_no_resample(core, resolvePathToNodeIdx);
        },
    );

    it(
        "numToSelect from selectFromSequence",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p>n1 = <selectFromSequence from="1" to="5" name="n1" /></p>
    <p>nums = <selectRandomNumbers name="nums1" from="1" to="10" numToSelect="$n1" displayDigits="10" /></p>
    <p name="p1">a1=$nums1[1], b1=$nums1[2], c1=$nums1[3], d1=$nums1[4], e1=$nums1[5]</p>

    <p>n2 = <selectFromSequence from="1" to="5" name="n2" /></p>
    <p>nums = <selectRandomNumbers name="nums2" from="1" to="10" numToSelect="$n2" displayDigits="10" /></p>
    <p name="p2">a2=$nums2[1], b2=$nums2[2], c2=$nums2[3], d2=$nums2[4], e2=$nums2[5]</p>

    <p>n3 = <selectFromSequence from="1" to="5" name="n3" /></p>
    <p>nums = <selectRandomNumbers name="nums3" from="1" to="10" numToSelect="$n3" displayDigits="10" /></p>
    <p name="p3">a3=$nums3[1], b3=$nums3[2], c3=$nums3[3], d3=$nums3[4], e3=$nums3[5]</p>

    <p>n4 = <selectFromSequence from="1" to="5" name="n4" /></p>
    <p>nums = <selectRandomNumbers name="nums4" from="1" to="10" numToSelect="$n4" displayDigits="10" /></p>
    <p name="p4">a4=$nums4[1], b4=$nums4[2], c4=$nums4[3], d4=$nums4[4], e4=$nums4[5]</p>

    <p>n5 = <selectFromSequence from="1" to="5" name="n5" /></p>
    <p>nums = <selectRandomNumbers name="nums5" from="1" to="10" numToSelect="$n5" displayDigits="10" /></p>
    <p name="p5">a5=$nums5[1], b5=$nums5[2], c5=$nums5[3], d5=$nums5[4], e5=$nums5[5]</p>
      `,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            let n1 = (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n1[1]",
                )
            ).stateValues.value;
            let n2 = (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n2[1]",
                )
            ).stateValues.value;
            let n3 = (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n3[1]",
                )
            ).stateValues.value;
            let n4 = (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n4[1]",
                )
            ).stateValues.value;
            let n5 = (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n5[1]",
                )
            ).stateValues.value;

            let nums1 = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("nums1"),
            ).map((x) => x.stateValues.value);
            let nums2 = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("nums2"),
            ).map((x) => x.stateValues.value);
            let nums3 = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("nums3"),
            ).map((x) => x.stateValues.value);
            let nums4 = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("nums4"),
            ).map((x) => x.stateValues.value);
            let nums5 = entriesOrReplacements(
                core,
                stateVariables,
                await resolvePathToNodeIdx("nums5"),
            ).map((x) => x.stateValues.value);

            expect(nums1.length).eq(n1);
            expect(nums2.length).eq(n2);
            expect(nums3.length).eq(n3);
            expect(nums4.length).eq(n4);
            expect(nums5.length).eq(n5);

            nums1.length = 5;
            nums2.length = 5;
            nums3.length = 5;
            nums4.length = 5;
            nums5.length = 5;

            nums1.fill("", n1);
            nums2.fill("", n2);
            nums3.fill("", n3);
            nums4.fill("", n4);
            nums5.fill("", n5);

            let l = ["a", "b", "c", "d", "e"];

            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq(
                nums1
                    .map(
                        (v, i) =>
                            `${l[i]}1=${v ? Math.round(v * 1e9) / 1e9 : "＿"}`,
                    )
                    .join(", "),
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p2")].stateValues
                    .text,
            ).eq(
                nums2
                    .map(
                        (v, i) =>
                            `${l[i]}2=${v ? Math.round(v * 1e9) / 1e9 : "＿"}`,
                    )
                    .join(", "),
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p3")].stateValues
                    .text,
            ).eq(
                nums3
                    .map(
                        (v, i) =>
                            `${l[i]}3=${v ? Math.round(v * 1e9) / 1e9 : "＿"}`,
                    )
                    .join(", "),
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p4")].stateValues
                    .text,
            ).eq(
                nums4
                    .map(
                        (v, i) =>
                            `${l[i]}4=${v ? Math.round(v * 1e9) / 1e9 : "＿"}`,
                    )
                    .join(", "),
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p5")].stateValues
                    .text,
            ).eq(
                nums5
                    .map(
                        (v, i) =>
                            `${l[i]}5=${v ? Math.round(v * 1e9) / 1e9 : "＿"}`,
                    )
                    .join(", "),
            );
        },
    );

    it("rounding", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p><selectRandomNumbers name="n1" from="10" to="20" displayDigits="10" /></p>
    <p><selectRandomNumbers name="n2" from="10" to="20" displayDigits="3" /></p>
    <p><selectRandomNumbers name="n3" from="10" to="20" displayDecimals="3" /></p>
    <p><selectRandomNumbers name="n4" type="discreteUniform" from="10" to="20" displayDigits="3" padZeros /></p>

    <p><sampleRandomNumbers name="n5" from="10" to="20" displayDigits="10" /></p>
    <p><sampleRandomNumbers name="n6" from="10" to="20" displayDigits="3" /></p>
    <p><sampleRandomNumbers name="n7" from="10" to="20" displayDecimals="3" /></p>
    <p><sampleRandomNumbers name="n8" type="discreteUniform" from="10" to="20" displayDigits="3" padZeros /></p>

    <p><number name="n1a">$n1</number></p>
    <p><number name="n2a">$n2</number></p>
    <p><number name="n3a">$n3</number></p>
    <p><number name="n4a">$n4</number></p>

    <p><number name="n5a">$n5</number></p>
    <p><number name="n6a">$n6</number></p>
    <p><number name="n7a">$n7</number></p>
    <p><number name="n8a">$n8</number></p>

    `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        let n1 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "n1[1]",
            )
        ).stateValues.value;
        let n2 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "n2[1]",
            )
        ).stateValues.value;
        let n3 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "n3[1]",
            )
        ).stateValues.value;
        let n4 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "n4[1]",
            )
        ).stateValues.value;
        let n5 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "n5[1]",
            )
        ).stateValues.value;
        let n6 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "n6[1]",
            )
        ).stateValues.value;
        let n7 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "n7[1]",
            )
        ).stateValues.value;
        let n8 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "n8[1]",
            )
        ).stateValues.value;

        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n1[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(n1 * 10 ** 8) / 10 ** 8));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n2[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(n2 * 10 ** 1) / 10 ** 1));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n3[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(n3 * 10 ** 3) / 10 ** 3));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n4[1]",
                )
            ).stateValues.text,
        ).eq(String(n4) + ".0");
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n5[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(n5 * 10 ** 8) / 10 ** 8));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n6[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(n6 * 10 ** 1) / 10 ** 1));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n7[1]",
                )
            ).stateValues.text,
        ).eq(String(Math.round(n7 * 10 ** 3) / 10 ** 3));
        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "n8[1]",
                )
            ).stateValues.text,
        ).eq(String(n8) + ".0");

        expect(
            stateVariables[await resolvePathToNodeIdx("n1a")].stateValues.text,
        ).eq(String(Math.round(n1 * 10 ** 8) / 10 ** 8));
        expect(
            stateVariables[await resolvePathToNodeIdx("n2a")].stateValues.text,
        ).eq(String(Math.round(n2 * 10 ** 1) / 10 ** 1));
        expect(
            stateVariables[await resolvePathToNodeIdx("n3a")].stateValues.text,
        ).eq(String(Math.round(n3 * 10 ** 3) / 10 ** 3));
        expect(
            stateVariables[await resolvePathToNodeIdx("n4a")].stateValues.text,
        ).eq(String(n4) + ".0");

        expect(
            stateVariables[await resolvePathToNodeIdx("n5a")].stateValues.text,
        ).eq(String(Math.round(n5 * 10 ** 8) / 10 ** 8));
        expect(
            stateVariables[await resolvePathToNodeIdx("n6a")].stateValues.text,
        ).eq(String(Math.round(n6 * 10 ** 1) / 10 ** 1));
        expect(
            stateVariables[await resolvePathToNodeIdx("n7a")].stateValues.text,
        ).eq(String(Math.round(n7 * 10 ** 3) / 10 ** 3));
        expect(
            stateVariables[await resolvePathToNodeIdx("n8a")].stateValues.text,
        ).eq(String(n8) + ".0");
    });

    it("copying parameters", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p>Number of samples <mathInput name="numSamples" prefill="10" /></p>
    <p>Specified type of random number <textInput name="type" /></p>
    <p>Specified mean <mathInput name="specifiedMean" prefill="0" /></p>
    <p>Specified variance <mathInput name="specifiedVariance" prefill="1" /></p>
    <p>Specified from <mathInput name="specifiedFrom" prefill="0" /></p>
    <p>Specified to <mathInput name="specifiedTo" prefill="1" /></p>
    <p>Specified step <mathInput name="specifiedStep" prefill="1" /></p>
    <p>Actual type: <text extend="$samples.type" name="actualType" /></p>
    <p>Actual from: <number extend="$samples.from" name="actualFrom" /></p>
    <p>Actual to: <number extend="$samples.to" name="actualTo" /></p>
    <p>Actual step: <number extend="$samples.step" name="actualStep" /></p>
    <p>Expected mean: <number extend="$samples.mean" name="expectedMean" displayDigits="10" /></p>
    <p>Expected variance: <number extend="$samples.variance" name="expectedVariance" displayDigits="10" /></p>
    <p>Expected standard deviation: <number extend="$samples.standardDeviation" name="expectedStandardDeviation" displayDigits="10" /></p>
    <p>Resulting mean: <mean name="resultingMean" displayDigits="10">$samples</mean></p>
    <p>Resulting variance: <variance name="resultingVariance" displayDigits="10">$samples</variance></p>
    <p>Resulting standard deviation: <standardDeviation name="resultingStandardDeviation" displayDigits="10">$samples</standardDeviation></p>
    <p name="p1">
      <sampleRandomNumbers name="samples" numSamples="$numSamples" type="$type" mean="$specifiedMean" variance="$specifiedVariance" from="$specifiedFrom" to="$specifiedTo" step="$specifiedStep" displayDigits="10" />
    </p>
    <p name="p2">$samples</p>

    <p extend="$p1" name="p3" />
    <p extend="$p2" name="p4" />

    <p extend="$p3" name="p5" />
    <p extend="$p4" name="p6" />
    `,
        });

        let checkSamples = async function ({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent,
            allowedErrorInMean,
            allowedErrorInVariance,
            checkAllSamples = true,
            stateVariables,
        }) {
            let samples = entriesOrReplacements(
                core,
                stateVariables,
                sampleComponent.componentIdx,
            ).map((x) => x.stateValues.value);
            expect(samples.length).eq(numSamples);

            expect(
                stateVariables[await resolvePathToNodeIdx("numSamples")]
                    .stateValues.value.tree,
            ).eq(numSamples);
            expect(
                stateVariables[await resolvePathToNodeIdx("type")].stateValues
                    .value,
            ).eq(specifiedType);
            expect(
                stateVariables[await resolvePathToNodeIdx("specifiedMean")]
                    .stateValues.value.tree,
            ).eq(specifiedMean);
            expect(
                stateVariables[await resolvePathToNodeIdx("specifiedVariance")]
                    .stateValues.value.tree,
            ).eq(specifiedVariance);
            expect(
                stateVariables[await resolvePathToNodeIdx("specifiedFrom")]
                    .stateValues.value.tree,
            ).eq(specifiedFrom);
            expect(
                stateVariables[await resolvePathToNodeIdx("specifiedTo")]
                    .stateValues.value.tree,
            ).eq(specifiedTo);
            expect(
                stateVariables[await resolvePathToNodeIdx("specifiedStep")]
                    .stateValues.value.tree,
            ).eq(specifiedStep);

            let type = specifiedType.toLowerCase();
            if (!["gaussian", "uniform", "discreteuniform"].includes(type)) {
                type = "uniform";
            }

            expect(
                stateVariables[await resolvePathToNodeIdx("actualType")]
                    .stateValues.value,
            ).eq(type);

            let from = specifiedFrom;
            let to = specifiedTo;
            let step = specifiedStep;
            let expectedMean = specifiedMean;
            let expectedVariance = specifiedVariance;

            if (type === "uniform") {
                step = NaN;
                expectedMean = (to + from) / 2;
                expectedVariance = (to - from) ** 2 / 12;
            } else if (type === "discreteuniform") {
                to = from + Math.floor((to - from) / step) * step;
                expectedMean = (to + from) / 2;
                expectedVariance =
                    ((((to - from) / step + 1) ** 2 - 1) * step ** 2) / 12;
            } else {
                from = NaN;
                to = NaN;
                step = NaN;
            }

            let expectedStandardDeviation = Math.sqrt(expectedVariance);

            expect(
                stateVariables[await resolvePathToNodeIdx("actualFrom")]
                    .stateValues.value,
            ).eqls(from);
            expect(
                stateVariables[await resolvePathToNodeIdx("actualTo")]
                    .stateValues.value,
            ).eqls(to);
            expect(
                stateVariables[await resolvePathToNodeIdx("actualStep")]
                    .stateValues.value,
            ).eqls(step);
            expect(
                stateVariables[await resolvePathToNodeIdx("expectedMean")]
                    .stateValues.value,
            ).closeTo(expectedMean, 1e-12);
            expect(
                stateVariables[await resolvePathToNodeIdx("expectedVariance")]
                    .stateValues.value,
            ).closeTo(expectedVariance, 1e-12);
            expect(
                stateVariables[
                    await resolvePathToNodeIdx("expectedStandardDeviation")
                ].stateValues.value,
            ).closeTo(expectedStandardDeviation, 1e-12);

            let resultingMean = mean(samples);
            let resultingVariance = variance(samples);
            let resultingStandardDeviation = Math.sqrt(resultingVariance);

            expect(
                stateVariables[await resolvePathToNodeIdx("resultingMean")]
                    .stateValues.value.tree,
            ).closeTo(resultingMean, 1e-12);
            expect(resultingMean).closeTo(expectedMean, allowedErrorInMean);

            expect(
                stateVariables[await resolvePathToNodeIdx("resultingVariance")]
                    .stateValues.value.tree,
            ).closeTo(resultingVariance, 1e-12);
            expect(resultingVariance).closeTo(
                expectedVariance,
                allowedErrorInVariance,
            );

            expect(
                stateVariables[
                    await resolvePathToNodeIdx("resultingStandardDeviation")
                ].stateValues.value.tree,
            ).closeTo(resultingStandardDeviation, 1e-12);
            expect(resultingStandardDeviation).closeTo(
                expectedStandardDeviation,
                Math.sqrt(allowedErrorInVariance),
            );

            if (checkAllSamples) {
                for (let ind = 1; ind <= 6; ind++) {
                    let numbers = stateVariables[
                        await resolvePathToNodeIdx(`p${ind}`)
                    ].stateValues.text
                        .split(",")
                        .map(Number);

                    expect(numbers.length).eq(numSamples);
                    for (let [i, num] of numbers.entries()) {
                        expect(num).closeTo(samples[i], 1e-8);
                    }
                }
            }
        };

        let numSamples = 10;
        let specifiedType = "";
        let specifiedMean = 0;
        let specifiedVariance = 1;
        let specifiedFrom = 0;
        let specifiedTo = 1;
        let specifiedStep = 1;

        // initial values
        let stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 0.4,
            allowedErrorInVariance: 0.4,
            stateVariables,
        });

        // Increase number of samples
        numSamples = 50;
        await updateMathInputValue({
            latex: numSamples.toString(),
            componentIdx: await resolvePathToNodeIdx("numSamples"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 0.2,
            allowedErrorInVariance: 0.2,
            checkAllSamples: false,
            stateVariables,
        });

        // change from and to
        specifiedFrom = -3;
        specifiedTo = 0;
        await updateMathInputValue({
            latex: specifiedFrom.toString(),
            componentIdx: await resolvePathToNodeIdx("specifiedFrom"),
            core,
        });
        await updateMathInputValue({
            latex: specifiedTo.toString(),
            componentIdx: await resolvePathToNodeIdx("specifiedTo"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 0.4,
            allowedErrorInVariance: 0.4,
            checkAllSamples: false,
            stateVariables,
        });

        // change type to discrete uniform
        specifiedType = "discreteUniform";

        await updateTextInputValue({
            text: specifiedType,
            componentIdx: await resolvePathToNodeIdx("type"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 0.6,
            allowedErrorInVariance: 0.5,
            checkAllSamples: false,
            stateVariables,
        });

        // change from, to, and step
        specifiedFrom = 3;
        specifiedTo = -8;
        specifiedStep = -4;

        await updateMathInputValue({
            latex: specifiedFrom.toString(),
            componentIdx: await resolvePathToNodeIdx("specifiedFrom"),
            core,
        });
        await updateMathInputValue({
            latex: specifiedTo.toString(),
            componentIdx: await resolvePathToNodeIdx("specifiedTo"),
            core,
        });
        await updateMathInputValue({
            latex: specifiedStep.toString(),
            componentIdx: await resolvePathToNodeIdx("specifiedStep"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 1.5,
            allowedErrorInVariance: 4.5,
            checkAllSamples: false,
            stateVariables,
        });

        // change type to gaussian
        specifiedType = "gaussian";

        await updateTextInputValue({
            text: specifiedType,
            componentIdx: await resolvePathToNodeIdx("type"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 0.8,
            allowedErrorInVariance: 0.8,
            checkAllSamples: false,
            stateVariables,
        });

        // change mean and variance
        specifiedMean = -11;
        specifiedVariance = 3;

        await updateMathInputValue({
            latex: specifiedMean.toString(),
            componentIdx: await resolvePathToNodeIdx("specifiedMean"),
            core,
        });
        await updateMathInputValue({
            latex: specifiedVariance.toString(),
            componentIdx: await resolvePathToNodeIdx("specifiedVariance"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 0.8,
            allowedErrorInVariance: 3,
            checkAllSamples: false,
            stateVariables,
        });

        // Increase number of samples
        numSamples = 200;
        await updateMathInputValue({
            latex: numSamples.toString(),
            componentIdx: await resolvePathToNodeIdx("numSamples"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 0.4,
            allowedErrorInVariance: 1,
            checkAllSamples: false,
            stateVariables,
        });

        // Decrease number of samples
        numSamples = 20;
        await updateMathInputValue({
            latex: numSamples.toString(),
            componentIdx: await resolvePathToNodeIdx("numSamples"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await checkSamples({
            numSamples,
            specifiedType,
            specifiedMean,
            specifiedVariance,
            specifiedFrom,
            specifiedTo,
            specifiedStep,
            sampleComponent:
                stateVariables[await resolvePathToNodeIdx("samples")],
            allowedErrorInMean: 1.5,
            allowedErrorInVariance: 4,
            checkAllSamples: true,
            stateVariables,
        });
    });

    it(
        "same numbers for given variant if variantDeterminesSeed",
        { tags: ["internal"] },
        async () => {
            let doenetML = `
    <setup><sequence length="100" name="s" /></setup>
    <p name="p1"><repeat for="$s">
      <sampleRandomNumbers variantDeterminesSeed />
    </repeat></p>

    `;

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariantIndex: 1,
            });

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            let samples = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p1"),
            ).map((x) => x.stateValues.value);

            expect(samples.length).eq(100);

            for (let sample of samples) {
                expect(sample).gt(0);
                expect(sample).lte(1);
            }

            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariantIndex: 1,
            }));

            stateVariables = await core.returnAllStateVariables(false, true);

            let samples2 = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p1"),
            ).map((x) => x.stateValues.value);

            expect(samples2).eqls(samples);

            ({ core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariantIndex: 2,
            }));

            stateVariables = await core.returnAllStateVariables(false, true);

            samples2 = childrenAsPresented(
                core,
                stateVariables,
                await resolvePathToNodeIdx("p1"),
            ).map((x) => x.stateValues.value);

            expect(samples2.length).eq(100);

            for (let [ind, sample] of samples2.entries()) {
                expect(sample).gt(0);
                expect(sample).lte(1);
                expect(sample).not.eq(samples[ind]);
            }
        },
    );

    it(`resample random numbers`, { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
          <p><sampleRandomNumbers name="srn1" numSamples="2" from="1" to="10" />,
          <sampleRandomNumbers name="srn2" from="1000" to="10000" />
          </p>

          <p>
            <callAction name="resamp1" target="$srn1" actionName="resample"><label>Resample first two</label></callAction>
            <callAction name="resamp2" target="$srn2" actionName="resample"><label>Resample last</label></callAction>
          </p>
      
          `,
        });

        let rn1, rn2, rn3;
        let rn1b, rn2b, rn3b;

        let stateVariables = await core.returnAllStateVariables(false, true);

        rn1 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn1[1]",
            )
        ).stateValues.value;
        rn2 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn1[2]",
            )
        ).stateValues.value;
        rn3 = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn2[1]",
            )
        ).stateValues.value;

        expect(rn1).gt(1).lt(10);
        expect(rn2).gt(1).lt(10);
        expect(rn3).gt(1000).lt(10000);

        let rn1Rounded = Math.round(rn1 * 100) / 100;

        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "srn1[1]",
                )
            ).stateValues.text,
        ).eq(rn1Rounded.toString());

        await callAction({
            componentIdx: await resolvePathToNodeIdx("resamp1"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        rn1b = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn1[1]",
            )
        ).stateValues.value;
        rn2b = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn1[2]",
            )
        ).stateValues.value;
        rn3b = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn2[1]",
            )
        ).stateValues.value;

        expect(rn1b).gt(1).lt(10);
        expect(rn2b).gt(1).lt(10);
        expect(rn3b).gt(1000).lt(10000);

        expect(rn1b).not.eq(rn1);
        expect(rn2b).not.eq(rn2);
        expect(rn3b).eq(rn3);

        let rn3Rounded = Math.round(rn3 * 100) / 100;

        expect(
            (
                await componentOrListEntry(
                    core,
                    stateVariables,
                    resolvePathToNodeIdx,
                    "srn2[1]",
                )
            ).stateValues.text,
        ).eq(rn3Rounded.toString());

        await callAction({
            componentIdx: await resolvePathToNodeIdx("resamp2"),
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        let rn1c = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn1[1]",
            )
        ).stateValues.value;
        let rn2c = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn1[2]",
            )
        ).stateValues.value;
        let rn3c = (
            await componentOrListEntry(
                core,
                stateVariables,
                resolvePathToNodeIdx,
                "srn2[1]",
            )
        ).stateValues.value;

        expect(rn1c).gt(1).lt(10);
        expect(rn2c).gt(1).lt(10);
        expect(rn3c).gt(1000).lt(10000);

        expect(rn1c).eq(rn1b);
        expect(rn2c).eq(rn2b);
        expect(rn3c).not.eq(rn3);
    });
});
