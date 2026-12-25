//! A `<cardSort>`'s grading ([`super::Reduction::CardSort`]), as the
//! current core's `calculateCardSortCredit` (utils/cardSort.js): the
//! student's piles are paired one to one with the key's piles to keep as
//! many cards in place as can be, exactly (Kuhn-Munkres over each group of
//! piles that share cards), with the same tie rule, so the same piles
//! always get the same marks.
//!
//! The inputs are a pair per card, in the order written: its pile (a
//! whole number from 1 to the number of cards; anything else is the pool,
//! and -1 a card that takes no part, a hidden one), then its key group (a
//! number naming its `<pile>`, or one of its own for a loose card).

use crate::order::InOrder as _;
/// What a [`super::Reduction::CardSort`] gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CardSortOut {
    /// The credit: the share of the cards taking part that would not have
    /// to move, with `partial`; else 1 when none would, and 0 otherwise.
    /// 0 with no card taking part.
    Credit {
        /// `matchPartial`.
        partial: bool,
    },
    /// How many piles the key has, of the cards taking part.
    KeyPiles,
    /// How many piles the student made, of the cards taking part.
    PilesMade,
    /// 1 when card `card` (from 0, in the order written) takes part, is in
    /// a pile and would have to move (the cards to check after a Check
    /// Work); else 0.
    ToMove {
        /// The card.
        card: u8,
    },
}

/// The cards taking part, each by its place written: (place, pile or 0,
/// key group).
fn cards(inp: &[f64]) -> Vec<(usize, usize, f64)> {
    let pairs = inp.as_chunks::<2>().0;
    let n = pairs.len();
    pairs
        .iter()
        .enumerate()
        .filter(|(_, p)| p[0] != -1.0)
        .map(|(k, p)| {
            let pile = if p[0].fract() == 0.0 && p[0] >= 1.0 && p[0] <= n as f64 {
                p[0] as usize
            } else {
                0
            };
            (k, pile, p[1])
        })
        .collect()
}

/// Indices into `cards` grouped by `key`, the groups in order of `order`
/// (their key, or their first card), each in the order written.
fn group_by<K: PartialEq>(
    cards: &[(usize, usize, f64)],
    key: impl Fn(&(usize, usize, f64)) -> Option<K>,
) -> Vec<(K, Vec<usize>)> {
    let mut groups: Vec<(K, Vec<usize>)> = Vec::new();
    for (i, c) in cards.iter().enumerate() {
        let Some(k) = key(c) else {
            continue;
        };
        match groups.iter_mut().find(|(g, _)| *g == k) {
            Some((_, list)) => list.push(i),
            None => groups.push((k, vec![i])),
        }
    }
    groups
}

/// The value of `out` over `inp` (see the module).
pub(crate) fn card_sort(out: CardSortOut, inp: &[f64]) -> f64 {
    let cards = cards(inp);
    match out {
        CardSortOut::KeyPiles => group_by(&cards, |c| Some(c.2.to_bits())).len() as f64,
        CardSortOut::PilesMade => group_by(&cards, |c| (c.1 > 0).then_some(c.1)).len() as f64,
        CardSortOut::Credit { partial } => {
            let n = cards.len();
            if n == 0 {
                return 0.0;
            }
            let in_place = in_place(&cards);
            let count = in_place.iter().filter(|&&b| b).count();
            if partial {
                count as f64 / n as f64
            } else if count == n {
                1.0
            } else {
                0.0
            }
        }
        CardSortOut::ToMove { card } => {
            let Some(i) = cards.iter().position(|c| c.0 == usize::from(card)) else {
                return 0.0;
            };
            if cards[i].1 == 0 {
                return 0.0;
            }
            if in_place(&cards)[i] { 0.0 } else { 1.0 }
        }
    }
}

