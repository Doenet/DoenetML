//! Every combination of values a selection's parameters can take
//! together (CHOICES-2.5, #5395): where ranges taken one by one say a
//! selection may fail, the load enumerates the values of the random
//! leaves its parameters read: each pick of another selection, each
//! iteration's index. It evaluates the parameters at each combination,
//! so `$a` and `$a+2` are taken together, and the entries of a selection
//! without replacement are different. The combinations enumerated hold
//! every one a build can make (they may hold more, as an order a
//! selection sorts in is not taken), so where each can be made, the
//! selection always can.

use super::*;
use crate::program::{Avoid, VecOp};

/// The most random leaves a combination is made of.
const MAX_LEAVES: usize = 8;
/// The most values one leaf takes in an enumeration.
const MAX_VALUES: usize = 400;
/// The most combinations, partial ones counted, an enumeration visits.
const MAX_VISITS: usize = 50_000;
/// The most nodes an enumeration reads, to find its leaves.
const MAX_NODES: usize = 4_000;

/// Whether a parameter may combine values with operator `spec`: those
/// CHOICES-2.6 lists (`+`, `-`, `*`, `/`, `min`, `max`, `abs`, `floor`,
/// `ceil` and `round`), what passes a value on as it is, and an entry of a
/// list. A power or a function of a value that varies is no parameter the
/// load analyses (`doenet-e0074`), however few its values.
fn analysable(spec: OpSpec) -> bool {
    matches!(
        spec,
        OpSpec::Add
            | OpSpec::Sub
            | OpSpec::RSub
            | OpSpec::Mul
            | OpSpec::Div
            | OpSpec::RDiv
            | OpSpec::Negate
            | OpSpec::Min
            | OpSpec::Max
            | OpSpec::Abs
            | OpSpec::Floor
            | OpSpec::Ceil
            | OpSpec::SnapFloor
            | OpSpec::SnapCeil
            | OpSpec::Round
            | OpSpec::RoundMath
            | OpSpec::Copy
            | OpSpec::Shown
            | OpSpec::ReadOnly
            | OpSpec::Vec(VecOp::Choose { .. })
            // A sequence's own, its `to` from its `length`, and the count
            // and a value of one a repeat goes over.
            | OpSpec::Vec(
                VecOp::SequenceParams { .. }
                    | VecOp::SequenceCount { .. }
                    | VecOp::SequenceEntry { .. }
            )
    )
}

/// A random leaf: what a combination gives a value.
#[derive(Clone, Copy)]
enum Leaf {
    /// The position of an iteration of a template, from 1 to its count.
    Iteration(TemplateId),
    /// One of the values of a `<select>`'s members.
    Member,
    /// Output `k` of pick `head`, a draw of values from a sequence or of
    /// primes.
    Pick(GraphNode, usize),
}

/// A pick: its operator and inputs.
struct Pick<'g> {
    op: VecOp,
    inputs: &'g [GraphNode],
}

impl Constants<'_, '_> {
    /// The pick node `u` is an output of: its head, the output and the
    /// pick.
    fn pick_of(&self, u: GraphNode) -> Option<(GraphNode, usize, Pick<'_>)> {
        let g = self.g;
        let (head, k) = match g.defs[u.index()] {
            Def::VecOut(head, k) => (head, k as usize),
            Def::Op(_) => (u, 0),
            _ => return None,
        };
        let Def::Op(op) = &g.defs[head.index()] else {
            return None;
        };
        match **op {
            GraphOp::Spec(OpSpec::Vec(
                vop @ (VecOp::SequencePick { .. } | VecOp::Draws { .. }),
            )) => Some((
                head,
                k,
                Pick {
                    op: vop,
                    inputs: op.inputs(),
                },
            )),
            _ => None,
        }
    }

    /// Whether node `v`, read by an entry of a list, is a value the author
    /// wrote, through what passes it on; a list's entries all are, or a
    /// sequence fills them.
    fn given_entry(&self, mut v: GraphNode) -> bool {
        for _ in 0..16 {
            match &self.g.defs[v.index()] {
                Def::Alias(x) => v = *x,
                Def::Given(_) => return true,
                _ => return false,
            }
        }
        false
    }

