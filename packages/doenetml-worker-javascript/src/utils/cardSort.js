/**
 * Grading for `<cardSort>`, the open-sort mode of the `<matching>` engine:
 * the student makes their own piles of cards, and the answer key is a single
 * correct sorting of the cards into piles.
 *
 * Cards are identified by their index among the active cards, in authored
 * order, so a smaller index means the card comes earlier in the source.
 */

/** Above this many key piles the exact solver is replaced by a greedy one. */
export const MAX_KEY_PILES_FOR_EXACT_SOLVER = 16;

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
 * Solver: dynamic programming over the student piles with a bitmask of the
 * key piles used so far, exact for up to `MAX_KEY_PILES_FOR_EXACT_SOLVER` key
 * piles. With more key piles a greedy pairing is used instead (heaviest pairs
 * first) and the `tooManyKeyPiles` warning is set; the greedy total can be
 * below the optimum.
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
 *   - `warnings`: zero or more of `"noCards"` and `"tooManyKeyPiles"`, for the
 *     caller to turn into diagnostics.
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

    let pairedKey;
    if (key.length > MAX_KEY_PILES_FOR_EXACT_SOLVER) {
        warnings.push("tooManyKeyPiles");
        pairedKey = greedyPairing(weights, key.length);
    } else {
        pairedKey = exactPairing(weights);
    }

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
 * The best pairing by dynamic programming over student piles with a bitmask
 * of used key piles, then read off with the tie rule. `weights[s]` lists
 * `[keyPile, weight]` in tie order. Returns the key pile for each student
 * pile, or null.
 */
function exactPairing(weights) {
    const m = weights.length;
    // best(s, mask): the largest total from student piles s, s+1, ... when the
    // key piles in mask are taken. Only reachable states are stored.
    const memo = new Map();
    function best(s, mask) {
        if (s === m) {
            return 0;
        }
        const memoKey = s * 2 ** 16 + mask;
        const cached = memo.get(memoKey);
        if (cached !== undefined) {
            return cached;
        }
        let result = best(s + 1, mask);
        for (const [k, w] of weights[s]) {
            if (!(mask & (1 << k))) {
                result = Math.max(result, w + best(s + 1, mask | (1 << k)));
            }
        }
        memo.set(memoKey, result);
        return result;
    }

    const paired = [];
    let mask = 0;
    for (let s = 0; s < m; s++) {
        const target = best(s, mask);
        let choice = null;
        for (const [k, w] of weights[s]) {
            if (
                !(mask & (1 << k)) &&
                w + best(s + 1, mask | (1 << k)) === target
            ) {
                choice = k;
                break;
            }
        }
        paired.push(choice);
        if (choice !== null) {
            mask |= 1 << choice;
        }
    }
    return paired;
}

/**
 * A greedy pairing for many key piles: the heaviest pairs first, ties broken
 * by student pile order and then key pile (tie) order. Deterministic, but not
 * always optimal.
 */
function greedyPairing(weights, numKeyPiles) {
    const pairs = [];
    weights.forEach((list, s) => {
        for (const [k, w] of list) {
            pairs.push({ s, k, w });
        }
    });
    pairs.sort((a, b) => b.w - a.w || a.s - b.s || a.k - b.k);

    const paired = weights.map(() => null);
    const keyUsed = new Array(numKeyPiles).fill(false);
    for (const { s, k } of pairs) {
        if (paired[s] === null && !keyUsed[k]) {
            paired[s] = k;
            keyUsed[k] = true;
        }
    }
    return paired;
}