/// For each card taking part, whether it is in place by the pairing the
/// tie rule picks.
fn in_place(cards: &[(usize, usize, f64)]) -> Vec<bool> {
    // The student's piles in ascending pile number.
    let mut student = group_by(cards, |c| (c.1 > 0).then_some(c.1));
    student.order_by_key(|(pile, _)| *pile);
    // The key's piles in the order of their first card (the tie order).
    let key = group_by(cards, |c| Some(c.2.to_bits()));
    let mut key_of = vec![0usize; cards.len()];
    for (k, (_, list)) in key.iter().enumerate() {
        for &i in list {
            key_of[i] = k;
        }
    }
    // For each student pile, its key piles of positive weight, in tie
    // order: the cards they share, except that a card alone earns nothing
    // unless the key has it alone too.
    let weights: Vec<Vec<(usize, i64)>> = student
        .iter()
        .map(|(_, list)| {
            let mut counts: Vec<(usize, i64)> = Vec::new();
            for &i in list {
                match counts.iter_mut().find(|(k, _)| *k == key_of[i]) {
                    Some((_, w)) => *w += 1,
                    None => counts.push((key_of[i], 1)),
                }
            }
            counts.retain(|&(k, _)| !(list.len() == 1 && key[k].1.len() > 1));
            counts.order_by_key(|&(k, _)| k);
            counts
        })
        .collect();
    let paired = exact_pairing(&weights);
    let mut out = vec![false; cards.len()];
    for (s, (_, list)) in student.iter().enumerate() {
        if let Some(k) = paired[s] {
            for &i in list {
                if key_of[i] == k {
                    out[i] = true;
                }
            }
        }
    }
    out
}

/// The key pile each student pile is paired with, if any: the best total
/// weight, the student piles taken in order, each taking the first key
/// pile (in tie order) that still reaches it.
fn exact_pairing(weights: &[Vec<(usize, i64)>]) -> Vec<Option<usize>> {
    let m = weights.len();
    let mut paired = vec![None; m];
    // Groups of student piles that share key piles, by union-find over
    // the student piles (0..m) and the key piles (m..).
    let num_keys = weights
        .iter()
        .flat_map(|l| l.iter().map(|&(k, _)| k + 1))
        .max()
        .unwrap_or(0);
    let mut parent: Vec<usize> = (0..m + num_keys).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for (s, list) in weights.iter().enumerate() {
        for &(k, _) in list {
            let (a, b) = (find(&mut parent, s), find(&mut parent, m + k));
            parent[a] = b;
        }
    }
    let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
    for (s, list) in weights.iter().enumerate() {
        if list.is_empty() {
            continue;
        }
        let root = find(&mut parent, s);
        match groups.iter_mut().find(|(r, _)| *r == root) {
            Some((_, list)) => list.push(s),
            None => groups.push((root, vec![s])),
        }
    }
    for (_, students) in groups {
        let mut used: Vec<usize> = Vec::new();
        for (i, &s) in students.iter().enumerate() {
            let target = best_total(weights, &students[i..], &used);
            for &(k, w) in &weights[s] {
                if used.contains(&k) {
                    continue;
                }
                used.push(k);
                if w + best_total(weights, &students[i + 1..], &used) == target {
                    paired[s] = Some(k);
                    break;
                }
                used.pop();
            }
        }
    }
    paired
}

/// The largest total weight of a one-to-one pairing of `students` with
/// key piles not `used` (a pile may stay unpaired).
fn best_total(weights: &[Vec<(usize, i64)>], students: &[usize], used: &[usize]) -> i64 {
    let mut keys: Vec<usize> = Vec::new();
    for &s in students {
        for &(k, _) in &weights[s] {
            if !used.contains(&k) && !keys.contains(&k) {
                keys.push(k);
            }
        }
    }
    if students.is_empty() || keys.is_empty() {
        return 0;
    }
    let size = students.len().max(keys.len());
    let mut cost = vec![vec![0i64; size]; size];
    for (r, &s) in students.iter().enumerate() {
        for &(k, w) in &weights[s] {
            if let Some(c) = keys.iter().position(|&x| x == k) {
                cost[r][c] = -w;
            }
        }
    }
    -hungarian_min_cost(&cost)
}

