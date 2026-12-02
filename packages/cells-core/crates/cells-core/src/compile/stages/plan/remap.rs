//! A clone of a copy, planned (ADR 0056, decision 2): the plan its original
//! is given, where the original sits, with every reference whose referent
//! is in the copied part naming that referent's clone. A reference whose
//! referent is outside keeps it.

use super::Planning;
use crate::compile::read::enters_template;
use crate::compile::*;

/// The rewrite of what an original's planning made into its clone's:
/// each element through the copies' maps, nearest the original first; a
/// reference or expression that changes is a new one, made once.
pub(super) struct Remap {
    maps: Vec<HashMap<ElemId, ElemId>>,
    /// The graph the original sits in, when it is outside the copied part,
    /// and the one the clone sits in: what a structural read
    /// (`Arg::Elem`) of the original's graph reads in the clone.
    graph: Option<(ElemId, ElemId)>,
    refs: HashMap<RefId, RefId>,
    exprs: HashMap<ExprId, ExprId>,
}

impl Remap {
    pub(super) fn new(maps: Vec<HashMap<ElemId, ElemId>>) -> Self {
        Remap {
            maps,
            graph: None,
            refs: HashMap::new(),
            exprs: HashMap::new(),
        }
    }

    /// Element `x`, through the copies' maps.
    pub(super) fn elem(&self, x: ElemId) -> ElemId {
        self.maps
            .iter()
            .fold(x, |x, m| m.get(&x).copied().unwrap_or(x))
    }

    /// Element `x` as a structural read names it: through the maps, and
    /// the original's graph as the clone's.
    fn structural(&self, x: ElemId) -> ElemId {
        let y = self.elem(x);
        match self.graph {
            Some((from, to)) if y == from => to,
            _ => y,
        }
    }

    /// Reference `p`, its referent the clone where it names one in the
    /// copied part.
    pub(super) fn reference(&mut self, ar: &mut Arenas, p: RefId) -> RefId {
        if let Some(&q) = self.refs.get(&p) {
            return q;
        }
        let mut plan = ar.refs[p.index()].clone();
        let mut changed = false;
        let mut here = plan.hops == 0;
        for step in &mut plan.steps {
            match step {
                Step::Elem(x) if here => {
                    let y = self.elem(*x);
                    changed |= y != *x;
                    *x = y;
                }
                Step::Iter(ip) | Step::Item(_, ip) => {
                    changed |= self.index(ar, ip);
                }
                _ => {}
            }
            if enters_template(step) {
                here = false;
            }
        }
        for entry in &mut plan.entries {
            changed |= self.index(ar, &mut entry.index);
        }
        let q = if changed { ar.push_ref(plan) } else { p };
        self.refs.insert(p, q);
        q
    }

    /// An index's cells rewritten; whether one changed.
    fn index(&mut self, ar: &mut Arenas, ip: &mut IndexPlan) -> bool {
        let mut changed = false;
        for term in &mut ip.terms {
            if let IndexTerm::Cell(q) = term {
                let r = self.reference(ar, *q);
                changed |= r != *q;
                *q = r;
            }
        }
        changed
    }

    /// Expression `id`, its cell leaves rewritten, with its symbolic text.
    pub(super) fn expr(&mut self, ar: &mut Arenas, id: ExprId) -> ExprId {
        if let Some(&q) = self.exprs.get(&id) {
            return q;
        }
        let e = ar.arena.get(id).clone();
        let out = match e.clone() {
            Expr::Num(_) | Expr::Sym(_) => None,
            Expr::Cell(p) => {
                let q = self.reference(ar, p);
                (q != p).then_some(Expr::Cell(q))
            }
            Expr::Neg(a) => {
                let b = self.expr(ar, a);
                (a != b).then_some(Expr::Neg(b))
            }
            Expr::Call(f, args) => self.exprs_of(ar, &args).map(|xs| Expr::Call(f, xs)),
            Expr::Shape(args) => self.exprs_of(ar, &args).map(Expr::Shape),
            Expr::Operator(args) => self.exprs_of(ar, &args).map(Expr::Operator),
            Expr::Written(args) => self.exprs_of(ar, &args).map(Expr::Written),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => {
                let (na, nb) = (self.expr(ar, a), self.expr(ar, b));
                (na != a || nb != b).then(|| e.with_operands(na, nb))
            }
        };
        let text = ar.sym_text.get(&id).cloned();
        let text = text.and_then(|text| match text {
            SymText::Nodes { nodes, plans, opts } => {
                let new: Box<[RefId]> = plans.iter().map(|&p| self.reference(ar, p)).collect();
                (new != plans).then_some(SymText::Nodes {
                    nodes,
                    opts,
                    plans: new,
                })
            }
            SymText::Leaf(p) => {
                let q = self.reference(ar, p);
                (q != p).then_some(SymText::Leaf(q))
            }
            SymText::Spelled(_) => None,
        });
        let q = match (out, text) {
            (None, None) => id,
            (out, text) => {
                let new = ar.arena.push(out.unwrap_or(e));
                if let Some(text) = text.or_else(|| ar.sym_text.get(&id).cloned()) {
                    ar.sym_text.insert(new, text);
                }
                new
            }
        };
        self.exprs.insert(id, q);
        q
    }