    /// The random leaf node `u` is, if it is one.
    fn leaf(&self, u: GraphNode) -> Option<Leaf> {
        match self.g.scope_leaves.get(&u) {
            Some(ScopeLeaf::IterIndex(t)) => return Some(Leaf::Iteration(*t)),
            Some(_) => return None,
            None => {}
        }
        if self.g.select_reads.contains_key(&u) {
            return Some(Leaf::Member);
        }
        self.pick_of(u).map(|(head, k, _)| Leaf::Pick(head, k))
    }

    /// What leaf `u` reads to have its values: an iteration's count, a
    /// select's members, a pick's parameters (not its seed).
    fn leaf_reads(&self, u: GraphNode, leaf: Leaf) -> Vec<GraphNode> {
        match leaf {
            Leaf::Iteration(t) => self.repeat_count(t).into_iter().collect(),
            Leaf::Member => self.g.select_reads[&u].clone(),
            Leaf::Pick(..) => match self.pick_of(u) {
                Some((_, _, pick)) => pick.inputs[1..].to_vec(),
                None => Vec::new(),
            },
        }
    }

    /// The random leaves `roots` read, each after the leaves it reads;
    /// None where they are too many or a read reaches what varies.
    fn leaves_of(&mut self, roots: &[GraphNode]) -> Option<Vec<(GraphNode, Leaf)>> {
        let mut out: Vec<(GraphNode, Leaf)> = Vec::new();
        let mut seen: FxMap<GraphNode, ()> = FxMap::default();
        let mut stack: Vec<(GraphNode, bool)> = roots.iter().rev().map(|&n| (n, false)).collect();
        while let Some((u, done)) = stack.pop() {
            if done {
                if let Some(leaf) = self.leaf(u) {
                    out.push((u, leaf));
                    if out.len() > MAX_LEAVES {
                        return None;
                    }
                }
                continue;
            }
            if seen.insert(u, ()).is_some() {
                continue;
            }
            if seen.len() > MAX_NODES || self.nonconst[u.index()] || self.is_axis(u) {
                return None;
            }
            // A value the load knows is read as it is.
            if self.range(u).as_point().is_some() && self.leaf(u).is_none() {
                continue;
            }
            if matches!(
                self.g.scope_leaves.get(&u),
                Some(ScopeLeaf::Varies | ScopeLeaf::Draw)
            ) {
                return None;
            }
            stack.push((u, true));
            let reads = match self.leaf(u) {
                Some(leaf) => self.leaf_reads(u, leaf),
                None => self.deps(u),
            };
            for v in reads.into_iter().rev() {
                stack.push((v, false));
            }
        }
        Some(out)
    }

    /// The value of node `n` where each leaf has its value in `env`;
    /// None where it can't be told.
    fn value_at(
        &self,
        n: GraphNode,
        env: &FxMap<GraphNode, f64>,
        memo: &mut FxMap<GraphNode, Option<f64>>,
    ) -> Option<f64> {
        if let Some(&v) = env.get(&n) {
            return Some(v);
        }
        if let Some(&v) = memo.get(&n) {
            return v;
        }
        let v = self.value_at_uncached(n, env, memo);
        memo.insert(n, v);
        v
    }

