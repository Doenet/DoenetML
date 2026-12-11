import { describe, expect, it } from "vitest";
import seedrandom from "seedrandom";
import { shuffledFirstUniqueIndices } from "../../utils/variants";

/**
 * The shuffle `determineVariantsForSection` ran before the sparse version: it
 * builds the array of all `numIndices` indices and swaps into its first
 * `numToChoose` positions. Kept here, verbatim apart from the wrapper, as the
 * reference the sparse version must match.
 */
function fullArrayShuffle({
    numIndices: N,
    numToChoose: maxIndex,
    rng,
}: {
    numIndices: number;
    numToChoose: number;
    rng: () => number;
}): number[] {
    const uniqueIndices = [...Array(N).keys()].map((i) => i + 1);

    for (let i = 0; i < maxIndex; i++) {
        const rand = rng();
        const j = i + Math.floor(rand * (N - i));
        [uniqueIndices[i], uniqueIndices[j]] = [
            uniqueIndices[j],
            uniqueIndices[i],
        ];
    }

    return uniqueIndices.slice(0, maxIndex);
}

/** An `rng` that records how many numbers were drawn from it. */
function countingRng(seed: string) {
    const rng = seedrandom.alea(seed);
    const counter = { calls: 0 };
    const counted = () => {
        counter.calls++;
        return rng();
    };
    return { rng: counted, counter };
}

function expectSameAsFullArray({
    numIndices,
    numToChoose,
    seed,
}: {
    numIndices: number;
    numToChoose: number;
    seed: string;
}) {
    const before = countingRng(seed);
    const after = countingRng(seed);
    const expected = fullArrayShuffle({
        numIndices,
        numToChoose,
        rng: before.rng,
    });
    const actual = shuffledFirstUniqueIndices({
        numIndices,
        numToChoose,
        rng: after.rng,
    });
    expect(actual).toEqual(expected);
    expect(after.counter.calls).toBe(before.counter.calls);
    // The stream is left in the same place too.
    expect(after.rng()).toBe(before.rng());
}

describe("shuffledFirstUniqueIndices @group1", () => {
    it(
        "matches the full-array shuffle for small numbers of indices, every choice count",
        { tags: ["internal"] },
        () => {
            for (let numIndices = 1; numIndices <= 12; numIndices++) {
                for (
                    let numToChoose = 0;
                    numToChoose <= numIndices;
                    numToChoose++
                ) {
                    for (let seed = 0; seed < 50; seed++) {
                        expectSameAsFullArray({
                            numIndices,
                            numToChoose,
                            seed: String(seed),
                        });
                    }
                }
            }
        },
    );

    it(
        "matches the full-array shuffle around 100 indices",
        { tags: ["internal"] },
        () => {
            for (const numIndices of [99, 100, 101, 150, 1000]) {
                for (const numToChoose of [1, 50, 99, 100]) {
                    if (numToChoose > numIndices) {
                        continue;
                    }
                    for (let seed = 0; seed < 200; seed++) {
                        expectSameAsFullArray({
                            numIndices,
                            numToChoose,
                            seed: String(seed),
                        });
                    }
                }
            }
            // Every index chosen.
            for (let seed = 0; seed < 200; seed++) {
                expectSameAsFullArray({
                    numIndices: 100,
                    numToChoose: 100,
                    seed: `all-${seed}`,
                });
            }
        },
    );

    it(
        "matches the full-array shuffle at millions of indices, including the stream the document uses",
        { tags: ["internal"] },
        () => {
            // 10! and 2 * 10!: a shuffled ten-choice `<choiceInput>`, alone and
            // beside a `<select>` of two.
            for (const numIndices of [3_628_800, 7_257_600]) {
                // `determineVariantsForSection` seeds its shuffle with "0".
                const seeds = ["0", "1", "17", "seed-a"];
                for (const seed of seeds) {
                    expectSameAsFullArray({
                        numIndices,
                        numToChoose: 100,
                        seed,
                    });
                }
            }
        },
    );

    it(
        "chooses distinct indices in range without building an array of every index",
        { tags: ["internal"] },
        () => {
            // An array of 10^12 entries cannot be allocated (the full-array
            // shuffle throws a RangeError), so finishing at all shows the sparse
            // version never builds one.
            const numIndices = 1e12;
            expect(() =>
                fullArrayShuffle({
                    numIndices,
                    numToChoose: 1,
                    rng: seedrandom.alea("0"),
                }),
            ).toThrow(RangeError);

            const chosen = shuffledFirstUniqueIndices({
                numIndices,
                numToChoose: 100,
                rng: seedrandom.alea("0"),
            });
            expect(chosen).toHaveLength(100);
            expect(new Set(chosen).size).toBe(100);
            for (const index of chosen) {
                expect(Number.isInteger(index)).toBe(true);
                expect(index).toBeGreaterThanOrEqual(1);
                expect(index).toBeLessThanOrEqual(numIndices);
            }
        },
    );
});