    /// Expressions `args` rewritten, when one changes.
    fn exprs_of(&mut self, ar: &mut Arenas, args: &[ExprId]) -> Option<Vec<ExprId>> {
        let new: Vec<ExprId> = args.iter().map(|&a| self.expr(ar, a)).collect();
        (new != args).then_some(new)
    }

    fn arg(&mut self, ar: &mut Arenas, a: &mut Arg) {
        match a {
            Arg::Ref(p, _) => *p = self.reference(ar, *p),
            Arg::Elem(x, _) => *x = self.structural(*x),
            Arg::Own(_) | Arg::Const(_) => {}
        }
    }

    pub(super) fn source(&mut self, ar: &mut Arenas, s: &mut Source) {
        match s {
            Source::Leaf(leaf) => match leaf {
                Leaf::GivenMath(Some(tree)) => {
                    *tree = tree.map_leaves(|p| self.reference(ar, p));
                }
                Leaf::Scope(ScopeConst::Seed(p)) => *p = self.reference(ar, *p),
                Leaf::Scope(ScopeConst::SeedEntry(p, q)) => {
                    *p = self.reference(ar, *p);
                    *q = self.reference(ar, *q);
                }
                Leaf::Scope(ScopeConst::SeedOf(a)) => self.arg(ar, a),
                _ => {}
            },
            Source::Flow(flow) => match flow {
                Flow::Alias(a) => self.arg(ar, a),
                Flow::Op(_, args) => {
                    for a in args {
                        self.arg(ar, a);
                    }
                }
                Flow::Math(id)
                | Flow::MathHandle(id, _)
                | Flow::MathEntry(id)
                | Flow::MathValue(id)
                | Flow::SymExpr(id, _) => *id = self.expr(ar, *id),
                Flow::VecOut(..)
                | Flow::ValueOf(..)
                | Flow::HeldOf(..)
                | Flow::HeldBy(..)
                | Flow::Aggregate(_) => {}
            },
            Source::Specialize(_, a, b) => {
                self.source(ar, a);
                self.source(ar, b);
            }
        }
    }

    /// An element's plan, rewritten.
    pub(super) fn plan(&mut self, ar: &mut Arenas, plan: &mut ElemPlan) {
        for s in &mut plan.props {
            self.source(ar, s);
        }
        for p in [&mut plan.from, &mut plan.extend].into_iter().flatten() {
            *p = self.reference(ar, *p);
        }
        for (_, p) in &mut plan.links {
            *p = self.reference(ar, *p);
        }
        for (_, x) in &mut plan.entry_elems {
            *x = self.elem(*x);
        }
        for by in &mut plan.hold.0 {
            if let HoldFlag::Ref(p) = &mut by.flag {
                *p = self.reference(ar, *p);
            }
        }
    }
}

