//! What no tick changes, and what it can be (ADR 0037): over the template
//! graph as define made it, which nodes are constants, read only through
//! stable references, and the range of each, exact for a document
//! constant; then the check of every load-time choice that reads them.
//!
//! A node is a constant when its definition is a constant leaf, a scope
//! leaf, a given value the writable walk does not reach, or an operator,
//! alias or vector output whose every input is a constant; when it is no
//! counted value; when, computed, every flag that holds it is a constant
//! (a value nothing computes no tick changes, held or not); and when
//! every read it makes through an index is stable: the index lands inside
//! what it indexes in every build ([`Need`]). This is a build's fold rule
//! (`Emit::folded_slots`) lifted to the check and stripped of its scope
//! rule, which the graph needs not, every referent existing in it.
//!
//! A constant's range ([`Range`]) is computed as the walks read a node,
//! through its definition (ADR 0035): a constant leaf is its value; an
//! iteration index ranges over its repeat's count; a draw over `[0, 1)`;
//! a select's stand-in over its members; an operator over all-exact
//! inputs is evaluated, and otherwise applies its range rule. Nothing
//! reads a seed, a count or state, and no cell is computed: the graph
//! holds no value a seed decides.

use super::define::Defined;
use super::*;
use crate::error::Error;
use crate::index::CellIdx;
use crate::program::{
    Dist, MAX_PRIME, MAX_PRIME_SPAN, Range, VecOp, fewest_in_sequence, primes_between, run_values,
    sequence_count, sequence_index,
};
use std::rc::Rc;

mod combos;

/// What a stable-reference need comes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Verdict {
    /// The referent exists in every build.
    Stable,
    /// The referent exists in no build: the missing value, a constant NaN.
    Missing,
    /// The referent may exist in one build and not in another.
    Unstable,
}

/// Why a node is not a constant: what its reads first reach.
enum Why {
    /// A given value a student's action can write, from the input at a
    /// position in the graph's components.
    Writable(GraphNode, Option<u32>),
    /// A counted value.
    Counted(GraphNode),
    /// A read through an index that may land past what it indexes.
    Unstable(GraphNode),
}

/// What a reader can change, as a load-time choice has it
/// ([`Defined::changeable`]).
struct Changeable {
    /// Per node, whether a reader can change it.
    written: Vec<bool>,
    /// The component through which each is changed.
    by: FxMap<GraphNode, u32>,
    /// Per node, whether no action at all changes it.
    constant: Vec<bool>,
}

/// The constants of a template graph, and their ranges.
pub(crate) struct Constants<'a, 'c> {
    g: &'a TemplateGraph,
    d: &'a Defined,
    c: CompiledRef<'c>,
    /// What a reader can change, where a component no graph draws makes it
    /// other than what some action writes.
    changeable: Option<Changeable>,
    /// Per node, whether it is not a constant.
    nonconst: Vec<bool>,
    /// Per need of `g.needs`, what it comes to.
    verdicts: Vec<Verdict>,
    /// The range of each node computed so far: sparse, since a check
    /// computes few ranges and a graph has a node per port (#3021).
    memo: FxMap<GraphNode, Range>,
    /// Each node's later definitions, by position in `g.later`.
    later: FxMap<GraphNode, Vec<usize>>,
    /// Who reads each node, through a definition or as a hold's flag:
    /// node `v`'s from `reader_start[v]` to `reader_start[v + 1]`.
    reader_start: Vec<u32>,
    readers: Vec<GraphNode>,
    /// The flags that hold each node.
    flags: FxMap<GraphNode, Vec<GraphNode>>,
    /// An engine of the evaluator's own, for a math constant's value;
    /// made when first needed.
    engine: std::cell::RefCell<Option<crate::sym::Engine>>,
    /// The symbolic templates read as arithmetic, each leaf the place of
    /// the input it reads; made when first read.
    trees: std::cell::RefCell<FxMap<u32, Option<Rc<crate::sym::Tree<u32>>>>>,
    /// The warnings that checking the choices finds.
    pub(crate) warnings: Vec<Diagnostic>,
    /// The options' weights of each select that writes one with a reference,
    /// as checking it evaluated them (#5805).
    pub(crate) weights: Vec<(ChoiceId, Vec<f64>)>,
}

/// What each need comes to before any is judged.
fn first_verdicts(g: &TemplateGraph) -> Vec<Verdict> {
    (g.needs.iter())
        .map(|need| match need {
            Need::Unstable => Verdict::Unstable,
            Need::All(_) => Verdict::Stable,
        })
        .collect()
}

impl<'a, 'c> Constants<'a, 'c> {
    /// The constants of `g`, defined as `d`: a fixpoint, each need judged
    /// over the constants of the round before until none changes.
    pub(crate) fn new(g: &'a TemplateGraph, d: &'a Defined, c: CompiledRef<'c>) -> Self {
        Self::over(g, d, c, None)
    }

    /// The constants a load-time choice may read: also a value that only a
    /// drag of what no graph draws would write, which no reader can, but not
    /// what it shows of it (`$P.x`).
    /// [`Self::constants`] is still what no action at all writes.
    pub(crate) fn for_choices(g: &'a TemplateGraph, d: &'a Defined, c: CompiledRef<'c>) -> Self {
        let strict = Self::new(g, d, c);
        let constant = strict.constants();
        match d.changeable(g, c, &constant) {
            Some((written, by)) => {
                let changeable = Changeable {
                    written,
                    by,
                    constant,
                };
                Self::over(g, d, c, Some(changeable))
            }
            None => strict,
        }
    }

    fn over(
        g: &'a TemplateGraph,
        d: &'a Defined,
        c: CompiledRef<'c>,
        changeable: Option<Changeable>,
    ) -> Self {
        let n = g.nodes.len();
        let mut later: FxMap<GraphNode, Vec<usize>> = FxMap::default();
        for (i, (s, _)) in g.later.iter().enumerate() {
            later.entry(*s).or_default().push(i);
        }
        // A flag holds what is computed: a value nothing computes no tick
        // changes, held or not, as a build's fold rule has it.
        let computed = |s: GraphNode| !matches!(g.defs[s.index()], Def::Given(_) | Def::Const(_));
        let holds: Vec<(GraphNode, GraphNode)> = g
            .holds
            .iter()
            .copied()
            .filter(|&(s, _)| computed(s))
            .collect();
        let mut flags: FxMap<GraphNode, Vec<GraphNode>> = FxMap::default();
        for &(s, f) in &holds {
            flags.entry(s).or_default().push(f);
        }
        // Readers, counted then placed.
        let mut count = vec![0u32; n + 1];
        for u in GraphNode::below(n) {
            for &v in g.reads(u) {
                count[v.index()] += 1;
            }
        }
        for &(_, f) in &holds {
            count[f.index()] += 1;
        }
        let mut reader_start = vec![0u32; n + 1];
        for v in 0..n {
            reader_start[v + 1] = reader_start[v] + count[v];
        }
        // Free what only building the readers needs before `settle`, where a
        // load's heap peaks (#3021).
        drop(count);
        let mut fill = reader_start.clone();
        let mut readers = vec![GraphNode::NONE; reader_start[n] as usize];
        let mut place = |v: GraphNode, u: GraphNode| {
            readers[fill[v.index()] as usize] = u;
            fill[v.index()] += 1;
        };
        for u in GraphNode::below(n) {
            for &v in g.reads(u) {
                place(v, u);
            }
        }
        for &(s, f) in &holds {
            place(f, s);
        }
        drop(fill);
        drop(holds);
        let mut k = Constants {
            g,
            d,
            c,
            changeable,
            nonconst: vec![false; n],
            verdicts: first_verdicts(g),
            memo: FxMap::default(),
            later,
            reader_start,
            readers,
            flags,
            engine: std::cell::RefCell::new(None),
            trees: Default::default(),
            warnings: Vec::new(),
            weights: Vec::new(),
        };
        k.settle();
        k
    }