    fn value_at_uncached(
        &self,
        n: GraphNode,
        env: &FxMap<GraphNode, f64>,
        memo: &mut FxMap<GraphNode, Option<f64>>,
    ) -> Option<f64> {
        let g = self.g;
        if self.nonconst[n.index()] {
            return None;
        }
        if self.leaf(n).is_none()
            && let Some(v) = self.known(n).as_point()
        {
            return Some(v);
        }
        if self.leaf(n).is_some() || g.scope_leaves.contains_key(&n) || self.later.contains_key(&n)
        {
            return None;
        }
        let read = |v: GraphNode, memo: &mut FxMap<GraphNode, Option<f64>>| {
            if self.edge(n, v) == Verdict::Missing {
                None
            } else {
                self.value_at(v, env, memo)
            }
        };
        match &g.defs[n.index()] {
            Def::Given(k) | Def::Const(k) => k.get(),
            Def::Unset => None,
            Def::Alias(v) => read(*v, memo),
            Def::Op(op) => match **op {
                // The number of the letters a selection drew or picked.
                GraphOp::Spec(OpSpec::Sym(SymKind::LetterNumber)) => match op.inputs()[..] {
                    [x] => match self.lettered(n, x) {
                        Some((by, number)) => self.read_at(by, number, env, memo),
                        None => self.letter_number(read(x, memo)?).as_point(),
                    },
                    _ => None,
                },
                GraphOp::Spec(spec) if !analysable(spec) => None,
                // An entry of a list the author wrote, not one a sequence
                // fills (CHOICES-2.6): past the index, every entry given.
                // The one of each iteration, a repeat's value among them, is
                // any (CHOICES-2.1, #5346).
                GraphOp::Spec(OpSpec::Vec(VecOp::Choose { .. }))
                    if !self.is_iteration(op.inputs()[0])
                        && !(op.inputs()[1..].iter()).all(|&v| self.given_entry(v)) =>
                {
                    None
                }
                // The count or a value of a sequence, whose excludes not
                // written are missing.
                GraphOp::Spec(OpSpec::Vec(
                    vop @ (VecOp::SequenceCount { .. } | VecOp::SequenceEntry { .. }),
                )) => {
                    let mut vals = Vec::with_capacity(op.inputs().len());
                    for &v in op.inputs() {
                        vals.push(read(v, memo)?);
                    }
                    let mut out = [0.0];
                    vop.eval(&vals, &mut out);
                    Some(out[0]).filter(|v| !v.is_nan())
                }
                GraphOp::Spec(OpSpec::Sym(_)) | GraphOp::Template(_) => None,
                GraphOp::Spec(spec) => {
                    let mut rs = Vec::with_capacity(op.inputs().len());
                    for &v in op.inputs() {
                        rs.push(Range::point(read(v, memo)?));
                    }
                    apply(spec, &rs, 0).as_point()
                }
            },
            Def::VecOut(head, k) => match &g.defs[head.index()] {
                Def::Op(op) => match **op {
                    GraphOp::Spec(spec @ OpSpec::Vec(_)) if analysable(spec) => {
                        let mut rs = Vec::with_capacity(op.inputs().len());
                        for &v in op.inputs() {
                            if self.edge(*head, v) == Verdict::Missing {
                                return None;
                            }
                            rs.push(Range::point(self.value_at(v, env, memo)?));
                        }
                        apply(spec, &rs, *k as usize).as_point()
                    }
                    _ => None,
                },
                _ => None,
            },
        }
    }

    /// The values leaf `u` can take where the leaves before it have theirs
    /// in `env`; None where they can't be told or are too many.
    fn leaf_values(
        &self,
        u: GraphNode,
        leaf: Leaf,
        env: &FxMap<GraphNode, f64>,
    ) -> Option<Vec<f64>> {
        let mut memo = FxMap::default();
        match leaf {
            Leaf::Iteration(t) => {
                let count = self.value_at(self.repeat_count(t)?, env, &mut memo)?;
                if !count.is_finite() || count > MAX_VALUES as f64 {
                    return None;
                }
                Some(
                    (1..=(count.floor().max(0.0) as usize))
                        .map(|i| i as f64)
                        .collect(),
                )
            }
            Leaf::Member => {
                let members = &self.g.select_reads[&u];
                let mut out = Vec::with_capacity(members.len());
                for &m in members {
                    out.push(self.read_at(u, m, env, &mut memo)?);
                }
                Some(out)
            }
            Leaf::Pick(head, k) => {
                let (_, _, pick) = self.pick_of(u)?;
                let at = |i: usize, memo: &mut FxMap<GraphNode, Option<f64>>| {
                    self.read_at(head, pick.inputs[i], env, memo)
                };
                let (n_params, n_exclude, replace, counted, n) = match pick.op {
                    VecOp::SequencePick { n_exclude } => (3, n_exclude as usize, true, false, 1),
                    VecOp::Draws {
                        dist:
                            Dist::Sequence {
                                replace,
                                avoid: Avoid::Nothing,
                                runs: false,
                                ..
                            },
                        n,
                        n_exclude,
                        counted,
                    } => (3, n_exclude as usize, replace, counted, n as usize),
                    VecOp::Draws {
                        dist:
                            Dist::Primes {
                                replace,
                                avoid: Avoid::Nothing,
                                ..
                            },
                        n,
                        n_exclude,
                        counted,
                    } => (2, n_exclude as usize, replace, counted, n as usize),
                    _ => return None,
                };
                // An entry past those drawn is the missing value.
                if counted {
                    let count = at(pick.inputs.len() - 1, &mut memo)?;
                    if !(count.fract() == 0.0 && (0.0..=n as f64).contains(&count)) {
                        return None;
                    }
                    if k as f64 >= count {
                        return Some(vec![f64::NAN]);
                    }
                }
                let mut values = if n_params == 3 {
                    let (f, s, to) = (at(1, &mut memo)?, at(2, &mut memo)?, at(3, &mut memo)?);
                    if !(f.is_finite() && s.is_finite() && to.is_finite()) || s == 0.0 {
                        return None;
                    }
                    let count = sequence_count(f, s, to);
                    if count > MAX_VALUES as f64 {
                        return None;
                    }
                    (0..count.max(0.0) as usize)
                        .map(|i| f + i as f64 * s)
                        .collect::<Vec<f64>>()
                } else {
                    let (f, to) = (at(1, &mut memo)?, at(2, &mut memo)?);
                    let primes = primes_between(f, to)?;
                    if primes.len() > MAX_VALUES {
                        return None;
                    }
                    primes.into_iter().map(|p| p as f64).collect()
                };
                for i in 0..n_exclude {
                    let x = at(1 + n_params + i, &mut memo)?;
                    if !x.is_finite() {
                        return None;
                    }
                    values.retain(|&v| (v - x).abs() > 1e-10 * x.abs().max(1.0));
                }
                // Without replacement, no value another entry has.
                if !replace {
                    let others: Vec<f64> = (env.iter())
                        .filter(|&(&v, _)| {
                            matches!(self.leaf(v), Some(Leaf::Pick(h, j)) if h == head && j != k)
                        })
                        .map(|(_, &x)| x)
                        .collect();
                    values.retain(|v| !others.contains(v));
                }
                // A selection that can't be made is an error of its own;
                // what reads it is not told here.
                (!values.is_empty()).then_some(values)
            }
        }
    }

