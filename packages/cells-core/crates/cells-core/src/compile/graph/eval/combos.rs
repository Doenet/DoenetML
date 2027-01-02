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
use crate::sym::Tree;

/// The most random leaves a combination is made of.
const MAX_LEAVES: usize = 8;
/// The most values one leaf takes in an enumeration.
const MAX_VALUES: usize = 5_000;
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
            // A sequence's own, its `to` from its `length`, and the count of
            // one a repeat goes over.
            | OpSpec::Vec(
                VecOp::SequenceParams { .. } | VecOp::SequenceCount { .. }
            )
    )
}

/// A random leaf: what a combination gives a value.
#[derive(Clone, Copy)]
pub(super) enum Leaf {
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
    /// wrote or a selection drew, through what passes it on; a list's
    /// entries all are, or a sequence fills them.
    fn given_entry(&self, mut v: GraphNode) -> bool {
        for _ in 0..16 {
            match &self.g.defs[v.index()] {
                Def::Alias(x) => v = *x,
                Def::Given(_) => return true,
                _ => return self.pick_of(v).is_some(),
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
    pub(super) fn leaves_of(&mut self, roots: &[GraphNode]) -> Option<Vec<(GraphNode, Leaf)>> {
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

    /// The value of node `n` where each leaf has its value in `env`, a
    /// math's the number it evaluates to: NaN where it is no number, and
    /// the missing value where it names an entry past those there are.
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
            Def::Given(k) | Def::Const(k) => k.get().or_else(|| self.math_number(n)),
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
                // A math's number, and a number as math: the number held
                // for either.
                GraphOp::Spec(OpSpec::Sym(SymKind::Evaluate | SymKind::NumberAsMath { .. })) => {
                    read(*op.inputs().first()?, memo)
                }
                // A selection of one read in a math: its one value.
                GraphOp::Spec(OpSpec::Sym(SymKind::LiveList { n: 1, width: 1, .. })) => {
                    match op.inputs()[..] {
                        [count, value] if read(count, memo)? == 1.0 => read(value, memo),
                        _ => None,
                    }
                }
                // A math lowered to numbers is its value, its first input.
                GraphOp::Template(i)
                    if g.templates[i as usize].blank
                        && g.templates[i as usize].post == crate::program::Post::None =>
                {
                    read(*op.inputs().first()?, memo)
                }
                // One of constants is its value, whatever its form.
                GraphOp::Spec(OpSpec::Sym(_)) => self.math_number(n),
                // A repeat's value over a sequence, which its index gives:
                // no other entry of a sequence is analysed (CHOICES-2.6).
                GraphOp::Spec(spec @ OpSpec::Vec(VecOp::SequenceEntry { .. }))
                    if self.is_iteration(op.inputs()[0]) =>
                {
                    let vals: Option<Vec<f64>> =
                        op.inputs().iter().map(|&v| read(v, memo)).collect();
                    evaluate(spec, &vals?, 0)
                }
                GraphOp::Spec(spec) if !analysable(spec) => None,
                // An entry of a list the author wrote or a selection drew,
                // not one a sequence fills (CHOICES-2.6): past the index,
                // every entry one. The one of each iteration, a repeat's
                // value among them, is any (CHOICES-2.1, #5346).
                GraphOp::Spec(OpSpec::Vec(VecOp::Choose { .. }))
                    if !self.is_iteration(op.inputs()[0])
                        && !(op.inputs()[1..].iter()).all(|&v| self.given_entry(v)) =>
                {
                    None
                }
                GraphOp::Template(i) => {
                    let tree = self.arithmetic(i)?;
                    number_of(&tree, &mut |k| read(op.inputs()[k as usize], memo))
                }
                GraphOp::Spec(spec) => {
                    let mut vals = Vec::with_capacity(op.inputs().len());
                    for &v in op.inputs() {
                        vals.push(read(v, memo)?);
                    }
                    evaluate(spec, &vals, 0)
                }
            },
            Def::VecOut(head, k) => match &g.defs[head.index()] {
                Def::Op(op) => match **op {
                    GraphOp::Spec(spec @ OpSpec::Vec(_)) if analysable(spec) => {
                        let mut vals = Vec::with_capacity(op.inputs().len());
                        for &v in op.inputs() {
                            if self.edge(*head, v) == Verdict::Missing {
                                return None;
                            }
                            vals.push(self.value_at(v, env, memo)?);
                        }
                        evaluate(spec, &vals, *k as usize)
                    }
                    _ => None,
                },
                _ => None,
            },
        }
    }

    /// Symbolic template `i`, as its text writes it, each leaf the place of
    /// the input it reads; None for one with an operation applied to it, or
    /// that reads several values as one.
    fn arithmetic(&self, i: u32) -> Option<Rc<Tree<u32>>> {
        if let Some(tree) = self.trees.borrow().get(&i) {
            return tree.clone();
        }
        let template = &self.g.templates[i as usize];
        let plain = !template.blank
            && template.post == crate::program::Post::None
            && template.shaped.iter().all(Option::is_none);
        let mut engine = self.engine.borrow_mut();
        let engine = engine.get_or_insert_with(crate::sym::Engine::new);
        let tree = plain
            .then(|| template.tree(self.c, engine, &mut |k| k))
            .flatten()
            .map(Rc::new);
        self.trees.borrow_mut().insert(i, tree.clone());
        tree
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
                        return Some(vec![crate::program::MISSING]);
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
                    // An entry that isn't there leaves out nothing.
                    if crate::program::is_missing(x) {
                        continue;
                    }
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

    /// What number node `n` is, as a sum of the values it reads, each some
    /// number of times, and a constant (CHOICES-2.5): `$i+5` less `$i` is
    /// 5 whatever `$i` is, however many values it has. None where it is no
    /// such sum, or may be no number.
    fn sum_of(&mut self, n: GraphNode, budget: &mut u32) -> Option<Sum> {
        *budget = budget.checked_sub(1)?;
        if self.nonconst[n.index()] {
            return None;
        }
        let range = self.range(n);
        if let Some(v) = range.as_point() {
            return v.is_finite().then(|| Sum::constant(v));
        }
        if let Some(ScopeLeaf::IterIndex(t)) = self.g.scope_leaves.get(&n) {
            return Some(Sum::of(Term::Iteration(*t)));
        }
        if let Some(sum) = self.sum_of_op(n, budget) {
            return Some(sum);
        }
        match range {
            Range::Span(lo, hi) if lo.is_finite() && hi.is_finite() => Some(Sum::of(Term::Node(n))),
            _ => None,
        }
    }

    /// [`Self::sum_of`], of what `n` is computed from.
    fn sum_of_op(&mut self, n: GraphNode, budget: &mut u32) -> Option<Sum> {
        let g = self.g;
        if g.scope_leaves.contains_key(&n)
            || g.select_reads.contains_key(&n)
            || self.later.contains_key(&n)
        {
            return None;
        }
        let mut read = |k: &mut Self, u: GraphNode, v: GraphNode| match k.edge(u, v) {
            Verdict::Missing => None,
            _ => k.sum_of(v, budget),
        };
        match &g.defs[n.index()] {
            Def::Alias(v) => read(self, n, *v),
            Def::Op(op) => {
                let spec = match **op {
                    GraphOp::Spec(spec) => spec,
                    // A math lowered to numbers is its value.
                    GraphOp::Template(i) if g.templates[i as usize].blank => OpSpec::Copy,
                    GraphOp::Template(i) => {
                        let tree = self.arithmetic(i)?;
                        return sum_of_tree(&tree, &mut |k| read(self, n, op.inputs()[k as usize]));
                    }
                };
                // A repeat's value over a sequence, each a step past the last.
                // Its excludes are padded with blanks, which leave out none.
                if let (
                    OpSpec::Vec(VecOp::SequenceEntry { .. }),
                    &[at, from, step, _, ref out @ ..],
                ) = (spec, op.inputs())
                {
                    let blank = |v: &GraphNode| match &g.defs[self.named(*v).index()] {
                        Def::Const(v) => v.get().is_some_and(f64::is_nan),
                        _ => false,
                    };
                    if !out.iter().all(blank) {
                        return None;
                    }
                    if !matches!(
                        g.scope_leaves.get(&self.named(at)),
                        Some(ScopeLeaf::IterIndex(_))
                    ) {
                        return None;
                    }
                    let step = read(self, n, step)?.as_constant()?;
                    let past = read(self, n, at)?.plus(&Sum::constant(-1.0));
                    return Some(read(self, n, from)?.plus(&past.times(step)));
                }
                let a = read(self, n, *op.inputs().first()?)?;
                if let OpSpec::Sym(SymKind::LiveList { n: 1, width: 1, .. }) = spec
                    && a.as_constant() == Some(1.0)
                {
                    return read(self, n, *op.inputs().get(1)?);
                }
                match spec {
                    OpSpec::Copy
                    | OpSpec::Shown
                    | OpSpec::ReadOnly
                    | OpSpec::Sym(SymKind::Evaluate | SymKind::NumberAsMath { .. }) => {
                        return Some(a);
                    }
                    OpSpec::Negate => return Some(a.times(-1.0)),
                    // Of a whole number, itself.
                    OpSpec::Round
                    | OpSpec::Floor
                    | OpSpec::Ceil
                    | OpSpec::SnapFloor
                    | OpSpec::SnapCeil => {
                        return match a.as_constant() {
                            Some(v) => evaluate(spec, &[v], 0)
                                .filter(|v| v.is_finite())
                                .map(Sum::constant),
                            None => a.is_whole().then_some(a),
                        };
                    }
                    _ => {}
                }
                let &[_, y] = op.inputs() else { return None };
                let b = read(self, n, y)?;
                match spec {
                    OpSpec::Add => Some(a.plus(&b)),
                    OpSpec::Sub => Some(a.plus(&b.times(-1.0))),
                    OpSpec::RSub => Some(b.plus(&a.times(-1.0))),
                    OpSpec::Mul => match (a.as_constant(), b.as_constant()) {
                        (Some(k), _) => Some(b.times(k)),
                        (_, Some(k)) => Some(a.times(k)),
                        _ => None,
                    },
                    OpSpec::Div => a.over(b.as_constant()?),
                    OpSpec::RDiv => b.over(a.as_constant()?),
                    _ => None,
                }
            }
            // A sequence of a `length`, not counted to a `to`: its `from`,
            // its `step` and that length.
            Def::VecOut(head, k) => {
                let Def::Op(op) = &g.defs[head.index()] else {
                    return None;
                };
                let GraphOp::Spec(OpSpec::Vec(VecOp::SequenceParams { given })) = **op else {
                    return None;
                };
                if given & 0b1010 != 0b1000 {
                    return None;
                }
                let bit = match k {
                    0 => 0b0001,
                    1 => 0b0100,
                    _ => 0b1000,
                };
                if given & bit == 0 {
                    return Some(Sum::constant(1.0));
                }
                let at = (given & 0xF & (bit - 1)).count_ones() as usize;
                let sum = read(self, *head, *op.inputs().get(at)?)?;
                (*k < 2 || sum.is_whole()).then_some(sum)
            }
            _ => None,
        }
    }

    /// The least `sum` can be: every value it reads at an end of its range.
    fn least(&mut self, sum: &Sum) -> f64 {
        let mut least = sum.constant;
        for &(term, times) in &sum.terms {
            let r = match term {
                Term::Iteration(t) => self.iteration(t),
                Term::Node(n) => self.range(n),
            };
            let Range::Span(lo, hi) = r else {
                return f64::NEG_INFINITY;
            };
            least += times * if times > 0.0 { lo } else { hi };
        }
        least
    }

    /// Whether the sequence from node `from` to node `to` by `step` surely
    /// holds as many values as are drawn from it and left out of it
    /// (CHOICES-2.5): `drawn` of them, or, where that is more than one, as
    /// many as the node `counted` says, at most `most` where an iteration
    /// with no end doesn't give it; and `left_out`. For parameters that
    /// can't be enumerated: an index of a repeat an input lengthens. None
    /// where it may not, else whether the count has no end.
    pub(super) fn surely_holds(
        &mut self,
        [from, step, to]: [GraphNode; 3],
        drawn: f64,
        counted: Option<(GraphNode, f64)>,
        left_out: usize,
    ) -> Option<bool> {
        let budget = &mut 1_000;
        let step = self.sum_of(step, budget)?.as_constant()?;
        let from = self.sum_of(from, budget)?;
        let steps = self
            .sum_of(to, budget)?
            .plus(&from.times(-1.0))
            .over(step)?;
        let Some((node, most)) = counted else {
            let held = sequence_count(0.0, 1.0, self.least(&steps));
            return (held - left_out as f64 >= drawn).then_some(false);
        };
        let (count, endless) = self.count_held(node, most)?;
        // Drawn again, one is enough.
        let count = match drawn > 1.0 {
            true => count,
            false => Sum::constant(1.0),
        };
        let spare = steps.plus(&count.times(-1.0));
        let held = self.least(&spare) + 1.0 - left_out as f64;
        // A step floating point leaves just short of whole is whole.
        (held >= -1e-9).then_some(endless)
    }

    /// The count node `node` is, and whether it has no end: an index of a
    /// repeat an input lengthens. None where it may be no whole number from
    /// 0, or more than `most` otherwise.
    fn count_held(&mut self, node: GraphNode, most: f64) -> Option<(Sum, bool)> {
        let count = self.sum_of(node, &mut 1_000)?;
        let greatest = -self.least(&count.times(-1.0));
        let endless = greatest == f64::INFINITY
            && count.terms.iter().any(
                |&(t, _)| matches!(t, Term::Iteration(t) if self.iteration(t).as_point().is_none()),
            );
        (count.is_whole() && self.least(&count) >= 0.0 && (greatest <= most || endless))
            .then_some((count, endless))
    }

    /// Whether the count node `node` is has no end ([`count_held`]).
    ///
    /// [`count_held`]: Self::count_held
    pub(super) fn count_is_endless(&mut self, node: GraphNode) -> bool {
        matches!(self.count_held(node, 0.0), Some((_, true)))
    }
}

/// The number `tree` is, by the operations a parameter may combine values
/// with (CHOICES-2.6), its leaves' numbers `leaf` gives: NaN where it is
/// none; None for any other form.
fn number_of(tree: &Tree<u32>, leaf: &mut dyn FnMut(u32) -> Option<f64>) -> Option<f64> {
    let mut all = |trees: &[Tree<u32>], from: f64, op: fn(f64, f64) -> f64| {
        trees
            .iter()
            .try_fold(from, |acc, t| Some(op(acc, number_of(t, leaf)?)))
    };
    Some(match tree {
        Tree::Num(v) => *v,
        Tree::Cell { cell, .. } => leaf(*cell)?,
        Tree::Add(terms) => all(terms, 0.0, |a, b| a + b)?,
        Tree::Mul(factors) => all(factors, 1.0, |a, b| a * b)?,
        Tree::Sub(a, b) => number_of(a, leaf)? - number_of(b, leaf)?,
        Tree::Div(a, b) => number_of(a, leaf)? / number_of(b, leaf)?,
        Tree::Neg(a) => -number_of(a, leaf)?,
        Tree::Apply(f, a) => {
            let spec = match f.as_str() {
                "abs" => OpSpec::Abs,
                "floor" => OpSpec::SnapFloor,
                "ceil" => OpSpec::SnapCeil,
                "round" => OpSpec::RoundMath,
                _ => return None,
            };
            evaluate(spec, &[number_of(a, leaf)?], 0)?
        }
        Tree::Call(f, args) => {
            let spec = match f.as_str() {
                "min" => OpSpec::Min,
                "max" => OpSpec::Max,
                _ => return None,
            };
            let (first, rest) = args.split_first()?;
            let mut v = number_of(first, leaf)?;
            for a in rest {
                v = evaluate(spec, &[v, number_of(a, leaf)?], 0)?;
            }
            v
        }
        _ => return None,
    })
}

/// [`number_of`], as a [`Sum`].
fn sum_of_tree(tree: &Tree<u32>, leaf: &mut dyn FnMut(u32) -> Option<Sum>) -> Option<Sum> {
    Some(match tree {
        Tree::Num(v) => Sum::constant(*v),
        Tree::Cell { cell, .. } => leaf(*cell)?,
        Tree::Add(terms) => {
            let mut sum = Sum::constant(0.0);
            for t in terms {
                sum = sum.plus(&sum_of_tree(t, leaf)?);
            }
            sum
        }
        Tree::Mul(factors) => {
            let mut product = Sum::constant(1.0);
            for t in factors {
                let t = sum_of_tree(t, leaf)?;
                product = match (product.as_constant(), t.as_constant()) {
                    (Some(k), _) => t.times(k),
                    (_, Some(k)) => product.times(k),
                    _ => return None,
                };
            }
            product
        }
        Tree::Sub(a, b) => sum_of_tree(a, leaf)?.plus(&sum_of_tree(b, leaf)?.times(-1.0)),
        Tree::Div(a, b) => sum_of_tree(a, leaf)?.over(sum_of_tree(b, leaf)?.as_constant()?)?,
        Tree::Neg(a) => sum_of_tree(a, leaf)?.times(-1.0),
        _ => return None,
    })
}

/// What a [`Sum`] adds: a value of its own.
#[derive(Clone, Copy, PartialEq)]
enum Term {
    /// The position of an iteration of a template.
    Iteration(TemplateId),
    /// The value of a node of a known range.
    Node(GraphNode),
}

/// Values each taken a number of times, and a constant, added.
#[derive(Clone)]
struct Sum {
    constant: f64,
    terms: Vec<(Term, f64)>,
}

impl Sum {
    fn constant(constant: f64) -> Sum {
        Sum {
            constant,
            terms: Vec::new(),
        }
    }

    fn of(term: Term) -> Sum {
        Sum {
            constant: 0.0,
            terms: vec![(term, 1.0)],
        }
    }

    fn as_constant(&self) -> Option<f64> {
        self.terms.is_empty().then_some(self.constant)
    }

    fn times(&self, k: f64) -> Sum {
        Sum {
            constant: self.constant * k,
            terms: (self.terms.iter())
                .map(|&(t, n)| (t, n * k))
                .filter(|&(_, n)| n != 0.0)
                .collect(),
        }
    }

    /// Divided by `k`; None by 0.
    fn over(&self, k: f64) -> Option<Sum> {
        (k != 0.0).then(|| Sum {
            constant: self.constant / k,
            terms: self.terms.iter().map(|&(t, n)| (t, n / k)).collect(),
        })
    }

    fn plus(&self, other: &Sum) -> Sum {
        let mut sum = self.clone();
        sum.constant += other.constant;
        for &(term, n) in &other.terms {
            match sum.terms.iter_mut().find(|(t, _)| *t == term) {
                Some((_, m)) => *m += n,
                None => sum.terms.push((term, n)),
            }
        }
        sum.terms.retain(|&(_, n)| n != 0.0);
        sum
    }

    /// Whether it is a whole number whatever the iterations it reads.
    fn is_whole(&self) -> bool {
        self.constant.fract() == 0.0
            && (self.terms.iter())
                .all(|&(t, n)| matches!(t, Term::Iteration(_)) && n.fract() == 0.0)
    }
}