    /// Judge every need over the constants, and mark the constants again,
    /// until no verdict changes. A verdict only ever gets worse, as the
    /// constants only ever shrink, so this ends.
    fn settle(&mut self) {
        loop {
            self.mark();
            self.memo.clear();
            let mut changed = false;
            for k in 0..self.g.needs.len() {
                if self.verdicts[k] == Verdict::Unstable {
                    continue;
                }
                let v = self.judge(k).max(self.verdicts[k]);
                if v != self.verdicts[k] {
                    self.verdicts[k] = v;
                    changed = true;
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// Whether node `n` is the seed of no constant: a given value a
    /// student can write, a counted value.
    fn is_seed(&self, n: GraphNode) -> bool {
        match &self.changeable {
            Some(ch) => ch.written[n.index()],
            None => matches!(self.g.defs[n.index()], Def::Given(_)) && self.d.essential[n.index()],
        }
    }

    /// The verdict of the read `u -> v`: stable unless a walk through an
    /// index made it.
    fn edge(&self, u: GraphNode, v: GraphNode) -> Verdict {
        self.g
            .read_needs
            .get(&(u, v))
            .map_or(Verdict::Stable, |&k| self.verdicts[k as usize])
    }

    /// Mark every node that is not a constant: the seeds, the readers of a
    /// read that is unstable, and everything that reads one of those.
    fn mark(&mut self) {
        let g = self.g;
        let n = g.nodes.len();
        let mut nonconst = vec![false; n];
        let mut stack: Vec<GraphNode> = Vec::new();
        let seed = |s: GraphNode, nonconst: &mut Vec<bool>, stack: &mut Vec<GraphNode>| {
            if !std::mem::replace(&mut nonconst[s.index()], true) {
                stack.push(s);
            }
        };
        for s in GraphNode::below(n) {
            if self.is_seed(s) {
                seed(s, &mut nonconst, &mut stack);
            }
        }
        for &s in &g.counted {
            seed(s, &mut nonconst, &mut stack);
        }
        #[allow(
            clippy::iter_over_hash_type,
            reason = "it seeds a closure, the same set in any order"
        )]
        for (&(u, v), &k) in &g.read_needs {
            // A flag's read, of a value nothing computes, is no read.
            let read =
                g.reads(u).contains(&v) || self.flags.get(&u).is_some_and(|f| f.contains(&v));
            if read && self.verdicts[k as usize] == Verdict::Unstable {
                seed(u, &mut nonconst, &mut stack);
            }
        }
        while let Some(v) = stack.pop() {
            let (a, b) = (
                self.reader_start[v.index()] as usize,
                self.reader_start[v.index() + 1] as usize,
            );
            for &u in &self.readers[a..b] {
                seed(u, &mut nonconst, &mut stack);
            }
        }
        self.nonconst = nonconst;
    }

    /// Whether node `n` is a constant.
    pub(crate) fn is_constant(&self, n: GraphNode) -> bool {
        !self.nonconst[n.index()]
    }

    /// Whether node `n` reads one of `seeds` or a counted value, whichever
    /// case of a conditional or iteration it reads them in.
    fn changes_from(&self, n: GraphNode, seeds: &[bool]) -> bool {
        let mut seen = crate::fx::HashSet::default();
        let mut stack = vec![n];
        while let Some(u) = stack.pop() {
            // What is constant reads nothing that changes.
            if self.is_constant(u) || !seen.insert(u) {
                continue;
            }
            if seeds[u.index()] || self.g.counted.contains(&u) {
                return true;
            }
            // Which case shows doesn't say whether one of them can be given
            // an entry.
            let choice = match &self.g.defs[u.index()] {
                Def::Op(op) => match **op {
                    GraphOp::Spec(OpSpec::Vec(VecOp::Choose { .. })) => Some(op.inputs()[0]),
                    _ => None,
                },
                _ => None,
            };
            for &v in self.g.reads(u) {
                if Some(v) != choice {
                    stack.push(v);
                }
            }
        }
        false
    }

    /// Per node, whether it is a constant: what [`PortAttrs::CONSTANT`]
    /// marks.
    pub(crate) fn constants(&self) -> Vec<bool> {
        if let Some(ch) = &self.changeable {
            return ch.constant.clone();
        }
        self.nonconst.iter().map(|&x| !x).collect()
    }

    /// Each constant port's range, by template and template slot: what
    /// the tests hold every build's constants to.
    #[cfg(feature = "testing")]
    pub(crate) fn port_ranges(&mut self) -> Vec<(TemplateId, TemplateSlot, Range)> {
        let (g, c) = (self.g, self.c);
        let mut out = Vec::new();
        for (s, node) in g.nodes.iter().enumerate() {
            let NodeKind::Port { elem, port } = node.kind else {
                continue;
            };
            let n = GraphNode::from_index(s);
            if self.nonconst[s] {
                continue;
            }
            let tpl = &c.plans.templates[node.template.index()];
            let reserved = tpl
                .plan(elem)
                .props
                .len()
                .max(tpl.row(elem).component_type.prop_defs().len());
            if port as usize >= reserved {
                continue;
            }
            let slot = tpl.sealed.elems[elem.index()]
                .slot_off
                .offset(port as usize);
            out.push((node.template, slot, self.range(n)));
        }
        out
    }

    // ---- stable references -------------------------------------------------

    /// What need `k` comes to over the current constants.
    fn judge(&mut self, k: usize) -> Verdict {
        let Need::All(conds) = &self.g.needs[k] else {
            return Verdict::Unstable;
        };
        let mut worst = Verdict::Stable;
        for cond in conds.clone() {
            worst = worst.max(self.judge_cond(&cond));
        }
        worst
    }

    /// Whether `cond`'s index lands inside what it indexes in every build
    /// (stable), in none (missing), or may in some and not others.
    fn judge_cond(&mut self, cond: &Cond) -> Verdict {
        let count = match cond.count {
            Count::Fixed(n) => Range::point(n as f64),
            Count::Node(c) => {
                if self.nonconst[c.index()] {
                    return Verdict::Unstable;
                }
                self.range(c)
            }
            Count::Picks(cid) => match self.num_to_select(cid) {
                Some(r) => r,
                None => return Verdict::Unstable,
            },
        };
        let mut index = Range::point(0.0);
        for term in &cond.terms {
            let r = match *term {
                IndexTerm::Const(k) => Range::point(k as f64),
                IndexTerm::Iter(hops) => self.iteration_above(cond.from, hops),
                IndexTerm::Holding(h) => match self.iteration_above(cond.from, h.hops) {
                    Range::Span(lo, hi) => {
                        let group = |x: f64| ((x - h.skip as f64) / h.each as f64).ceil();
                        Range::Span(group(lo), group(hi))
                    }
                    other => other,
                },
                IndexTerm::Cell(..) => return Verdict::Unstable,
            };
            index = index.corners(r, |a, b| a + b);
        }
        match (index, count) {
            (Range::Span(ilo, ihi), Range::Span(clo, chi)) => {
                if ilo >= 1.0 && ihi <= clo {
                    Verdict::Stable
                } else if ihi < 1.0 || ilo > chi {
                    Verdict::Missing
                } else {
                    Verdict::Unstable
                }
            }
            _ => Verdict::Unstable,
        }
    }

    /// The most iterations the repeat whose body is template `t` has in
    /// any build, when its count is a constant; None when it is not (a
    /// student may change it) or `t` is no repeat's body.
    pub(crate) fn most_iterations(&mut self, t: TemplateId) -> Option<f64> {
        let n = self.repeat_count(t)?;
        if self.nonconst[n.index()] {
            return None;
        }
        match self.range(n) {
            Range::Span(_, hi) if !hi.is_nan() => Some(hi.max(0.0).floor()),
            _ => None,
        }
    }

    /// The node that `n`, by references alone, is.
    fn named(&self, mut n: GraphNode) -> GraphNode {
        for _ in 0..64 {
            let Def::Alias(v) = &self.g.defs[n.index()] else {
                break;
            };
            n = *v;
        }
        n
    }

    /// How many collect `n`, the node of its count or one that names it,
    /// gathers, where the DoenetML fixes the count of every repeat it
    /// gathers from.
    fn gathers(&mut self, n: GraphNode) -> Option<f64> {
        let g = self.g;
        let n = self.named(n);
        let (_, (t, e), from) = g.gathered.iter().find(|(c, ..)| *c == n)?;
        let mut total = 0.0;
        for &held in from {
            let (mut each, mut at) = (1.0, held);
            while let Some((pt, _)) = self.c.plans.templates[at.index()].parent {
                if let Some(count) = self.repeat_count(at) {
                    if self.nonconst[count.index()] {
                        return None;
                    }
                    each *= self.range(count).as_point()?;
                }
                at = pt;
            }
            total += each;
        }
        let tpl = &self.c.plans.templates[t.index()];
        let ty = tpl.row(*e).component_type;
        Some(ty.gathered(&tpl.plan(*e).props, total as usize) as f64)
    }

    /// The count node of the repeat whose body is template `t`, if it is
    /// one.
    fn repeat_count(&self, t: TemplateId) -> Option<GraphNode> {
        let (pt, pe) = self.c.plans.templates[t.index()].parent?;
        let row = self.c.plans.templates[pt.index()].row(pe);
        if !matches!(row.body, Body::Repeat { .. }) {
            return None;
        }
        let pi = row.component_type.count_prop()?;
        Some(self.g.port(pt, pe, pi))
    }

    /// What the position of an iteration of template `t` ranges over: from
    /// 1 to its repeat's count, unbounded when the count is no constant.
    fn iteration(&mut self, t: TemplateId) -> Range {
        let count = self.repeat_count(t).map(|n| self.range(n));
        self.iteration_of(count)
    }

    /// [`Self::iteration`], of the template `hops` levels up from `s`.
    fn iteration_above(&mut self, mut s: TemplateId, hops: u32) -> Range {
        for _ in 0..hops {
            s = self.g.parent[s.index()].expect("an index's hops stay in the document");
        }
        self.iteration(s)
    }

    fn iteration_of(&self, count: Option<Range>) -> Range {
        match count {
            Some(Range::Span(_, hi)) => Range::Span(1.0, hi.max(1.0)),
            _ => Range::Span(1.0, f64::INFINITY),
        }
    }

    /// What the `numToSelect` of select `cid` can be; None where its port
    /// is no constant. Not checked here (a select's own check is
    /// `check_choices`).
    pub(crate) fn num_to_select(&mut self, cid: ChoiceId) -> Option<Range> {
        let def = &self.c.plans.choices[cid.index()];
        let (t, e) = def.at;
        let pi = num_to_select_port(self.c.plans.templates[t.index()].row(e).component_type);
        if (self.g.n_ports[t.index()][e.index()] as usize) <= pi {
            return None;
        }
        let n = self.g.port(t, e, pi);
        if self.nonconst[n.index()] {
            return None;
        }
        Some(self.range(n))
    }

    // ---- ranges ------------------------------------------------------------

    /// The range of node `n`: ⊤ when it is no constant.
    pub(crate) fn range(&mut self, n: GraphNode) -> Range {
        if let Some(&r) = self.memo.get(&n) {
            return r;
        }
        // Depth first, each node after what it reads; a node met again
        // while open closes a loop the cycle check let pass (a recurrence
        // folded onto itself): ⊤.
        let mut open = FxMap::default();
        let mut stack = vec![(n, false)];
        while let Some((u, ready)) = stack.pop() {
            if self.memo.contains_key(&u) {
                continue;
            }
            if self.nonconst[u.index()] {
                self.memo.insert(u, Range::Top);
                continue;
            }
            if ready {
                open.remove(&u);
                let r = self.compute(u);
                self.memo.insert(u, r);
                continue;
            }
            if open.insert(u, ()).is_some() {
                self.memo.insert(u, Range::Top);
                continue;
            }
            stack.push((u, true));
            for v in self.deps(u) {
                if !self.memo.contains_key(&v) {
                    stack.push((v, false));
                }
            }
        }
        self.memo.get(&n).copied().unwrap_or(Range::Top)
    }

    /// What node `u`'s range is computed from.
    fn deps(&self, u: GraphNode) -> Vec<GraphNode> {
        let g = self.g;
        let mut out = Vec::new();
        match g.scope_leaves.get(&u) {
            Some(ScopeLeaf::IterIndex(t)) => {
                out.extend(self.repeat_count(*t));
                return out;
            }
            Some(ScopeLeaf::Draw | ScopeLeaf::Varies) => return out,
            None => {}
        }
        if let Some(members) = g.select_reads.get(&u) {
            return members.clone();
        }
        let defs = std::iter::once(&g.defs[u.index()]).chain(
            self.later
                .get(&u)
                .into_iter()
                .flatten()
                .map(|&i| &g.later[i].1),
        );
        for def in defs {
            match def {
                Def::VecOut(head, _) => out.extend_from_slice(g.defs[head.index()].reads()),
                def => out.extend_from_slice(def.reads()),
            }
        }
        out
    }

    /// The range of what has computed: ⊤ for what has not.
    fn known(&self, v: GraphNode) -> Range {
        self.memo.get(&v).copied().unwrap_or(Range::Top)
    }

    /// The range of the read `u -> v`: ⊤ for a read of the missing value.
    fn read(&self, u: GraphNode, v: GraphNode) -> Range {
        match self.edge(u, v) {
            Verdict::Missing => Range::Top,
            _ => self.known(v),
        }
    }

    /// Whether node `u` is a limit of a graph's axis: it can't change where
    /// the graph's axes are fixed, but what a selection chooses from isn't
    /// worked out from one (CHOICES-2.6, #5345).
    fn is_axis(&self, u: GraphNode) -> bool {
        let node = &self.g.nodes[u.index()];
        let NodeKind::Port { elem, port } = node.kind else {
            return false;
        };
        (self.c.plans.templates[node.template.index()]
            .row(elem)
            .component_type)
            .graph_bounds()
            .is_some_and(|bounds| bounds.contains(&(port as usize)))
    }

    /// Node `u`'s range, from its definitions, once what they read is
    /// computed.
    fn compute(&self, u: GraphNode) -> Range {
        let g = self.g;
        match g.scope_leaves.get(&u) {
            Some(ScopeLeaf::IterIndex(t)) => {
                let count = self.repeat_count(*t).map(|n| self.known(n));
                return self.iteration_of(count);
            }
            Some(ScopeLeaf::Draw) => return Range::Span(0.0, 1.0),
            Some(ScopeLeaf::Varies) => return Range::Top,
            None => {}
        }
        if self.is_axis(u) {
            return Range::Top;
        }
        if let Some(members) = g.select_reads.get(&u) {
            return members
                .iter()
                .map(|&m| self.read(u, m))
                .reduce(Range::hull)
                .unwrap_or(Range::Top);
        }
        let mut r = self.def_range(u, &g.defs[u.index()]);
        for &i in self.later.get(&u).into_iter().flatten() {
            r = r.hull(self.def_range(u, &g.later[i].1));
        }
        r
    }

    /// A text that node `n` reads, through a text another selection picks,
    /// that is no number, where another it may pick is one: the choice
    /// that reads it can't be made for that pick (CHOICES-2.5, #5426).
    fn picked_no_number(&self, n: GraphNode) -> Option<String> {
        let mut seen: FxMap<GraphNode, ()> = FxMap::default();
        let mut stack = vec![n];
        while let Some(u) = stack.pop() {
            if seen.insert(u, ()).is_some() || seen.len() > 256 {
                continue;
            }
            let defs = std::iter::once(&self.g.defs[u.index()]).chain(
                self.later
                    .get(&u)
                    .into_iter()
                    .flatten()
                    .map(|&i| &self.g.later[i].1),
            );
            for def in defs {
                if let Def::Op(op) = def
                    && let GraphOp::Spec(OpSpec::Sym(
                        read @ (SymKind::TextAsNumber { latex: false, .. } | SymKind::LetterNumber),
                    )) = **op
                    && let [x] = op.inputs()[..]
                {
                    let number = |v: f64| match read {
                        SymKind::LetterNumber => self.letter_number(v),
                        _ => self.text_number(v),
                    };
                    let mut texts = Vec::new();
                    if self.texts_of(u, x, &mut texts, 0) {
                        let bad = texts.iter().find(|&&v| number(v) == Range::Top);
                        let good = texts.iter().any(|&v| number(v) != Range::Top);
                        if let (Some(&v), true) = (bad, good)
                            && v >= 0.0
                            && (v as usize) < self.c.dast.strings.len()
                        {
                            let id = crate::dast::StrId::from_value(v);
                            return Some(self.c.dast.strings.get(id).trim().to_string());
                        }
                    }
                    continue;
                }
                match def {
                    Def::VecOut(head, _) => stack.push(*head),
                    def => stack.extend_from_slice(def.reads()),
                }
            }
        }
        None
    }

    /// The texts, as their string ids, that node `v`, read by `u`, may
    /// hold: its one value, or each a selection it reads may pick, through
    /// aliases. False when that isn't known.
    fn texts_of(&self, u: GraphNode, v: GraphNode, out: &mut Vec<f64>, depth: u32) -> bool {
        if depth > 16 {
            return false;
        }
        if let Some(p) = self.read(u, v).as_point() {
            out.push(p);
            return true;
        }
        if let Some(members) = self.g.select_reads.get(&v) {
            return members.iter().all(|&m| self.texts_of(v, m, out, depth + 1));
        }
        match &self.g.defs[v.index()] {
            Def::Alias(w) if !self.later.contains_key(&v) => self.texts_of(v, *w, out, depth + 1),
            _ => false,
        }
    }

    /// The number the text with string id `v` writes, as math reads it:
    /// a number, or constant math (`1+1`, #5426); ⊤ for any other.
    fn text_number(&self, v: f64) -> Range {
        if !(v >= 0.0 && v.fract() == 0.0 && (v as usize) < self.c.dast.strings.len()) {
            return Range::Top;
        }
        let id = crate::dast::StrId::from_value(v);
        let text = self.c.dast.strings.get(id).trim();
        crate::compile::ir::expr::number_as_math(text)
            .or_else(|| crate::compile::stages::plan::display::constant_math(text))
            .filter(|v| v.is_finite())
            .map_or(Range::Top, Range::point)
    }

    /// The number whose letters node `v`, read by `u`, is, and the node that
    /// reads it: one drawn by a selection of letters, through aliases.
    fn lettered(&self, mut u: GraphNode, mut v: GraphNode) -> Option<(GraphNode, GraphNode)> {
        for _ in 0..16 {
            if self.edge(u, v) == Verdict::Missing || self.later.contains_key(&v) {
                return None;
            }
            match &self.g.defs[v.index()] {
                Def::Alias(w) => (u, v) = (v, *w),
                Def::Op(op) => {
                    return match (&**op, op.inputs()) {
                        (GraphOp::Spec(OpSpec::Sym(SymKind::Letters)), [n, _]) => Some((v, *n)),
                        _ => None,
                    };
                }
                _ => return None,
            }
        }
        None
    }

    /// The number of the letters the text with string id `v` is; ⊤ for any
    /// other.
    fn letter_number(&self, v: f64) -> Range {
        if !(v >= 0.0 && v.fract() == 0.0 && (v as usize) < self.c.dast.strings.len()) {
            return Range::Top;
        }
        let id = crate::dast::StrId::from_value(v);
        crate::program::texts::letters_number(self.c.dast.strings.get(id).trim())
            .map_or(Range::Top, Range::point)
    }

    /// The range definition `def` gives node `u`.
    fn def_range(&self, u: GraphNode, def: &Def) -> Range {
        match def {
            Def::Given(k) | Def::Const(k) => match k.get() {
                Some(v) => Range::point(v),
                // A math handle, the engine's.
                None => Range::Top,
            },
            Def::Unset => Range::Top,
            Def::Alias(v) => self.read(u, *v),
            // A math constant's number, as the engine evaluates it.
            Def::Op(op) => match **op {
                GraphOp::Spec(OpSpec::Sym(SymKind::Evaluate)) => match op.inputs()[..] {
                    [x] if self.edge(u, x) != Verdict::Missing => self.math_value(x),
                    _ => Range::Top,
                },
                // `valueOnNaN` of a constant that is no number (#5402).
                GraphOp::Spec(OpSpec::NanTo)
                    if let [x, y] = op.inputs()[..]
                        && self.edge(u, x) != Verdict::Missing
                        && self.is_nan(x) =>
                {
                    self.read(u, y)
                }
                // A constant text is the number it writes, as math reads
                // it (VALUES-1.4, #5342): a parameter may read one.
                // Of a text another selection picks, each it may pick
                // (#5426).
                GraphOp::Spec(OpSpec::Sym(SymKind::TextAsNumber { latex: false, .. })) => {
                    match op.inputs()[..] {
                        [x] => {
                            let mut texts = Vec::new();
                            if self.texts_of(u, x, &mut texts, 0) {
                                texts
                                    .into_iter()
                                    .map(|v| self.text_number(v))
                                    .reduce(Range::hull)
                                    .unwrap_or(Range::Top)
                            } else {
                                Range::Top
                            }
                        }
                        _ => Range::Top,
                    }
                }
                // The number of the letters a text is: of each a selection
                // may pick, or of those a selection of letters drew by
                // their number (#5396).
                GraphOp::Spec(OpSpec::Sym(SymKind::LetterNumber)) => match op.inputs()[..] {
                    [x] => match self.lettered(u, x) {
                        Some((by, number)) => self.read(by, number),
                        None => {
                            let mut texts = Vec::new();
                            match self.texts_of(u, x, &mut texts, 0) {
                                true => texts
                                    .into_iter()
                                    .map(|v| self.letter_number(v))
                                    .reduce(Range::hull)
                                    .unwrap_or(Range::Top),
                                false => Range::Top,
                            }
                        }
                    },
                    _ => Range::Top,
                },
                // The terms its excludes leave: at least those there are
                // less one for each.
                GraphOp::Spec(OpSpec::Sym(SymKind::SequenceTermsLeft {
                    n_exclude,
                    count: true,
                })) => match op.inputs().first().map(|&length| self.read(u, length)) {
                    Some(Range::Span(lo, hi)) => Range::Span(lo - f64::from(n_exclude), hi),
                    _ => Range::Top,
                },
                // Of each iteration, a repeat's value among them
                // (CHOICES-2.1, #5346).
                GraphOp::Spec(OpSpec::Vec(VecOp::Choose { .. }))
                    if self.is_iteration(op.inputs()[0]) =>
                {
                    let (at, entries) = (op.inputs()[0], &op.inputs()[1..]);
                    match self.read(u, at) {
                        Range::Span(lo, hi) if lo >= 1.0 && hi <= entries.len() as f64 => entries
                            [lo as usize - 1..hi as usize]
                            .iter()
                            .map(|&v| self.read(u, v))
                            .reduce(Range::hull)
                            .unwrap_or(Range::Top),
                        _ => Range::Top,
                    }
                }
                GraphOp::Spec(OpSpec::Vec(VecOp::SequenceEntry { .. })) => {
                    self.sequence_entry(u, op.inputs())
                }
                GraphOp::Spec(spec) => {
                    let rs: Vec<Range> = op.inputs().iter().map(|&v| self.read(u, v)).collect();
                    apply(spec, &rs, 0)
                }
                // A symbolic template: its value is the engine's.
                GraphOp::Template(_) => Range::Top,
            },
            Def::VecOut(head, k) => match &self.g.defs[head.index()] {
                Def::Op(op) => match **op {
                    GraphOp::Spec(spec) => {
                        let rs: Vec<Range> =
                            op.inputs().iter().map(|&v| self.read(*head, v)).collect();
                        // Each value a selection draws from one sequence is
                        // among the same ones, where it draws as many.
                        let drawn = match spec {
                            OpSpec::Vec(VecOp::Draws {
                                dist: Dist::Sequence { .. },
                                counted,
                                ..
                            }) => {
                                !counted
                                    || matches!(rs.last(), Some(&Range::Span(least, _))
                                        if least > f64::from(*k))
                            }
                            _ => false,
                        };
                        apply(spec, &rs, if drawn { 0 } else { *k as usize })
                    }
                    GraphOp::Template(_) => Range::Top,
                },
                _ => Range::Top,
            },
        }
    }

    /// Whether node `n`, through references, is the position of an
    /// iteration.
    fn is_iteration(&self, n: GraphNode) -> bool {
        matches!(
            self.g.scope_leaves.get(&self.named(n)),
            Some(ScopeLeaf::IterIndex(_))
        )
    }

    /// The range of node `u`, an entry of a sequence by its position
    /// (`VecOp::SequenceEntry`: the position, `from`, `step`, the most there
    /// are, the excludes): as many steps past `from` as its position, and one
    /// more for each exclude there is.
    fn sequence_entry(&self, u: GraphNode, inputs: &[GraphNode]) -> Range {
        let [at, from, step, _, excludes @ ..] = inputs else {
            return Range::Top;
        };
        let (Range::Span(lo, hi), from, step) =
            (self.read(u, *at), self.read(u, *from), self.read(u, *step))
        else {
            return Range::Top;
        };
        if lo < 1.0 {
            return Range::Top;
        }
        let left_out = excludes.iter().filter(|&&x| !self.is_nan(x)).count();
        Range::Span(lo - 1.0, hi - 1.0 + left_out as f64)
            .corners(step, |k, step| step * k)
            .corners(from, |past, from| from + past)
    }

    /// The number math node `x` evaluates to, when its cell is a math
    /// value the graph knows the text of (a constant, or a given math no
    /// student can write), or is made of such (a `simplify` of one, #5402);
    /// ⊤ otherwise.
    fn math_value(&self, x: GraphNode) -> Range {
        self.math_number(x).map_or(Range::Top, Range::point)
    }

    /// [`Self::math_value`], NaN where it is no number; None where the graph
    /// doesn't know it.
    fn math_number(&self, x: GraphNode) -> Option<f64> {
        let mut engine = self.engine.borrow_mut();
        let engine = engine.get_or_insert_with(crate::sym::Engine::new);
        let h = self.math_of(x, engine, 0)?;
        Some(engine.evaluate(h, None))
    }

    /// The math node `x` holds, where it is constant: one the graph knows
    /// the text of, one of those simplified, or a function of constants.
    fn math_of(
        &self,
        x: GraphNode,
        engine: &mut crate::sym::Engine,
        depth: u32,
    ) -> Option<crate::sym::Handle> {
        if self.nonconst[x.index()] || depth > 16 {
            return None;
        }
        let def = self.d.def(self.d.cell_of(x));
        match &self.g.defs[def.index()] {
            Def::Const(k) | Def::Given(k) if k.get().is_none() => {
                Some(math_handle(engine, self.c, self.g.math.get(&def)?))
            }
            Def::Op(op) => {
                let GraphOp::Spec(OpSpec::Sym(
                    kind @ (SymKind::Normalize { .. } | SymKind::SubstituteFunction { .. }),
                )) = **op
                else {
                    return None;
                };
                let inputs = op.inputs().iter().map(|&v| {
                    let of = self.d.def(self.d.cell_of(v));
                    if self.edge(def, v) == Verdict::Missing || self.nonconst[of.index()] {
                        return None;
                    }
                    match &self.g.defs[of.index()] {
                        Def::Const(k) | Def::Given(k) if k.get().is_some() => k.get(),
                        _ => match self.known(of).as_point() {
                            Some(x) => Some(x),
                            None => Some(self.math_of(of, engine, depth + 1)?.to_value()),
                        },
                    }
                });
                let inputs: Vec<f64> = inputs.collect::<Option<_>>()?;
                crate::program::math_of_constants(engine, kind, &inputs)
            }
            _ => None,
        }
    }

    /// Whether node `x` is a constant the load knows to be no number.
    fn is_nan(&self, x: GraphNode) -> bool {
        let x = self.d.def(self.d.cell_of(x));
        match &self.g.defs[x.index()] {
            Def::Op(op) => {
                matches!(**op, GraphOp::Spec(OpSpec::Sym(SymKind::Evaluate)))
                    && matches!(op.inputs()[..], [m] if self.math_number(m).is_some_and(f64::is_nan))
            }
            Def::Const(k) | Def::Given(k) => k.get().is_some_and(f64::is_nan),
            _ => false,
        }
    }

    // ---- explanations ------------------------------------------------------

    /// Why node `n`, no constant, is not one: the first seed its reads
    /// reach, breadth first.
    fn why(&self, n: GraphNode) -> Option<Why> {
        let g = self.g;
        let mut seen = FxMap::default();
        let mut queue = std::collections::VecDeque::from([n]);
        seen.insert(n, ());
        while let Some(u) = queue.pop_front() {
            if self.is_seed(u) {
                let by = match &self.changeable {
                    Some(ch) => &ch.by,
                    None => &self.d.written_by,
                };
                return Some(Why::Writable(u, by.get(&u).copied()));
            }
            if g.counted.contains(&u) {
                return Some(Why::Counted(u));
            }
            let flags = self.flags.get(&u).map_or(&[][..], Vec::as_slice);
            for &v in g.reads(u).iter().chain(flags) {
                if self.edge(u, v) == Verdict::Unstable {
                    return Some(Why::Unstable(v));
                }
            }
            for &v in g.reads(u).iter().chain(flags) {
                if self.nonconst[v.index()] && seen.insert(v, ()).is_none() {
                    queue.push_back(v);
                }
            }
        }
        None
    }

    /// The type of what a reader changes node `n` through: the input or
    /// sampler that writes what it reads, else the component that holds
    /// it. None for a count, or a read through an index, which change in
    /// other ways.
    fn changeable(&self, n: GraphNode) -> Option<crate::components::ComponentType> {
        match self.why(n)? {
            Why::Writable(leaf, by) => by
                .map(|ci| self.g.comps[ci as usize].component_type)
                .or_else(|| refuse::slot_owner(self.g, leaf)),
            Why::Counted(_) | Why::Unstable(_) => None,
        }
    }

    /// The reason a parameter reading node `n` is refused, as a clause.
    fn explain(&self, n: GraphNode) -> String {
        let label = |n| refuse::slot_label(self.g, self.c, n);
        match self.why(n) {
            Some(Why::Writable(leaf, by)) => {
                let by = by
                    .and_then(|ci| {
                        let comp = &self.g.comps[ci as usize];
                        (!comp.base.is_none()).then(|| label(comp.base))
                    })
                    .map(|l| {
                        let owner = l.split('.').next().unwrap_or(&l).to_string();
                        format!(" through '{owner}'")
                    })
                    .unwrap_or_default();
                format!("'{}' can be changed by a student{by}", label(leaf))
            }
            Some(Why::Counted(c)) => format!(
                "'{}' is a count, which follows what a student does",
                label(c)
            ),
            Some(Why::Unstable(v)) => format!(
                "'{}' is read through an index that may name nothing in some build",
                label(v)
            ),
            None => "it can change while a student works".into(),
        }
    }
}

/// What operator `spec` gives, output `k`, over inputs in `rs`: evaluated
/// when every input is one value, else its range rule ([`OpSpec::range`]),
/// which speaks for its first output only.
fn apply(spec: OpSpec, rs: &[Range], k: usize) -> Range {
    let points: Option<Vec<f64>> = rs.iter().map(|r| r.as_point()).collect();
    match points {
        Some(vals) => evaluate(spec, &vals, k).map_or(Range::Top, Range::point),
        None if k == 0 => spec.range(rs),
        None => Range::Top,
    }
}

/// Output `k` of operator `spec` over inputs `vals`, NaN where it is no
/// number; None for one only the engine evaluates.
fn evaluate(spec: OpSpec, vals: &[f64], k: usize) -> Option<f64> {
    match spec {
        OpSpec::Sym(_) => None,
        OpSpec::Vec(v) => {
            if vals.len() != v.n_in() || k >= v.n_out() {
                return None;
            }
            let mut out = vec![0.0; v.n_out()];
            v.eval(vals, &mut out);
            Some(out[k])
        }
        spec => (spec.scalar_arity() == Some(vals.len())).then(|| {
            let op = spec.bind_scalar(&CellIdx::below(vals.len()).collect::<Vec<_>>());
            op.eval(vals)
        }),
    }
}

/// How a range reads in a message.
fn show(r: Range) -> String {
    match r {
        Range::Top => "anything".into(),
        Range::Span(lo, hi) if lo == hi => format!("{lo}"),
        Range::Span(lo, hi) => format!("from {lo} to {hi}"),
    }
}

/// Parameter `name` and the values `r` it can take, in no language:
/// "`to` = 3", "`to` ∈ [1, 3]".
fn known(name: &str, r: Range) -> String {
    match r {
        Range::Top => format!("`{name}` ∈ (-∞, ∞)"),
        Range::Span(lo, hi) if lo == hi => format!("`{name}` = {lo}"),
        Range::Span(lo, hi) => format!("`{name}` ∈ [{lo}, {hi}]"),
    }
}

/// [`known`] of the excludes: those of one value together.
fn excluding(excludes: &[Range]) -> String {
    let one: Vec<String> = (excludes.iter())
        .filter_map(|x| x.as_point().map(|v| v.to_string()))
        .collect();
    let one = (!one.is_empty()).then(|| format!("`exclude` = {}", one.join(", ")));
    (one.into_iter())
        .chain(
            (excludes.iter())
                .filter(|x| x.as_point().is_none())
                .map(|&x| known("exclude", x)),
        )
        .collect::<Vec<_>>()
        .join(", ")
}

/// Check every load-time choice of `g` (ADR 0037): each parameter a
/// constant, and every draw of every select possible for every value its
/// parameters can take. Returns each select's `numToSelect`, by choice; a
/// select that fails names its element to box.
pub(crate) fn check_choices(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
) -> std::result::Result<Vec<(ChoiceId, PickCount)>, Failure> {
    let mut picks = Vec::new();
    let mut more = Vec::new();
    for comp in &g.comps {
        let Some((t, e)) = comp.elem else { continue };
        let tpl = &c.plans.templates[t.index()];
        let row = tpl.row(e);
        let node = (!row.node.is_none()).then_some(row.node);
        // A clone has no tag of its own: what the author wrote around it
        // fails, the copy that made it, and not the whole document.
        let fail = |error| Failure {
            error,
            node: super::cycles::written_around(c, g, super::Comp::Elem(t, e))
                .filter(|&n| c.dast.str(n) != "document"),
        };
        let checked = match check_sequence(g, k, c, t, e) {
            // What it avoids, checked over every combination, where it
            // fails at one (#5394).
            Ok(()) => match sequence_combinations(g, k, c, t, e, true) {
                Some(Combined::Fails { when, avoided }) => Err(avoid_fails(
                    c,
                    node,
                    row.component_type.tag(),
                    when,
                    avoided,
                )),
                _ => Ok(()),
            },
            Err(error) if error_may_be_combined(&error) => {
                match sequence_combinations(g, k, c, t, e, false) {
                    Some(Combined::Always) => Ok(()),
                    // An end with no end of its own (an index of a repeat
                    // an input lengthens).
                    None if let Some(held) = sequence_surely_holds(g, k, c, t, e) => {
                        more.extend(held.map(|n| (row.node, n)));
                        Ok(())
                    }
                    // Parameters no range tells, whose every value the
                    // load knows: the selection fails, and no form of a
                    // parameter is to blame (CHOICES-2.5, #5395, #5396).
                    Some(Combined::Fails { when, avoided }) if not_told(&error) => {
                        let tag = row.component_type.tag();
                        Err(avoid_fails(c, node, tag, when, avoided))
                    }
                    _ if counts_terms_left(c, t, e) => Err(Error::Unsupported(format!(
                        "<{}> of math whose `exclude`, with a parameter that is no literal, may leave fewer values than it selects",
                        row.component_type.tag()
                    ))),
                    _ => Err(error),
                }
            }
            Err(Error::MoreItems(found)) => {
                more.extend(found);
                Ok(())
            }
            Err(error) => Err(error),
        }
        .and_then(|()| check_letters(g, k, c, t, e));
        // Whatever its values, one in no form a parameter takes is the
        // error (CHOICES-2.6, #5397).
        let checked = match checked {
            Ok(()) | Err(Error::ChoiceDomain { .. } | Error::SelectTooFewValues { .. })
                if !tpl.tables.is_box(e)
                    && let Some(error) = changed_pick_read(c, row.node) =>
            {
                Err(error)
            }
            checked => checked,
        };
        checked.map_err(fail)?;
        let tag = match node {
            Some(n) if c.dast.kind(n) == crate::dast::NodeKind::Element => c.dast.str(n),
            _ => row.component_type.tag(),
        };
        let found = c
            .plans
            .live_needs
            .items
            .get(&row.node)
            .copied()
            .unwrap_or(0);
        if let Some(n) = check_capped(g, k, tpl.plan(e), tag, t, e, found).map_err(fail)? {
            more.push((row.node, n));
        }
        if row.component_type.chooses_at_load()
            && let Body::Choice(cid) = row.body
        {
            picks.push((cid, check_select(g, k, c, t, e, cid).map_err(fail)?));
        }
    }
    if !more.is_empty() {
        return Err(Failure {
            error: Error::MoreItems(more),
            node: None,
        });
    }
    picks.order_by_key(|p| p.0);
    picks.dedup_by_key(|p| p.0);
    check_draw_indexes(g, k, c, &picks)?;
    check_written_entries(g, k, c)?;
    warn_value_indexes(g, k, c);
    warn_credits(g, k, c);
    Ok(picks)
}

/// The fewest a count `n` can be, as far as its definition shows: a
/// constant's least, a sum's the sum of its terms', the least of those a
/// choice is among (a list a case holds, one blank while no case is shown),
/// and 0 for a value a reader can change (entries written beside a list of a live length are
/// there whatever its length).
fn least_count(k: &mut Constants<'_, '_>, n: GraphNode, depth: u32) -> f64 {
    if depth > 64 {
        return 0.0;
    }
    if k.is_constant(n) {
        return match k.range(n) {
            Range::Span(lo, _) if lo.is_finite() => lo.max(0.0),
            _ => 0.0,
        };
    }
    let g = k.g;
    match &g.defs[n.index()] {
        Def::Alias(v) => least_count(k, *v, depth + 1),
        Def::Op(op) if **op == GraphOp::Spec(OpSpec::Add) => {
            let inputs = op.inputs().to_vec();
            inputs
                .into_iter()
                .map(|i| least_count(k, i, depth + 1))
                .sum()
        }
        Def::Op(op)
            if matches!(
                **op,
                GraphOp::Spec(OpSpec::Vec(crate::program::VecOp::Choose { .. }))
            ) =>
        {
            let among = op.inputs()[1..].to_vec();
            (among.into_iter())
                .map(|i| least_count(k, i, depth + 1))
                .fold(f64::INFINITY, f64::min)
        }
        _ => 0.0,
    }
}

/// A warning at a `credit` written as a reference (`credit="$n"`) whose
/// value nothing can change and is no credit: no number, or one below 0 or
/// above 1, which counts as the nearer (DIAGNOSTICS-2.2, #5410).
fn warn_credits(g: &TemplateGraph, k: &mut Constants<'_, '_>, c: CompiledRef<'_>) {
    use crate::compile::diagnostics as dg;
    let d = c.dast;
    for &(n, m) in &g.credits {
        let (at, text) = c.plans.credit_refs[&m];
        if !k.is_constant(n) {
            continue;
        }
        let mut read = k.range(n);
        let mut no_number = k.is_nan(n);
        if let Some(id) = read.as_point()
            && text
        {
            read = k.text_number(id);
            no_number = read == Range::Top;
        }
        let (tag, value) = (d.str(at).to_string(), d.reference_written(m));
        let warning = match read.as_point() {
            _ if no_number => dg::credit_not_a_number(at, tag, value),
            Some(x) if !(0.0..=1.0).contains(&x) => dg::credit_not_in_range(at, tag, value, x),
            _ => continue,
        };
        if !(k.warnings.iter()).any(|w| w.code == warning.code && w.node == warning.node) {
            k.warnings.push(warning);
        }
    }
}

/// A warning at a reference whose index a value gives (`$l[$k]`), where
/// the load fixes that value and the list's count, and the index is past
/// the end: it names nothing, but where the load can't tell, a reference
/// stays a warning, as one a tag between the brackets fixes (DIAGNOSTICS-2.2,
/// DIAGNOSTICS-2.7, #4187, #5214).
fn warn_value_indexes(g: &TemplateGraph, k: &mut Constants<'_, '_>, c: CompiledRef<'_>) {
    // A reference read in several places warns once.
    let mut warned: Vec<NodeId> = Vec::new();
    for &(index, n, live, p) in &g.value_indexes {
        if !k.is_constant(index) {
            continue;
        }
        info_index_of_some_variants(k, c, index, n, live, p);
        let count = match live {
            None => n as f64,
            Some(live) if k.is_constant(live) => match k.range(live).as_point() {
                Some(count) => count.min(n as f64),
                None => continue,
            },
            Some(_) => continue,
        };
        let Some(at) = k.range(index).as_point() else {
            continue;
        };
        if !at.is_finite() || at.fract() != 0.0 || (1.0..=count).contains(&at) {
            continue;
        }
        let node = c.plans.refs[p.index()].node;
        if node.is_none()
            || c.dast.kind(node) != crate::dast::NodeKind::Macro
            || warned.contains(&node)
        {
            continue;
        }
        warned.push(node);
        k.warnings.push(past_end(c, node));
    }
    // Into the entries a math, or an item of a list, is written with.
    let reached = match g.written_ends.is_empty() {
        true => return,
        false => k.d.reached(g, c),
    };
    for (index, n, whole, p) in &g.written_ends {
        let node = c.plans.refs[p.index()].node;
        if !k.is_constant(*index)
            || !c.dast.is_macro(node)
            || warned.contains(&node)
            || whole.iter().any(|&math| k.changes_from(math, &reached))
        {
            continue;
        }
        let Some(at) = k.range(*index).as_point() else {
            continue;
        };
        if at.is_finite() && at.fract() == 0.0 && !(1.0..=*n as f64).contains(&at) {
            warned.push(node);
            k.warnings.push(past_end(c, node));
        }
    }
}

/// The warning at reference `node`, whose index is past the end.
fn past_end(c: CompiledRef<'_>, node: NodeId) -> Diagnostic {
    let error = Error::IndexPastEnd(c.dast.macro_written(node));
    let mut w = Diagnostic::warning(error.code(), Some(node), error.to_string());
    w.args = crate::compile::diagnostics::texts(error.args());
    w
}

/// An info at reference `p`, whose index is a value the variant draws,
/// where some variants draw one past the end of a list of `n` entries, the
/// same in every one (DIAGNOSTICS-1.1, DIAGNOSTICS-2.2, #5180).
fn info_index_of_some_variants(
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    index: GraphNode,
    n: usize,
    live: Option<GraphNode>,
    p: RefId,
) {
    let node = c.plans.refs[p.index()].node;
    if live.is_some() || node.is_none() || !c.dast.is_macro(node) {
        return;
    }
    let Range::Span(least, most) = k.range(index) else {
        return;
    };
    if least >= most || most <= n as f64 || least > n as f64 {
        return;
    }
    // One that differs by the iteration it is read in is past the end in
    // that iteration, whatever the variant (VALUES-1.2).
    let g = k.g;
    let (mut seen, mut todo) = (vec![index], vec![index]);
    while let Some(at) = todo.pop() {
        if matches!(g.scope_leaves.get(&at), Some(ScopeLeaf::IterIndex(_))) {
            return;
        }
        let read: &[GraphNode] = match &g.defs[at.index()] {
            Def::Alias(of) | Def::VecOut(of, _) => std::slice::from_ref(of),
            Def::Op(op) => op.inputs(),
            _ => &[],
        };
        for &of in read {
            if !seen.contains(&of) {
                seen.push(of);
                todo.push(of);
            }
        }
    }
    let written = c.dast.macro_written(node);
    let info = Diagnostic::info(
        "doenet-i0054",
        Some(node),
        format!(
            "'${written}' names nothing in the variants whose index is more than {n}: it shows a blank there"
        ),
    );
    if !k.warnings.contains(&info) {
        k.warnings.push(info);
    }
}

/// The macro nodes of reference `p` and of every other reference planned
/// the same and written the same: a reference written twice in one
/// expression is walked once, by the first.
fn same_written(c: CompiledRef<'_>, p: RefId) -> Vec<NodeId> {
    let plan = &c.plans.refs[p.index()];
    let written = c.dast.macro_written(plan.node);
    let mut out = vec![plan.node];
    for q in &c.plans.refs {
        if q.node != plan.node
            && !q.node.is_none()
            && c.dast.is_macro(q.node)
            && q.hops == plan.hops
            && q.steps == plan.steps
            && q.prop == plan.prop
            && q.entries == plan.entries
            && c.dast.macro_written(q.node) == written
            && !out.contains(&q.node)
        {
            out.push(q.node);
        }
    }
    out
}

/// A literal index past the most picks a select makes, or the most values
/// a selection draws, where a value gives how many: it can never give
/// anything (DIAGNOSTICS-2.7), as one past a literal count can't.
fn check_draw_indexes(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    picks: &[(ChoiceId, PickCount)],
) -> std::result::Result<(), Failure> {
    use crate::error::Holds;
    let mut past: Vec<(RefId, i64, NodeId, Holds)> = Vec::new();
    for &(cid, at, p) in &g.pick_indexes {
        let def = &c.plans.choices[cid.index()];
        let Some(&(_, count)) = picks.iter().find(|p| p.0 == cid) else {
            continue;
        };
        if def.num_to_select.is_none() && at > i64::from(count.most) {
            let node = c.plans.templates[def.at.0.index()].row(def.at.1).node;
            past.push((p, at, node, Holds::Picks(count.most as usize)));
        } else if count.varies && at > i64::from(count.least) && at <= i64::from(count.most) {
            // Past the picks of some variants or iterations: an info in
            // every one, as the DoenetML decides it (DIAGNOSTICS-1.1,
            // #3906).
            let m = c.plans.refs[p.index()].node;
            if !m.is_none() && c.dast.is_macro(m) && c.dast.macro_has_index(m) {
                let written = c.dast.macro_written(m);
                let info = Diagnostic::info(
                    "doenet-i0054",
                    Some(m),
                    format!(
                        "'${written}' names nothing where fewer than {at} are picked: it shows a blank there"
                    ),
                );
                if !k.warnings.contains(&info) {
                    k.warnings.push(info);
                }
            }
        }
    }
    for &(list, live, at, p) in &g.list_indexes {
        let Comp::Elem(t, e) = list else { continue };
        let node = c.plans.templates[t.index()].row(e).node;
        let drawn = !node.is_none()
            && ["numToSelect", "numSamples"]
                .iter()
                .any(|a| c.dast.attr_peek(node, a).is_some());
        // A count a reader can change (an input's, a value a button
        // writes, or what reads one) may be below the index: an info at
        // load, whatever the count is then (DIAGNOSTICS-2.9, #5180).
        if !k.is_constant(live) && at as f64 > least_count(k, live, 0) {
            let m = c.plans.refs[p.index()].node;
            // An index the author wrote, not an entry a planner splices.
            if !m.is_none() && c.dast.is_macro(m) && c.dast.macro_has_index(m) {
                let written = c.dast.macro_written(m);
                let message = format!(
                    "'${written}' names nothing while what it indexes has fewer than {at}, and a reader can change how many it has: it shows a blank then"
                );
                // At each place the reference is written: one written
                // twice in an expression is walked once (#5180).
                for m in same_written(c, p) {
                    let info = Diagnostic::info("doenet-i0054", Some(m), message.clone());
                    if !k.warnings.contains(&info) {
                        k.warnings.push(info);
                    }
                }
            }
            continue;
        }
        if drawn
            && k.is_constant(live)
            && let Range::Span(least, most) = k.range(live)
        {
            if at as f64 > most {
                past.push((p, at, node, Holds::Items(most.max(0.0) as usize)));
            } else if at as f64 > least {
                // As many as the iteration's index: past the count of the
                // first ones, for any seed (DIAGNOSTICS-2.2). As many as
                // another selection draws: past the count of some
                // variants, an info in every one (DIAGNOSTICS-1.1, #3906).
                let m = c.plans.refs[p.index()].node;
                if m.is_none() || !c.dast.is_macro(m) {
                    continue;
                }
                let written = c.dast.macro_written(m);
                let of = match g.scope_leaves.get(&k.named(live)) {
                    Some(ScopeLeaf::IterIndex(_)) => "iterations",
                    _ => "variants",
                };
                let message = format!(
                    "'${written}' names nothing in the {of} whose count is less than {at}: it shows a blank there"
                );
                let info = Diagnostic::info("doenet-i0054", Some(m), message);
                if !k.warnings.contains(&info) {
                    k.warnings.push(info);
                }
            }
        }
    }
    for (p, at, of, has) in past {
        let node = c.plans.refs[p.index()].node;
        if node.is_none() || of.is_none() {
            continue;
        }
        let written = c.dast.macro_written(node);
        let end = written.find(&format!("[{at}]")).unwrap_or(written.len());
        return Err(Failure {
            error: Error::NoEntry {
                display: written[..end].to_string(),
                entry: at,
                referent: format!("the `<{}>`", c.dast.str(of)),
                has,
            },
            node: Some(node),
        });
    }
    Ok(())
}

/// A literal index past the entries a math is written with: an info where
/// something can give it that entry, and a failure naming the references
/// where nothing changes the math, which the next compile finds in error
/// where it reads them (DIAGNOSTICS-2.7, #5341).
fn check_written_entries(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
) -> std::result::Result<(), Failure> {
    if c.plans.past_written.is_empty() {
        return Ok(());
    }
    let reached = k.d.reached(g, c);
    // One nothing in the graph reads is an error, as nothing shows that it
    // could name an entry.
    let mut never = c.plans.past_written.clone();
    for &(math, p) in &g.past_written {
        if !k.changes_from(math, &reached) {
            continue;
        }
        let written = c.dast.macro_written(c.plans.refs[p.index()].node);
        for m in same_written(c, p) {
            never.remove(&m);
            let info = Diagnostic::info(
                "doenet-i0054",
                Some(m),
                format!(
                    "'${written}' names nothing while what it indexes has no such entry, and what it indexes can change: it shows a blank then"
                ),
            );
            if !k.warnings.contains(&info) {
                k.warnings.push(info);
            }
        }
    }
    if never.is_empty() {
        return Ok(());
    }
    let mut never: Vec<NodeId> = never.into_iter().collect();
    never.order();
    Err(Failure {
        error: Error::NeverGiven(never),
        node: None,
    })
}

/// An element that reads the first items of a collection (ADR 0129):
/// how many it must be compiled to read where the DoenetML fixes a count
/// past those, or an error where that, or what the load found there, is
/// more than it can. A count a reader changes is not known here: the load
/// reads it (`Document::settle_load`).
fn check_capped(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    plan: &ElemPlan,
    tag: &str,
    t: TemplateId,
    e: ElemId,
    found: u32,
) -> std::result::Result<Option<u32>, Error> {
    let mut more = None;
    for c in plan.capped() {
        let port = g.port(t, e, c.count.index());
        let n = match k.range(port) {
            Range::Span(lo, _) => lo,
            Range::Top => k.gathers(port).unwrap_or(0.0),
        }
        .max(f64::from(found));
        if n > f64::from(c.most) {
            return Err(Error::Unsupported(format!(
                "a <{tag}> of a collection of {n} items: it reads at most {}",
                c.most
            )));
        }
        if n > f64::from(c.read) {
            more = more.max(Some(n.ceil() as u32));
        }
    }
    Ok(more)
}

/// The size budget at the counts the source fixes (#3037): the components
/// template `t` makes, each repeat's body as many times as its constant
/// count can be (an iteration counted as a component, as the build counts
/// it). A repeat that takes the document past
/// [`MAX_COMPONENTS`](crate::limits::MAX_COMPONENTS) is boxed, the
/// innermost first, before any build allocates it. A count no constant
/// bounds counts nothing here: the build checks it at the count asked for.
pub(crate) fn check_sizes(
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
) -> std::result::Result<(), Failure> {
    template_size(k, c, TemplateId::new(0), 0.0).map(|_| ())
}

/// The components template `t` makes, `before` made already around it.
fn template_size(
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    t: TemplateId,
    before: f64,
) -> std::result::Result<f64, Failure> {
    use crate::limits::{MAX_CELLS, MAX_COMPONENTS};
    let tpl = &c.plans.templates[t.index()];
    let mut total = 0.0;
    for e in 0..tpl.elems.len() {
        let e = ElemId::from_index(e);
        if tpl.is_dead(e) {
            continue;
        }
        total += 1.0;
        let row = tpl.row(e);
        let Body::Repeat { template: body } = row.body else {
            continue;
        };
        let Some(n) = k.most_iterations(body) else {
            continue;
        };
        if n == 0.0 {
            continue;
        }
        // One iteration, as the first of `n`; then all of them.
        let one = template_size(k, c, body, before + total)?;
        total += n * (one + 1.0);
        if before + total > MAX_COMPONENTS as f64 {
            let name = match row.name {
                StrId::NONE => String::new(),
                s => format!(" name=\"{}\"", c.dast.strings.get(s).trim()),
            };
            return Err(Failure {
                error: Error::TooLarge(format!(
                    "<{}{name}> with {n} iterations makes the document larger than the core \
                     builds: more than {MAX_COMPONENTS} components or {MAX_CELLS} cells",
                    row.component_type.tag()
                )),
                node: (!row.node.is_none()).then_some(row.node),
            });
        }
    }
    Ok(total)
}

/// The attribute text of `name` on the element at `node`, as written.
fn attr_text(c: CompiledRef<'_>, node: NodeId, name: &str) -> String {
    let d = c.dast;
    if node.is_none() {
        return String::new();
    }
    let Some(a) = d.attr(node, name) else {
        return String::new();
    };
    d.content_written(d.attr_children(a))
}

/// Parameter `attr` of a load-time choice of `tag` at `node`, node `n`,
/// with no bound: one that reads a value a reader may change is not
/// constant, `doenet-e0070` (CHOICES-2.3); else the load can't analyse
/// it, `doenet-e0074`.
fn unbounded(
    k: &Constants<'_, '_>,
    c: CompiledRef<'_>,
    tag: &str,
    node: NodeId,
    attr: &str,
    n: GraphNode,
) -> Error {
    if k.changeable(n).is_some() {
        not_constant(k, c, tag, node, attr, n)
    } else if let Some(text) = k.picked_no_number(n) {
        // A text another selection picks, which is no number for some
        // pick: the choice can't be made in every variant (CHOICES-2.5,
        // #5426).
        let d = c.dast;
        let reference = (!node.is_none())
            .then(|| d.attr(node, attr))
            .flatten()
            .and_then(|a| {
                d.attr_children(a)
                    .iter()
                    .find(|&&m| d.kind(m) == crate::dast::NodeKind::Macro)
                    .map(|&m| format!("${}", d.macro_written(m)))
            });
        Error::ChoiceNotANumber {
            tag: tag.into(),
            attr: attr.into(),
            when: match reference {
                Some(r) => format!("`{r}` = {text}"),
                None => format!("it reads {text}"),
            },
        }
    } else {
        not_analysable(c, node, tag, attr)
    }
}

/// Parameter `attr` of a load-time choice of `tag` at `node`, whose range
/// the load can't analyse: `doenet-e0074` at the attribute where written,
/// quoting the part it can't analyse (CHOICES-2.6, #3163).
fn not_analysable(c: CompiledRef<'_>, node: NodeId, tag: &str, attr: &str) -> Error {
    // A number or letters written there (`from="a"`), worked out with
    // another parameter that reads a value: that one is what isn't known.
    let reads = |name: &str| attr_text(c, node, name).contains('$');
    let writes = |name: &str| !node.is_none() && c.dast.attr_peek(node, name).is_some();
    let ends = ["from", "to", "step", "length"];
    let attr = match ends.contains(&attr) && writes(attr) && !reads(attr) {
        true => (ends.into_iter().find(|&n| writes(n) && reads(n))).unwrap_or(attr),
        false => attr,
    };
    // A reference there that names nothing is the mistake: its error, at
    // it, says so (DIAGNOSTICS-2.7, #5398).
    if let Some(error) = names_nothing_in(c, node, attr) {
        return error;
    }
    // One that reads a selection boxed by an error of its own says nothing
    // more: that error says why (CHOICES-2.5, #5398).
    if let Some(shown) = boxed_read_in(c, node, attr) {
        return Error::BoxedReferent(shown);
    }
    let text = attr_text(c, node, attr);
    let written = !node.is_none() && c.dast.attr(node, attr).is_some();
    // Text with no reference that is no number is no parameter at all: an
    // error at it, as any value that is no number is (DIAGNOSTICS-2.8,
    // #5401).
    if written && not_a_number(&text) && !of_letters_or_maths(c, node) {
        return Error::BadValue {
            attr: attr.into(),
            text,
        }
        .at_attr(attr);
    }
    let nodes = match c.dast.attr_peek(node, attr) {
        Some(a) => c.dast.attr_children(a),
        None => &[],
    };
    let (part, within) = unanalysable_in(c, nodes, 0).unwrap_or((text, None));
    let error = Error::ChoiceNotAnalysable {
        tag: tag.into(),
        attr: attr.into(),
        part,
        within: within.map(Box::new),
    };
    if written { error.at_attr(attr) } else { error }
}

/// Whether parameter `attr` of `node` is in a form the load can't analyse
/// ([`unanalysable_in`]).
fn unanalysable_at(c: CompiledRef<'_>, node: NodeId, attr: &str) -> bool {
    let a = c.dast.attr_peek(node, attr);
    a.is_some_and(|a| unanalysable_in(c, c.dast.attr_children(a), 0).is_some())
}

/// What the load can't analyse of a parameter that holds `nodes`, as
/// written, and the `<number>`, `<integer>` or `<math>` it is in, by the
/// reference to it and its tag (CHOICES-2.6, #5397): a term of the
/// parameter's own, or of what a reference in it names, followed. None
/// where no one form is to blame.
fn unanalysable_in(
    c: CompiledRef<'_>,
    nodes: &[NodeId],
    depth: u32,
) -> Option<(String, Option<(String, String)>)> {
    use crate::dast::NodeKind;
    let d = c.dast;
    let reads = |nodes: &[NodeId]| {
        let mut stack = nodes.to_vec();
        while let Some(n) = stack.pop() {
            match d.kind(n) {
                NodeKind::Macro => return true,
                NodeKind::Element if d.is_from_function_macro(n) => return true,
                NodeKind::Element => stack.extend(d.children(n)),
                _ => {}
            }
        }
        false
    };
    // One that reads nothing is its value in any form.
    if depth > 16 || !reads(nodes) {
        return None;
    }
    if let Some(part) = unanalysable_part(&d.content_written(nodes)) {
        return Some((part, None));
    }
    let macros = nodes.iter().filter(|&&n| d.kind(n) == NodeKind::Macro);
    macros.copied().find_map(|m| {
        let at = named_alone(c, m)?;
        let tag = d.str(at);
        if !matches!(tag, "number" | "integer" | "math") {
            return None;
        }
        let held = d.children(at);
        let (part, within) = unanalysable_in(c, held, depth + 1).or_else(|| {
            (changes_its_value(c, at) && reads(held)).then(|| (d.content_written(held), None))
        })?;
        let here = || (format!("${}", d.macro_written(m)), tag.to_string());
        Some((part, Some(within.unwrap_or_else(here))))
    })
}

/// The error of the first parameter of the selection at `node` that reads a
/// `<number valueOnNaN>` or a `<math simplify>` of another selection's
/// value, which is no form a parameter takes (CHOICES-2.6, #5397).
fn changed_pick_read(c: CompiledRef<'_>, node: NodeId) -> Option<Error> {
    let d = c.dast;
    if node.is_none()
        || d.kind(node) != crate::dast::NodeKind::Element
        || !d.str(node).starts_with("select")
    {
        return None;
    }
    let params = ["numToSelect", "from", "to", "step", "length", "exclude"];
    let attr = params.into_iter().find(|name| {
        (d.attr_peek(node, name)).is_some_and(|a| reads_changed_pick(c, d.attr_children(a), 0))
    })?;
    Some(not_analysable(c, node, d.str(node), attr))
}

/// Whether a reference in `nodes` names a number or a math that changes a
/// selection's value by an attribute of its own, or holds one that does.
fn reads_changed_pick(c: CompiledRef<'_>, nodes: &[NodeId], depth: u32) -> bool {
    let d = c.dast;
    depth <= 16
        && named_in(c, nodes).any(|at| {
            matches!(d.str(at), "number" | "integer" | "math")
                && (changes_its_value(c, at) && reads_pick_in(c, d.children(at), 0)
                    || reads_changed_pick(c, d.children(at), depth + 1))
        })
}

/// Whether a reference in `nodes` names a selection, alone or through the
/// numbers and maths it is written in.
fn reads_pick_in(c: CompiledRef<'_>, nodes: &[NodeId], depth: u32) -> bool {
    let d = c.dast;
    depth <= 16
        && named_in(c, nodes).any(|at| {
            let tag = d.str(at);
            tag.starts_with("select")
                || matches!(tag, "number" | "integer" | "math")
                    && reads_pick_in(c, d.children(at), depth + 1)
        })
}

/// The components the references directly in `nodes` name, each the one of
/// its name: of several, which it reads is the scopes' to say.
fn named_in<'a>(c: CompiledRef<'a>, nodes: &'a [NodeId]) -> impl Iterator<Item = NodeId> + 'a {
    use crate::dast::NodeKind;
    let d = c.dast;
    let macros = nodes.iter().filter(move |&&n| d.kind(n) == NodeKind::Macro);
    macros.filter_map(move |&m| named_alone(c, m))
}

/// The one component of the name reference `m` is, where it is a name only.
fn named_alone(c: CompiledRef<'_>, m: NodeId) -> Option<NodeId> {
    let d = c.dast;
    let [name] = d.macro_path(m) else { return None };
    let name = d.strings.get(*name).trim();
    let mut named = NodeId::below(d.len()).filter(|&n| {
        d.kind(n) == crate::dast::NodeKind::Element
            && (d.attr_peek(n, "name"))
                .is_some_and(|a| d.content_written(d.attr_children(a)) == name)
    });
    match (named.next(), named.next()) {
        (Some(at), None) => Some(at),
        _ => None,
    }
}

/// Whether the number or math at `at` has an attribute that changes its
/// value, which takes it out of the forms of a parameter.
fn changes_its_value(c: CompiledRef<'_>, at: NodeId) -> bool {
    (["valueOnNaN", "simplify"].iter()).any(|a| c.dast.attr_peek(at, a).is_some())
}

/// Whether what `node` draws from is written as letters or math (its
/// `type`), so that its `from` is no number.
fn of_letters_or_maths(c: CompiledRef<'_>, node: NodeId) -> bool {
    !node.is_none()
        && c.dast.attr_peek(node, "type").is_some()
        && ["letters", "math"]
            .iter()
            .any(|ty| attr_text(c, node, "type").trim().eq_ignore_ascii_case(ty))
}

/// Whether a reference in parameter `attr` of `node` names a selection by
/// its name.
fn reads_a_pick(c: CompiledRef<'_>, node: NodeId, attr: &str) -> bool {
    use crate::dast::NodeKind;
    let d = c.dast;
    let Some(a) = d.attr_peek(node, attr) else {
        return false;
    };
    let named: Vec<&str> = (d.attr_children(a).iter())
        .filter(|&&m| d.kind(m) == NodeKind::Macro)
        .filter_map(|&m| d.macro_path(m).first())
        .map(|&name| d.strings.get(name).trim())
        .collect();
    NodeId::below(d.len())
        .filter(|&n| d.kind(n) == NodeKind::Element && d.str(n).starts_with("select"))
        .filter_map(|n| d.attr_peek(n, "name"))
        .any(|a| named.contains(&d.content_written(d.attr_children(a)).trim()))
}

/// Whether parameter text `text` holds no reference and is no number,
/// nor constant math.
fn not_a_number(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty()
        && !text.contains('$')
        && crate::compile::ir::expr::number_as_math(text).is_none()
        && crate::compile::stages::plan::display::constant_math(text).is_none()
}

/// The first reference in attribute `attr` of `node`, as written, whose
/// name is an element boxed by an error, or one holding a reference that
/// names nothing, whose own error says why (#5398).
fn boxed_read_in(c: CompiledRef<'_>, node: NodeId, attr: &str) -> Option<String> {
    let d = c.dast;
    let holds_nothing = |n: NodeId| {
        let mut stack: Vec<NodeId> = d.children(n).to_vec();
        while let Some(m) = stack.pop() {
            match d.kind(m) {
                crate::dast::NodeKind::Macro => {
                    if c.plans
                        .refs
                        .iter()
                        .any(|p| p.node == m && p.names_nothing())
                    {
                        return true;
                    }
                }
                crate::dast::NodeKind::Element => stack.extend(d.children(m).iter().copied()),
                _ => {}
            }
        }
        false
    };
    let a = (!node.is_none()).then(|| d.attr(node, attr)).flatten()?;
    let mut stack: Vec<NodeId> = d.attr_children(a).to_vec();
    while let Some(m) = stack.pop() {
        if d.kind(m) != crate::dast::NodeKind::Macro {
            stack.extend(d.children(m).iter().copied());
            continue;
        }
        let Some(&name) = d.macro_path(m).first() else {
            continue;
        };
        let name = d.strings.get(name).trim();
        let boxed = c.plans.templates.iter().any(|t| {
            t.outlined.elems.iter().enumerate().any(|(i, el)| {
                !el.node.is_none()
                    && d.attr(el.node, "name").is_some_and(|a| {
                        let kids = d.attr_children(a);
                        kids.len() == 1
                            && d.kind(kids[0]) == crate::dast::NodeKind::Text
                            && d.str(kids[0]).trim() == name
                    })
                    && (t.tables.is_box(ElemId::from_index(i)) || holds_nothing(el.node))
            })
        });
        if boxed {
            return Some(format!("${}", d.macro_written(m)));
        }
    }
    None
}

/// The error of the first reference in attribute `attr` of `node` that
/// names nothing, marked at it; where `attr` isn't written (a `from` a
/// `length` gives), in any attribute of `node`.
fn names_nothing_in(c: CompiledRef<'_>, node: NodeId, attr: &str) -> Option<Error> {
    if node.is_none() {
        return None;
    }
    let mut stack: Vec<NodeId> = match c.dast.attr(node, attr) {
        Some(a) => c.dast.attr_children(a).to_vec(),
        None => c
            .dast
            .attrs(node)
            .flat_map(|a| c.dast.attr_children(a).iter().copied())
            .collect(),
    };
    let mut macros = Vec::new();
    while let Some(n) = stack.pop() {
        if c.dast.kind(n) == crate::dast::NodeKind::Macro {
            macros.push(n);
        }
        stack.extend(c.dast.children(n).iter().copied());
    }
    macros.order_by_key(|&m| m.index());
    let d = c.dast;
    // A name no attribute in the document gives (`name`, `valueName`, ...):
    // one made to name nothing for another reason (a boolean read as a
    // number) has its own diagnostic.
    // A name given only inside a repeat the reference is outside of names
    // nothing there either (#5398).
    let repeats: Vec<Vec<NodeId>> = NodeId::below(d.len())
        .filter(|&n| d.kind(n) == crate::dast::NodeKind::Element && d.str(n).starts_with("repeat"))
        .map(|r| {
            let mut inside = Vec::new();
            let mut stack = vec![r];
            while let Some(n) = stack.pop() {
                inside.push(n);
                if d.kind(n) == crate::dast::NodeKind::Element {
                    stack.extend(d.children(n));
                    stack.extend(d.attrs(n).flat_map(|a| d.attr_children(a).iter().copied()));
                }
            }
            inside
        })
        .collect();
    let given = |name: &str, m: NodeId| {
        NodeId::below(d.len()).any(|n| {
            d.kind(n) == crate::dast::NodeKind::Element
                && d.attrs(n).any(|a| {
                    let kids = d.attr_children(a);
                    kids.len() == 1
                        && d.kind(kids[0]) == crate::dast::NodeKind::Text
                        && d.str(kids[0]).trim() == name
                })
                && !repeats
                    .iter()
                    .any(|inside| inside[1..].contains(&n) && !inside.contains(&m))
        })
    };
    macros.into_iter().find_map(|m| {
        let name = d.macro_path(m).first().map(|&s| d.strings.get(s))?;
        (!given(name, m)
            && c.plans
                .refs
                .iter()
                .any(|p| p.node == m && p.names_nothing()))
        .then(|| Error::AtNode {
            mark: m,
            error: Box::new(Error::UnknownName(c.dast.macro_written(m).to_string())),
        })
    })
}

/// The term of a parameter written as `text` that the load can't analyse:
/// the first term, between `+` and `-` outside brackets, that holds an
/// operator or a function a range doesn't follow (`$a^2` of `$a^2+5`).
fn unanalysable_part(text: &str) -> Option<String> {
    const FOLLOWED: [&str; 6] = ["min", "max", "abs", "floor", "ceil", "round"];
    let mut terms = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    for (i, ch) in text.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '+' | '-' if depth == 0 && !text[..i].trim().is_empty() => {
                terms.push(&text[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    terms.push(&text[start..]);
    let opaque = |term: &str| {
        if term.contains('^') || term.contains("$$") {
            return true;
        }
        // A function applied (a name before a bracket) that isn't followed.
        let bytes = term.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i].is_ascii_alphabetic() && (i == 0 || bytes[i - 1] != b'$') {
                let s = i;
                while i < bytes.len() && bytes[i].is_ascii_alphanumeric() {
                    i += 1;
                }
                if term[i..].starts_with('(') && !FOLLOWED.contains(&&term[s..i]) {
                    return true;
                }
            } else {
                i += 1;
            }
        }
        false
    };
    terms
        .into_iter()
        .map(str::trim)
        .find(|t| opaque(t))
        .map(str::to_string)
}

/// Node `n`, a parameter `attr` of a load-time choice of `tag` at `node`,
/// must be a constant.
fn constant_param(
    k: &Constants<'_, '_>,
    c: CompiledRef<'_>,
    tag: &str,
    node: NodeId,
    attr: &str,
    n: GraphNode,
) -> std::result::Result<(), Error> {
    if k.is_constant(n) {
        return Ok(());
    }
    Err(not_constant(k, c, tag, node, attr, n))
}

/// The error of node `n`, a parameter `attr` of a load-time choice of
/// `tag` at `node`, that reads a value that may change: at the attribute
/// where written.
fn not_constant(
    k: &Constants<'_, '_>,
    c: CompiledRef<'_>,
    tag: &str,
    node: NodeId,
    attr: &str,
    n: GraphNode,
) -> Error {
    let changeable = k.changeable(n);
    // A sampler draws again when resampled.
    let sampler =
        changeable.is_some_and(|ty| ty.def().actions.iter().any(|a| a.name == "resample"));
    let error = Error::ChoiceNotConstant(Box::new(crate::error::ChoiceNotConstant {
        tag: tag.into(),
        attr: attr.into(),
        text: attr_text(c, node, attr),
        reason: k.explain(n),
        reference: attr_reference(c, node, attr),
        changeable: changeable.map(|ty| ty.tag().into()),
        sampler,
    }));
    // Marked at the attribute, when the element writes it.
    let written = !node.is_none() && c.dast.attr(node, attr).is_some();
    if written { error.at_attr(attr) } else { error }
}

/// The first reference in attribute `name` of the element at `node`, as
/// written (`$m`), else the attribute's text.
fn attr_reference(c: CompiledRef<'_>, node: NodeId, name: &str) -> String {
    let d = c.dast;
    if node.is_none() {
        return String::new();
    }
    d.attr(node, name)
        .and_then(|a| {
            d.attr_children(a)
                .iter()
                .find(|&&n| d.kind(n) == crate::dast::NodeKind::Macro)
                .map(|&n| format!("${}", d.macro_written(n)))
        })
        .unwrap_or_else(|| attr_text(c, node, name))
}

/// A sequence pick (a `<selectFromSequence>`'s `value`) or values drawn
/// from a distribution (`VecOp::Draws`), in element `e` of template `t`:
/// its parameters constants; for a sequence, its step never 0, and the
/// sequence, less what it excludes, never holding fewer values than it
/// draws; for primes, likewise the primes in its range. Nothing for an
/// element that plans neither.
fn check_sequence(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    t: TemplateId,
    e: ElemId,
) -> std::result::Result<(), Error> {
    let tpl = &c.plans.templates[t.index()];
    let node = tpl.row(e).node;
    // A count the plan took the number of, as what is written there reads
    // (#5345).
    let count = tpl.plan(e).count_read().map_or(Ok(()), |p| {
        let tag = tpl.row(e).component_type.tag();
        constant_param(k, c, tag, node, "numToSelect", g.port(t, e, p.index()))
    });
    let Some((op, args)) = tpl.plan(e).props.iter().find_map(|s| match s {
        Source::Flow(Flow::Op(spec, args)) => match **spec {
            OpSpec::Vec(op @ (VecOp::SequencePick { .. } | VecOp::Draws { .. })) => {
                Some((op, args))
            }
            _ => None,
        },
        _ => None,
    }) else {
        return count;
    };
    let ports: Vec<GraphNode> = args
        .iter()
        .map(|a| match a {
            Arg::Own(p) => g.port(t, e, p.index()),
            _ => unreachable!("a pick reads its own ports"),
        })
        .collect();
    let tag = tpl.row(e).component_type.tag();
    // A sampler draws again when what it reads changes (CHOICES-1.1,
    // #3011): its parameters may read what a student changes, and ones
    // that describe nothing to draw from draw nothing then.
    if tpl
        .row(e)
        .component_type
        .prop_index("resampleCount")
        .is_some()
    {
        return Ok(());
    }
    // Draw, the parameters, then the excludes; how many values must be
    // left to draw (none for a continuous distribution).
    let (names, need): (&[&str], f64) = match op {
        // Its categories' sizes come after `numDraws`, read as excludes
        // are; whether they describe a population is the draw's.
        VecOp::Draws {
            dist: Dist::MultivariateHypergeometric,
            ..
        } => (&["numDraws"], 0.0),
        VecOp::Draws {
            dist: Dist::Uniform,
            ..
        } => (&["from", "to"], 0.0),
        VecOp::Draws {
            dist: Dist::Gaussian,
            ..
        } => (&["mean", "standardDeviation"], 0.0),
        // The other distributions' (ADR 0079): a normal mixture's
        // parameters are named by the list each is in, below.
        VecOp::Draws {
            dist: Dist::LogNormal,
            ..
        } => (&["logMean", "logStandardDeviation"], 0.0),
        VecOp::Draws {
            dist: Dist::Hypergeometric,
            ..
        } => (&["numTotal", "numSuccesses", "numDraws"], 0.0),
        VecOp::Draws {
            dist: Dist::Binomial,
            ..
        } => (&["numTrials", "probability"], 0.0),
        VecOp::Draws {
            dist: Dist::Poisson,
            ..
        } => (&["mean"], 0.0),
        VecOp::Draws {
            dist: Dist::NormalMixture { .. },
            ..
        } => (&[], 0.0),
        VecOp::Draws {
            dist: Dist::Sequence { replace, .. } | Dist::Primes { replace, .. },
            n,
            ..
        } => {
            let need = if replace { 1.0 } else { n as f64 };
            match op {
                VecOp::Draws {
                    dist: Dist::Primes { .. },
                    ..
                } => (&["from", "to"], need),
                _ => (&["from", "step", "to"], need),
            }
        }
        _ => (&["from", "step", "to"], 1.0),
    };
    let rest = match op {
        VecOp::Draws {
            dist: Dist::MultivariateHypergeometric,
            ..
        } => "numInCategories",
        _ => "exclude",
    };
    // Past the parameters and the excludes, the combinations a selection
    // avoids (ADR 0079), which the draw reads as they are.
    let (n_params, n_exclude) = match op {
        VecOp::Draws {
            dist, n_exclude, ..
        } => (dist.n_params(), n_exclude as usize),
        VecOp::SequencePick { n_exclude } => (3, n_exclude as usize),
        _ => (names.len(), ports.len() - 1 - names.len()),
    };
    let mixture = ["means", "standardDeviations", "weights"];
    // A count read from elsewhere, the draw's last input (ADR 0129).
    let counted = matches!(op, VecOp::Draws { counted: true, .. });
    // Each parameter that isn't a constant is an error at it, all of them
    // reported (DIAGNOSTICS-2.3), each attribute once.
    let mut refused: Vec<Error> = Vec::new();
    for (i, &n) in ports[1..].iter().enumerate() {
        let name = match op {
            _ if counted && i == ports.len() - 2 => "numToSelect",
            VecOp::Draws {
                dist: Dist::NormalMixture { k: parts },
                ..
            } if i < n_params => mixture[i / (parts as usize).max(1)],
            _ if i < n_params => names.get(i).copied().unwrap_or(rest),
            _ if i < n_params + n_exclude => rest,
            _ => "excludeCombinations",
        };
        // The end of a sequence that writes its length instead.
        let writes = |name| !node.is_none() && c.dast.attr_peek(node, name).is_some();
        let name = match name {
            "to" if !writes("to") && writes("length") => "length",
            // A `from` or `step` not written, worked out from the length
            // and the others: those written are each refused (#3896).
            "from" | "step" if !writes(name) && writes("length") => continue,
            // Of letters, one written as such, or not written, says
            // nothing of the reader's: what reads it is refused (#5396).
            "from" | "step" | "to"
                if of_letters_or_maths(c, node)
                    && !attr_text(c, node, name).contains('$')
                    && ["from", "step", "to", "length"]
                        .iter()
                        .any(|&n| writes(n) && attr_text(c, node, n).contains('$')) =>
            {
                continue;
            }
            name => name,
        };
        if let Err(e) = constant_param(k, c, tag, node, name, n)
            && !refused.iter().any(|r| r.attribute() == e.attribute())
        {
            refused.push(e);
        }
    }
    refused.extend(count.err());
    match refused.len() {
        0 => {}
        1 => return Err(refused.remove(0)),
        _ => return Err(Error::Several(refused)),
    }
    // As many values as the count can be, every one of them a count the
    // list holds.
    let need = match op {
        VecOp::Draws {
            n, counted: true, ..
        } => {
            use crate::components::structure::select_random_numbers::DRAWS_AT_ONCE;
            let count = match k.range(ports[ports.len() - 1]) {
                Range::Top => {
                    (k.range_over_combinations(ports[ports.len() - 1])).unwrap_or(Range::Top)
                }
                r => r,
            };
            let most = match count {
                // More than it is compiled to hold, and no more than one
                // draws at once: compiled again to hold them.
                Range::Span(lo, hi)
                    if lo > -1e-6
                        && hi >= n as f64 + 1e-6
                        && hi < DRAWS_AT_ONCE as f64 + 1e-6
                        && may_grow(c, node, hi) =>
                {
                    return Err(Error::MoreItems(vec![(node, (hi + 1e-6).floor() as u32)]));
                }
                // A range a little wide of whole numbers, as an operator's
                // round-off makes it, holds the whole numbers in it.
                Range::Span(lo, hi) if lo > -1e-6 && hi < n as f64 + 1e-6 => (hi + 1e-6).floor(),
                // With no end, of values that can always be drawn: as many
                // as one draws, and a change to more is refused.
                _ if need <= 1.0 && k.count_is_endless(ports[ports.len() - 1]) => {
                    if usize::from(n) < DRAWS_AT_ONCE && may_grow(c, node, DRAWS_AT_ONCE as f64) {
                        return Err(Error::MoreItems(vec![(node, DRAWS_AT_ONCE as u32)]));
                    }
                    f64::from(n)
                }
                // A reference there that names nothing is the mistake: its
                // error, at it, says so (DIAGNOSTICS-2.7, #5398).
                _ if let Some(error) = names_nothing_in(c, node, "numToSelect") => {
                    return Err(error);
                }
                Range::Top if unanalysable_at(c, node, "numToSelect") => {
                    return Err(not_analysable(c, node, tag, "numToSelect"));
                }
                _ => {
                    return Err(Error::ChoiceDomain {
                        tag: tag.into(),
                        reason: format!(
                            "its numToSelect (\"{}\") can be {}, and a numToSelect that is no \
                             literal is a whole number from 0 to {DRAWS_AT_ONCE}",
                            attr_text(c, node, "numToSelect"),
                            show(count)
                        ),
                        when: known("numToSelect", count),
                        left: None,
                    });
                }
            };
            if need > 1.0 { most } else { need.min(most) }
        }
        _ => need,
    };
    // Coprime values of a computed count, when it can be more than one:
    // positive whole numbers, `from` and `step` sharing no factor (as
    // the planner refuses for a literal count, ADR 0129).
    if let VecOp::Draws {
        dist:
            Dist::Sequence {
                avoid: crate::program::Avoid::Factor,
                ..
            },
        counted: true,
        ..
    } = op
        && let Range::Span(_, most) = k.range(ports[ports.len() - 1])
        && {
            if most < 2.0 - 1e-6 {
                // As beside one number drawn (#3933).
                let (code, message) =
                    crate::components::structure::select_from_sequence::COPRIME_ONE;
                let mut w = Diagnostic::warning(code, Some(node), message.into());
                w.attribute = Some("coprime".into());
                k.warnings.push(w);
            }
            most >= 2.0 - 1e-6
        }
        && let (Some(f), Some(s), Some(to)) = (
            k.range(ports[1]).as_point(),
            k.range(ports[2]).as_point(),
            k.range(ports[3]).as_point(),
        )
    {
        let domain = crate::components::structure::combinations::refused;
        let last = f + (sequence_count(f, s, to) - 1.0) * s;
        if f.fract() != 0.0 || s.fract() != 0.0 || f <= 0.0 || last <= 0.0 {
            return Err(domain(
                "doenet-e0041",
                "Cannot select coprime combinations as not selecting positive integers.",
            ));
        }
        if crate::program::dists::gcd(&[f, s]) != 1.0 {
            return Err(domain(
                "doenet-e0042",
                "Cannot select coprime numbers. All possible values share a common factor. (Specified values of \"from\" or \"to\" must be coprime with \"step\".)",
            ));
        }
    }
    // A gaussian's parameters another selection gives: one value that
    // describes no distribution is an error at its attribute in every
    // variant, as a literal one is, boxing nothing (DIAGNOSTICS-2.6,
    // #5296).
    let literal = |i: usize| match args.get(i) {
        Some(Arg::Own(p)) => matches!(
            tpl.plan(e).props.get(p.index()),
            Some(Source::Leaf(Leaf::Given(..) | Leaf::Const(_)))
        ),
        _ => false,
    };
    if let VecOp::Draws {
        dist: Dist::Gaussian,
        ..
    } = op
        && !(literal(1) && literal(2))
    {
        let (mean, sd) = (k.range(ports[1]), k.range(ports[2]));
        // Only where the load knows every value it can take: a bounded
        // span, some value of which describes nothing.
        let mean_fails = matches!(mean, Range::Span(lo, hi) if lo == hi && !lo.is_finite());
        let sd_fails =
            matches!(sd, Range::Span(lo, hi) if lo.is_finite() && hi.is_finite() && lo < 0.0);
        let spread = if !node.is_none() && c.dast.attr_peek(node, "variance").is_some() {
            "variance"
        } else {
            "standardDeviation"
        };
        let at = if mean_fails {
            Some("mean")
        } else if sd_fails {
            Some(spread)
        } else {
            None
        };
        if let Some(at) = at {
            let written = |name: &str, otherwise: &str| {
                Some(attr_text(c, node, name))
                    .filter(|t| !t.trim().is_empty())
                    .unwrap_or_else(|| otherwise.to_string())
            };
            let (m, d) = (written("mean", "0"), written(spread, "1"));
            let writes = !node.is_none() && c.dast.attr_peek(node, at).is_some();
            // What it draws is already a blank then: an error boxing
            // nothing, as a literal's is.
            let error = Error::UnusableParameters {
                code: "doenet-w0126",
                attr: writes.then(|| at.to_string()),
                message: format!(
                    "Invalid mean ({m}) or standardDeviation ({d}) for a gaussian random variable. The mean must be a finite number, and the standardDeviation (or the variance it is derived from) must be finite and non-negative. No numbers can be sampled."
                ),
                args: vec![("mean", m), ("standardDeviation", d)],
            };
            if !node.is_none() {
                k.warnings.push(Diagnostic::error(Some(node), &error));
            }
        }
    }
    if need == 0.0 {
        return Ok(());
    }
    let runs = matches!(
        op,
        VecOp::Draws {
            dist: Dist::Sequence { runs: true, .. },
            ..
        }
    );
    let r: Vec<Range> = ports[1..=n_params + n_exclude]
        .iter()
        .map(|&n| k.range(n))
        .collect();
    let domain = |reason: String, when: String| Error::ChoiceDomain {
        tag: tag.into(),
        reason,
        when,
        left: None,
    };
    if names.len() == 2 {
        for (i, (name, r)) in names.iter().zip([r[0], r[1]]).enumerate() {
            if r == Range::Top {
                return Err(unbounded(k, c, tag, node, name, ports[1 + i]));
            }
        }
        return check_primes(c, node, need, r[0], r[1], &r[2..], domain);
    }
    // Those a run gives, each a value (#5447): constants, as planned.
    let of_runs = runs.then(|| -> Vec<Range> {
        let runs = r[3..].iter().map(|x| x.as_point().unwrap_or(f64::NAN));
        let runs: Vec<f64> = runs.collect();
        run_values(&runs).map(Range::point).collect()
    });
    let excludes = of_runs.as_deref().unwrap_or(&r[3..]);
    let (from, step, to) = (r[0], r[1], r[2]);
    let what = if need > 1.0 {
        format!("fewer than {need} values")
    } else {
        "nothing".to_string()
    };
    for (i, (name, r)) in names.iter().zip([from, step, to]).enumerate() {
        if r == Range::Top {
            // One worked out from the others (a `from` a `length` gives) is
            // no number for one written that isn't: the error is there
            // (DIAGNOSTICS-2.8, #5401).
            let writes = |n: &str| !node.is_none() && c.dast.attr_peek(node, n).is_some();
            let blamed = |to_blame: &dyn Fn(&str) -> bool| {
                (["from", "step", "to", "length"].into_iter())
                    .find(|&n| writes(n) && !writes(name) && to_blame(n))
            };
            // Or for one written in a form the load can't analyse, which is
            // named; one that reads another selection's pick is no fault of
            // its form (CHOICES-2.5).
            let name = blamed(&|n| not_a_number(&attr_text(c, node, n)))
                .filter(|_| !of_letters_or_maths(c, node))
                .or_else(|| {
                    blamed(&|n| attr_text(c, node, n).contains('$') && !reads_a_pick(c, node, n))
                })
                .unwrap_or(name);
            return Err(unbounded(k, c, tag, node, name, ports[1 + i]));
        }
    }
    if excludes.contains(&Range::Top) {
        return Err(not_analysable(c, node, tag, "exclude"));
    }
    let where_ = || {
        format!(
            "from is {}, step is {}, to is {}",
            show(from),
            show(step),
            show(to)
        )
    };
    let when = || {
        [("from", from), ("step", step), ("to", to)]
            .map(|(name, r)| known(name, r))
            .join(", ")
    };
    if step.may_be_zero() {
        return Err(domain(
            format!("its step can be 0 ({})", where_()),
            known("step", step),
        ));
    }
    if let (Some(f), Some(s), Some(to)) = (from.as_point(), step.as_point(), to.as_point()) {
        // Exact: the values the sequence holds, less those excluded.
        let count = sequence_count(f, s, to);
        if count < need {
            return Err(Error::SelectTooFewValues {
                need,
                length: count.max(0.0),
            });
        }
        let mut hit: Vec<u64> = Vec::new();
        let mut unsure = 0.0;
        let (a, b) = (f.min(to), f.max(to));
        for x in excludes {
            match *x {
                Range::Span(lo, hi) if lo == hi => {
                    if let Some(i) = sequence_index(f, s, count, lo)
                        && !hit.contains(&i)
                    {
                        hit.push(i);
                    }
                }
                // One of several values: it may fall in the sequence.
                Range::Span(lo, hi) => {
                    if hi >= a && lo <= b {
                        unsure += 1.0;
                    }
                }
                Range::Top => unsure += 1.0,
            }
        }
        let left = count - hit.len() as f64;
        if left - unsure < need {
            return Err(Error::ChoiceDomain {
                tag: tag.into(),
                reason: format!("its exclude can leave {what} to pick ({})", where_()),
                when: format!("{}, {}", when(), excluding(excludes)),
                left: (unsure == 0.0).then_some((left, need)),
            });
        }
        return Ok(());
    }
    // Over ranges: the fewest values at a corner of the parameters' box,
    // each exclude that may fall in the sequence taken off.
    // From a value to the same one (`from="$i" to="$i"`) is that one.
    let fewest = match k.named(ports[1]) == k.named(ports[3]) {
        true => 1.0,
        false => fewest_in_sequence(from, step, to),
    };
    if fewest < 1.0 {
        return Err(domain(
            format!("its sequence can be empty ({})", where_()),
            when(),
        ));
    }
    if fewest < need {
        return Err(domain(
            format!("its sequence can hold {what} to pick ({})", where_()),
            when(),
        ));
    }
    let hull = from.hull(to);
    let hits = excludes
        .iter()
        .filter(|x| match (x, hull) {
            (Range::Span(lo, hi), Range::Span(a, b)) => *hi >= a && *lo <= b,
            _ => true,
        })
        .count();
    if fewest - (hits as f64) < need {
        return Err(domain(
            format!("its exclude can leave {what} to pick ({})", where_()),
            format!("{}, {}", when(), excluding(excludes)),
        ));
    }
    Ok(())
}

/// Whether element `e` of template `t` draws from the terms its excludes
/// leave, which the load does not compare with them.
fn counts_terms_left(c: CompiledRef<'_>, t: TemplateId, e: ElemId) -> bool {
    (c.plans.templates[t.index()].plan(e).props.iter()).any(|s| {
        matches!(s, Source::Flow(Flow::Op(spec, _))
            if matches!(**spec, OpSpec::Sym(SymKind::SequenceTermsLeft { count: true, .. })))
    })
}

/// Where element `e` of template `t` draws letters by numbers a selection
/// or an index gives, that every one is some letters, from `a` (#5396), and
/// none past those a drawn number is shown as.
fn check_letters(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    t: TemplateId,
    e: ElemId,
) -> std::result::Result<(), Error> {
    use crate::components::values::structural_sequence::MAX_LETTERS;
    let tpl = &c.plans.templates[t.index()];
    let props = &tpl.plan(e).props;
    let op = |s: &Source| match s {
        Source::Flow(Flow::Op(spec, args)) => Some((**spec, args.clone())),
        _ => None,
    };
    if !(props.iter().filter_map(op)).any(|(s, _)| s == OpSpec::Sym(SymKind::Letters)) {
        return Ok(());
    }
    let ends = props.iter().filter_map(op).find_map(|(spec, args)| {
        matches!(
            spec,
            OpSpec::Vec(VecOp::Draws {
                dist: Dist::Sequence { .. },
                ..
            })
        )
        .then(|| match (args.get(1), args.get(3)) {
            (Some(Arg::Own(a)), Some(Arg::Own(b))) => Some([*a, *b]),
            _ => None,
        })?
    });
    let Some(ends) = ends else { return Ok(()) };
    let (node, tag) = (tpl.row(e).node, tpl.row(e).component_type.tag());
    for port in ends {
        let port = g.port(t, e, port.index());
        let r = match k.range(port) {
            Range::Top => k.range_over_combinations(port).unwrap_or(Range::Top),
            r => r,
        };
        match r {
            Range::Span(lo, hi) if lo >= 1.0 && hi <= MAX_LETTERS as f64 => {}
            Range::Span(_, hi) if hi > MAX_LETTERS as f64 => {
                return Err(Error::Unsupported(format!(
                    "<{tag} type=\"letters\"> that can reach past the letters `zz`, with a parameter that is no literal"
                )));
            }
            Range::Span(..) => {
                return Err(Error::ChoiceDomain {
                    tag: tag.into(),
                    reason: "its letters can go before `a`".into(),
                    when: known("the number of a letter", r),
                    left: None,
                });
            }
            Range::Top => return Err(not_analysable(c, node, tag, "from")),
        }
    }
    Ok(())
}

/// The error of a selection whose `coprime` or `excludeCombinations`
/// (`avoided`), or whose sequence, leaves nothing to draw at the values
/// `when` (CHOICES-2.5, #5394): `doenet-e0073` in every variant.
fn avoid_fails(
    c: CompiledRef<'_>,
    node: Option<NodeId>,
    tag: &str,
    when: String,
    avoided: bool,
) -> Error {
    let written = |name: &str| node.is_some_and(|n| c.dast.attr_peek(n, name).is_some());
    let what = if written("excludeCombinations") {
        "its excludeCombinations"
    } else if written("coprime") {
        "its coprime"
    } else {
        "what it avoids"
    };
    Error::ChoiceDomain {
        tag: tag.into(),
        reason: match avoided {
            true => format!("{what} can leave nothing to draw (when {when})"),
            false => format!("it can have too few values to draw (when {when})"),
        },
        when,
        left: None,
    }
}

/// Whether `error`, of a selection's parameters, says the ranges taken
/// one by one may fail or can't be told: what every combination of their
/// values may still prove can always be made (CHOICES-2.5, #5395).
fn error_may_be_combined(error: &Error) -> bool {
    match error {
        Error::AtAttr { error, .. } => error_may_be_combined(error),
        Error::ChoiceDomain { .. }
        | Error::SelectTooFewValues { .. }
        | Error::ChoiceNotAnalysable { .. } => true,
        _ => false,
    }
}

/// Whether the selection at `node` can be compiled again to hold `n`
/// values: it wasn't for as many.
fn may_grow(c: CompiledRef<'_>, node: NodeId, n: f64) -> bool {
    let known = c.plans.live_needs.items.get(&node).copied().unwrap_or(0);
    !node.is_none() && f64::from(known) + 1e-6 < n
}

/// Whether `error` says the load can't tell what a parameter is.
fn not_told(error: &Error) -> bool {
    match error {
        Error::AtAttr { error, .. } => not_told(error),
        error => matches!(error, Error::ChoiceNotAnalysable { .. }),
    }
}

/// The sequence pick or draw of element `e` of template `t`: its operator
/// and the nodes it reads, the draw first.
fn drawn_from(
    g: &TemplateGraph,
    c: CompiledRef<'_>,
    t: TemplateId,
    e: ElemId,
) -> Option<(VecOp, Vec<GraphNode>)> {
    let props = &c.plans.templates[t.index()].plan(e).props;
    let (op, args) = props.iter().find_map(|s| match s {
        Source::Flow(Flow::Op(spec, args)) => match **spec {
            OpSpec::Vec(op @ (VecOp::SequencePick { .. } | VecOp::Draws { .. })) => {
                Some((op, args))
            }
            _ => None,
        },
        _ => None,
    })?;
    let ports = (args.iter())
        .map(|a| match a {
            Arg::Own(p) => Some(g.port(t, e, p.index())),
            _ => None,
        })
        .collect::<Option<_>>()?;
    Some((op, ports))
}

/// Whether the sequence that pick `(t, e)` draws from surely holds enough
/// values, by how its parameters differ
/// ([`Constants::surely_holds`]): for one whose values can't be enumerated.
/// One that avoids something, or draws from runs or primes, isn't told.
/// None where it may not; else how many it must be compiled to hold, where
/// that is more than it is: a count with no end, the most one draws.
fn sequence_surely_holds(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    t: TemplateId,
    e: ElemId,
) -> Option<Option<u32>> {
    use crate::components::structure::select_random_numbers::DRAWS_AT_ONCE;
    use crate::program::Avoid;
    let (op, ports) = drawn_from(g, c, t, e)?;
    let (replace, n, n_exclude, counted) = match op {
        VecOp::SequencePick { n_exclude } => (true, 1, n_exclude, false),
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
        } => (replace, n, n_exclude, counted),
        _ => return None,
    };
    let &[_, from, step, to, ..] = &ports[..] else {
        return None;
    };
    let count = counted.then(|| (ports[ports.len() - 1], f64::from(n)));
    let drawn = if replace { 1.0 } else { f64::from(n) };
    let endless = k.surely_holds([from, step, to], drawn, count, n_exclude.into())?;
    if !endless || usize::from(n) >= DRAWS_AT_ONCE {
        return Some(None);
    }
    let node = c.plans.templates[t.index()].row(e).node;
    may_grow(c, node, DRAWS_AT_ONCE as f64).then_some(Some(DRAWS_AT_ONCE as u32))
}

/// What every combination of the values a pick's parameters read comes
/// to (CHOICES-2.5, #5395, #5394).
#[derive(Debug, Clone, PartialEq)]
enum Combined {
    /// The pick can be made at every one.
    Always,
    /// It can't at one: the parameters' values there, named, and whether
    /// what it avoids (`coprime`, `excludeCombinations`) is what fails.
    Fails { when: String, avoided: bool },
}

/// Whether the values from a sequence, or the primes, that pick `(t, e)`
/// draws can be drawn at every combination of the values its parameters
/// read, what it avoids (`coprime`, `excludeCombinations`, ADR 0079)
/// avoided (CHOICES-2.5, #5395, #5394); None where the combinations can't
/// be enumerated, or it fails for a parameter and not for what is picked. With `avoiding`, only a pick that avoids something is
/// checked.
fn sequence_combinations(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    t: TemplateId,
    e: ElemId,
    avoiding: bool,
) -> Option<Combined> {
    use crate::program::Avoid;
    let (op, ports) = drawn_from(g, c, t, e)?;
    // Primes or not, how many excludes and values; whether the values are
    // drawn again, and counted by the last input; what they avoid.
    let (primes, n_exclude, replace, n, counted, avoid) = match op {
        VecOp::SequencePick { n_exclude } => {
            (false, n_exclude as usize, true, 1, false, Avoid::Nothing)
        }
        VecOp::Draws {
            dist: Dist::Sequence { replace, avoid, .. },
            n,
            n_exclude,
            counted,
        } => (
            false,
            n_exclude as usize,
            replace,
            n as usize,
            counted,
            avoid,
        ),
        VecOp::Draws {
            dist: Dist::Primes { replace, avoid, .. },
            n,
            n_exclude,
            counted,
        } => (
            true,
            n_exclude as usize,
            replace,
            n as usize,
            counted,
            avoid,
        ),
        _ => return None,
    };
    if avoiding && avoid == Avoid::Nothing {
        return None;
    }
    let n_combos = match avoid {
        Avoid::Combinations { m } => m as usize * n,
        _ => 0,
    };
    let runs = matches!(
        op,
        VecOp::Draws {
            dist: Dist::Sequence { runs: true, .. },
            ..
        }
    );
    let n_params = if primes { 2 } else { 3 };
    if ports.len() != 1 + n_params + n_exclude + n_combos + usize::from(counted)
        || (counted && n_combos > 0)
    {
        return None;
    }
    let roots = &ports[1..];
    let failing = std::cell::RefCell::new(None::<(Vec<f64>, bool)>);
    let held = k.every_combination(roots, |vals| {
        let fail = |avoided: bool| {
            *failing.borrow_mut() = Some((vals.to_vec(), avoided));
            false
        };
        let need = if counted {
            let count = vals[vals.len() - 1];
            if !(count.fract() == 0.0 && (0.0..=n as f64).contains(&count)) {
                return fail(false);
            }
            if replace { count.min(1.0) } else { count }
        } else if replace {
            1.0
        } else {
            n as f64
        };
        if need == 0.0 {
            return true;
        }
        let excludes = &vals[n_params..n_params + n_exclude];
        let of_runs: Vec<f64> = match runs {
            true => run_values(excludes).collect(),
            false => Vec::new(),
        };
        let excludes = if runs { &of_runs[..] } else { excludes };
        // An entry that isn't there leaves out nothing; what is no number
        // may leave out one.
        let unsure = (excludes.iter())
            .filter(|&&x| !x.is_finite() && !crate::program::is_missing(x))
            .count() as f64;
        let need = need + unsure;
        let excluded = |v: f64| {
            excludes
                .iter()
                .any(|x| (v - x).abs() <= 1e-10 * x.abs().max(1.0))
        };
        // The values left to draw from.
        let left: Vec<f64> = if primes {
            match primes_between(vals[0], vals[1]) {
                Some(ps) => (ps.into_iter().map(|p| p as f64))
                    .filter(|&v| !excluded(v))
                    .collect(),
                None => return fail(false),
            }
        } else {
            let (f, s, to) = (vals[0], vals[1], vals[2]);
            if !(f.is_finite() && s.is_finite() && to.is_finite()) || s == 0.0 {
                return fail(false);
            }
            let count = sequence_count(f, s, to);
            if count < need {
                return fail(false);
            }
            if avoid == Avoid::Nothing || count > MAX_AVOID_LISTED {
                // Counted, not listed: each exclude takes off at most one.
                // What it avoids, of too many to list, is the draw's.
                let mut hit: Vec<u64> = Vec::new();
                for &x in excludes {
                    if let Some(i) = sequence_index(f, s, count, x)
                        && !hit.contains(&i)
                    {
                        hit.push(i);
                    }
                }
                return count - hit.len() as f64 >= need || fail(false);
            }
            (0..count.max(0.0) as usize)
                .map(|i| f + i as f64 * s)
                .filter(|&v| !excluded(v))
                .collect()
        };
        if (left.len() as f64) < need {
            return fail(false);
        }
        let combos: Vec<&[f64]> = vals[n_params + n_exclude..n_params + n_exclude + n_combos]
            .chunks(n.max(1))
            .collect();
        // As many values as it draws, again or not.
        let draws = if counted {
            vals[vals.len() - 1] as usize
        } else {
            n
        };
        match some_draw(&left, draws, replace, avoid, &combos) {
            Some(false) => fail(true),
            // Found, or too many to search: the draw's.
            _ => true,
        }
    })?;
    if held {
        return Some(Combined::Always);
    }
    let (vals, avoided) = failing.into_inner()?;
    // Of parameters nothing random decides, or with one that is no number
    // whatever is picked, the error is that parameter's.
    if !avoiding && !avoided {
        if k.leaves_of(roots)?.is_empty() {
            return None;
        }
        for &param in &roots[..n_params] {
            if k.every_combination(&[param], |v| !v[0].is_finite()) == Some(true) {
                return None;
            }
        }
    }
    let names: &[&str] = if primes {
        &["from", "to"]
    } else {
        &["from", "step", "to"]
    };
    let when = (names.iter().zip(&vals))
        .map(|(name, v)| format!("`{name}` = {v}"))
        .collect::<Vec<_>>()
        .join(", ");
    Some(Combined::Fails { when, avoided })
}

/// The most values a sequence lists for what a pick avoids to be
/// searched; past it, the draw decides.
const MAX_AVOID_LISTED: f64 = 100_000.0;

/// Whether a draw of `need` values from `left` (again, with `replace`)
/// can avoid what `avoid` names: a common factor (every value a positive
/// whole number, and some draw's greatest common divisor 1), or the
/// combinations `combos` (an entry NaN matching any value). None where
/// the draws are too many to search.
fn some_draw(
    left: &[f64],
    need: usize,
    replace: bool,
    avoid: crate::program::Avoid,
    combos: &[&[f64]],
) -> Option<bool> {
    use crate::program::Avoid;
    const MAX_DRAWS: usize = 200_000;
    match avoid {
        Avoid::Nothing => Some(true),
        Avoid::Factor => {
            if need <= 1 {
                return Some(true);
            }
            if left.iter().any(|&v| v.fract() != 0.0 || v <= 0.0) {
                return Some(false);
            }
            // Sets in order of position, each value after the one before
            // (again with replacement): the order drawn has the same factor.
            fn walk(
                left: &[f64],
                need: usize,
                replace: bool,
                from: usize,
                g: f64,
                visits: &mut usize,
            ) -> Option<bool> {
                if need == 0 {
                    return Some(g == 1.0);
                }
                for i in from..left.len() {
                    *visits += 1;
                    if *visits > MAX_DRAWS {
                        return None;
                    }
                    let next = if g == 0.0 {
                        left[i]
                    } else {
                        crate::program::dists::gcd(&[g, left[i]])
                    };
                    let at = if replace { i } else { i + 1 };
                    if walk(left, need - 1, replace, at, next, visits)? {
                        return Some(true);
                    }
                }
                Some(false)
            }
            walk(left, need, replace, 0, 0.0, &mut 0)
        }
        Avoid::Combinations { .. } => {
            let matches = |draw: &[f64], combo: &[f64]| {
                draw.iter()
                    .zip(combo)
                    .all(|(v, x)| x.is_nan() || (v - x).abs() <= 1e-10 * x.abs().max(1.0))
            };
            // Draws in the order drawn, each value once without
            // replacement.
            fn walk(
                left: &[f64],
                need: usize,
                replace: bool,
                draw: &mut Vec<usize>,
                ok: &dyn Fn(&[usize]) -> bool,
                visits: &mut usize,
            ) -> Option<bool> {
                if draw.len() == need {
                    return Some(ok(draw));
                }
                for i in 0..left.len() {
                    if !replace && draw.contains(&i) {
                        continue;
                    }
                    *visits += 1;
                    if *visits > MAX_DRAWS {
                        return None;
                    }
                    draw.push(i);
                    let found = walk(left, need, replace, draw, ok, visits);
                    draw.pop();
                    if found? {
                        return Some(true);
                    }
                }
                Some(false)
            }
            let ok = |draw: &[usize]| {
                let values: Vec<f64> = draw.iter().map(|&i| left[i]).collect();
                !combos.iter().any(|combo| matches(&values, combo))
            };
            walk(left, need, replace, &mut Vec::new(), &ok, &mut 0)
        }
    }
}

/// Primes drawn from `from` to `to` less the excludes: the range within
/// what a draw sieves, and holding `need` primes for every value the
/// parameters can take.
fn check_primes(
    c: CompiledRef<'_>,
    node: NodeId,
    need: f64,
    from: Range,
    to: Range,
    excludes: &[Range],
    domain: impl Fn(String, String) -> Error,
) -> std::result::Result<(), Error> {
    let (Range::Span(f0, f1), Range::Span(t0, t1)) = (from, to) else {
        let name = if from == Range::Top { "from" } else { "to" };
        return Err(domain(
            format!(
                "its {name} (\"{}\") cannot be bounded, so it cannot be known to hold a prime",
                attr_text(c, node, name)
            ),
            format!("`{name}` = `{}`", attr_text(c, node, name)),
        ));
    };
    let where_ = || format!("from is {}, to is {}", show(from), show(to));
    let when = || format!("{}, {}", known("from", from), known("to", to));
    // The widest range any build draws from must be one a draw sieves.
    if primes_between(f0, t1).is_none() {
        return Err(domain(
            format!(
                "its range is wider than {MAX_PRIME_SPAN} or reaches past {MAX_PRIME} ({})",
                where_()
            ),
            when(),
        ));
    }
    // The fewest primes: those in the narrowest range, less each exclude
    // that may be one of them.
    let primes = primes_between(f1, t0).unwrap_or_default();
    let mut exact: Vec<u64> = Vec::new();
    let mut unsure = 0;
    for x in excludes {
        match *x {
            Range::Span(lo, hi) if lo == hi => {
                if lo.fract() == 0.0 && lo >= 0.0 && primes.binary_search(&(lo as u64)).is_ok() {
                    exact.push(lo as u64);
                }
            }
            Range::Span(lo, hi) if hi < f0 || lo > t1 => {}
            _ => unsure += 1,
        }
    }
    exact.order();
    exact.dedup();
    let left = primes.len() as f64 - (exact.len() + unsure) as f64;
    if left < need {
        let what = if need > 1.0 {
            format!("fewer than {need} primes")
        } else {
            "no prime".to_string()
        };
        let exact = f0 == f1 && t0 == t1 && unsure == 0;
        return Err(Error::ChoiceDomain {
            tag: "selectPrimeNumbers".into(),
            reason: format!("its range can hold {what} to pick ({})", where_()),
            when: if excludes.is_empty() {
                when()
            } else {
                format!("{}, {}", when(), excluding(excludes))
            },
            left: exact.then_some((left, need)),
        });
    }
    Ok(())
}

/// An option's weight written with a reference, attribute `a` of `option`,
/// planned at port `n`: one number wherever the select is drawn, and in
/// every variant, or NaN where it may differ. An error is marked at the attribute.
fn option_weight(
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    n: GraphNode,
    (option, a): (NodeId, AttrId),
) -> std::result::Result<f64, Error> {
    let attr = "selectWeight";
    let written = || c.dast.content_written(c.dast.attr_children(a));
    let error = if !k.is_constant(n) {
        not_constant(k, c, "option", option, attr, n)
    } else {
        match k.range(n).as_point() {
            Some(w) if w.is_finite() => return Ok(w),
            // One that differs by the iteration or the variant: read where
            // it is drawn.
            None => return Ok(f64::NAN),
            Some(_) => Error::BadValue {
                attr: attr.into(),
                text: written(),
            }
            .at_attr(attr),
        }
    };
    Err(Error::AtNode {
        mark: option,
        error: Box::new(error),
    })
}

/// A `<select>`, element `e` of template `t`, choice `cid`: its
/// `numToSelect` a constant, and whatever it can be drawable from its
/// options (ADR 0014). Returns the most it can be, and whether it varies
/// by the scope or the variant.
fn check_select(
    g: &TemplateGraph,
    k: &mut Constants<'_, '_>,
    c: CompiledRef<'_>,
    t: TemplateId,
    e: ElemId,
    cid: ChoiceId,
) -> std::result::Result<PickCount, Error> {
    let node = c.plans.templates[t.index()].row(e).node;
    let pi = num_to_select_port(c.plans.templates[t.index()].row(e).component_type);
    if (g.n_ports[t.index()][e.index()] as usize) <= pi {
        return Ok(PickCount::default());
    }
    let port = g.port(t, e, pi);
    constant_param(k, c, "select", node, "numToSelect", port)?;
    // One the ranges taken one by one can't tell, the values it takes over
    // every combination of what it reads (CHOICES-2.5, #5395).
    let r = match k.range(port) {
        Range::Top => k.range_over_combinations(port).unwrap_or(Range::Top),
        r => r,
    };
    let domain = |reason: String, left| Error::ChoiceDomain {
        tag: "select".into(),
        reason,
        when: known("numToSelect", r),
        left,
    };
    let varies = r.as_point().is_none();
    let v = match r {
        // One that is not whole at some draw picks as many as the next
        // whole number, as the current core's does.
        // One with no bound (an iteration of a repeat an input lengthens)
        // draws with replacement whatever it is.
        Range::Span(lo, hi) if lo >= 0.0 && varies => hi.ceil().min(f64::from(u32::MAX)),
        Range::Span(lo, _) if !varies => lo,
        // A reference there that names nothing is the mistake: its error,
        // at it, says so (DIAGNOSTICS-2.7, #5398).
        _ if let Some(error) = names_nothing_in(c, node, "numToSelect") => return Err(error),
        Range::Top if unanalysable_at(c, node, "numToSelect") => {
            return Err(not_analysable(c, node, "select", "numToSelect"));
        }
        _ => {
            return Err(domain(
                format!(
                    "its numToSelect (\"{}\") must be a number of options, and is {}",
                    attr_text(c, node, "numToSelect"),
                    show(r)
                ),
                None,
            ));
        }
    };
    // One that varies is checked where it is drawn.
    if !varies && v > crate::limits::MAX_PICKS as f64 {
        return Err(crate::limits::too_many_picks(v));
    }
    if v < 0.0 || v.fract() != 0.0 || v > u32::MAX as f64 {
        return Err(Error::BadValue {
            attr: "numToSelect".into(),
            text: v.to_string(),
        });
    }
    let num = v as u32;
    let def = &c.plans.choices[cid.index()];
    let mut weights = def.weights.clone();
    for (i, &(option, by, a)) in def.weights_at.iter().enumerate() {
        weights[option] = option_weight(k, c, g.port(t, e, pi + 1 + i), (by, a))?;
    }
    if !def.weights_at.is_empty() {
        k.weights.push((cid, weights.clone()));
    }
    // Options that name variants are all picked in the variants they name,
    // so the count has to be how many name each, whatever it is drawn as
    // (CHOICES-2.5, #5394). A literal one is checked with the variants.
    for variant in def.for_variants.iter().flatten() {
        // One that names it twice is picked twice in it.
        let options = (def.for_variants.iter().flatten()).filter(|&name| name == variant);
        let options = options.count();
        let exact = match r.as_point() {
            Some(_) => r,
            None => k.range_over_combinations(port).unwrap_or(r),
        };
        match exact.as_point() {
            Some(v) if v == options as f64 => {}
            Some(_) => {
                return Err(Error::SelectVariantOptionCount {
                    variant: variant.clone(),
                    options,
                    num_to_select: num,
                });
            }
            None => {
                return Err(domain(
                    format!(
                        "it has {options} options for the variant `{variant}`, and its numToSelect (\"{}\") is {}",
                        attr_text(c, node, "numToSelect"),
                        show(exact)
                    ),
                    None,
                ));
            }
        }
    }
    // Whether the select can draw its picks is a fact about the source,
    // checked here and not when drawing, which a select in a repeat does
    // for every iteration a student adds (ADR 0014).
    let n = def.branches.len();
    if n > 0 && num > 0 {
        if varies && !def.with_replacement && num as usize > n {
            return Err(domain(
                format!(
                    "it has {n} options, and its numToSelect (\"{}\") is {}",
                    attr_text(c, node, "numToSelect"),
                    show(r)
                ),
                Some((n as f64, v)),
            ));
        }
        if !def.with_replacement && num as usize > n {
            return Err(Error::TooFewOptions {
                wanted: num as usize,
                options: n,
            });
        }
        // One not known here may be drawn.
        let drawable = (weights.iter()).filter(|&&w| w > 0.0 || w.is_nan()).count();
        if drawable == 0 || !def.with_replacement && num as usize > drawable {
            return Err(Error::Unsupported(
                "a <select> whose remaining options all have weight 0".into(),
            ));
        }
    }
    let least = match r {
        Range::Span(lo, _) if varies => lo.max(0.0).ceil().min(f64::from(num)) as u32,
        _ => num,
    };
    // A variant that more options name than it may pick: one written as a
    // number is checked with the variants' names (#5394).
    if let Some((variant, options)) = def.most_named_variant()
        && options > least as usize
    {
        return Err(Error::SelectVariantOptionCount {
            variant: variant.to_string(),
            options,
            num_to_select: least,
        });
    }
    Ok(PickCount {
        most: num,
        least,
        varies,
    })
}
