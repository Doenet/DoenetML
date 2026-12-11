/**
 * Grading for `<cardSort>`, the open-sort mode of the `<matching>` engine:
 * the student makes their own piles of cards, and the answer key is a single
 * correct sorting of the cards into piles.
 *
 * Cards are identified by their index among the active cards, in authored
 * order, so a smaller index means the card comes earlier in the source.
 */

/**
 * Score a student's piles against the key's piles.
 *
 * The measure is the share of cards that would not have to move to reach the
 * key's sorting:
 * - The weight of a student pile S paired with a key pile K is |S ∩ K|, except
 *   that it is 0 when |S| = 1 and |K| > 1 (the lone rule: a card alone earns
 *   credit only when the key says it belongs alone).
 * - Student piles are paired one-to-one with key piles to make the total
 *   weight as large as possible. That total is the number of cards that would
 *   not have to move, and `credit = total / numCards`.
 * - Cards in no student pile are in the pool: they count in `numCards` and
 *   earn nothing.
 * - Without `matchPartial` (cardSort's default) the credit is 1 when every
 *   card is in place, and 0 otherwise.
 * - With no cards the credit is 0 and the `noCards` warning is set.
 *
 * Tie rule, so the same piles always get the same marks: student piles are
 * taken in ascending pile order, and each takes, among the key piles that
 * still reach the optimum, the one whose first card (smallest index) comes
 * earliest. A pile is left unpaired only when no key pile it shares a card
 * with still reaches the optimum.
 *
 * Solver: exact for any number of piles (`exactPairing`): the piles are split
 * into groups that share cards, and each group is solved as an assignment
 * problem (Kuhn-Munkres), with the tie rule read off by fixing the student
 * piles in order and solving again.
 *
 * Bad input is ignored rather than thrown on: an index that is not an integer
 * in `[0, numCards)` is dropped, a card listed in more than one student pile
 * (or more than once) counts only where it first appears, and the same for
 * key piles. A card in no key pile is treated as a loose card (a key pile of
 * its own). Piles left empty are dropped, keeping the order of the others.
 *
 * @param {Object} args
 * @param {number[][]} args.studentPiles the student's piles in ascending pile
 *   number, each an array of card indices.
 * @param {number[][]} args.keyPiles the key's piles, each an array of card
 *   indices; a loose card is a pile of one.
 * @param {number} args.numCards the number of active cards.
 * @param {boolean} [args.matchPartial=false] whether to give partial credit.
 * @returns {{
 *   credit: number,
 *   numInPlace: number,
 *   itemsToMove: number[],
 *   warnings: string[],
 * }}
 *   - `numInPlace`: the cards counted by the chosen pairing.
 *   - `itemsToMove`: the cards not counted, sorted ascending. It includes the
 *     pool cards; a caller marking cards for feedback should keep only the
 *     cards that are in a pile.
 *   - `warnings`: `["noCards"]` when there are no cards, else empty, for the
 *     caller to turn into a diagnostic.
 */
export function calculateCardSortCredit({
    studentPiles,
    keyPiles,
    numCards,
    matchPartial = false,
}) {
    const n = Number.isInteger(numCards) && numCards > 0 ? numCards : 0;
    const warnings = [];

    const rawStudent = Array.isArray(studentPiles) ? studentPiles : [];
    const rawKey = Array.isArray(keyPiles) ? keyPiles : [];

    if (n === 0) {
        warnings.push("noCards");
        return {
            credit: 0,
            numInPlace: 0,
            itemsToMove: [],
            warnings,
        };
    }

    const student = cleanPiles(rawStudent, n);
    const key = cleanPiles(rawKey, n);

    // A card in no key pile is a loose card: a key pile of its own.
    const inKey = new Set(key.flatMap((p) => p.cards));
    for (let c = 0; c < n; c++) {
        if (!inKey.has(c)) {
            key.push({ cards: [c] });
        }
    }

    // Key piles in the order of their first card, which is the tie order.
    // Index ties cannot happen: piles are disjoint and nonempty.
    key.sort((a, b) => a.cards[0] - b.cards[0]);

    const keyOfCard = new Array(n);
    key.forEach((pile, k) => {
        for (const c of pile.cards) {
            keyOfCard[c] = k;
        }
    });

    // weights[s] lists [keyPile, weight] for each key pile with positive
    // weight, in key-pile (tie) order.
    const weights = student.map((pile) => {
        const counts = new Map();
        for (const c of pile.cards) {
            const k = keyOfCard[c];
            counts.set(k, (counts.get(k) ?? 0) + 1);
        }
        const list = [];
        for (const [k, count] of counts) {
            const w =
                pile.cards.length === 1 && key[k].cards.length > 1 ? 0 : count;
            if (w > 0) {
                list.push([k, w]);
            }
        }
        list.sort((a, b) => a[0] - b[0]);
        return list;
    });

    const pairedKey = exactPairing(weights);

    // A pairing is only made with positive weight, which is then the number
    // of the pile's cards in the paired key pile.
    const inPlace = new Set();
    student.forEach((pile, s) => {
        const k = pairedKey[s];
        if (k === null) {
            return;
        }
        for (const c of pile.cards) {
            if (keyOfCard[c] === k) {
                inPlace.add(c);
            }
        }
    });

    const numInPlace = inPlace.size;
    const itemsToMove = [];
    for (let c = 0; c < n; c++) {
        if (!inPlace.has(c)) {
            itemsToMove.push(c);
        }
    }

    let credit;
    if (matchPartial) {
        credit = numInPlace / n;
    } else {
        credit = numInPlace === n ? 1 : 0;
    }

    return { credit, numInPlace, itemsToMove, warnings };
}

