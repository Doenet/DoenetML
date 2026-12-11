import { describe, expect, it } from "vitest";
import { calculateCardSortCredit } from "../../utils/cardSort";

/**
 * Grade piles written with card names. Cards are numbered in the order they
 * first appear in the key, which stands in for authored order.
 */
function grade({
    key,
    student,
    matchPartial = true,
}: {
    key: string[][];
    student: string[][];
    matchPartial?: boolean;
}) {
    const names = key.flat();
    const index = (name: string) => {
        const i = names.indexOf(name);
        if (i === -1) {
            throw Error(`Unknown card ${name}`);
        }
        return i;
    };
    const result = calculateCardSortCredit({
        keyPiles: key.map((p) => p.map(index)),
        studentPiles: student.map((p) => p.map(index)),
        numCards: names.length,
        matchPartial,
    });
    return {
        ...result,
        itemsToMoveNames: result.itemsToMove.map((i: number) => names[i]),
    };
}

/** Piles named a1..a{size}, b1..., one array per pile. */
function piles(numPiles: number, size: number) {
    return Array.from({ length: numPiles }, (_, p) =>
        Array.from(
            { length: size },
            (_, c) => `${String.fromCharCode(97 + p)}${c + 1}`,
        ),
    );
}

const fourOfThree = piles(4, 3);
const sixPairs = piles(6, 2);
const threePairs = piles(3, 2);
const twoThreeLoose = [["a1", "a2"], ["b1", "b2", "b3"], ["L"]];
const twoOfSix = piles(2, 6);

/**
 * Each row of the plan's section 3 table: key, student piles, the expected
 * partial credit (matchPartial true) and whether it is all correct.
 */
const tableRows: {
    name: string;
    key: string[][];
    student: string[][];
    credit: number;
}[] = [
    {
        name: "4 piles of 3, exact",
        key: fourOfThree,
        student: fourOfThree,
        credit: 1,
    },
    {
        name: "4 piles of 3, one card moved",
        key: fourOfThree,
        student: [
            ["a1", "a2"],
            ["b1", "b2", "b3", "a3"],
            ["c1", "c2", "c3"],
            ["d1", "d2", "d3"],
        ],
        credit: 11 / 12,
    },
    {
        name: "6 pairs, one card moved, partner left alone",
        key: sixPairs,
        student: [["a2"], ["b1", "b2", "a1"], ...sixPairs.slice(2)],
        credit: 10 / 12,
    },
    {
        name: "3 pairs, one card moved",
        key: threePairs,
        student: [["a2"], ["b1", "b2", "a1"], ["c1", "c2"]],
        credit: 4 / 6,
    },
    {
        name: "2 + 3 + loose, loose in the pile of 3",
        key: twoThreeLoose,
        student: [
            ["a1", "a2"],
            ["b1", "b2", "b3", "L"],
        ],
        credit: 5 / 6,
    },
    {
        name: "2 + 3 + loose, loose in the pool",
        key: twoThreeLoose,
        student: [
            ["a1", "a2"],
            ["b1", "b2", "b3"],
        ],
        credit: 5 / 6,
    },
    {
        name: "2 + 3 + loose, loose alone",
        key: twoThreeLoose,
        student: twoThreeLoose,
        credit: 1,
    },
    {
        name: "2 piles of 6, each split 3 + 3",
        key: twoOfSix,
        student: [
            ["a1", "a2", "a3"],
            ["a4", "a5", "a6"],
            ["b1", "b2", "b3"],
            ["b4", "b5", "b6"],
        ],
        credit: 0.5,
    },
    {
        name: "2 piles of 6, everything in one pile",
        key: twoOfSix,
        student: [twoOfSix.flat()],
        credit: 0.5,
    },
    {
        name: "4 piles of 3, every card alone",
        key: fourOfThree,
        student: fourOfThree.flat().map((c) => [c]),
        credit: 0,
    },
    {
        name: "6 pairs, every card alone",
        key: sixPairs,
        student: sixPairs.flat().map((c) => [c]),
        credit: 0,
    },
    {
        name: "4 piles of 3, one big pile",
        key: fourOfThree,
        student: [fourOfThree.flat()],
        credit: 3 / 12,
    },
    {
        name: "4 piles of 3, swap two",
        key: fourOfThree,
        student: [
            ["a1", "a2", "b3"],
            ["b1", "b2", "a3"],
            ["c1", "c2", "c3"],
            ["d1", "d2", "d3"],
        ],
        credit: 10 / 12,
    },
    {
        name: "4 piles of 3, merge two",
        key: fourOfThree,
        student: [
            [...fourOfThree[0], ...fourOfThree[1]],
            fourOfThree[2],
            fourOfThree[3],
        ],
        credit: 9 / 12,
    },
    {
        name: "4 piles of 3, split 1 + 2",
        key: fourOfThree,
        student: [["a1"], ["a2", "a3"], ...fourOfThree.slice(1)],
        credit: 11 / 12,
    },
    {
        name: "untouched (every card in the pool)",
        key: fourOfThree,
        student: [],
        credit: 0,
    },
    {
        name: "one card in the pool",
        key: fourOfThree,
        student: [["a1", "a2"], ...fourOfThree.slice(1)],
        credit: 11 / 12,
    },
    {
        name: "1 card, own pile",
        key: [["x"]],
        student: [["x"]],
        credit: 1,
    },
    {
        name: "1 card, pool",
        key: [["x"]],
        student: [],
        credit: 0,
    },
    {
        // The plan's table says 0.50 here, which ignores the lone rule:
        // {a1,b1} earns 1, while {a2} and {b2} are lone cards whose key piles
        // have two cards, so they earn 0. Total 1 of 4.
        name: "key {a1,a2},{b1,b2}; student {a1,b1},{a2},{b2}",
        key: [
            ["a1", "a2"],
            ["b1", "b2"],
        ],
        student: [["a1", "b1"], ["a2"], ["b2"]],
        credit: 0.25,
    },
];