/// The smallest total cost of a perfect assignment in a square matrix
/// (the Hungarian algorithm with potentials).
fn hungarian_min_cost(cost: &[Vec<i64>]) -> i64 {
    let n = cost.len();
    let inf = i64::MAX / 4;
    let mut u = vec![0i64; n + 1];
    let mut v = vec![0i64; n + 1];
    let mut p = vec![0usize; n + 1];
    let mut way = vec![0usize; n + 1];
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0;
        let mut minv = vec![inf; n + 1];
        let mut used = vec![false; n + 1];
        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = inf;
            let mut j1 = 0;
            for j in 1..=n {
                if !used[j] {
                    let cur = cost[i0 - 1][j - 1] - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=n {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    (1..=n).map(|j| cost[p[j] - 1][j - 1]).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pairs for piles `piles` (0 the pool, -1 hidden) and keys `keys`.
    fn inp(piles: &[f64], keys: &[f64]) -> Vec<f64> {
        piles.iter().zip(keys).flat_map(|(&p, &k)| [p, k]).collect()
    }

    #[test]
    fn credit_is_the_share_of_cards_in_place() {
        // Key: {0,1,2} {3,4}; student: {0,1} {2,3,4}.
        let x = inp(&[1.0, 1.0, 2.0, 2.0, 2.0], &[1.0, 1.0, 1.0, 2.0, 2.0]);
        assert_eq!(card_sort(CardSortOut::Credit { partial: true }, &x), 0.8);
        assert_eq!(card_sort(CardSortOut::Credit { partial: false }, &x), 0.0);
        assert_eq!(card_sort(CardSortOut::KeyPiles, &x), 2.0);
        assert_eq!(card_sort(CardSortOut::PilesMade, &x), 2.0);
        // Card 2 is the one to move.
        let moves: Vec<f64> = (0..5)
            .map(|c| card_sort(CardSortOut::ToMove { card: c }, &x))
            .collect();
        assert_eq!(moves, [0.0, 0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn pile_numbers_do_not_matter_and_hidden_cards_take_no_part() {
        let x = inp(&[3.0, 3.0, 1.0, -1.0], &[7.0, 7.0, 8.0, 7.0]);
        assert_eq!(card_sort(CardSortOut::Credit { partial: false }, &x), 1.0);
        assert_eq!(card_sort(CardSortOut::KeyPiles, &x), 2.0);
    }

    #[test]
    fn a_card_alone_earns_only_when_it_belongs_alone() {
        // Key {0,1}; student {0} and 1 in the pool.
        let x = inp(&[1.0, 0.0], &[1.0, 1.0]);
        assert_eq!(card_sort(CardSortOut::Credit { partial: true }, &x), 0.0);
        assert_eq!(card_sort(CardSortOut::ToMove { card: 0 }, &x), 1.0);
        // A pool card is never marked.
        assert_eq!(card_sort(CardSortOut::ToMove { card: 1 }, &x), 0.0);
        assert_eq!(card_sort(CardSortOut::Credit { partial: true }, &[]), 0.0);
    }

    #[test]
    fn the_tie_rule_pairs_the_first_student_pile_with_the_first_key_pile() {
        // Key {0,1} {2,3}; student one pile {0,1,2,3}: either key pile
        // reaches 2; the first (by its first card) is taken.
        let x = inp(&[1.0, 1.0, 1.0, 1.0], &[1.0, 1.0, 2.0, 2.0]);
        let moves: Vec<f64> = (0..4)
            .map(|c| card_sort(CardSortOut::ToMove { card: c }, &x))
            .collect();
        assert_eq!(moves, [0.0, 0.0, 1.0, 1.0]);
    }
}
