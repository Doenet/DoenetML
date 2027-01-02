//! A clone of a copy, planned (ADR 0056, decision 2): the plan its original
//! is given, where the original sits, with every reference whose referent
//! is in the copied part naming that referent's clone. A reference whose
//! referent is outside keeps it.

use super::{Placing, Planning};
use crate::compile::read::{Rewriter, enters_template, respelled};
use crate::compile::*;

/// The rewrite of what an original's planning made into its clone's: each
/// reference through the copies on the way, nearest the original first. A
/// copy whose referent sits in another template reads it through a path:
/// a reference into the copied part names the clone, and any other is
/// read through the path. A reference or expression that changes is a new
/// one, made once.
pub(super) struct Remap<'a> {
    rd: SourceReader<'a>,
    steps: Vec<CopyMap>,
    /// The graph the original sits in, when it is outside the copied part,
    /// and the one the clone sits in: what a structural read
    /// (`Arg::Elem`) of the original's graph reads in the clone.
    graph: Option<(ElemId, ElemId)>,
    /// The nodes the copy writes itself: a reference planned from one names
    /// what it says.
    own: HashSet<NodeId>,
    refs: HashMap<RefId, RefId>,
    exprs: HashMap<ExprId, ExprId>,
}

impl<'a> Remap<'a> {
    /// Through `steps`, the nearest the original first; a step's map is
    /// applied unless `use_map` is false and the copy is linked (a linked
    /// copy's `$ref` child names what its original names) with no unlinked
    /// one after it, whose map is of the linked one's clones.
    pub(super) fn new(rd: SourceReader<'a>, mut steps: Vec<CopyMap>, use_map: bool) -> Self {
        if !use_map {
            for m in steps.iter_mut().rev().take_while(|m| !m.unlinked) {
                m.elems.clear();
            }
        }
        Remap {
            rd,
            steps,
            graph: None,
            own: HashSet::default(),
            refs: HashMap::default(),
            exprs: HashMap::default(),
        }
    }

    /// Element `x` of the original's template, in the clone's: `None` for
    /// one only a reference reaches from there.
    pub(super) fn elem(&mut self, ar: &mut Arenas, x: ElemId) -> Option<ElemId> {
        let p = self.elem_ref(ar, x);
        let plan = &ar.refs[p.index()];
        match plan.steps[..] {
            [Step::Elem(y)] if plan.hops == 0 && plan.prop.is_none() && plan.entries.is_empty() => {
                Some(y)
            }
            _ => None,
        }
    }

    /// A reference, from the clone's template, to element `x` of the
    /// original's.
    pub(super) fn elem_ref_pub(&mut self, ar: &mut Arenas, x: ElemId) -> RefId {
        self.elem_ref(ar, x)
    }