// A unit test of a core module: internal (see AGENTS.md).
describe("calculateCardSortCredit @group4", { tags: ["internal"] }, () => {
    describe("plan table, matchPartial true", () => {
        for (const row of tableRows) {
            it(row.name, () => {
                const result = grade({ key: row.key, student: row.student });
                expect(result.credit).toBeCloseTo(row.credit, 12);
                const n = row.key.flat().length;
                expect(result.numInPlace).toBe(Math.round(row.credit * n));
                expect(result.itemsToMove.length).toBe(n - result.numInPlace);
                expect(result.warnings).toEqual([]);
            });
        }
    });

    describe("plan table, matchPartial false", () => {
        for (const row of tableRows) {
            it(row.name, () => {
                const result = grade({
                    key: row.key,
                    student: row.student,
                    matchPartial: false,
                });
                expect(result.credit).toBe(row.credit === 1 ? 1 : 0);
            });
        }
    });

    it("matchPartial defaults to false", () => {
        const result = calculateCardSortCredit({
            keyPiles: [
                [0, 1],
                [2, 3],
            ],
            studentPiles: [[0, 1], [2]],
            numCards: 4,
        });
        expect(result.credit).toBe(0);
        expect(result.numInPlace).toBe(2);
    });

    it("tie row gives the same marks on every run", () => {
        const args = {
            key: [
                ["a1", "a2"],
                ["b1", "b2"],
            ],
            student: [["a1", "b1"], ["a2"], ["b2"]],
        };
        const first = grade(args);
        const second = grade(args);
        // {a1,b1} reaches the optimum with either key pile; it takes the one
        // whose first card comes earliest, {a1,a2}.
        expect(first.itemsToMoveNames).toEqual(["a2", "b1", "b2"]);
        expect(second.itemsToMove).toEqual(first.itemsToMove);
    });

    it("tie rule follows the first card, not the order key piles are given", () => {
        // Same key as the tie row, listed with the b pile first.
        const result = calculateCardSortCredit({
            keyPiles: [
                [2, 3],
                [0, 1],
            ],
            studentPiles: [[0, 2], [1], [3]],
            numCards: 4,
            matchPartial: true,
        });
        expect(result.itemsToMove).toEqual([1, 2, 3]);
    });

    it("an earlier student pile takes the earliest key pile among ties", () => {
        // Student piles {a1,b1} and {a2,b2}: each could pair with either key
        // pile. Pile 1 takes {a1,a2}; pile 2 is left with {b1,b2}.
        const result = grade({
            key: [
                ["a1", "a2"],
                ["b1", "b2"],
            ],
            student: [
                ["a1", "b1"],
                ["a2", "b2"],
            ],
        });
        expect(result.credit).toBe(0.5);
        expect(result.itemsToMoveNames).toEqual(["a2", "b1"]);
    });

    it("itemsToMove includes pool cards and is sorted", () => {
        const result = grade({
            key: fourOfThree,
            student: [
                ["d1", "d2", "d3"],
                ["b3", "b1"],
            ],
        });
        expect(result.itemsToMoveNames).toEqual([
            "a1",
            "a2",
            "a3",
            "b2",
            "c1",
            "c2",
            "c3",
        ]);
    });

    it("no cards: credit 0 and a warning", () => {
        const result = calculateCardSortCredit({
            studentPiles: [],
            keyPiles: [],
            numCards: 0,
            matchPartial: true,
        });
        expect(result).toEqual({
            credit: 0,
            numInPlace: 0,
            itemsToMove: [],
            warnings: ["noCards"],
        });
    });

    it("bad numCards counts as no cards", () => {
        for (const numCards of [-1, 2.5, NaN, undefined]) {
            const result = calculateCardSortCredit({
                studentPiles: [[0]],
                keyPiles: [[0]],
                numCards: numCards as number,
                matchPartial: true,
            });
            expect(result.credit).toBe(0);
            expect(result.warnings).toEqual(["noCards"]);
        }
    });

    it("empty student piles array: everything in the pool", () => {
        const result = calculateCardSortCredit({
            studentPiles: [],
            keyPiles: [[0, 1], [2]],
            numCards: 3,
            matchPartial: true,
        });
        expect(result.credit).toBe(0);
        expect(result.itemsToMove).toEqual([0, 1, 2]);
    });

    it("empty student piles are ignored", () => {
        const result = calculateCardSortCredit({
            studentPiles: [[], [0, 1], [], [2]],
            keyPiles: [[0, 1], [2]],
            numCards: 3,
        });
        expect(result.credit).toBe(1);
        expect(result.itemsToMove).toEqual([]);
    });

    it("a card in two student piles counts only in the first", () => {
        const result = calculateCardSortCredit({
            studentPiles: [
                [0, 1],
                [1, 2, 3],
            ],
            keyPiles: [
                [0, 1],
                [2, 3],
            ],
            numCards: 4,
        });
        expect(result.credit).toBe(1);
    });

    it("a card repeated in one pile counts once", () => {
        const result = calculateCardSortCredit({
            studentPiles: [[0, 0]],
            keyPiles: [[0, 1]],
            numCards: 2,
            matchPartial: true,
        });
        // The pile is really {0}: a lone card whose key pile has two cards.
        expect(result.numInPlace).toBe(0);
    });

    it("out-of-range and non-integer indices are ignored", () => {
        const result = calculateCardSortCredit({
            studentPiles: [
                [0, 1, 7, -1, 1.5, "2" as unknown as number],
                [2],
                null as unknown as number[],
            ],
            keyPiles: [[0, 1], [2], [9]],
            numCards: 3,
        });
        expect(result.credit).toBe(1);
        expect(result.warnings).toEqual([]);
    });

    it("a card in no key pile is treated as loose", () => {
        const alone = calculateCardSortCredit({
            studentPiles: [[0, 1], [2]],
            keyPiles: [[0, 1]],
            numCards: 3,
        });
        expect(alone.credit).toBe(1);
        const grouped = calculateCardSortCredit({
            studentPiles: [[0, 1, 2]],
            keyPiles: [[0, 1]],
            numCards: 3,
            matchPartial: true,
        });
        expect(grouped.itemsToMove).toEqual([2]);
    });

    it("many key piles are still graded exactly, with no warning", () => {
        // Key {0,1,2,3}, {4,5} and loose cards; the student has {0,1,4,5},
        // {2,3} and each loose card alone. The best pairing moves only 0
        // and 1. (A greedy pairing kept 17 of 21 here, with 15 loose cards.)
        for (const numLoose of [14, 15, 30]) {
            const loose = Array.from({ length: numLoose }, (_, i) => [6 + i]);
            const numCards = 6 + numLoose;
            const result = calculateCardSortCredit({
                studentPiles: [[0, 1, 4, 5], [2, 3], ...loose],
                keyPiles: [[0, 1, 2, 3], [4, 5], ...loose],
                numCards,
                matchPartial: true,
            });
            expect(result.numInPlace, `${numLoose}`).toBe(numCards - 2);
            expect(result.itemsToMove).toEqual([0, 1]);
            expect(result.warnings).toEqual([]);
        }

        // 40 pairs, all right, and with one card moved
        const keyPiles = Array.from({ length: 40 }, (_, p) => [
            2 * p,
            2 * p + 1,
        ]);
        const exact = calculateCardSortCredit({
            studentPiles: keyPiles,
            keyPiles,
            numCards: 80,
        });
        expect(exact.credit).toBe(1);
        expect(exact.warnings).toEqual([]);
        const moved = calculateCardSortCredit({
            studentPiles: [[0], [1, 2, 3], ...keyPiles.slice(2)],
            keyPiles,
            numCards: 80,
            matchPartial: true,
        });
        // 0 alone earns nothing (its key pile has two), 1 must move
        expect(moved.numInPlace).toBe(78);
        expect(moved.itemsToMove).toEqual([0, 1]);
    });

    describe("exact solver against exhaustive search", () => {
        /** A small seeded generator (mulberry32) so cases are reproducible. */
        function makeRandom(seed: number) {
            let a = seed >>> 0;
            return () => {
                a = (a + 0x6d2b79f5) >>> 0;
                let t = a;
                t = Math.imul(t ^ (t >>> 15), t | 1);
                t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
                return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
            };
        }

        /** Partition 0..n-1 into random piles; with pool, some cards are left out. */
        function randomPiles(
            random: () => number,
            n: number,
            maxPiles: number,
            withPool: boolean,
        ) {
            const result: number[][] = Array.from(
                { length: maxPiles },
                () => [],
            );
            for (let c = 0; c < n; c++) {
                if (withPool && random() < 0.2) {
                    continue;
                }
                result[Math.floor(random() * maxPiles)].push(c);
            }
            return result.filter((p) => p.length > 0);
        }

        function weight(s: number[], k: number[]) {
            if (s.length === 1 && k.length > 1) {
                return 0;
            }
            return s.filter((c) => k.includes(c)).length;
        }

        /** The largest total over every one-to-one partial pairing. */
        function bruteForce(student: number[][], key: number[][]) {
            function go(s: number, used: boolean[]): number {
                if (s === student.length) {
                    return 0;
                }
                let best = go(s + 1, used);
                key.forEach((k, j) => {
                    if (!used[j]) {
                        used[j] = true;
                        best = Math.max(
                            best,
                            weight(student[s], k) + go(s + 1, used),
                        );
                        used[j] = false;
                    }
                });
                return best;
            }
            return go(
                0,
                key.map(() => false),
            );
        }

        /**
         * The earlier solver, kept as a reference: dynamic programming over
         * the student piles with a bitmask of used key piles, and the tie
         * rule read off the same way. Its state space grows as 2 to the
         * number of key piles, so here it is run on each group of piles that
         * share cards separately (groups do not affect each other's best
         * total or choices), which keeps it feasible for 20 to 30 key piles.
         */
        function bitmaskPairing(student: number[][], key: number[][]) {
            const sortedKey = key
                .map((cards) => [...cards].sort((x, y) => x - y))
                .sort((x, y) => x[0] - y[0]);
            const allWeights = student.map((s) => {
                const list: [number, number][] = [];
                sortedKey.forEach((k, j) => {
                    const w = weight(s, k);
                    if (w > 0) {
                        list.push([j, w]);
                    }
                });
                return list;
            });

            // groups of student piles joined through shared key piles
            const groupOf = student.map((_, s) => s);
            function root(x: number): number {
                while (groupOf[x] !== x) {
                    x = groupOf[x];
                }
                return x;
            }
            const firstStudentOfKey = new Map<number, number>();
            allWeights.forEach((list, s) => {
                for (const [k] of list) {
                    const other = firstStudentOfKey.get(k);
                    if (other === undefined) {
                        firstStudentOfKey.set(k, s);
                    } else {
                        groupOf[root(s)] = root(other);
                    }
                }
            });
            const groups = new Map<number, number[]>();
            student.forEach((_, s) => {
                const r = root(s);
                if (!groups.has(r)) {
                    groups.set(r, []);
                }
                groups.get(r)!.push(s);
            });

            const inPlace = new Set<number>();
            for (const members of groups.values()) {
                const localKeys = [
                    ...new Set(
                        members.flatMap((s) => allWeights[s].map(([k]) => k)),
                    ),
                ].sort((x, y) => x - y);
                const local = new Map(localKeys.map((k, i) => [k, i]));
                const weights = members.map((s) =>
                    allWeights[s].map(
                        ([k, w]) => [local.get(k)!, w] as [number, number],
                    ),
                );
                const memo = new Map<number, number>();
                function best(i: number, mask: number): number {
                    if (i === weights.length) {
                        return 0;
                    }
                    const memoKey = i * 2 ** 31 + mask;
                    const cached = memo.get(memoKey);
                    if (cached !== undefined) {
                        return cached;
                    }
                    let result = best(i + 1, mask);
                    for (const [k, w] of weights[i]) {
                        if (!(mask & (1 << k))) {
                            result = Math.max(
                                result,
                                w + best(i + 1, mask | (1 << k)),
                            );
                        }
                    }
                    memo.set(memoKey, result);
                    return result;
                }
                let mask = 0;
                for (let i = 0; i < weights.length; i++) {
                    const target = best(i, mask);
                    for (const [k, w] of weights[i]) {
                        if (
                            !(mask & (1 << k)) &&
                            w + best(i + 1, mask | (1 << k)) === target
                        ) {
                            mask |= 1 << k;
                            const keyCards = sortedKey[localKeys[k]];
                            for (const c of student[members[i]]) {
                                if (keyCards.includes(c)) {
                                    inPlace.add(c);
                                }
                            }
                            break;
                        }
                    }
                }
            }
            return inPlace;
        }

        it("agrees with the earlier bitmask solver on 200 cases of 20 to 30 key piles", () => {
            const random = makeRandom(5122026);
            for (let trial = 0; trial < 200; trial++) {
                const numKeyPiles = 20 + Math.floor(random() * 11);
                // key piles of 1 to 4 cards
                const keyPiles: number[][] = [];
                let n = 0;
                for (let p = 0; p < numKeyPiles; p++) {
                    const size = 1 + Math.floor(random() * 4);
                    keyPiles.push(
                        Array.from({ length: size }, (_, i) => n + i),
                    );
                    n += size;
                }
                // the student: the key with some cards moved to other
                // piles, some to new piles and some to the pool
                const pileOf = new Array(n);
                keyPiles.forEach((pile, p) => {
                    for (const c of pile) {
                        pileOf[c] = p;
                    }
                });
                const numMoves = 1 + Math.floor(random() * 8);
                for (let i = 0; i < numMoves; i++) {
                    const c = Math.floor(random() * n);
                    const r = random();
                    pileOf[c] =
                        r < 0.15
                            ? -1
                            : r < 0.35
                              ? numKeyPiles + Math.floor(random() * 3)
                              : Math.floor(random() * numKeyPiles);
                }
                const byPile = new Map<number, number[]>();
                pileOf.forEach((p, c) => {
                    if (p >= 0) {
                        if (!byPile.has(p)) {
                            byPile.set(p, []);
                        }
                        byPile.get(p)!.push(c);
                    }
                });
                const studentPiles = [...byPile.keys()]
                    .sort((x, y) => x - y)
                    .map((p) => byPile.get(p)!);
                // the key given in a shuffled order, which must not matter
                const givenKey = [...keyPiles].sort(() => random() - 0.5);

                const result = calculateCardSortCredit({
                    studentPiles,
                    keyPiles: givenKey,
                    numCards: n,
                    matchPartial: true,
                });
                const inPlace = bitmaskPairing(studentPiles, keyPiles);
                const label = JSON.stringify({ studentPiles, keyPiles });
                expect(result.numInPlace, label).toBe(inPlace.size);
                expect(result.itemsToMove, label).toEqual(
                    Array.from({ length: n }, (_, c) => c).filter(
                        (c) => !inPlace.has(c),
                    ),
                );
                expect(result.warnings).toEqual([]);
            }
        });

        it("agrees with the earlier bitmask solver, marks included, on the small cases", () => {
            const random = makeRandom(777);
            for (let trial = 0; trial < 400; trial++) {
                const n = 1 + Math.floor(random() * 9);
                const keyPiles = randomPiles(
                    random,
                    n,
                    1 + Math.floor(random() * 5),
                    false,
                );
                const studentPiles = randomPiles(
                    random,
                    n,
                    1 + Math.floor(random() * 6),
                    true,
                );
                const result = calculateCardSortCredit({
                    studentPiles,
                    keyPiles,
                    numCards: n,
                    matchPartial: true,
                });
                const inPlace = bitmaskPairing(studentPiles, keyPiles);
                expect(result.itemsToMove).toEqual(
                    Array.from({ length: n }, (_, c) => c).filter(
                        (c) => !inPlace.has(c),
                    ),
                );
            }
        });

        it("matches on 400 seeded random cases", () => {
            const random = makeRandom(20261205);
            for (let trial = 0; trial < 400; trial++) {
                const n = 1 + Math.floor(random() * 9);
                const keyPiles = randomPiles(
                    random,
                    n,
                    1 + Math.floor(random() * 5),
                    false,
                );
                const studentPiles = randomPiles(
                    random,
                    n,
                    1 + Math.floor(random() * 6),
                    true,
                );
                const result = calculateCardSortCredit({
                    studentPiles,
                    keyPiles,
                    numCards: n,
                    matchPartial: true,
                });
                const expected = bruteForce(studentPiles, keyPiles);
                expect(
                    result.numInPlace,
                    JSON.stringify({ studentPiles, keyPiles }),
                ).toBe(expected);
                expect(result.credit).toBeCloseTo(expected / n, 12);
                expect(result.itemsToMove.length).toBe(n - expected);

                const again = calculateCardSortCredit({
                    studentPiles,
                    keyPiles,
                    numCards: n,
                    matchPartial: true,
                });
                expect(again.itemsToMove).toEqual(result.itemsToMove);
            }
        });
    });
});