/**
 * Drop bad and repeated indices and empty piles, keeping the order of the
 * rest. Each pile's cards are sorted ascending.
 */
function cleanPiles(piles, n) {
    const seen = new Set();
    const result = [];
    for (const pile of piles) {
        if (!Array.isArray(pile)) {
            continue;
        }
        const cards = [];
        for (const c of pile) {
            if (Number.isInteger(c) && c >= 0 && c < n && !seen.has(c)) {
                seen.add(c);
                cards.push(c);
            }
        }
        if (cards.length > 0) {
            cards.sort((a, b) => a - b);
            result.push({ cards });
        }
    }
    return result;
}

/**
 * The best pairing, read off with the tie rule. `weights[s]` lists
 * `[keyPile, weight]` (positive weights only) in tie order. Returns the key
 * pile for each student pile, or null.
 *
 * Why this solver: the best one-to-one pairing is an assignment problem, which
 * Kuhn-Munkres solves exactly in O(n³) for any number of piles, so there is no
 * cap and no fallback that grades differently above it (a greedy fallback
 * under-credited, and adding one loose card could change how an unrelated
 * mistake was graded). Two things keep it fast and the marks stable:
 * - The piles are split into connected groups (a student pile and a key pile
 *   are joined when they share a card with positive weight). Groups do not
 *   affect each other's best total, so each is solved alone, and n is the
 *   size of a group, which is small in any real answer.
 * - The tie rule (student piles in ascending order, each taking the first key
 *   pile, in tie order, that still reaches the optimum, else none) is read
 *   off by fixing each choice and solving the rest again. With integer
 *   weights the comparisons are exact. This gives the same choices as the
 *   earlier bitmask dynamic programming, which the tests check.
 */
function exactPairing(weights) {
    const m = weights.length;
    const paired = new Array(m).fill(null);

    // Connected groups, by union-find over student piles and key piles.
    const parent = new Map();
    function find(x) {
        while (parent.get(x) !== x) {
            parent.set(x, parent.get(parent.get(x)));
            x = parent.get(x);
        }
        return x;
    }
    function add(x) {
        if (!parent.has(x)) {
            parent.set(x, x);
        }
    }
    weights.forEach((list, s) => {
        add(`s${s}`);
        for (const [k] of list) {
            add(`k${k}`);
            parent.set(find(`s${s}`), find(`k${k}`));
        }
    });
    const groups = new Map();
    for (let s = 0; s < m; s++) {
        if (weights[s].length === 0) {
            continue;
        }
        const root = find(`s${s}`);
        if (!groups.has(root)) {
            groups.set(root, []);
        }
        groups.get(root).push(s);
    }

    for (const students of groups.values()) {
        // students are in ascending order
        const used = new Set();
        for (let i = 0; i < students.length; i++) {
            const s = students[i];
            const rest = students.slice(i + 1);
            const target = bestTotal(weights, students.slice(i), used);
            for (const [k, w] of weights[s]) {
                if (used.has(k)) {
                    continue;
                }
                used.add(k);
                if (w + bestTotal(weights, rest, used) === target) {
                    paired[s] = k;
                    break;
                }
                used.delete(k);
            }
        }
    }
    return paired;
}

/**
 * The largest total weight of a one-to-one pairing of the student piles
 * `students` with key piles not in `used` (a pile may stay unpaired), by
 * Kuhn-Munkres on the square matrix of costs `-weight`, padded with zeros.
 */
function bestTotal(weights, students, used) {
    const keyIndex = new Map();
    for (const s of students) {
        for (const [k] of weights[s]) {
            if (!used.has(k) && !keyIndex.has(k)) {
                keyIndex.set(k, keyIndex.size);
            }
        }
    }
    const rows = students.length;
    const cols = keyIndex.size;
    if (rows === 0 || cols === 0) {
        return 0;
    }
    const size = Math.max(rows, cols);
    const cost = Array.from({ length: size }, () => new Array(size).fill(0));
    students.forEach((s, r) => {
        for (const [k, w] of weights[s]) {
            const c = keyIndex.get(k);
            if (c !== undefined) {
                cost[r][c] = -w;
            }
        }
    });
    return -hungarianMinCost(cost);
}

/**
 * The smallest total cost of a perfect assignment in a square cost matrix
 * (the Hungarian algorithm with potentials, O(n³)).
 */
function hungarianMinCost(cost) {
    const n = cost.length;
    const u = new Array(n + 1).fill(0);
    const v = new Array(n + 1).fill(0);
    const p = new Array(n + 1).fill(0);
    const way = new Array(n + 1).fill(0);
    for (let i = 1; i <= n; i++) {
        p[0] = i;
        let j0 = 0;
        const minv = new Array(n + 1).fill(Infinity);
        const usedCol = new Array(n + 1).fill(false);
        do {
            usedCol[j0] = true;
            const i0 = p[j0];
            let delta = Infinity;
            let j1 = 0;
            for (let j = 1; j <= n; j++) {
                if (!usedCol[j]) {
                    const cur = cost[i0 - 1][j - 1] - u[i0] - v[j];
                    if (cur < minv[j]) {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if (minv[j] < delta) {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for (let j = 0; j <= n; j++) {
                if (usedCol[j]) {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
        } while (p[j0] !== 0);
        do {
            const j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
        } while (j0 !== 0);
    }
    let total = 0;
    for (let j = 1; j <= n; j++) {
        total += cost[p[j] - 1][j - 1];
    }
    return total;
}