    /// [`Self::elem_ref_pub`].
    fn elem_ref(&mut self, ar: &mut Arenas, x: ElemId) -> RefId {
        let p = ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(x)],
            None,
            RefDisplay::Spelled("(an element of the original)".into()),
        ));
        self.reference(ar, p)
    }

    /// Whether `x`, an element of the original's template, is in the part
    /// the nearest copy copied.
    pub(super) fn copied(&self, x: ElemId) -> bool {
        self.steps.first().is_some_and(|m| m.elems.contains_key(&x))
    }

    /// Reference `p`, from the original's template, as read from the
    /// clone's.
    pub(super) fn reference(&mut self, ar: &mut Arenas, p: RefId) -> RefId {
        if let Some(&q) = self.refs.get(&p) {
            return q;
        }
        if self.own.contains(&ar.refs[p.index()].node) {
            return p;
        }
        let mut q = p;
        for k in 0..self.steps.len() {
            q = self.step(ar, k, q);
        }
        if q != p {
            ar.read_as(q, p);
        }
        self.refs.insert(p, q);
        q
    }

    /// `refs` name what they name in the clone's template already.
    fn keep(&mut self, refs: &[RefId]) {
        self.refs.extend(refs.iter().map(|&p| (p, p)));
    }

    /// Reference `p` through copy `k` of the steps.
    fn step(&mut self, ar: &mut Arenas, k: usize, p: RefId) -> RefId {
        let mut plan = ar.refs[p.index()].clone();
        if let Some(q) = self.around_step(ar, k, &plan) {
            return q;
        }
        if let Some(path) = self.steps[k].path {
            // Into the copied part: the clone, here; else through the path.
            let mut last = None;
            if plan.hops == 0 {
                for (i, s) in plan.steps.iter().enumerate() {
                    if let Step::Elem(x) = s
                        && self.steps[k].elems.contains_key(x)
                    {
                        last = Some(i);
                    }
                    if enters_template(s) {
                        break;
                    }
                }
            }
            let Some(i) = last else {
                return self.rd.rebase_ref_through(ar, path, p);
            };
            let Step::Elem(x) = plan.steps[i] else {
                unreachable!("an element step")
            };
            let y = self.steps[k].elems[&x];
            let mut steps = vec![Step::Elem(y)];
            steps.extend(plan.steps.drain(i + 1..));
            self.choice_names(k, x, y, &mut steps);
            plan.steps = steps;
            for st in &mut plan.steps {
                if let Step::Iter(ip) | Step::Item(_, ip) = st {
                    self.index(ar, k, ip);
                }
            }
            for entry in &mut plan.entries {
                self.index(ar, k, &mut entry.index);
            }
            return ar.push_ref(plan);
        }
        let mut changed = false;
        let mut here = plan.hops == 0;
        let mut choices = Vec::new();
        for st in &mut plan.steps {
            match st {
                Step::Elem(x) if here => {
                    if let Some(&y) = self.steps[k].elems.get(x) {
                        changed = true;
                        choices.push((*x, y));
                        *x = y;
                    }
                }
                Step::Iter(ip) | Step::Item(_, ip) => {
                    changed |= self.index(ar, k, ip);
                }
                _ => {}
            }
            if enters_template(st) {
                here = false;
            }
        }
        for (x, y) in choices {
            self.choice_names(k, x, y, &mut plan.steps);
        }
        for entry in &mut plan.entries {
            changed |= self.index(ar, k, &mut entry.index);
        }
        if changed { ar.push_ref(plan) } else { p }
    }

    /// Reference `plan` of an original in a case, which names a component
    /// outside it that the container around it copied: the clone there
    /// ([`CopyMap::around`]). None for any other.
    fn around_step(&mut self, ar: &mut Arenas, k: usize, plan: &RefPlan) -> Option<RefId> {
        let step = &self.steps[k];
        let around = step.around.as_deref()?;
        let Some(&Step::Elem(x)) = plan.steps.first() else {
            return None;
        };
        let y = *around.elems.get(&x)?;
        if plan.hops == 0 || self.rd.template_up(step.from, plan.hops) != around.from {
            return None;
        }
        let (mut hops, mut t) = (0, step.to);
        while t != around.to {
            t = self.rd.template_up(t, 1);
            hops += 1;
        }
        let (from, to) = (around.from, around.to);
        let mut plan = plan.clone();
        plan.hops = hops;
        plan.steps[0] = Step::Elem(y);
        self.names_of_clone((from, x), (to, y), &mut plan.steps);
        for st in &mut plan.steps {
            if let Step::Iter(ip) | Step::Item(_, ip) = st {
                self.index(ar, k, ip);
            }
        }
        for entry in &mut plan.entries {
            self.index(ar, k, &mut entry.index);
        }
        Some(ar.push_ref(plan))
    }

    /// A name read of choice `x` in `steps` (`$W`, one a
    /// `<conditionalContent>`'s case holds) is read of its clone `y`,
    /// through copy `k`.
    fn choice_names(&self, k: usize, x: ElemId, y: ElemId, steps: &mut [Step]) {
        let CopyMap { from, to, .. } = self.steps[k];
        self.names_of_clone((from, x), (to, y), steps);
    }

    /// [`Self::choice_names`] of the choice at `x`, whose clone is at `y`.
    fn names_of_clone(
        &self,
        (from, x): (TemplateId, ElemId),
        (to, y): (TemplateId, ElemId),
        steps: &mut [Step],
    ) {
        self.names_in_rows((from, x), (to, y), steps);
        let (Some(original), Some(clone)) = (self.rd.choice_at(from, x), self.rd.choice_at(to, y))
        else {
            return;
        };
        for i in 0..steps.len() {
            match steps[i] {
                Step::Iface(ref mut cid, _) if *cid == original => *cid = clone,
                // The one component of a case or option of an extend made
                // case by case: the same case's of its clone.
                Step::InOption(b) if self.rd.case_extend((from, x)) => {
                    let (of, by) = (self.rd.choice(original), self.rd.choice(clone));
                    let Some(b2) = (of.branches.iter().position(|&o| o == b))
                        .and_then(|n| by.branches.get(n).copied())
                    else {
                        continue;
                    };
                    let (one, one2) = (self.rd.one_elem(b), self.rd.one_elem(b2));
                    steps[i] = Step::InOption(b2);
                    if let (Some(Step::Elem(y)), Some(one), Some(one2)) =
                        (steps.get_mut(i + 1), one, one2)
                        && *y == one
                    {
                        *y = one2;
                    }
                }
                _ => {}
            }
        }
    }

    /// A name read of a choice in an iteration (`$r[1].P`, where a case
    /// holds `P`) of the repeat at `x` is read of the one in its clone's at
    /// `y`, whose body was outlined apart, from the same DoenetML.
    fn names_in_rows(
        &self,
        (from, x): (TemplateId, ElemId),
        (to, y): (TemplateId, ElemId),
        steps: &mut [Step],
    ) {
        let Some(i) = (steps.iter()).position(|s| matches!(s, Step::Elem(z) if *z == y)) else {
            return;
        };
        let body = |t: TemplateId, e: ElemId| match self.rd.outlined_elem(t, e).ok()?.body {
            Body::Repeat { template } => Some(template),
            _ => None,
        };
        // The templates the steps so far enter, each with its clone.
        let mut pairs: Vec<(TemplateId, TemplateId)> = Vec::new();
        let mut at = Some((from, x, to, y));
        for step in &mut steps[i + 1..] {
            match step {
                Step::Iter(_) => {
                    let Some((a, b)) =
                        (at.take()).and_then(|(f, x, t, y)| Some((body(f, x)?, body(t, y)?)))
                    else {
                        return;
                    };
                    if a == b {
                        return;
                    }
                    pairs.push((a, b));
                }
                Step::Elem(e) => {
                    let Some(&(a, b)) = pairs.last() else { return };
                    // An iteration in error holds nothing in the copy.
                    if e.index() >= self.rd.n_elems(b) {
                        steps.fill(Step::Nothing);
                        return;
                    }
                    at = Some((a, *e, b, *e));
                }
                Step::Iface(cid, _) => {
                    let original = self.rd.choice(*cid);
                    let (t, e) = original.at;
                    let Some(clone) = (pairs.iter().find(|p| p.0 == t))
                        .and_then(|&(_, b)| self.rd.choice_at(b, e))
                    else {
                        return;
                    };
                    *cid = clone;
                    let theirs = self.rd.choice(clone).branches.iter().copied();
                    pairs.extend(original.branches.iter().copied().zip(theirs));
                }
                _ => return,
            }
        }
    }

    /// An index's cells rewritten through copy `k`; whether one changed.
    fn index(&mut self, ar: &mut Arenas, k: usize, ip: &mut IndexPlan) -> bool {
        let mut changed = false;
        for term in &mut ip.terms {
            if let IndexTerm::Cell(q, _) = term {
                let r = self.step(ar, k, *q);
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
            // An operand the engine parses from its spelling, each reference
            // in it a `cellN<plan>` leaf (a condition's, a when's).
            Expr::Sym(text) => self.spelled(ar, &text).map(Expr::Sym),
            Expr::Num(_) => None,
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
            SymText::Piece(p) => {
                let q = self.reference(ar, p);
                (q != p).then_some(SymText::Piece(q))
            }
            SymText::Exact(_) => None,
            SymText::Spelled(text) => self.spelled(ar, &text).map(SymText::Spelled),
            SymText::SpelledAs(text, opts) => self
                .spelled(ar, &text)
                .map(|text| SymText::SpelledAs(text, opts)),
        });
        let q = match (out, text) {
            (None, None) => id,
            (out, text) => {
                let new = ar.arena.push(out.unwrap_or(e));
                if let Some(text) = text.or_else(|| ar.sym_text.get(&id).cloned()) {
                    ar.sym_text.insert(new, text);
                }
                if ar.coord_maths.contains(&id) {
                    ar.coord_maths.insert(new);
                }
                new
            }
        };
        self.exprs.insert(id, q);
        q
    }

    /// Math text, rewritten.
    pub(super) fn math(&mut self, ar: &mut Arenas, math: &mut ParsedMath) {
        if let ParsedMath::Expr(id) | ParsedMath::Held(id, _) = math {
            *id = self.expr(ar, *id);
        }
        match math {
            ParsedMath::Expr(_) => {}
            ParsedMath::Entries(ids) | ParsedMath::Held(_, ids) => {
                for id in ids {
                    *id = self.expr(ar, *id);
                }
            }
            ParsedMath::Bracketed(_, parts) => {
                for part in parts {
                    match part {
                        BracketPart::Value(id) => *id = self.expr(ar, *id),
                        BracketPart::List(p, id) => {
                            *p = self.reference(ar, *p);
                            *id = self.expr(ar, *id);
                        }
                    }
                }
            }
        }
    }

    /// Text `text` spelled for the engine, each `cellN<plan>` leaf naming
    /// the plan rewritten; None when none changes.
    fn spelled(&mut self, ar: &mut Arenas, text: &str) -> Option<String> {
        let out = respelled(ar, text, &mut |ar, p| self.reference(ar, p));
        (out != text).then_some(out)
    }

    /// Expressions `args` rewritten, when one changes.
    fn exprs_of(&mut self, ar: &mut Arenas, args: &[ExprId]) -> Option<Vec<ExprId>> {
        let new: Vec<ExprId> = args.iter().map(|&a| self.expr(ar, a)).collect();
        (new != args).then_some(new)
    }

    /// An argument: a port of an element of the original's template is
    /// one of the clone's where it is copied (or is the original's graph),
    /// else read through a reference.
    fn arg(&mut self, ar: &mut Arenas, a: &mut Arg) {
        match *a {
            Arg::Ref(p, sel) => *a = Arg::Ref(self.reference(ar, p), sel),
            Arg::Elem(x, port) => {
                if let Some((from, to)) = self.graph
                    && x == from
                {
                    *a = Arg::Elem(to, port);
                    return;
                }
                let p = self.elem_ref(ar, x);
                let plan = &ar.refs[p.index()];
                *a = match plan.steps[..] {
                    [Step::Elem(y)] if plan.hops == 0 => Arg::Elem(y, port),
                    _ => Arg::Ref(p, Sel::Port(port.index() as u16)),
                };
            }
            Arg::Own(_) | Arg::Const(_) => {}
        }
    }

    pub(super) fn source(&mut self, ar: &mut Arenas, s: &mut Source) {
        match s {
            Source::Leaf(leaf) => match leaf {
                Leaf::GivenMath(Some(tree)) => {
                    **tree = tree.map_leaves(|p| self.reference(ar, p));
                }
                Leaf::Scope(ScopeConst::SeedEntry(p, q)) => {
                    *p = self.reference(ar, *p);
                    *q = self.reference(ar, *q);
                }
                Leaf::Scope(ScopeConst::SeedOf(a) | ScopeConst::SeedOr(a, _)) => {
                    self.arg(ar, a);
                }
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
                | Flow::Symbol(id)
                | Flow::MathHandle(id, _)
                | Flow::MathEntry(id)
                | Flow::WrittenEntry(id)
                | Flow::MathValue(id)
                | Flow::SymExpr(id, _)
                | Flow::MathWritten(id, _) => *id = self.expr(ar, *id),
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

    /// A record of the original's, as read by the clone, and whether it
    /// lost content ([`record::Record::rebase`]).
    pub(super) fn record(
        &mut self,
        ar: &mut Arenas,
        mut r: record::Record,
    ) -> (record::Record, record::Lost) {
        let same_template = self.steps.iter().all(|m| m.path.is_none());
        let lost = r.rebase(&mut Rewrite {
            remap: self,
            ar,
            same_template,
        });
        (r, lost)
    }

    /// An element's plan, rewritten.
    pub(super) fn plan(&mut self, ar: &mut Arenas, plan: &mut ElemPlan) {
        for s in &mut plan.props {
            self.source(ar, s);
        }
        for p in [&mut plan.from, &mut plan.extend].into_iter().flatten() {
            *p = self.reference(ar, *p);
        }
        // The clone of whose settings the original shows by.
        if let Some(s) = plan.settings_mut() {
            s.from = self.reference(ar, s.from);
            if let Some(p) = &mut s.entry {
                *p = self.reference(ar, *p);
            }
        }
        for p in plan.piece_of_mut().iter_mut().flatten() {
            *p = self.reference(ar, *p);
        }
        for p in plan.more_from_mut() {
            *p = self.reference(ar, *p);
        }
        for (_, p) in &mut plan.links {
            *p = self.reference(ar, *p);
        }
        plan.entry_elems = std::mem::take(&mut plan.entry_elems)
            .into_iter()
            .filter_map(|(k, x)| match x {
                EntryOf::Elem(x) => self.elem(ar, x).map(|y| (k, EntryOf::Elem(y))),
                EntryOf::StyleOf(p) => Some((k, EntryOf::StyleOf(self.reference(ar, p)))),
                EntryOf::HiddenWith(p) => Some((k, EntryOf::HiddenWith(self.reference(ar, p)))),
                EntryOf::MayBeNone | EntryOf::Constrained(_) => Some((k, x)),
                EntryOf::Piece(p) => Some((k, EntryOf::Piece(self.reference(ar, p)))),
                EntryOf::Operand(p) => Some((k, EntryOf::Operand(self.reference(ar, p)))),
            })
            .collect();
        for by in &mut plan.hold.0 {
            if let HoldFlag::Ref(p) = &mut by.flag {
                *p = self.reference(ar, *p);
            }
        }
    }
}

/// Planning, what a copy reads of its source's content.
impl Planning<'_> {
    /// The wiring of copy `e`, planned over its source's record, whose
    /// text is read where it is written: what names something copied with
    /// it names the copy's (COPIES-1.4, #4438), but in what the copy writes
    /// itself. `steps` are the maps on the way, nearest the source first.
    pub(super) fn read_in_the_copy(
        &mut self,
        node: NodeId,
        steps: Vec<CopyMap>,
        wiring: &mut ElemWiring,
    ) {
        let mut remap = Remap::new(*self.rd, steps, true);
        super::ctx::nodes_under(self.rd.dast, node, &mut remap.own);
        for s in wiring.sources_mut() {
            remap.source(&mut self.ar, s);
        }
    }
}

/// A [`Remap`] as what rewrites a record.
struct Rewrite<'r, 'a> {
    remap: &'r mut Remap<'a>,
    ar: &'r mut Arenas,
    same_template: bool,
}

impl Rewriter for Rewrite<'_, '_> {
    fn reference(&mut self, p: &mut RefId) {
        *p = self.remap.reference(self.ar, *p);
    }

    fn expr(&mut self, id: &mut ExprId) {
        *id = self.remap.expr(self.ar, *id);
    }

    fn no_elements(&self, nodes: &[NodeId]) -> bool {
        let d = self.remap.rd.dast;
        nodes.iter().all(|&n| d.kind(n) != NodeKind::Element)
    }

    fn same_template(&self) -> bool {
        self.same_template
    }
}

/// Planning, a clone of a copy (ADR 0056, decision 2).
impl Planning<'_> {
    /// Clone `to` of a copy with state, its plan `plan`: each given value
    /// takes the value of its source's port when built, and each draw is
    /// its source's (ADR 0056, decision 3). Its source is what it was
    /// cloned from, through the clones of extends of its template, which
    /// are planned as their originals are not: its ports are the clone's,
    /// one for one. One in another template is read through the path that
    /// names it.
    fn seed_from_source(&self, t: TemplateId, to: ElemId, plan: &mut ElemPlan) {
        let Some(port_of) = self.clone_source_ports(t, to) else {
            return;
        };
        let texts = self.text_ports(self.rd.own_row(t, to).component_type, plan);
        for (k, source) in plan.props.iter_mut().enumerate() {
            let Some(arg) = port_of(k) else {
                continue;
            };
            if super::attrs::is_seeded_leaf(source) || texts.contains(&k) {
                *source = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg)));
            } else if matches!(source, Source::Leaf(Leaf::Scope(ScopeConst::Draw))) {
                *source = Source::alias(arg);
            }
        }
    }

    /// Each row of a repeat rebuilt in a container a `copyWithState`
    /// copies (`Clones::seeded`) starts from its counterpart in the
    /// source's iteration: what holds state is seeded from it and what is
    /// drawn is its draw, as a clone of a copy with state's are
    /// ([`Self::seed_from_source`]; COPIES-1.3, #4433).
    pub(super) fn seed_rebuilt_iterations(&mut self) {
        let mut seeded: Vec<_> = self.clones.seeded.iter().map(|(&at, &p)| (at, p)).collect();
        use crate::order::InOrder as _;
        seeded.order_by_key(|&((t, e), _)| (t.index(), e.index()));
        for ((t, e), p) in seeded {
            if self.tables[t.index()].is_box(e) {
                continue;
            }
            let ty = self.rd.own_row(t, e).component_type;
            let mut plan = std::mem::take(&mut self.tables[t.index()].plans[e.index()]);
            let texts = self.text_ports(ty, &plan);
            // What an adder adds after the copy was made starts as written,
            // as does an iteration the source has none of: one past its
            // count, of a repeat that counts by what was copied with it.
            let added = self.rd.is_added(t) || self.rd.counts_apart(t);
            let mut written = Vec::new();
            let ports = plan.props.len();
            for (k, source) in plan.props.iter_mut().enumerate() {
                let arg = Arg::Ref(p, Sel::Port(k as u16));
                if super::attrs::is_seeded_leaf(source) || texts.contains(&k) {
                    let own = Port::table(ports + written.len());
                    let seed = match added {
                        true => ScopeConst::SeedOr(arg, own),
                        false => ScopeConst::SeedOf(arg),
                    };
                    let start = std::mem::replace(source, Source::Leaf(Leaf::Scope(seed)));
                    if added {
                        written.push(match start {
                            Source::Leaf(Leaf::Given(v, _)) => Source::constant(v),
                            start => start,
                        });
                    }
                } else if matches!(source, Source::Leaf(Leaf::Scope(ScopeConst::Draw))) {
                    *source = Source::alias(arg);
                }
            }
            plan.props.extend(written);
            self.tables[t.index()].plans[e.index()] = plan;
        }
    }

    /// Port `k` of the source of clone `to` of a copy with state, as an
    /// argument ([`Self::seed_from_source`]): the source followed through
    /// the clones of extends of its template; one in another template
    /// read through the path that names it. None when it has no source.
    pub(super) fn clone_source_ports(
        &self,
        t: TemplateId,
        to: ElemId,
    ) -> Option<impl Fn(usize) -> Option<Arg> + use<>> {
        // A copy written in the source is of what its path names.
        let (mut ft, mut from) = match self.clones.of.get(&(t, to)) {
            Some(&(of, _)) => of,
            None => match (self.rd.own_row(t, to).extend)
                .and_then(|p| self.rd.static_target(&self.ar, t, p))
            {
                Some(of) => of,
                None => self.made_again_source(t, to)?,
            },
        };
        // Two that extend each other lead back to where it began.
        let mut met = Vec::new();
        while ft == t && !met.contains(&from) {
            met.push(from);
            let row = self.rd.own_row(t, from);
            match self.clones.of.get(&(t, from)) {
                Some(&((nt, next), _)) if nt == t && row.cloned && !row.copy.unlinked() => {
                    (ft, from) = (nt, next)
                }
                // A bare extend (`<list name="e" extend="$l"/>`) is its
                // referent again, whose ports it shares, a list's entries
                // among them (#4439).
                _ if !row.cloned
                    && row.copy == crate::dast::CopyKind::Extend
                    && row.node != NodeId::NONE
                    && self.writes_nothing_of_its_own(t, from)
                    && let Some((nt, next)) =
                        (row.extend).and_then(|p| self.rd.static_target(&self.ar, t, p))
                    && nt == t
                    && next != from
                    && self.rd.own_row(nt, next).component_type == row.component_type =>
                {
                    from = next;
                }
                _ => break,
            }
        }
        let path = self.rd.own_row(t, to).extend;
        let same = ft == t;
        Some(move |k: usize| match path {
            _ if same => Some(Arg::Elem(from, Port::table(k))),
            Some(p) => Some(Arg::Ref(p, Sel::Port(k as u16))),
            None => None,
        })
    }

    /// The source of element `e`, a choice made again in a copied container
    /// (#3839): the element at its place among the children of what its
    /// parent, a clone, was cloned from.
    pub(super) fn made_again_source(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(TemplateId, ElemId)> {
        let parent = self.rd.own_row(t, e).name_scope;
        let &((pt, pe), _) = self.clones.of.get(&(t, parent))?;
        let at = (self.rd.elem_children(t, parent).iter()).position(|&x| x == e)?;
        let from = *self.rd.elem_children(pt, pe).get(at)?;
        (self.rd.own_row(pt, from).component_type == self.rd.own_row(t, e).component_type)
            .then_some((pt, from))
    }

    /// The node written for element `e`, a choice made again in a copied
    /// container: [`Self::made_again_source`] followed to one written.
    pub(super) fn made_again_written(&self, t: TemplateId, e: ElemId) -> Option<NodeId> {
        let mut at = (t, e);
        for _ in 0..64 {
            at = self.made_again_source(at.0, at.1)?;
            let node = self.rd.own_row(at.0, at.1).node;
            if node != NodeId::NONE {
                return Some(node);
            }
        }
        None
    }

    /// Warns `doenet-w0186` at each module copy that passes what clone `ne`
    /// of a `copyWithState` reads (COPIES-1.3): the clone keeps its
    /// source's choice. False when nothing passed reaches it.
    pub(super) fn warn_held_module_attrs(
        &mut self,
        t: TemplateId,
        ne: ElemId,
        written: Option<NodeId>,
    ) -> bool {
        let held = self.rd.held_module_attrs(&self.ar, t, ne, written);
        for &(mt, module, a) in &held {
            let attribute = self.rd.dast.attr_name(a).to_string();
            let node = self.rd.own_row(mt, module).node;
            self.ar.warn_with(
                node,
                "doenet-w0186",
                &format!("`{attribute}` reaches a choice inside this `copyWithState`, which keeps the choices it copies, so it does not change them. Use `copy` to make the choices again."),
                [("attribute", attribute.clone())].into_iter().collect(),
            );
        }
        !held.is_empty()
    }

    /// The props of `plan`, a `<math>`'s, that hold its text where the text
    /// names nothing, as [`Self::content_held`] finds them: none of its
    /// given leaves, though a change to the math is kept in them.
    pub(super) fn text_ports(&self, ty: ComponentType, plan: &ElemPlan) -> Vec<usize> {
        let (Some(value), Some(expr)) = (ty.prop_index("value"), ty.prop_index("expr")) else {
            return Vec::new();
        };
        let fixed = |source: Option<&Source>| match source {
            Some(Source::Leaf(Leaf::Given(..))) => true,
            Some(&Source::Flow(
                Flow::MathHandle(id, _) | Flow::MathEntry(id) | Flow::WrittenEntry(id),
            )) => self.ar.arena.no_cells(id),
            _ => false,
        };
        if let Some(&Source::Flow(Flow::MathValue(id))) = plan.props.get(value) {
            let math = !self.ar.arena.is_numeric(id)
                || crate::compile::stages::seal::types::written_math(&self.ar, self.rd.dast, id);
            // Before the settings a value gives (`expand="$e"`) are applied,
            // which the one started from it applies as they are for it.
            let before = (plan.props.iter())
                .position(|s| matches!(s, Source::Flow(Flow::MathHandle(h, _)) if *h == id));
            let expr = before.unwrap_or(expr);
            return match self.ar.arena.no_cells(id) {
                true => vec![if math { expr } else { value }],
                false => Vec::new(),
            };
        }
        let shape = ty.shape();
        let (Some(at), Some(n)) = (shape.sequence_position("entries"), plan.list.count()) else {
            return Vec::new();
        };
        let list = shape.list_props(n as usize);
        shape
            .sequence_slots(ty.prop_defs().len() + list, at)
            .filter(|&k| fixed(plan.props.get(k)))
            .collect()
    }

    /// Holds clone `ne` of a `copyWithState` at its source's choice when
    /// what a module copy passes reaches it: every prop the source's
    /// (a bare copy), and `doenet-w0186` at the module copy for each
    /// attribute passed (COPIES-1.3). False when nothing passed reaches it.
    fn hold_choice(&mut self, t: TemplateId, ne: ElemId) -> bool {
        if !self.warn_held_module_attrs(t, ne, None) {
            return false;
        }
        self.tables[t.index()].plans[ne.index()].extend = self.rd.own_row(t, ne).extend;
        self.plan_bare_copy(t, ne);
        true
    }

    /// Plan clone `ne` of a copy, in template `t`, whose original, followed
    /// to the element written in the source, is `w` of template `wt`: plan
    /// `w` as it is planned where it sits, and give the clone that plan,
    /// rewritten through the copies on the way ([`Remap`]). What `w`'s
    /// planning gives the elements it owns (an answer's) goes to their
    /// clones. Nothing of `w`'s own plan changes: it is planned again, or
    /// was, on its own.
    pub(super) fn plan_unlinked_clone(
        &mut self,
        t: TemplateId,
        ne: ElemId,
        (wt, w): (TemplateId, ElemId),
        maps: Vec<CopyMap>,
    ) {
        // What an owner plans, its clone's planning gives, as an answer's
        // does the choice input its `<choice>`s are sugar for (ADR 0088);
        // a box is read as one by the clone, which linking boxes.
        let made = {
            let row = self.rd.own_row(wt, w);
            row.node == NodeId::NONE && row.component_type.plays(Role::ImplicitChoiceInput)
        };
        if made
            || self.rd.own_row(t, ne).planned_as.def().flags.owned
            || self.tables[wt.index()].is_box(w)
        {
            return;
        }
        if let Some(error) = self.inline_answer_copy_error(t, ne) {
            self.box_in_place(t, ne, error);
            return;
        }
        let mut remap = Remap::new(*self.rd, maps, true);
        if let (Some(from), Some(to)) = (self.rd.in_graph(wt, w), self.rd.in_graph(t, ne))
            && !remap.copied(from)
        {
            remap.graph = Some((from, to));
        }
        // What a module's attribute gives names what it names where the
        // attribute is written, in the clone's template.
        if let Some(g) = self.given_here.filter(|g| g.pasted) {
            for &n in self.rd.dast.attr_children(g.attr) {
                super::ctx::nodes_under(self.rd.dast, n, &mut remap.own);
            }
        }
        // `w` and what is under it: the rows `w`'s planning may write.
        let mut under = vec![w];
        let mut i = 0;
        while i < under.len() {
            for ch in &self.rd.own_row(wt, under[i]).children {
                if let Child::Elem(k) = ch {
                    under.push(*k);
                }
            }
            i += 1;
        }
        let saved: Vec<ElemPlan> = under
            .iter()
            .map(|&x| std::mem::take(&mut self.tables[wt.index()].plans[x.index()]))
            .collect();
        let saved_given: Vec<Option<HashMap<GivenId, Port>>> = under
            .iter()
            .map(|&x| self.planned.given.remove(&(wt, x)))
            .collect();
        let (n_shares, n_reads, n_paths, n_warnings) = (
            self.planned.shares.len(),
            self.planned.reads.len(),
            self.planned.paths.len(),
            self.ar.warnings.len(),
        );
        // Its echoes' ports are the clone's, as what is planned here is.
        let echoes = std::mem::take(&mut self.planned.echoes);
        let overrides = std::mem::take(&mut self.planned.style_overrides);
        let outer = self.placing.replace(Placing {
            original: (wt, w),
            clone: (t, ne),
            refs: Vec::new(),
            math: None,
        });
        let mut r = self.math_as_placed((wt, w), (t, ne)).and_then(|math| {
            if let Some(placing) = &mut self.placing {
                placing.math = math;
            }
            self.plan_elem_body(wt, w)
        });
        // Its `initialValue` read once, as the original's (#3244).
        if r.is_ok() {
            self.seed_initial_value(wt, w);
        }
        // An owned element its owner leaves to plan itself (a bare
        // `<when>` in an answer, read as a boolean, #4591) is planned
        // here too, so its clone has a plan. Not one whose clone has its
        // own already: the award of an answer deeper in `w`, which the
        // answer's clone planned.
        for &x in &under[1..] {
            let row = self.rd.own_row(wt, x);
            if r.is_err() || row.node == NodeId::NONE || !row.planned_as.def().flags.owned {
                continue;
            }
            if !self.tables[wt.index()].plans[x.index()].props.is_empty() {
                // One its owner planned: the settings it writes, read back.
                r = self.plan_display(wt, x);
            } else if remap
                .elem(&mut self.ar, x)
                .is_none_or(|y| self.tables[t.index()].plans[y.index()].props.is_empty())
            {
                r = self.plan_elem_body(wt, x);
            }
        }
        if let Some(placed) = std::mem::replace(&mut self.placing, outer) {
            remap.keep(&placed.refs);
        }
        let produced: Vec<ElemPlan> = under
            .iter()
            .zip(saved)
            .map(|(&x, s)| std::mem::replace(&mut self.tables[wt.index()].plans[x.index()], s))
            .collect();
        let given: Vec<Option<HashMap<GivenId, Port>>> = under
            .iter()
            .zip(saved_given)
            .map(|(&x, s)| match s {
                Some(s) => self.planned.given.insert((wt, x), s),
                None => self.planned.given.remove(&(wt, x)),
            })
            .collect();
        let echoes = std::mem::replace(&mut self.planned.echoes, echoes);
        let mut overrides = std::mem::replace(&mut self.planned.style_overrides, overrides);
        let shares = self.planned.shares.split_off(n_shares);
        let reads = self.planned.reads.split_off(n_reads);
        let paths = self.planned.paths.split_off(n_paths);
        // The original warns where it is written, once.
        self.ar.warnings.truncate(n_warnings);
        if let Err(error) = r {
            self.box_in_place(t, ne, error);
            return;
        }
        // A copy with state keeps the choice: what a module copy passes
        // that the choice reads is held at the source's value, so the
        // clone is the source's draw, and the copy is told (COPIES-1.3).
        let draws = given
            .first()
            .and_then(Option::as_ref)
            .is_some_and(|g| g.contains_key(&GivenId::Draw));
        if draws && under.len() == 1 && self.hold_choice(t, ne) {
            return;
        }
        // Each row `w`'s planning wrote, and the clone it goes to.
        let mut clone_of: HashMap<ElemId, ElemId> = HashMap::from_iter([(w, ne)]);
        for &x in &under[1..] {
            if let Some(y) = remap.elem(&mut self.ar, x) {
                clone_of.insert(x, y);
            }
        }
        for ((&x, mut plan), given) in under.iter().zip(produced).zip(given) {
            let Some(&to) = clone_of.get(&x) else {
                continue;
            };
            if x != w && (plan.props.is_empty() || (wt == t && to == x)) {
                continue;
            }
            remap.plan(&mut self.ar, &mut plan);
            // What a renderer reads presentation through (a label, a
            // style), as for any copy: what it was cloned from, where its
            // original extends nothing.
            if plan.extend.is_none() {
                plan.extend = self.rd.own_row(t, to).extend;
            }
            if self.rd.own_row(t, to).copy == CopyKind::CopyWithState
                && !self.given_here.is_some_and(|g| g.pasted)
            {
                self.seed_from_source(t, to, &mut plan);
            }
            self.tables[t.index()].plans[to.index()] = plan;
            if let Some(given) = given {
                self.planned.given.insert((t, to), given);
            }
            // A matrix input's boxes start as its source's are
            // (COPIES-1.2, #5826).
            if self.rd.own_row(t, to).copy == CopyKind::CopyWithState
                && let Some(p) = self.rd.own_row(t, to).extend
                && let Some(referent) = self.extend_referent(t, p)
            {
                self.seed_matrix(t, to, referent);
            }
            // Its style number is where it sits, not where its original
            // does (INHERITANCE-1.7, ADR 0126): planned again.
            let ty = self.rd.own_row(t, to).component_type;
            if let Some(pi) = ty.style_prop().filter(|_| ty.style_is_trailing())
                && let Some(slot) = self.tables[t.index()].plans[to.index()].props.get_mut(pi)
            {
                *slot = Source::absent();
                if let Err(error) = self.plan_style_number(t, to) {
                    self.box_in_place(t, to, error);
                }
            }
        }
        #[allow(clippy::iter_over_hash_type, reason = "each is kept by its own key")]
        for (&(node, op), &port) in &echoes {
            for &x in under
                .iter()
                .filter(|&&x| self.rd.own_row(wt, x).node == node)
            {
                if let Some(&to) = clone_of.get(&x) {
                    self.planned.clone_echoes.insert((t, to, op), port);
                }
            }
        }
        for &x in &under {
            if let Some(&to) = clone_of.get(&x)
                && let Some(own) = overrides.remove(&self.rd.own_row(wt, x).node)
            {
                self.planned.clone_overrides.insert((t, to), own);
            }
        }
        for &x in &under {
            if let Some(&to) = clone_of.get(&x).filter(|&&to| (wt, x) != (t, to))
                && let Err(error) = self.hold_where_it_sits(t, to, (wt, x))
            {
                self.box_in_place(t, to, error);
            }
        }
        for mut share in shares {
            let Some(&e) = clone_of.get(&share.e).filter(|_| share.t == wt) else {
                continue;
            };
            share.referent = match share.referent {
                Referent::Here(x) => match remap.elem(&mut self.ar, x) {
                    Some(y) => Referent::Here(y),
                    None => Referent::Path(remap.elem_ref_pub(&mut self.ar, x), wt, x),
                },
                Referent::Path(p, rt, re) => {
                    Referent::Path(remap.reference(&mut self.ar, p), rt, re)
                }
            };
            share.t = t;
            share.e = e;
            self.planned.shares.push(share);
        }
        for (rt, e, p) in reads {
            let p = remap.reference(&mut self.ar, p);
            match clone_of.get(&e).filter(|_| rt == wt) {
                Some(&e) => self.planned.reads.push((t, e, p)),
                None => self.planned.reads.push((rt, e, p)),
            }
        }
        for mut path in paths {
            path.path = remap.reference(&mut self.ar, path.path);
            path.t = t;
            self.planned.paths.push(path);
        }
    }
}