    /// The value of the read `u -> v` where the leaves have theirs in
    /// `env`.
    fn read_at(
        &self,
        u: GraphNode,
        v: GraphNode,
        env: &FxMap<GraphNode, f64>,
        memo: &mut FxMap<GraphNode, Option<f64>>,
    ) -> Option<f64> {
        if self.edge(u, v) == Verdict::Missing {
            return None;
        }
        self.value_at(v, env, memo)
    }

    /// Whether `ok` holds of the values of `roots` at every combination of
    /// the random leaves they read: Some(true) where it does, Some(false)
    /// where one combination fails, None where the combinations can't be
    /// enumerated.
    pub(super) fn every_combination(
        &mut self,
        roots: &[GraphNode],
        ok: impl Fn(&[f64]) -> bool,
    ) -> Option<bool> {
        let leaves = self.leaves_of(roots)?;
        let mut env: FxMap<GraphNode, f64> = FxMap::default();
        let mut visits = 0usize;
        // Depth first, a leaf's values told by the leaves before it.
        fn walk(
            k: &Constants<'_, '_>,
            leaves: &[(GraphNode, Leaf)],
            roots: &[GraphNode],
            env: &mut FxMap<GraphNode, f64>,
            visits: &mut usize,
            ok: &dyn Fn(&[f64]) -> bool,
        ) -> Option<bool> {
            *visits += 1;
            if *visits > MAX_VISITS {
                return None;
            }
            let Some(&(u, leaf)) = leaves.first() else {
                let mut memo = FxMap::default();
                let mut vals = Vec::with_capacity(roots.len());
                for &r in roots {
                    vals.push(k.value_at(r, env, &mut memo)?);
                }
                return Some(ok(&vals));
            };
            for v in k.leaf_values(u, leaf, env)? {
                env.insert(u, v);
                let held = walk(k, &leaves[1..], roots, env, visits, ok);
                env.remove(&u);
                if held != Some(true) {
                    return held;
                }
            }
            Some(true)
        }
        walk(self, &leaves, roots, &mut env, &mut visits, &ok)
    }

    /// The values node `n` takes over every combination of the random
    /// leaves it reads, as a range; None where they can't be enumerated
    /// or one is no number.
    pub(super) fn range_over_combinations(&mut self, n: GraphNode) -> Option<Range> {
        let hull = std::cell::Cell::new(None::<Range>);
        let held = self.every_combination(&[n], |vals| {
            let v = vals[0];
            if !v.is_finite() {
                return false;
            }
            hull.set(Some(match hull.get() {
                Some(r) => r.hull(Range::point(v)),
                None => Range::point(v),
            }));
            true
        })?;
        if held { hull.get() } else { None }
    }
}