/// Planning, a clone of a copy (ADR 0056, decision 2).
impl Planning<'_> {
    /// Clone `to` of a copy with state, its plan `plan`: each given value
    /// takes the value of its source's port when built, and each draw is
    /// its source's (ADR 0056, decision 3). Its source is what it was
    /// cloned from, through the clones of extends, which are planned as
    /// their originals are not: its ports are the clone's, one for one.
    fn seed_from_source(&self, t: TemplateId, to: ElemId, plan: &mut ElemPlan) {
        let Some(&(mut from, _)) = self.clones.of.get(&(t, to)) else {
            return;
        };
        loop {
            let row = self.rd.own_row(t, from);
            match self.clones.of.get(&(t, from)) {
                Some(&(next, _)) if row.cloned && !row.copy.unlinked() => from = next,
                _ => break,
            }
        }
        for (k, source) in plan.props.iter_mut().enumerate() {
            let arg = Arg::Elem(from, Port::table(k));
            if super::attrs::is_seeded_leaf(source) {
                *source = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg)));
            } else if matches!(source, Source::Leaf(Leaf::Scope(ScopeConst::Draw))) {
                *source = Source::alias(arg);
            }
        }
    }

    /// Plan clone `ne` of a copy, whose original, followed to the element
    /// written in the source, is `w`: plan `w` as it is planned where it
    /// sits, and give the clone that plan, rewritten through the copies'
    /// maps ([`Remap`]). What `w`'s planning gives the elements it owns
    /// (an answer's) goes to their clones. Nothing of `w`'s own plan
    /// changes: it is planned again, or was, on its own.
    pub(super) fn plan_unlinked_clone(
        &mut self,
        t: TemplateId,
        ne: ElemId,
        w: ElemId,
        maps: Vec<HashMap<ElemId, ElemId>>,
    ) {
        // What an owner plans, its clone's planning gives; a box is read
        // as one by the clone, which linking boxes.
        if self.rd.own_row(t, ne).planned_as.def().flags.owned || self.tables[t.index()].is_box(w) {
            return;
        }
        let mut remap = Remap::new(maps);
        if let (Some(from), Some(to)) = (self.rd.in_graph(t, w), self.rd.in_graph(t, ne))
            && remap.elem(from) == from
        {
            remap.graph = Some((from, to));
        }
        // `w` and what is under it: the rows `w`'s planning may write.
        let mut under = vec![w];
        let mut i = 0;
        while i < under.len() {
            for ch in &self.rd.own_row(t, under[i]).children {
                if let Child::Elem(k) = ch {
                    under.push(*k);
                }
            }
            i += 1;
        }
        let saved: Vec<ElemPlan> = under
            .iter()
            .map(|&x| std::mem::take(&mut self.tables[t.index()].plans[x.index()]))
            .collect();
        let saved_given: Vec<Option<HashMap<GivenId, Port>>> = under
            .iter()
            .map(|&x| self.planned.given.remove(&(t, x)))
            .collect();
        let (n_shares, n_reads, n_paths, n_warnings) = (
            self.planned.shares.len(),
            self.planned.reads.len(),
            self.planned.paths.len(),
            self.ar.warnings.len(),
        );
        let r = self.plan_elem_body(t, w);
        let produced: Vec<ElemPlan> = under
            .iter()
            .zip(saved)
            .map(|(&x, s)| std::mem::replace(&mut self.tables[t.index()].plans[x.index()], s))
            .collect();
        let given: Vec<Option<HashMap<GivenId, Port>>> = under
            .iter()
            .zip(saved_given)
            .map(|(&x, s)| match s {
                Some(s) => self.planned.given.insert((t, x), s),
                None => self.planned.given.remove(&(t, x)),
            })
            .collect();
        let shares = self.planned.shares.split_off(n_shares);
        let reads = self.planned.reads.split_off(n_reads);
        let paths = self.planned.paths.split_off(n_paths);
        // The original warns where it is written, once.
        self.ar.warnings.truncate(n_warnings);
        if let Err(error) = r {
            self.box_in_place(t, ne, error);
            return;
        }
        for ((&x, mut plan), given) in under.iter().zip(produced).zip(given) {
            let to = if x == w { ne } else { remap.elem(x) };
            if (x != w && plan.props.is_empty()) || (x != w && to == x) {
                continue;
            }
            remap.plan(&mut self.ar, &mut plan);
            // What a renderer reads presentation through (a label, a
            // style), as for any copy: what it was cloned from, where its
            // original extends nothing.
            if plan.extend.is_none() {
                plan.extend = self.rd.own_row(t, to).extend;
            }
            if self.rd.own_row(t, to).copy == CopyKind::CopyWithState {
                self.seed_from_source(t, to, &mut plan);
            }
            self.tables[t.index()].plans[to.index()] = plan;
            if let Some(given) = given {
                self.planned.given.insert((t, to), given);
            }
        }
        for mut share in shares {
            share.e = if share.e == w {
                ne
            } else {
                remap.elem(share.e)
            };
            share.referent = match share.referent {
                Referent::Here(x) => Referent::Here(remap.elem(x)),
                Referent::Path(p, rt, re) => {
                    Referent::Path(remap.reference(&mut self.ar, p), rt, re)
                }
            };
            self.planned.shares.push(share);
        }
        for (rt, e, p) in reads {
            let e = if rt == t && e == w {
                ne
            } else if rt == t {
                remap.elem(e)
            } else {
                e
            };
            let p = remap.reference(&mut self.ar, p);
            self.planned.reads.push((rt, e, p));
        }
        for mut path in paths {
            path.path = remap.reference(&mut self.ar, path.path);
            self.planned.paths.push(path);
        }
    }
}
