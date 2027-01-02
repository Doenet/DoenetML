//! The type pass: every port's type, inferred once when sealing from its
//! source and the ports it reads. It is a worklist fixpoint from `Num` up
//! over every template at once; through a choice a port's type is the join
//! of the branches'. A reference is followed to the ports it names as far
//! as the templates tell, and where every build is sure to land on a
//! component, the reference's shape (one cell, a point's coordinates, no
//! text inside math, one kind of value per interface name) is checked
//! here.
//!
//! A port's type is how it is held (`PortType`), a fact of an analysis and
//! not what the value is to an author (ADR 0105 §1). The pass raises no
//! author diagnostic of its own: the shape checks above are the closed
//! list [`LegacyCheck`], each waiting to move to the typing stage.

use super::Seal;
use crate::compile::boxes::subtree;
use crate::compile::*;
use crate::components::{PropAt, PropSel, SameCell};

/// What the type pass finds: every port's type, by template and template
/// slot, and the shapes of references inside math that name several cells.
type Typed = (Vec<Vec<PortType>>, HashMap<RefId, LeafShape>);

/// Where a reference path stands while it is walked.
#[derive(Clone, Debug)]
enum Walk {
    /// At the root of templates: after an index into a repeat or a select,
    /// before a name picks an element of the iteration or the option.
    Scope(Vec<TemplateId>),
    /// At elements, one per branch or candidate.
    Elems(Vec<(TemplateId, ElemId)>),
    /// At the rows a point list synthesizes, each of the list's row type
    /// (a `<point>`, a `<vector>` for a list of vectors, #5313), with every
    /// port numeric.
    Points(ComponentType),
    /// Nothing the compile can see: a box, an index on nothing indexable.
    /// The build reads it as the missing value.
    Missing,
}

/// What a reference names: where it stands, and whether every build is
/// sure to land on a component there (an index into a collect
/// that gathers from no repeat, or into a point list, may be past the end
/// at every count, which the build reads as the missing value and checks
/// nothing of).
struct Target {
    at: Walk,
    lands: bool,
}

/// Sealing, the type pass: every port's type, a worklist fixpoint over every
/// template at once.
impl Seal<'_> {
    /// Every port's type, by template and template slot (`offs` are the
    /// elements' slot offsets), and the checks that need them. The checks
    /// run once every type is settled, so one element's failure changes
    /// no other's: every element that fails a check is reported, and the
    /// compile boxes them together and runs again once (ADR 0050,
    /// decision 4). With the types, how each reference inside symbolic
    /// math that names several cells sits in its expression (ADR 0089).
    pub(super) fn infer_types(
        &self,
        offs: &[(Vec<TemplateSlot>, u32)],
    ) -> std::result::Result<Typed, Vec<Failure>> {
        let mut types: Vec<Vec<PortType>> = offs
            .iter()
            .map(|(_, n)| vec![PortType::Num; *n as usize])
            .collect();
        let mut pass = Types {
            seal: self,
            offs,
            types: &mut types,
            walks: Default::default(),
            collects: Default::default(),
            gathering: Vec::new(),
            collect_loop: Vec::new(),
            math_rows: Default::default(),
            to_math_rows: Default::default(),
            has_symbol: Default::default(),
            reads: Default::default(),
            leaf_shapes: Default::default(),
        };
        pass.check_collects().map_err(|f| vec![f])?;
        // Which element and port each template slot is, and who reads it.
        let mut owner: Vec<Vec<(ElemId, usize)>> = offs
            .iter()
            .map(|(_, n)| vec![(ElemId::NONE, 0); *n as usize])
            .collect();
        let mut readers: Vec<Vec<Vec<(TemplateId, TemplateSlot)>>> = offs
            .iter()
            .map(|(_, n)| vec![Vec::new(); *n as usize])
            .collect();
        // Every port once, from `Num` up, recording what it read; then
        // every reader of a port that rose, until none rises. Every rule
        // only raises a type, so this ends.
        let mut work: Vec<(TemplateId, TemplateSlot)> = Vec::new();
        for t in self.template_ids() {
            let tpl = self.view(t);
            for e in ElemId::below(tpl.elems.len()) {
                let plan = tpl.plan(e);
                for (pi, src) in plan.props.iter().enumerate() {
                    let slot = pass.offs[t.index()].0[e.index()].offset(pi);
                    owner[t.index()][slot.index()] = (e, pi);
                    pass.reads.clear();
                    let ty = pass
                        .source_type(t, e, pi, src, false)
                        .map_err(|f| vec![f])?;
                    // Each once: an entry of a list by a live index
                    // reads every entry's port, and a running sum's many
                    // such entries the same ones.
                    pass.reads.order();
                    pass.reads.dedup();
                    for &(rt, rs) in &pass.reads {
                        readers[rt.index()][rs.index()].push((t, slot));
                    }
                    if pass.raise(t, slot, ty) {
                        work.push((t, slot));
                    }
                }
            }
        }
        while let Some((rt, rs)) = work.pop() {
            for &(t, slot) in &readers[rt.index()][rs.index()] {
                let (e, pi) = owner[t.index()][slot.index()];
                let src = &self.view(t).plan(e).props[pi];
                // A math's handle is a number or math: one that is math
                // rises no more.
                if matches!(src, Source::Flow(Flow::MathHandle(..) | Flow::MathEntry(_)))
                    && pass.types[t.index()][slot.index()] == PortType::Math
                {
                    continue;
                }
                // Its reads were recorded the first time; they do not
                // change.
                pass.reads.clear();
                let ty = pass
                    .source_type(t, e, pi, src, false)
                    .map_err(|f| vec![f])?;
                if pass.raise(t, slot, ty) {
                    work.push((t, slot));
                }
            }
        }
        // The checks, once every type is settled: what a reference's shape
        // must be, read where the types are final. Each element's first
        // failure, of every element that has one.
        let mut failed: Vec<((TemplateId, ElemId), Failure)> = Vec::new();
        for t in self.template_ids() {
            let tpl = self.view(t);
            for e in ElemId::below(tpl.elems.len()) {
                for (pi, src) in tpl.plan(e).props.iter().enumerate() {
                    if let Err(f) = pass.source_type(t, e, pi, src, true) {
                        failed.push(((t, e), f));
                        break;
                    }
                }
            }
        }
        if !failed.is_empty() {
            return Err(self.outermost(failed));
        }
        pass.check_interfaces().map_err(|f| vec![f])?;
        let leaf_shapes = std::mem::take(&mut pass.leaf_shapes);
        // A fact never contradicts a type (ADR 0105 §2): a table prop
        // is held as text exactly when its type is a text. One that is not
        // is a bug in the core, which every document a test loads checks,
        // once the checks above have refused what they refuse.
        // A port that only aliases the missing constant, through any
        // chain of references (`<text>$l.text</text>` of an empty list),
        // holds the missing value too.
        #[cfg(debug_assertions)]
        let missing_alias = {
            let mut reads: Vec<Vec<Vec<(TemplateId, TemplateSlot)>>> = offs
                .iter()
                .map(|(_, n)| vec![Vec::new(); *n as usize])
                .collect();
            for (rt, by_slot) in readers.iter().enumerate() {
                for (rs, rd) in by_slot.iter().enumerate() {
                    for &(t, slot) in rd {
                        reads[t.index()][slot.index()]
                            .push((TemplateId::new(rt as u32), TemplateSlot::from_index(rs)));
                    }
                }
            }
            let mut missing: Vec<Vec<bool>> =
                offs.iter().map(|(_, n)| vec![false; *n as usize]).collect();
            let mut changed = true;
            while changed {
                changed = false;
                for t in self.template_ids() {
                    for (slot, &(e, pi)) in owner[t.index()].iter().enumerate() {
                        if missing[t.index()][slot] || e == ElemId::NONE {
                            continue;
                        }
                        let now = match &self.view(t).plan(e).props[pi] {
                            Source::Leaf(Leaf::Const(_)) => true,
                            Source::Flow(Flow::Alias(Arg::Ref(..) | Arg::Elem(..)))
                            | Source::Leaf(Leaf::Scope(
                                ScopeConst::SeedOf(_) | ScopeConst::SeedOr(..),
                            )) => {
                                let r = &reads[t.index()][slot];
                                // One that lands on no typed port (an item of
                                // an empty list, a whole pick) reads none.
                                r.iter().all(|&(rt, rs)| missing[rt.index()][rs.index()])
                            }
                            // A choice among such ports, after its place
                            // (a text slider of missing texts).
                            Source::Flow(Flow::Op(op, args))
                                if matches!(**op, OpSpec::Vec(VecOp::Choose { .. })) =>
                            {
                                args.iter().skip(1).all(|a| {
                                    matches!(a, Arg::Own(p) if missing[t.index()]
                                    [offs[t.index()].0[e.index()].offset(p.index()).index()])
                                })
                            }
                            _ => false,
                        };
                        if now {
                            missing[t.index()][slot] = true;
                            changed = true;
                        }
                    }
                }
            }
            // A port that only aliases, through a loop of references with
            // no value anywhere on it (`<text name="t">$t</text>`), holds
            // no value of a type: the cycle is refused after sealing
            // (`doenet-e0005`). The ports whose every read is such a port,
            // as a greatest fixpoint over the aliases.
            let mut seedless: Vec<Vec<bool>> = owner
                .iter()
                .enumerate()
                .map(|(t, by_slot)| {
                    by_slot
                        .iter()
                        .map(|&(e, pi)| {
                            e != ElemId::NONE
                                && matches!(
                                    self.view(TemplateId::new(t as u32)).plan(e).props[pi],
                                    Source::Flow(Flow::Alias(Arg::Ref(..) | Arg::Elem(..)))
                                        | Source::Leaf(Leaf::Scope(
                                            ScopeConst::SeedOf(_) | ScopeConst::SeedOr(..),
                                        ))
                                )
                        })
                        .collect()
                })
                .collect();
            let mut changed = true;
            while changed {
                changed = false;
                for t in self.template_ids() {
                    for slot in 0..seedless[t.index()].len() {
                        if !seedless[t.index()][slot] {
                            continue;
                        }
                        let r = &reads[t.index()][slot];
                        if r.is_empty()
                            || r.iter().any(|&(rt, rs)| !seedless[rt.index()][rs.index()])
                        {
                            seedless[t.index()][slot] = false;
                            changed = true;
                        }
                    }
                }
            }
            for (m, s) in missing.iter_mut().zip(&seedless) {
                for (m, &s) in m.iter_mut().zip(s) {
                    *m |= s;
                }
            }
            missing
        };
        // An extend of a choice itself, not of its one component (no
        // interface step), is refused when it is outlined again (ADR 0076
        // §5), and one of a component of another type when it is stamped
        // (doenet-e0065): its props alias the other's by position and are
        // not checked.
        #[cfg(debug_assertions)]
        let refused = |mut t: TemplateId, mut e: ElemId| -> bool {
            let own = self.templates[t.index()].elems[e.index()].component_type;
            // What extends it in turn (`$y`) aliases the same props. A
            // chain that loops is an error of its own.
            for _ in 0..64 {
                let Some(p) = self.templates[t.index()].elems[e.index()].extend else {
                    return false;
                };
                let plan = &self.ar.refs[p.index()];
                let Some(&Step::Elem(x)) = plan.steps.last() else {
                    return false;
                };
                if !plan.entries.is_empty()
                    || plan.steps.iter().any(|s| !matches!(s, Step::Elem(_)))
                {
                    return false;
                }
                for _ in 0..plan.hops {
                    match self.templates[t.index()].parent {
                        Some((up, _)) => t = up,
                        None => return false,
                    }
                }
                let Some(el) = self.templates[t.index()].elems.get(x.index()) else {
                    return false;
                };
                if matches!(el.body, Body::Choice(_)) || el.component_type != own {
                    return true;
                }
                e = x;
            }
            false
        };
        // A reference to an element boxed after it was planned (a cell
        // with a reference in a layout attribute, ADR 0089) reads the
        // missing value, as any reference to a box does.
        #[cfg(debug_assertions)]
        let names_box = |t: TemplateId, p: RefId| -> bool {
            let plan = &self.ar.refs[p.index()];
            let Some(&Step::Elem(x)) = plan.steps.last() else {
                return false;
            };
            if !plan.entries.is_empty() || plan.steps.iter().any(|s| !matches!(s, Step::Elem(_))) {
                return false;
            }
            let mut rt = t;
            for _ in 0..plan.hops {
                match self.templates[rt.index()].parent {
                    Some((up, _)) => rt = up,
                    None => return false,
                }
            }
            x.index() < self.templates[rt.index()].elems.len() && self.view(rt).is_box(x)
        };
        #[cfg(debug_assertions)]
        for t in self.template_ids() {
            let tpl = self.view(t);
            for e in ElemId::below(tpl.elems.len()) {
                let ty = tpl.elems[e.index()].component_type;
                if refused(t, e) {
                    continue;
                }
                for (pi, def) in ty.prop_defs().iter().enumerate() {
                    if pi >= tpl.plan(e).props.len() {
                        break;
                    }
                    // The missing value is a value of every type (ADR 0046),
                    // held as the missing number: a constant, or a reference
                    // that names nothing.
                    let missing = match &tpl.plan(e).props[pi] {
                        Source::Leaf(Leaf::Const(_)) => true,
                        Source::Flow(Flow::Alias(Arg::Ref(p, _))) => {
                            // A whole item (a pick whose options are of
                            // unlike types, an entry that is a conditional)
                            // is refused where it is read, after sealing.
                            let plan = &self.ar.refs[p.index()];
                            let whole_item = !plan.entries.is_empty()
                                || plan.prop.is_none()
                                    && matches!(plan.steps.last(), Some(Step::Item(..)));
                            plan.names_nothing() || names_box(t, *p) || whole_item
                        }
                        _ => false,
                    };
                    let slot = pass.offs[t.index()].0[e.index()].offset(pi);
                    if missing || missing_alias[t.index()][slot.index()] {
                        continue;
                    }
                    let held = pass.types[t.index()][slot.index()] == PortType::Text;
                    let typed = ty.prop_type(def.name).and_then(|p| p.held_as_text());

                    debug_assert!(
                        typed.is_none_or(|text| text == held),
                        "<{}>'s `{}` is {:?} by its type, held as {:?}",
                        ty.tag(),
                        def.name,
                        ty.prop_type(def.name),
                        pass.types[t.index()][slot.index()],
                    );
                }
            }
        }
        Ok((types, leaf_shapes))
    }

    /// The failures of `failed` to box together: one per node, and none
    /// of an element under another that failed, which is not there once
    /// that one is a box. A box reports nothing of what is under it.
    fn outermost(&self, failed: Vec<((TemplateId, ElemId), Failure)>) -> Vec<Failure> {
        let mut under: HashSet<(TemplateId, ElemId)> = HashSet::default();
        for &((t, e), _) in &failed {
            under.extend(subtree(self.templates, t, e).into_iter().skip(1));
        }
        let mut nodes = HashSet::default();
        failed
            .into_iter()
            .filter(|(at, f)| !under.contains(at) && f.node.is_none_or(|n| nodes.insert(n)))
            .map(|(_, f)| f)
            .collect()
    }
}

/// The pass's state: the seal it reads, the slot offsets, the types so
/// far, and what the walks found, which is found once. What it reads of
/// the seal is borrowed for the seal's lifetimes (`'s`, `'a`), never for a
/// borrow of the pass, so a method holds a row or a plan while it records
/// a read or fills a cache through `&mut self`.
struct Types<'s, 'a> {
    seal: &'s Seal<'a>,
    offs: &'s [(Vec<TemplateSlot>, u32)],
    types: &'s mut Vec<Vec<PortType>>,
    /// Where each reference lands, by (template, plan).
    walks: HashMap<(TemplateId, RefId), (Walk, bool)>,
    /// What each collect gathers, by (template, element).
    collects: HashMap<(TemplateId, ElemId), Collected>,
    /// The collects whose items are being found, each reached from the one
    /// before.
    gathering: Vec<(TemplateId, ElemId)>,
    /// The first loop of collects found.
    collect_loop: Vec<(TemplateId, ElemId)>,
    /// The collects of maths that gather entries of a list of maths, which
    /// are no elements (`collect.list-entries`, #3849).
    math_rows: HashSet<(TemplateId, ElemId)>,
    /// The references to an item of one of them, with the type it gathers: a
    /// math, whatever else the collect gathers.
    to_math_rows: HashMap<(TemplateId, RefId), ComponentType>,
    /// Whether each math text has a free symbol, by expression.
    has_symbol: HashMap<ExprId, bool>,
    /// The ports read while typing one port, as (template, template
    /// slot): its dependencies, which the worklist follows.
    reads: Vec<(TemplateId, TemplateSlot)>,
    /// How each reference inside symbolic math that names several cells
    /// sits in its expression (ADR 0089), found by the checks.
    leaf_shapes: HashMap<RefId, LeafShape>,
}

impl<'s, 'a> Types<'s, 'a> {
    /// The type of port `pi` of element `e` of template `t`, as settled so
    /// far; recorded as a read of the port being typed.
    fn port(&mut self, t: TemplateId, e: ElemId, pi: usize) -> PortType {
        let slot = self.offs[t.index()].0[e.index()].offset(pi);
        self.reads.push((t, slot));
        self.types[t.index()]
            .get(slot.index())
            .copied()
            .unwrap_or_default()
    }

    /// The one element a bare extend `e` of template `t` (its list its
    /// referent's, `ListLen::AsReferent`) stands for, where its path names
    /// one.
    fn bare_referent(&mut self, t: TemplateId, e: ElemId) -> Option<(TemplateId, ElemId)> {
        let tpl = self.seal.view(t);
        if tpl.plan(e).list != crate::compile::ir::ListLen::AsReferent {
            return None;
        }
        let q = tpl.row(e).extend?;
        match self.walk(t, q).at {
            Walk::Elems(cands) => match cands[..] {
                [one] => Some(one),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether element `e` of template `t` has a port `pi`: a prop of its
    /// type or a hidden port of its plan.
    fn has_port(&self, t: TemplateId, e: ElemId, pi: usize) -> bool {
        let tpl = self.seal.view(t);
        pi < tpl
            .plan(e)
            .props
            .len()
            .max(tpl.row(e).component_type.prop_defs().len())
    }

    /// Raise template slot `slot` of `t` to `ty` if that is above it;
    /// whether it rose.
    fn raise(&mut self, t: TemplateId, slot: TemplateSlot, ty: PortType) -> bool {
        let old = self.types[t.index()][slot.index()];
        let new = old.join(ty);
        if new != old {
            self.types[t.index()][slot.index()] = new;
            true
        } else {
            false
        }
    }

    /// The row of element `e` of template `t`.
    fn row(&self, t: TemplateId, e: ElemId) -> &'a Elem {
        self.seal.view(t).row(e)
    }

    /// A failure on element `e` of template `t`: one of the closed list
    /// of author diagnostics this pass still raises ([`LegacyCheck`]). The
    /// pass has no other way to refuse a document (ADR 0105 §4).
    fn fail(&self, t: TemplateId, e: ElemId, check: LegacyCheck) -> Failure {
        let error = check.into_error();
        // One made for what is written around it (a response of an answer)
        // fails there: a failure at no element is the whole document's.
        let mut at = e;
        while at != ElemId::NONE {
            let row = self.row(t, at);
            if row.node != NodeId::NONE {
                return Failure {
                    error,
                    node: Some(row.node),
                };
            }
            at = row.name_scope;
        }
        Failure { error, node: None }
    }

    /// What `src`, port `pi` of element `e` of template `t`, holds; with
    /// `check`, the shape checks too, which raise what the build would.
    fn source_type(
        &mut self,
        t: TemplateId,
        e: ElemId,
        pi: usize,
        src: &Source,
        check: bool,
    ) -> std::result::Result<PortType, Failure> {
        Ok(match src {
            Source::Leaf(leaf) => match leaf {
                // A constant on a prop that holds text is the id of a
                // string (an object's empty label, INHERITANCE-1.9).
                Leaf::Const(_)
                    if self
                        .row(t, e)
                        .component_type
                        .prop_defs()
                        .get(pi)
                        .is_some_and(|d| d.text) =>
                {
                    PortType::Text
                }
                Leaf::Given(_, _) | Leaf::Const(_) => PortType::Num,
                Leaf::GivenText(_) | Leaf::ConstText(_) => PortType::Text,
                Leaf::GivenMath(_) => PortType::Math,
                Leaf::Scope(ScopeConst::IterIndex | ScopeConst::Draw) => PortType::Num,
                Leaf::Scope(ScopeConst::SeedEntry(p, q)) => {
                    if check {
                        self.one_cell(t, e, *p, ArityOf::Prop(pi))?;
                        self.one_cell(t, e, *q, ArityOf::Prop(pi))?;
                    }
                    PortType::Math
                }
                // Of the type of the port it seeds from (ADR 0056).
                Leaf::Scope(ScopeConst::SeedOf(arg) | ScopeConst::SeedOr(arg, _)) => {
                    self.arg_type(t, e, pi, *arg, check)?
                }
            },
            Source::Flow(flow) => match flow {
                // Credit, a number, a count; an operator's value, numeric
                // or evaluated.
                // A matrix input's grid of boxes, a matrix (ADR 0045); a
                // list of iterations' values.
                Flow::Aggregate(crate::components::Aggregate {
                    op:
                        crate::components::AggOp::Grid { .. }
                        | crate::components::AggOp::Values { .. }
                        | crate::components::AggOp::Products,
                    ..
                }) => PortType::Math,
                // A spreadsheet's place's text (ADR 0134).
                Flow::Aggregate(crate::components::Aggregate {
                    op:
                        crate::components::AggOp::PlaceText
                        | crate::components::AggOp::Texts
                        | crate::components::AggOp::TextsWith(_),
                    ..
                }) => PortType::Text,
                // A periodic set's listing, a math as the set is.
                Flow::VecOut(head, k)
                    if matches!(
                        self.seal.view(t).plan(e).props.get(head.index()),
                        Some(Source::Flow(Flow::Op(op, _)))
                            if matches!(**op, OpSpec::Sym(sym) if sym.makes_math_at(*k))
                    ) =>
                {
                    PortType::Math
                }
                Flow::Aggregate(_) | Flow::VecOut(..) | Flow::ValueOf(..) => PortType::Num,
                // The expression when it is math, else the number, which may
                // itself be held as math (a bound math input's).
                Flow::HeldOf(expr, number) => {
                    let number = self.port(t, e, number.index());
                    if self.port(t, e, expr.index()) == PortType::Math {
                        PortType::Math
                    } else {
                        number
                    }
                }
                // What it stands for, a number as math among them: the math
                // when `by` is math.
                Flow::HeldBy(by, _, numeric) => {
                    if self.port(t, e, by.index()) == PortType::Math {
                        PortType::Math
                    } else {
                        self.port(t, e, numeric.index())
                    }
                }
                // Lowered to operators, or NaN: a number either way.
                Flow::Math(id) | Flow::Symbol(id) => {
                    if check {
                        self.check_leaves(t, e, *id, false)?;
                    }
                    PortType::Num
                }
                // A math's value, which evaluates its expression when that
                // is symbolic: a leaf naming several cells is the
                // expression's then (ADR 0089).
                Flow::MathValue(id) => {
                    if check {
                        let symbolic = self.symbolic(t, *id)?;
                        self.check_leaves(t, e, *id, symbolic)?;
                    }
                    PortType::Num
                }
                Flow::MathHandle(id, _) | Flow::MathEntry(id) => {
                    let symbolic = self.symbolic(t, *id)?;
                    if check {
                        self.check_leaves(t, e, *id, symbolic)?;
                    }
                    if symbolic {
                        PortType::Math
                    } else {
                        PortType::Num
                    }
                }
                Flow::SymExpr(id, _) | Flow::WrittenEntry(id) => {
                    if check {
                        self.check_leaves(t, e, *id, true)?;
                    }
                    PortType::Math
                }
                // Its leaves are its `expr`'s, checked there.
                Flow::MathWritten(..) => PortType::Math,
                Flow::Op(spec, args) => {
                    // A join and an order read text (ADR 0053).
                    // A coordinate read from a value parses the text it names.
                    let reads_text = matches!(**spec, OpSpec::Sym(kind) if kind.reads_text())
                        || (matches!(**spec, OpSpec::Sym(SymKind::Coordinate))
                            && matches!(**args, [Arg::Ref(..), Arg::Ref(..)]));
                    // A choose over own ports holds what its branches hold
                    // (a sort's entry, ADR 0041 decision 7).
                    // A follow too: its source and what was written
                    // (ADR 0012, amended).
                    let chooses =
                        matches!(**spec, OpSpec::Vec(VecOp::Choose { .. } | VecOp::Follow));
                    // A value shown as it is holds what it reads; a value
                    // else a fallback, what both hold (a spreadsheet's cell
                    // typed over from a prefill of references).
                    let shown = matches!(**spec, OpSpec::Shown | OpSpec::ReadOnly | OpSpec::NanTo);
                    // A value written over the one planned is of its type (a
                    // letter drawn, #3861).
                    let over = matches!(**spec, OpSpec::Vec(VecOp::SequenceWritten));
                    let mut branches = PortType::Num;
                    for (i, a) in args.iter().enumerate() {
                        let ty = self.arg_type(t, e, pi, *a, check)?;
                        if over {
                            if i == 0 {
                                branches = ty;
                            }
                            continue;
                        }
                        if (chooses && i > 0) || shown {
                            branches = branches.join(ty);
                            continue;
                        }
                        // A reference read by an operator is a number: text
                        // compares only through the planned `Eq` of own ports.
                        if check
                            && !reads_text
                            && ty == PortType::Text
                            && let Arg::Ref(p, _) = a
                        {
                            return Err(self.fail(
                                t,
                                e,
                                LegacyCheck::TextAsNumber(
                                    self.seal.ar.ref_display(self.seal.dast, *p),
                                ),
                            ));
                        }
                    }
                    match **spec {
                        OpSpec::Sym(kind) if kind.makes_math() => PortType::Math,
                        OpSpec::Sym(kind) if kind.makes_text() => PortType::Text,
                        _ if chooses || shown || over => branches,
                        _ => PortType::Num,
                    }
                }
                Flow::Alias(arg) => {
                    let ty = self.arg_type(t, e, pi, *arg, check)?;
                    // A text aliased into a port the type shows as a number
                    // or a boolean (`<number>$t</number>`) would read the
                    // string id as the number: refused, never a wrong value
                    // (TYPES-1.1; VALUES-1.1 converts it once the tick can parse text).
                    if check
                        && ty == PortType::Text
                        && let Arg::Ref(p, _) = arg
                        && self.shows_as_number(t, e, pi)
                    {
                        return Err(self.fail(
                            t,
                            e,
                            LegacyCheck::TextAsNumber(self.seal.ar.ref_display(self.seal.dast, *p)),
                        ));
                    }
                    ty
                }
            },
            Source::Specialize(_, first, rest) => self
                .source_type(t, e, pi, first, check)?
                .join(self.source_type(t, e, pi, rest, check)?),
        })
    }

    /// What an argument of port `pi` of element `e`'s plan reads; `pi`
    /// names the prop an arity error is about.
    fn arg_type(
        &mut self,
        t: TemplateId,
        e: ElemId,
        pi: usize,
        arg: Arg,
        check: bool,
    ) -> std::result::Result<PortType, Failure> {
        Ok(match arg {
            Arg::Const(_) => PortType::Num,
            Arg::Own(p) => self.port(t, e, p.index()),
            Arg::Elem(x, p) => self.port(t, x, p.index()),
            Arg::Ref(p, Sel::Whole) => {
                let cells = self.ref_cells(t, e, p, check)?;
                if check {
                    self.arity(t, e, &cells, 1, ArityOf::Prop(pi))?;
                }
                cells.types.first().copied().unwrap_or_default()
            }
            Arg::Ref(p, Sel::Coord(j)) => {
                let cells = self.ref_cells(t, e, p, check)?;
                if check {
                    self.arity(t, e, &cells, 2, ArityOf::Coords)?;
                }
                // One cell (a math, or a text the build parses as one,
                // CORE-REQUESTS row 152): its entry `j + 1` evaluated, a
                // number.
                if cells.types.len() == 1 {
                    return Ok(PortType::Num);
                }
                match cells.types.get(j as usize).copied().unwrap_or_default() {
                    // Its number, or the symbol that shows it.
                    PortType::Math => PortType::Num,
                    ty => ty,
                }
            }
            // A list's points are numbers; so is a count of coordinates.
            Arg::Ref(_, Sel::Item(..) | Sel::Dims) => PortType::Num,
            // The cells' texts, joined.
            Arg::Ref(_, Sel::Joined) => PortType::Text,
            // Port `k` of the element the path names: its type there.
            Arg::Ref(p, Sel::Port(k)) => {
                let Target { at, .. } = self.walk(t, p);
                let points = matches!(at, Walk::Points(_));
                let cands = match at {
                    Walk::Elems(cands) => cands,
                    Walk::Scope(templates) => self.single_components(&templates),
                    Walk::Points(_) | Walk::Missing => Vec::new(),
                };
                // Through a choice's interface, port `k` is the reader's
                // own prop, read from a member of another type by its name
                // (ADR 0076 §5).
                let iface = matches!(
                    self.seal.ar.refs[p.index()].steps.last(),
                    Some(Step::Iface(..))
                );
                let reader = (e != ElemId::NONE).then(|| self.row(t, e).component_type);
                // Nothing the walk names here, as an item of a collect a
                // repeat iterates over (`<repeat for="$c">`): a stand-in
                // reading its own port `k` of its referent holds what its
                // type declares there, a text as a text.
                // A math as a math (`$v.value` of a collected input in a
                // repeat over the collect): read as a number, it would be
                // its handle (lists.md).
                if cands.is_empty()
                    && !iface
                    && let Some(r) = reader
                    && let Some(def) = r.prop_defs().get(k as usize)
                {
                    let declared = r.prop_type(def.name);
                    if declared.and_then(|p| p.held_as_text()) == Some(true) {
                        return Ok(PortType::Text);
                    }
                    // Not a list's point, whose coordinates are numbers;
                    // nor what a reference that names nothing gives, only
                    // ever the missing value, which joins with a number as
                    // well as with a math.
                    if !points
                        && !self.seal.ar.refs[p.index()].names_nothing()
                        && matches!(declared, Some(crate::components::PropType::Is(_)))
                        && declared.and_then(crate::components::PropType::value_kind)
                            == Some(crate::compile::api::ValueKind::Math)
                    {
                        return Ok(PortType::Math);
                    }
                }
                // An element with no port `k` (an error box, which has no
                // props) adds nothing; the build reports what it names.
                // The `expr` of an item of a collect that gathers entries of a
                // list of maths is a math (#3849).
                let to_rows = self.names_row_math(t, p, |_, (expr, _)| expr == usize::from(k));
                let from = if to_rows {
                    PortType::Math
                } else {
                    PortType::Num
                };
                cands.into_iter().fold(from, |ty, (ct, ce)| {
                    let k = match reader {
                        Some(r) if iface => {
                            match r.stand_in_prop(self.row(ct, ce).component_type, k as usize) {
                                Some(q) => q,
                                None => return ty,
                            }
                        }
                        _ => k as usize,
                    };
                    // A bare extend's entries are its referent's ports
                    // (`ListLen::AsReferent`): their type there (#4439).
                    let (mut ct, mut ce) = (ct, ce);
                    for _ in 0..8 {
                        if self.has_port(ct, ce, k) {
                            break;
                        }
                        match self.bare_referent(ct, ce) {
                            Some(next) => (ct, ce) = next,
                            None => break,
                        }
                    }
                    if self.has_port(ct, ce, k) {
                        ty.join(self.port(ct, ce, k))
                    } else {
                        ty
                    }
                })
            }
        })
    }

    /// Whether port `pi` of element `e` is what its type shows as a number
    /// or a boolean (a `<number>`'s or `<boolean>`'s `value`).
    fn shows_as_number(&self, t: TemplateId, e: ElemId, pi: usize) -> bool {
        use crate::components::TextKind;
        // An extend's type change is the extend check's to report.
        if e == ElemId::NONE || self.seal.view(t).plan(e).extend.is_some() {
            return false;
        }
        matches!(
            self.row(t, e).component_type.text_kind(),
            Some(TextKind::Number(p) | TextKind::Boolean(p)) if p == pi
        )
    }

    /// Whether the handle of a `<math>` of template `t` with expression
    /// `id` is a math cell: its text has a free symbol, is constant text
    /// that is no number as written (`pi/2`, `6/2`, `sin(1)`; ADR 0043),
    /// holds a value with entries (ADR 0041, decision 8), or has a leaf
    /// that stands for an expression (`math_leaf`) or names a value of
    /// several cells (`shaped_leaf`, ADR 0089). A call of one of the
    /// engine's functions over numbers is a number, as `$n + 1` is
    /// (`sin($n)`, ADR 0043 and ADR 0089).
    fn symbolic(&mut self, t: TemplateId, id: ExprId) -> std::result::Result<bool, Failure> {
        let (ar, dast) = (self.seal.ar, self.seal.dast);
        let arena = &ar.arena;
        let has_symbol = *self.has_symbol.entry(id).or_insert_with(|| {
            let mut syms = Vec::new();
            arena.symbols(id, &mut syms);
            !syms.is_empty() || written_math(ar, dast, id) || arena.has_shape(id)
        });
        if has_symbol {
            return Ok(true);
        }
        let mut leaves = Vec::new();
        arena.cell_leaves(id, &mut leaves);
        Ok(leaves
            .into_iter()
            .any(|p| self.math_leaf(t, p) || self.shaped_leaf(t, p).is_some()))
    }

    /// How the cells reference `p` names inside math sit in the expression
    /// when they are a value of several (ADR 0089): a point's coordinates
    /// a tuple, a list's entries a list. `None` when it names one cell, or
    /// when what it names says no shape (a box, a table list).
    fn shaped_leaf(&mut self, t: TemplateId, p: RefId) -> Option<LeafShape> {
        let cells = self.ref_cells(t, ElemId::NONE, p, false).ok()?;
        let shape = match cells.shape? {
            // A capped list of texts read whole is its entries, as any
            // list's: the live operator reads numbers and math.
            LeafShape::Live { width, .. } if cells.types.contains(&PortType::Text) => {
                LeafShape::List {
                    width,
                    bracket: Bracketed::None,
                }
            }
            // A vertex's coordinates (`$pg.vertices[2].xs`), a list as a
            // point's `xs` is (#2989), whose own shape says so.
            LeafShape::Tuple { .. }
                if !(self.seal.ar.refs[p.index()].prop)
                    .is_some_and(|rp| rp.sel.is_list_parts())
                    && Reader::new(self.seal.dast, self.seal.settled)
                        .names_coordinates(self.seal.ar, p) =>
            {
                LeafShape::List {
                    width: 1,
                    bracket: Bracketed::None,
                }
            }
            shape => shape,
        };
        // A capped list read whole is always its live entries' value.
        (!cells.known || cells.types.len() != 1 || matches!(shape, LeafShape::Live { .. }))
            .then_some(shape)
    }

    /// Whether reference `p` names a collection's values as one math (a
    /// bare reference to a repeat or a collect read as a value).
    fn names_collection_values(&mut self, t: TemplateId, p: RefId) -> bool {
        let Ok(cells) = self.ref_cells(t, ElemId::NONE, p, false) else {
            return false;
        };
        cells.at.iter().all(|&(ct, ce, pi)| {
            let ty = self.row(ct, ce).component_type;
            // So a list written whole, one math of its entries (#4273).
            if crate::components::values::over_value::is_over_value(ty) {
                let held = ty.prop_defs().get(pi).map(|def| def.name);
                return held.is_some() && held == ty.default_prop();
            }
            ty.default_prop().is_none()
                && ty.prop_defs().get(pi).is_some_and(|def| {
                    matches!(
                        def.from,
                        crate::components::PropFrom::Aggregate(crate::components::Aggregate {
                            op: crate::components::AggOp::Values { first: None },
                            over: crate::components::Collection::Gathered
                                | crate::components::Collection::Iterations,
                        }) | crate::components::PropFrom::Aggregate(crate::components::Aggregate {
                            op: crate::components::AggOp::Products,
                            over: crate::components::Collection::Iterations,
                        })
                    )
                })
        }) && !cells.at.is_empty()
    }

    /// Whether the one cell reference `p` names inside math stands for an
    /// expression, so the leaf is a math leaf bound to that expression: a
    /// symbolic math's, math input's or
    /// function's `expr` or `value`, or an answer's or response's
    /// expression props when what it submits is one.
    fn math_leaf(&mut self, t: TemplateId, p: RefId) -> bool {
        let Ok(cells) = self.ref_cells(t, ElemId::NONE, p, false) else {
            return false;
        };
        if cells.types.len() != 1 {
            return false;
        }
        // A math cell that stands for no prop's expression (an entry of a
        // math list, ADR 0041) is its own; a text is the expression it
        // writes, which the build parses in the tick (`SymKind::TextAsMath`,
        // REFERENCES-2.2, ADR 0064 §3), so the math is symbolic.
        if matches!(cells.types[0], PortType::Math | PortType::Text) {
            return true;
        }
        if self.reads_row_math(t, p) {
            return true;
        }
        cells.at.iter().any(|&(ct, ce, pi)| {
            let ty = self.row(ct, ce).component_type;
            ty.expr_of(pi)
                .is_some_and(|e| self.port(ct, ce, usize::from(e.when)) == PortType::Math)
        })
    }

    /// The leaves of math text `id` of element `e`, checked as the build
    /// binds them: each names one cell, or, in symbolic math (`shaped`),
    /// a value of several, whose shape is recorded (ADR 0089); and no
    /// value of several holds a text. One text is the expression it
    /// writes in symbolic math (`math_leaf`), and the number it writes in
    /// math lowered to numbers; a build reads it either way in the tick.
    fn check_leaves(
        &mut self,
        t: TemplateId,
        e: ElemId,
        id: ExprId,
        shaped: bool,
    ) -> std::result::Result<(), Failure> {
        let mut leaves = Vec::new();
        self.seal.ar.arena.cell_leaves(id, &mut leaves);
        // A condition's operand is spelled text the engine parses at the
        // build: its leaves are checked here all the same, so the build
        // never finds what the load did not report.
        if let Some(text) = self.seal.ar.sym_text.get(&id) {
            for p in text.plans() {
                if !leaves.contains(&p) {
                    leaves.push(p);
                }
            }
        }
        // A point's `xs` is a list of its coordinates where it is compared:
        // among other values (`$P.xs = $l`), or as an answer's content
        // (ANSWERS-1.8). Elsewhere it is read as the point, which a new
        // value writes coordinate by coordinate (ACTIONS-1.1).
        let compared = !matches!(self.seal.ar.arena.get(id), Expr::Cell(_))
            || self.row(t, e).component_type.def().machinery
                == Some(crate::components::Machinery::Answer);
        for p in leaves {
            let shape = if shaped { self.shaped_leaf(t, p) } else { None };
            // So read, it is a list, not its tuple (#2989, #3668).
            let shape = match shape {
                Some(LeafShape::Tuple { .. })
                    if compared
                        && self.seal.ar.refs[p.index()]
                            .prop
                            .is_some_and(|rp| rp.sel.is_list_parts()) =>
                {
                    Some(LeafShape::List {
                        width: 1,
                        bracket: Bracketed::None,
                    })
                }
                shape => shape,
            };
            let text = match shape {
                Some(shape) => {
                    let cells = self.ref_cells(t, e, p, true)?;
                    if cells.mixed {
                        return Err(self.fail(
                            t,
                            e,
                            LegacyCheck::MixedShapes(self.seal.ar.ref_display(self.seal.dast, p)),
                        ));
                    }
                    // A list in brackets is its items written there
                    // (LISTS-2.9).
                    let shape = match (shape, self.seal.ar.list_brackets.get(&p)) {
                        // A point's coordinates are a tuple among brackets
                        // too, not items.
                        (
                            LeafShape::Live {
                                bracket: Bracketed::Alone(_) | Bracketed::Angled,
                                ..
                            },
                            _,
                        ) => shape,
                        (LeafShape::Live { width, .. }, Some(&bracket)) => {
                            LeafShape::Live { width, bracket }
                        }
                        (LeafShape::List { width, .. }, Some(&bracket)) => {
                            LeafShape::List { width, bracket }
                        }
                        _ => shape,
                    };
                    self.leaf_shapes.insert(p, shape);
                    // A list of texts is each the expression it writes
                    // (#4279); not yet one of a length the tick finds (the
                    // choices a reader picks), nor in math lowered to
                    // numbers.
                    let each_read = shaped
                        && matches!(shape, LeafShape::List { .. })
                        && (self.seal.ar.refs[p.index()].prop)
                            .is_none_or(|rp| rp.of.lists_items() || rp.of.lists_entries());
                    !each_read && cells.types.contains(&PortType::Text)
                }
                // One text is the expression or the number it writes.
                None => {
                    let ty = self.one_cell(t, e, p, ArityOf::MathLeaf)?;
                    // A repeat's or a collect's values, or a list input's,
                    // in brackets: what they make of them (LISTS-2.9).
                    // A list input's expression is beside its value, a
                    // number.
                    if let Some(&bracket) = self.seal.ar.list_brackets.get(&p)
                        && (self.seal.ar.list_maths.contains(&p)
                            || (ty == PortType::Math && self.names_collection_values(t, p)))
                    {
                        // Math lowered to numbers has no place for as many
                        // items as the tick finds (`<number>max($s, 7)</number>`).
                        if !shaped {
                            return Err(self.fail(
                                t,
                                e,
                                LegacyCheck::LeafCells(self.seal.ar.ref_display(self.seal.dast, p)),
                            ));
                        }
                        self.leaf_shapes.insert(p, LeafShape::ListCell { bracket });
                    }
                    false
                }
            };
            if text {
                return Err(self.fail(
                    t,
                    e,
                    LegacyCheck::TextInMath(self.seal.ar.ref_display(self.seal.dast, p)),
                ));
            }
        }
        Ok(())
    }

    /// The type of the one cell `p` names, checked to be one where every
    /// build is sure to land.
    fn one_cell(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        of: ArityOf,
    ) -> std::result::Result<PortType, Failure> {
        let cells = self.ref_cells(t, e, p, true)?;
        self.arity(t, e, &cells, 1, of)?;
        Ok(cells.types.first().copied().unwrap_or_default())
    }

    /// The build's arity check, where it is sure to apply: `cells` must
    /// hold `expected` cells (at least, for coordinates) of what element
    /// `e` reads.
    fn arity(
        &self,
        t: TemplateId,
        e: ElemId,
        cells: &Cells,
        expected: usize,
        of: ArityOf,
    ) -> std::result::Result<(), Failure> {
        let got = cells.types.len();
        let ok = match of {
            // One cell may stand for a math, whose entries are the
            // coordinates where it runs (#3444): the graph and the build
            // tell, and refuse one that doesn't. A repeat read as a value
            // (the list of its iterations' values, #3822) holds no point's
            // coordinates; a collect of points (a polygon's vertices) and
            // a prop of a repeat-like type (an iterate) are read.
            // An entry naming nothing at the load (of an empty list) is
            // the blank in each coordinate, as the build reads it.
            ArityOf::Coords => {
                got >= 2
                    || (got == 0 && !self.seal.ar.refs[cells.plan.index()].entries.is_empty())
                    || (got == 1
                        && cells.at.iter().all(|&(t, e, port)| {
                            let ty = self.row(t, e).component_type;
                            // Read whole: it has no default prop, or the
                            // port is its default prop.
                            let whole = ty.default_prop().is_none_or(|name| {
                                ty.prop_defs().get(port).is_some_and(|d| d.name == name)
                            });
                            !(whole
                                && matches!(
                                    ty.structure_kind(),
                                    Some(crate::components::StructureKind::Repeat { .. })
                                ))
                        }))
            }
            // An entry naming nothing at the load (of an empty list) is
            // the blank, as the build reads it (CORE-REQUESTS row 174).
            _ => {
                got == expected
                    || (got == 0 && !self.seal.ar.refs[cells.plan.index()].entries.is_empty())
            }
        };
        if ok || !cells.lands || !cells.known {
            return Ok(());
        }
        // An index into a repeat, written in its own template, names an
        // iteration holding the reference too: a cycle, an error at the
        // reference (DIAGNOSTICS-2.4, #5130).
        if let Some(error) = self.reads_own_iteration(t, cells.plan) {
            return Err(Failure {
                error,
                node: Some(self.row(t, e).node).filter(|&n| n != NodeId::NONE),
            });
        }
        let component_type = self.row(t, e).component_type;
        let check = match of {
            ArityOf::MathLeaf => {
                LegacyCheck::LeafCells(self.seal.ar.ref_display(self.seal.dast, cells.plan))
            }
            ArityOf::Coords => LegacyCheck::Cells {
                component_type,
                prop: "coords".into(),
                expected: 2,
                got,
            },
            ArityOf::Prop(pi) => LegacyCheck::Cells {
                component_type,
                prop: port_name(component_type, &self.seal.view(t).plan(e).props, pi).into(),
                expected,
                got,
            },
        };
        Err(self.fail(t, e, check))
    }

    /// The cells reference `p`, planned from template `t` and read by
    /// element `e`, names: their types (the join over the branches or
    /// candidates it may land on), and the ports they are when they are
    /// table props. With `check`, a whole pick's components are checked to
    /// hold one kind of value.
    fn ref_cells(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        check: bool,
    ) -> std::result::Result<Cells, Failure> {
        let mut cells = self.port_cells(t, e, p, check)?;
        // A math's text or LaTeX after its prop (#4417): one text, no port
        // of the table.
        if let Some(then) = self.seal.ar.refs[p.index()].then {
            if !cells.types.is_empty() {
                cells.types = vec![if then.number {
                    PortType::Math
                } else if then.hide || then.entry_hide.is_some() || then.whether.is_some() {
                    // An entry's hide: true or false, as 1 or 0.
                    PortType::Num
                } else {
                    PortType::Text
                }];
            }
            cells.at.clear();
            cells.shape = None;
            cells.mixed = false;
            return Ok(cells);
        }
        let rows = self.reads_row_math(t, p);
        let entries = &self.seal.ar.refs[p.index()].entries;
        // An entry is one value: a tuple when it is several cells.
        if let Some(last) = entries.last() {
            cells.shape = (!last.in_handle() && last.width > 1)
                .then_some(LeafShape::Tuple { len: last.width });
            cells.mixed = false;
        }
        if entries.is_empty() || cells.types.is_empty() {
            return Ok(cells);
        }
        // An entry of the port's sequence (ADR 0041): its cells, typed as
        // the entries they may be, and no port of the table, since it may
        // be the missing value.
        for entry in entries {
            // Inside the value one cell holds: math when it stands for an
            // expression, else the cell as a sequence of one.
            if entry.in_handle() {
                let math = cells.types.len() == 1
                    && (cells.types[0] == PortType::Math
                        || rows
                        || cells.at.iter().any(|&(ct, ce, pi)| {
                            let ty = self.row(ct, ce).component_type;
                            ty.expr_of(pi).is_some_and(|x| {
                                self.port(ct, ce, usize::from(x.when)) == PortType::Math
                            })
                        }));
                let one = cells.types.first().copied().unwrap_or_default();
                cells.types = vec![if math { PortType::Math } else { one }];
                continue;
            }
            let width = usize::from(entry.width);
            let n = cells.types.len() / width;
            cells.types = match entry.index.entry_in(n) {
                Some(k) => cells.types[(k - 1) * width..k * width].to_vec(),
                None => (0..width)
                    .map(|j| {
                        (0..n).fold(PortType::Num, |ty, k| ty.join(cells.types[k * width + j]))
                    })
                    .collect(),
            };
        }
        cells.at.clear();
        Ok(cells)
    }

    /// Whether `p` names an item of a collect that gathers entries of a list
    /// of maths, each a symbolic `<math>` the build makes and no element of
    /// a template (`collect.list-entries`, #3849), by a prop `is` accepts,
    /// given the positions of its `expr` and `value`.
    fn names_row_math(
        &self,
        t: TemplateId,
        p: RefId,
        is: impl Fn(Option<RefProp>, (usize, usize)) -> bool,
    ) -> bool {
        self.to_math_rows
            .get(&(t, p))
            .and_then(|ty| ty.math_ports())
            .is_some_and(|ports| is(self.seal.ar.refs[p.index()].prop, ports))
    }

    /// What a prop of such an item holds, by the math's own declaration,
    /// where `p` names one that is no number: its `expr` a math, its `text`
    /// a text.
    fn row_math_prop(&self, t: TemplateId, p: RefId) -> Option<PortType> {
        let ty = *self.to_math_rows.get(&(t, p))?;
        let (expr, _) = ty.math_ports()?;
        match self.seal.ar.refs[p.index()].prop?.sel_on(ty)? {
            PropSel::At(PropAt::Position(i)) if i == expr => Some(PortType::Math),
            PropSel::At(PropAt::Position(i)) => ty
                .prop_type(ty.prop_defs().get(i)?.name)
                .and_then(|held| held.held_as_text())
                .filter(|&text| text)
                .map(|_| PortType::Text),
            PropSel::Derived { op, .. } => match crate::components::derived::holds(op) {
                2 => Some(PortType::Text),
                1 => Some(PortType::Math),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether `p` names such an item's value, which stands for its `expr`.
    fn reads_row_math(&self, t: TemplateId, p: RefId) -> bool {
        self.names_row_math(t, p, |rp, (expr, value)| match rp.map(|rp| rp.sel) {
            None => true,
            Some(PropSel::At(PropAt::Position(i))) => i == expr || i == value,
            Some(_) => false,
        })
    }

    /// `ref_cells` before the plan's entry steps: the cells of the port.
    fn port_cells(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        check: bool,
    ) -> std::result::Result<Cells, Failure> {
        let Target { at, lands } = self.walk(t, p);
        let to_rows = self.row_math_prop(t, p);
        let plan = &self.seal.ar.refs[p.index()];
        let mut cells = Cells {
            plan: p,
            types: Vec::new(),
            at: Vec::new(),
            lands,
            known: true,
            shape: None,
            mixed: false,
        };
        let cands: Vec<(TemplateId, ElemId)> = match at {
            // A conditional read as a value is each component its cases
            // show, as the template graph has it (CHOICES-1.8).
            Walk::Elems(cands)
                if plan.prop.is_none()
                    && plan.entries.is_empty()
                    && (cands.iter()).any(|&(ct, ce)| {
                        self.row(ct, ce).component_type.default_sel().is_none()
                    }) =>
            {
                cands
                    .into_iter()
                    .flat_map(
                        |(ct, ce)| match self.row(ct, ce).component_type.default_sel() {
                            None => self.seal.shown_members(ct, ce),
                            Some(_) => vec![(ct, ce)],
                        },
                    )
                    .collect()
            }
            Walk::Elems(cands) => cands,
            Walk::Scope(templates) => {
                let singles = self.single_components(&templates);
                // A branch of one `$ref` to an element in error is the
                // missing value there (DIAGNOSTICS-2.5, #3668).
                for &bt in &templates {
                    let view = self.seal.view(bt);
                    let mut refs = view
                        .children
                        .iter()
                        .filter(|c| !matches!(c, Child::Text(_)));
                    let (Some(Child::Macro(id)), None) = (refs.next(), refs.next()) else {
                        continue;
                    };
                    let missing = match view.tables.ref_child_plans[id.index()] {
                        RefChildPlan::Boxed => true,
                        RefChildPlan::Ref(q) => match self.walk(bt, q).at {
                            Walk::Missing => true,
                            Walk::Elems(es) => {
                                es.iter().any(|&(xt, xe)| self.seal.view(xt).is_box(xe))
                            }
                            _ => false,
                        },
                        RefChildPlan::Unplanned => false,
                    };
                    if missing {
                        cells.lands = false;
                    }
                }
                // A whole pick of a select stands for every option's one
                // component, which must hold one kind of value.
                if check
                    && singles.len() > 1
                    && let Some(&(ct, ce)) = singles.first()
                {
                    let component_type = self.row(ct, ce).component_type;
                    if singles
                        .iter()
                        .all(|&(mt, me)| self.row(mt, me).component_type == component_type)
                    {
                        let what = format!("<{}>", component_type.tag());
                        self.members_agree(t, e, component_type, &singles, &what)?;
                    }
                }
                singles
            }
            Walk::Points(row) => {
                // A synthesized row: numbers, as many as the prop has.
                let sel = match plan.prop {
                    Some(rp) => rp.sel_on(row),
                    None => row.default_sel(),
                };
                let point = row.shape();
                let n = sel.map_or(0, |sel| sel_len(sel, 2, point, Some(0)).unwrap_or(0));
                cells.types = vec![PortType::Num; n];
                cells.shape = sel.and_then(|sel| sel_shape(sel, 2, point));
                return Ok(cells);
            }
            Walk::Missing => {
                cells.lands = false;
                if let Some(held) = to_rows {
                    cells.types = vec![held];
                } else if self.reads_row_math(t, p) {
                    cells.types = vec![PortType::Num];
                }
                return Ok(cells);
            }
        };
        if let Some(held) = to_rows {
            cells.types = vec![held];
        }
        for (k, (ct, ce)) in cands.into_iter().enumerate() {
            // A group of one collection read as a value is that collection
            // (`<list><repeat>…</repeat></list>`, #3822).
            let ce = match &self.row(ct, ce).children[..] {
                [crate::compile::ir::Child::Elem(one)]
                    if plan.prop.is_none()
                        && self.row(ct, ce).component_type.value_sel().is_none()
                        && self.row(ct, *one).component_type.default_prop().is_none()
                        && self.row(ct, *one).component_type.value_sel().is_some() =>
                {
                    *one
                }
                _ => ce,
            };
            // An element in error is the missing value where it is read
            // (DIAGNOSTICS-2.5): its own error is reported.
            if self.seal.view(ct).is_box(ce) {
                cells.lands = false;
                cells.join_shape(None, k == 0);
                continue;
            }
            let ty = self.row(ct, ce).component_type;
            let sel = match plan.prop {
                Some(rp) => rp.sel_on(ty),
                None => ty.value_sel(),
            };
            let Some(sel) = sel else {
                // No such prop, or a table list as a whole: the build
                // refuses it by name; nothing here to type.
                cells.known = false;
                cells.join_shape(None, k == 0);
                continue;
            };
            let n_public = self.seal.view(ct).plan(ce).n_public(ty);
            let shape = self.seal.view(ct).plan(ce).shape(ty);
            // A tuple's entries are as many as its constant count says.
            let leaf_shape = match (sel, ty.text_kind()) {
                (
                    PropSel::Parts { .. },
                    Some(
                        crate::components::TextKind::Tuple(n, _)
                        | crate::components::TextKind::Coords(n, ..),
                    ),
                ) => match self.seal.view(ct).plan(ce).props.get(n) {
                    // Made whole where a flag says which brackets (#3428).
                    _ if ty
                        .angle_flag(sel, Some(&self.seal.view(ct).plan(ce).props))
                        .is_some() =>
                    {
                        Some(LeafShape::Live {
                            width: 1,
                            bracket: Bracketed::Angled,
                        })
                    }
                    // A point's `xs` in brackets is the list of its
                    // coordinates, its items there, as a list's are
                    // (LISTS-2.9, #4315); elsewhere its tuple.
                    Some(Source::Leaf(Leaf::Const(_)))
                        if sel.is_list_parts() && self.seal.ar.list_brackets.contains_key(&p) =>
                    {
                        Some(LeafShape::List {
                            width: 1,
                            bracket: Bracketed::None,
                        })
                    }
                    Some(Source::Leaf(Leaf::Const(len))) => Some(LeafShape::Tuple {
                        len: byte(*len as usize),
                    }),
                    // As many as a value says (`<point>$mi</point>`, an
                    // entry of a list over a value, #2989): its live ones.
                    _ if ty
                        .live_parts(sel, Some(&self.seal.view(ct).plan(ce).props))
                        .is_some() =>
                    {
                        Some(LeafShape::Live {
                            width: 1,
                            bracket: match sel.is_list_parts() {
                                true => Bracketed::None,
                                false => Bracketed::Alone(crate::sym::Shape::Tuple),
                            },
                        })
                    }
                    _ => sel_shape(sel, shape.width(), shape),
                },
                _ => sel_shape(sel, shape.width(), shape),
            };
            cells.join_shape(leaf_shape, k == 0);
            let n_points = n_public.map(|n| shape.list_len(n));
            // A point's coordinates are as many as it has (#2989).
            let sel_len = |sel, width, shape, n_points| match sel {
                PropSel::Parts { .. } => {
                    Some(ty.parts_used(sel, Some(&self.seal.view(ct).plan(ce).props)))
                }
                PropSel::TableList => Some(2 * ty.table_point_positions().len()),
                _ => sel_len(sel, width, shape, n_points),
            };
            let Some(len) = sel_len(sel, shape.width(), shape, n_points) else {
                // As many as the referent has: known only when built. What
                // its entries hold, each branch's list tells (a math
                // list's hold expressions, not numbers).
                cells.known = false;
                if matches!(sel, PropSel::At(PropAt::List)) && shape.width() == 1 {
                    let held = self.referent_entries(ct, ce, 0);
                    if cells.types.len() < held.len() {
                        cells.types.resize(held.len(), PortType::Num);
                    }
                    for (at, ty) in cells.types.iter_mut().zip(held) {
                        *at = at.join(ty);
                    }
                }
                continue;
            };
            if cells.types.len() < len {
                cells.types.resize(len, PortType::Num);
            }
            match sel {
                PropSel::At(PropAt::Position(i)) => {
                    cells.types[0] = cells.types[0].join(self.port(ct, ce, i));
                    cells.at.push((ct, ce, i));
                }
                PropSel::Parts { .. } => {
                    for (k, &i) in sel.parts().iter().take(len).enumerate() {
                        cells.types[k] = cells.types[k].join(self.port(ct, ce, i as usize));
                    }
                }
                // What its operator makes, made where the reference is
                // read (ADR 0127).
                // An echo holds what its attribute is read as (ADR 0124).
                PropSel::Derived { op, .. }
                    if crate::components::derived::echo_of(op).is_some() =>
                {
                    let ty = match crate::components::derived::holds(op) {
                        2 => PortType::Text,
                        _ => PortType::Num,
                    };
                    cells.types[0] = cells.types[0].join(ty);
                }
                // A flag read up the tree is a number (ADR 0133).
                PropSel::Derived { op, .. } if crate::components::derived::up_flag(op) => {
                    cells.types[0] = cells.types[0].join(PortType::Num);
                }
                // A flag counted as 1 or 0.
                PropSel::Derived { op, .. }
                    if matches!(
                        crate::components::derived::DERIVED[op as usize].spec,
                        OpSpec::Truthy
                    ) =>
                {
                    cells.types[0] = cells.types[0].join(PortType::Num);
                }
                PropSel::Derived { op, .. } => {
                    let OpSpec::Sym(kind) = crate::components::derived::DERIVED[op as usize].spec
                    else {
                        unreachable!("a derived prop is a symbolic operator")
                    };
                    let ty = if kind.makes_text() {
                        PortType::Text
                    } else if kind.makes_math() {
                        PortType::Math
                    } else {
                        PortType::Num
                    };
                    cells.types[0] = cells.types[0].join(ty);
                }
                // A list's entries: a point's coordinates are numbers,
                // which `Num` already says; a value list's are its ports'.
                PropSel::At(at) => {
                    let n = n_public.unwrap_or(0);
                    let w = shape.width();
                    // One entry of the list, by a literal: its cells are
                    // all this reads, since `ref_cells` keeps no other. A
                    // running sum's references are about the square of the
                    // list's length, each of which would read every entry.
                    let one = match (at, plan.entries.first()) {
                        (PropAt::List, Some(entry)) if !entry.in_handle() => {
                            let width = usize::from(entry.width);
                            entry
                                .index
                                .entry_in(shape.list_len(n) * w / width)
                                .map(|k| (k - 1) * width..k * width)
                        }
                        _ => None,
                    };
                    if let Some(one) = one {
                        for i in one {
                            if let Some(pi) = shape.list_slot(n, i / w + 1, i % w) {
                                cells.types[i] = cells.types[i].join(self.port(ct, ce, pi));
                            }
                        }
                        continue;
                    }
                    let slots: Vec<Option<usize>> = match at {
                        PropAt::Item(k) => (0..w).map(|j| shape.list_slot(n, k, j)).collect(),
                        PropAt::Coord(k, j) => vec![shape.list_slot(n, k, j)],
                        PropAt::List => (1..=shape.list_len(n))
                            .flat_map(|k| (0..w).map(move |j| shape.list_slot(n, k, j)))
                            .collect(),
                        PropAt::Sequence(s) => shape.sequence_slots(n, s).map(Some).collect(),

                        PropAt::Position(_) => unreachable!("matched above"),
                    };
                    for (k, pi) in slots.into_iter().enumerate() {
                        if let Some(pi) = pi {
                            cells.types[k] = cells.types[k].join(self.port(ct, ce, pi));
                        }
                    }
                }
                PropSel::TableList => {
                    for (k, &i) in ty.table_point_positions().iter().flatten().enumerate() {
                        cells.types[k] = cells.types[k].join(self.port(ct, ce, i as usize));
                    }
                }
            }
        }
        Ok(cells)
    }

    /// What each entry of value list `e` of template `t` holds, one whose
    /// list is its referent's ([`ListLen::AsReferent`]): the join of the
    /// entries at its place in every list its extend may name.
    fn referent_entries(&mut self, t: TemplateId, e: ElemId, depth: usize) -> Vec<PortType> {
        let Some(p) = self.row(t, e).extend.filter(|_| depth < 16) else {
            return Vec::new();
        };
        let plan = &self.seal.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return Vec::new();
        }
        let cands = match self.walk(t, p).at {
            Walk::Elems(cands) => cands,
            Walk::Scope(templates) => self.single_components(&templates),
            Walk::Points(_) | Walk::Missing => return Vec::new(),
        };
        let mut out: Vec<PortType> = Vec::new();
        for (ct, ce) in cands {
            if self.seal.view(ct).is_box(ce) {
                continue;
            }
            let ty = self.row(ct, ce).component_type;
            let shape = self.seal.view(ct).plan(ce).shape(ty);
            if shape.width() != 1 {
                continue;
            }
            let held: Vec<PortType> = match self.seal.view(ct).plan(ce).n_public(ty) {
                None => self.referent_entries(ct, ce, depth + 1),
                Some(n) => (1..=shape.list_len(n))
                    .map(|k| match shape.list_slot(n, k, 0) {
                        Some(pi) => self.port(ct, ce, pi),
                        None => PortType::Num,
                    })
                    .collect(),
            };
            if out.len() < held.len() {
                out.resize(held.len(), PortType::Num);
            }
            for (at, ty) in out.iter_mut().zip(held) {
                *at = at.join(ty);
            }
        }
        out
    }

    /// The one component each of `templates` holds at its root: what
    /// `$r[k]` or `$s[k]` names as a whole; none where a template holds
    /// several, which the build refuses as ambiguous.
    fn single_components(&mut self, templates: &[TemplateId]) -> Vec<(TemplateId, ElemId)> {
        let mut out = Vec::new();
        for &bt in templates {
            let children = self.seal.view(bt).children.clone();
            out.extend(self.single_component_of(bt, &children));
        }
        // A group of one stands for the one it holds (CHOICES-1.5, #3668),
        // beside a component of its type or where every option holds such
        // a group (#5513), as the template graph has it.
        let one_type = |s: &Self, out: &[(TemplateId, ElemId)]| {
            let mut types = out.iter().map(|&(t, e)| s.row(t, e).component_type);
            let first = types.next();
            types.all(|ty| Some(ty) == first)
        };
        if !(out.iter()).any(|&(t, e)| self.row(t, e).component_type.stands_for_its_one()) {
            return out;
        }
        let mut held = out.clone();
        for m in &mut held {
            while self.row(m.0, m.1).component_type.stands_for_its_one() {
                let children = self.row(m.0, m.1).children.clone();
                let Some(one) = self.single_component_of(m.0, &children) else {
                    break;
                };
                *m = one;
            }
        }
        if !one_type(self, &out) || one_type(self, &held) {
            return held;
        }
        out
    }

    /// The one component `children`, of template `bt`, hold: an element, or
    /// the one a lone `$ref` names whole.
    fn single_component_of(
        &mut self,
        bt: TemplateId,
        children: &[Child],
    ) -> Option<(TemplateId, ElemId)> {
        // A setup is no component of what holds it, nor is what holds
        // nothing (LISTS-2.4).
        let mut children = children.to_vec();
        children.retain(|c| !self.seal.uncounted(bt, c));
        let roots: Vec<ElemId> = children
            .iter()
            .filter_map(|c| match c {
                Child::Elem(e) => Some(*e),
                _ => None,
            })
            .collect();
        if let [one] = roots[..] {
            return Some((bt, one));
        }
        // A branch of one `$ref` (`<option>$m</option>`) holds a copy
        // of the one component it names, whole (#3668).
        let mut refs = children.iter().filter(|c| !matches!(c, Child::Text(_)));
        if roots.is_empty()
            && let (Some(Child::Macro(id)), None) = (refs.next(), refs.next())
            && let RefChildPlan::Ref(p) = self.seal.view(bt).tables.ref_child_plans[id.index()]
            && self.seal.ar.refs[p.index()].prop.is_none()
            && self.seal.ar.refs[p.index()].entries.is_empty()
            && let Walk::Elems(es) = self.walk(bt, p).at
            && let [one] = es[..]
        {
            return Some(one);
        }
        None
    }

    /// Where reference `p`, planned from template `t`, lands, as far as
    /// the templates tell, over every iteration, item and branch at once.
    fn walk(&mut self, t: TemplateId, p: RefId) -> Target {
        let key = (t, p);
        if let Some((at, lands)) = self.walks.get(&key) {
            return Target {
                at: at.clone(),
                lands: *lands,
            };
        }
        let target = self.walk_uncached(t, p);
        self.walks.insert(key, (target.at.clone(), target.lands));
        target
    }

    /// The cycle reference `p`, read in template `t`, closes when it is an
    /// index alone into a repeat that `t` is made inside: each iteration
    /// holds the reference itself.
    fn reads_own_iteration(&self, t: TemplateId, p: RefId) -> Option<Error> {
        let plan = &self.seal.ar.refs[p.index()];
        let [Step::Elem(x), Step::Iter(_)] = plan.steps[..] else {
            return None;
        };
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
            return None;
        }
        let mut at = t;
        for _ in 0..plan.hops {
            at = self.seal.templates[at.index()].parent?.0;
        }
        let mut up = t;
        let mut steps = 0;
        while let Some(parent) = self.seal.templates[up.index()].parent
            && steps < 64
        {
            if parent == (at, x) {
                return Some(Error::CycleAt {
                    label: self.seal.ar.ref_display(self.seal.dast, p),
                    marks: vec![plan.node],
                    boxes: Vec::new(),
                });
            }
            up = parent.0;
            steps += 1;
        }
        None
    }

    fn walk_uncached(&mut self, t: TemplateId, p: RefId) -> Target {
        let plan = &self.seal.ar.refs[p.index()];
        let from = t;
        let mut t = t;
        for _ in 0..plan.hops {
            let Some((pt, _)) = self.seal.templates[t.index()].parent else {
                return Target {
                    at: Walk::Missing,
                    lands: false,
                };
            };
            t = pt;
        }
        let mut cur = Walk::Scope(vec![t]);
        let mut lands = true;
        for step in &plan.steps {
            cur = match step {
                // Names nothing: the missing value, one cell anywhere it
                // is read (ADR 0046).
                Step::Nothing => {
                    return Target {
                        at: Walk::Missing,
                        lands: false,
                    };
                }
                // The pick as one option's: that option's template.
                Step::InOption(b) => match cur {
                    Walk::Scope(ts) if ts.contains(b) => Walk::Scope(vec![*b]),
                    _ => Walk::Missing,
                },
                Step::Elem(e) => {
                    let cands: Vec<(TemplateId, ElemId)> = match cur {
                        Walk::Scope(ts) => ts.into_iter().map(|t| (t, *e)).collect(),
                        Walk::Elems(es) => es.into_iter().map(|(t, _)| (t, *e)).collect(),
                        Walk::Points(_) | Walk::Missing => Vec::new(),
                    };
                    // A box, and what is under one, reads as undefined.
                    let cands: Vec<_> = cands
                        .into_iter()
                        .filter(|&(ct, ce)| {
                            let tpl = self.seal.view(ct);
                            !tpl.is_box(ce) && !tpl.row(ce).component_type.plays(Role::Refused)
                        })
                        .collect();
                    if cands.is_empty() {
                        Walk::Missing
                    } else {
                        Walk::Elems(cands)
                    }
                }
                // A name in a gathered item: each element of that name.
                Step::Named(map) => {
                    let cands: Vec<_> = map
                        .iter()
                        .map(|&(ct, _, ce)| (ct, ce))
                        .filter(|&(ct, ce)| {
                            let tpl = self.seal.view(ct);
                            !tpl.is_box(ce) && !tpl.row(ce).component_type.plays(Role::Refused)
                        })
                        .collect();
                    if cands.is_empty() {
                        Walk::Missing
                    } else {
                        Walk::Elems(cands)
                    }
                }
                Step::Iter(_) | Step::Item(..) => {
                    let Walk::Elems(es) = cur else {
                        return Target {
                            at: Walk::Missing,
                            lands: false,
                        };
                    };
                    let mut scopes = Vec::new();
                    let mut elems = Vec::new();
                    let mut points = None;
                    // The step's kind says what the index walks (ADR
                    // 0032, decision 5); planning made it from the row.
                    for (ct, ce) in es {
                        let row = self.row(ct, ce);
                        match (step, &row.body) {
                            (Step::Iter(_), Body::Repeat { template }) => scopes.push(*template),
                            (Step::Item(Collection::Picks, _), Body::Choice(cid)) => {
                                scopes.extend(
                                    self.seal.choices[cid.index()].branches.iter().copied(),
                                );
                            }
                            (
                                Step::Item(Collection::Gathered, _),
                                Body::Collect {
                                    component_type,
                                    numbers,
                                },
                            ) => {
                                let (items, varies) = self.collected(ct, ce, *component_type);
                                if self.math_rows.contains(&(ct, ce)) {
                                    self.to_math_rows.insert((from, p), *component_type);
                                }
                                lands &= varies;
                                // Gathered where none comes and goes, in
                                // order: a constant index names one of them
                                // (#4120, #4850).
                                let made = self.math_rows.contains(&(ct, ce)) || *numbers;
                                let one = match step {
                                    Step::Item(_, index) if !varies && !made => index
                                        .constant_value()
                                        .and_then(|k| usize::try_from(k).ok())
                                        .filter(|&k| k >= 1)
                                        .and_then(|k| items.get(k - 1).copied()),
                                    _ => None,
                                };
                                match one {
                                    Some(item) => elems.push(item),
                                    None => elems.extend(items),
                                }
                            }
                            // An entry, by a constant index, written in the
                            // list as an element: that element, which the
                            // list's row there is (#5313).
                            (Step::Item(Collection::ListPoints, index), _)
                                if let Some(x) = self.written_entry(ct, ce, index) =>
                            {
                                elems.push((ct, x));
                            }
                            (Step::Item(Collection::ListPoints, _), _) => {
                                let ty = row.component_type;
                                points = points.or(Some(
                                    ty.entry_row()
                                        .filter(|&r| !ty.row_as_math(r))
                                        .unwrap_or(Role::ListPoint.ty()),
                                ));
                                lands = false;
                            }
                            // A list of components' items: its element
                            // children, any of which the index may name.
                            (Step::Item(Collection::Items, _), _) => {
                                elems.extend(
                                    self.seal.view(ct).row(ce).children.iter().filter_map(|c| {
                                        match c {
                                            Child::Elem(x) => Some((ct, *x)),
                                            _ => None,
                                        }
                                    }),
                                );
                            }
                            _ => {}
                        }
                    }
                    if !scopes.is_empty() {
                        Walk::Scope(scopes)
                    } else if !elems.is_empty() {
                        Walk::Elems(elems)
                    } else if let Some(row) = points {
                        Walk::Points(row)
                    } else {
                        Walk::Missing
                    }
                }
                Step::Iface(cid, id) => {
                    let name = self.seal.names.path_text(id);
                    let iface = &self.seal.choice_seals[cid.index()].iface;
                    let def = &self.seal.choices[cid.index()];
                    match iface.get(&name) {
                        // A select or conditional standing for one
                        // component is each it may show (CHOICES-1.5).
                        Some((_, elems)) => Walk::Elems(
                            def.branches
                                .iter()
                                .copied()
                                .zip(elems.iter().copied())
                                .flat_map(|(b, x)| self.seal.shown_members(b, x))
                                .collect(),
                        ),
                        None => Walk::Missing,
                    }
                }
            };
        }
        Target { at: cur, lands }
    }

    /// The element written as the entry a constant `index` names in list
    /// `e` of template `t`, where its rows are its own and the planner
    /// counts them: the row the build and the graph put there (#5313).
    fn written_entry(&self, t: TemplateId, e: ElemId, index: &IndexPlan) -> Option<ElemId> {
        let k = u32::try_from(index.constant_value()?)
            .ok()?
            .checked_sub(1)?;
        let (tpl, row) = (self.seal.view(t), self.row(t, e));
        let plan = tpl.plan(e);
        if !row.component_type.holds_list_points()
            || row.component_type.entry_row().is_none()
            || plan.points_from_elsewhere(row.copy)
            || plan.keeps_children
            || plan.list.count().is_none()
        {
            return None;
        }
        plan.entry_elems.iter().find_map(|&(j, x)| match x {
            EntryOf::Elem(x) if j == k => Some(x),
            _ => None,
        })
    }

    /// The elements collect `e` of template `t` gathers, as far as the
    /// templates tell: the elements of `component_type` under what it
    /// gathers from, not recursing into a match; and whether any sits in a
    /// repeat's body or a conditional's case.
    fn collected(&mut self, t: TemplateId, e: ElemId, component_type: ComponentType) -> Collected {
        let key = (t, e);
        if let Some(found) = self.collects.get(&key) {
            return found.clone();
        }
        // One that gathers from itself, or through another, is found as it
        // is reached again ([`Self::check_collects`]).
        if let Some(k) = self.gathering.iter().position(|&on| on == key) {
            if self.collect_loop.is_empty() {
                self.collect_loop = self.gathering[k..].to_vec();
            }
            return Collected::default();
        }
        self.gathering.push(key);
        let found = self.collected_uncached(t, e, component_type);
        self.gathering.pop();
        self.collects.insert(key, found.clone());
        found
    }

    fn collected_uncached(
        &mut self,
        t: TemplateId,
        e: ElemId,
        component_type: ComponentType,
    ) -> Collected {
        let mut out = Vec::new();
        let mut varies = false;
        let Some(from) = self.seal.view(t).plan(e).from else {
            return (out, varies);
        };
        let Target { at, .. } = self.walk(t, from);
        let mut seen = HashSet::default();
        let roots: Vec<(TemplateId, Option<ElemId>, bool)> = match at {
            Walk::Elems(es) => es.into_iter().map(|(t, e)| (t, Some(e), false)).collect(),
            Walk::Scope(ts) => ts.into_iter().map(|t| (t, None, true)).collect(),
            Walk::Points(_) | Walk::Missing => Vec::new(),
        };
        let mut rows = false;
        for (rt, re, in_repeat) in roots {
            self.gather(
                rt,
                re,
                component_type,
                in_repeat,
                &mut out,
                &mut varies,
                &mut rows,
                &mut seen,
            );
        }
        if rows {
            self.math_rows.insert((t, e));
        }
        (out, varies)
    }

    /// `collected`'s walk under element `e` of template `t` (the template's
    /// own children when `e` is None).
    #[allow(clippy::too_many_arguments)]
    fn gather(
        &mut self,
        t: TemplateId,
        e: Option<ElemId>,
        component_type: ComponentType,
        in_repeat: bool,
        out: &mut Vec<(TemplateId, ElemId)>,
        varies: &mut bool,
        rows: &mut bool,
        seen: &mut HashSet<(TemplateId, ElemId)>,
    ) {
        // What a collect gathers from itself a repeat, a choice or another
        // collect (`from="$r"`): its body, as one found inside it.
        if let Some(e) = e
            && !matches!(self.seal.view(t).row(e).body, Body::Plain)
        {
            self.gather_body(t, e, component_type, in_repeat, out, varies, rows, seen);
            return;
        }
        if let Some(e) = e
            && !seen.insert((t, e))
        {
            return;
        }
        let tpl = self.seal.view(t);
        let children = match e {
            Some(e) => &tpl.row(e).children,
            None => &tpl.children,
        };
        for child in children {
            match child {
                Child::Elem(k) => {
                    let k = *k;
                    if tpl.is_box(k) {
                        continue;
                    }
                    let row = tpl.row(k);
                    if row.component_type == component_type {
                        out.push((t, k));
                        *varies |= in_repeat;
                        continue;
                    }
                    if row.component_type.owns_its_vertices() {
                        continue;
                    }
                    if row.component_type.gathered_by(component_type) {
                        // A number a collect of maths gathers, or a value a
                        // tag computes: a `<math>` the build makes.
                        *rows = true;
                        *varies |= in_repeat;
                        continue;
                    }
                    *rows |= row.component_type.rows_gathered_as_math(component_type)
                        && (row.children.is_empty()
                            || row.children.iter().any(|c| {
                                !matches!(c, Child::Elem(x)
                                    if tpl.row(*x).component_type == component_type)
                            }));
                    self.gather_body(t, k, component_type, in_repeat, out, varies, rows, seen);
                }
                // A `$ref` child is a copy of what it names when that is a
                // component of the type, with the original's ports.
                Child::Macro(id) => {
                    // A property or an entry of what it names (`$m.value`)
                    // is no element: a value, gathered as a math where it
                    // shows as one.
                    if let RefChildPlan::Ref(p) = tpl.tables.ref_child_plans[id.index()]
                        && let plan = &self.seal.ar.refs[p.index()]
                        && (plan.prop.is_some() || !plan.entries.is_empty())
                    {
                        *rows |= Role::MathValue.ty().gathered_by(component_type);
                        *varies |= in_repeat;
                    }
                    if let RefChildPlan::Ref(p) = tpl.tables.ref_child_plans[id.index()]
                        && self.seal.ar.refs[p.index()].prop.is_none()
                        && let Walk::Elems(es) = self.walk(t, p).at
                    {
                        for (ct, ce) in es {
                            if self.row(ct, ce).component_type == component_type {
                                out.push((ct, ce));
                                *varies |= in_repeat;
                            }
                            let ty = self.row(ct, ce).component_type;
                            *rows |= ty != component_type && ty.gathered_by(component_type)
                                || ty.rows_gathered_as_math(component_type);
                        }
                    }
                }
                Child::Text(_) => {}
            }
        }
    }

    /// [`Self::gather`] of what element `k` of template `t`, no item
    /// itself, holds: its iterations, its cases, what it gathered, or its
    /// children.
    #[allow(clippy::too_many_arguments)]
    fn gather_body(
        &mut self,
        t: TemplateId,
        k: ElemId,
        component_type: ComponentType,
        in_repeat: bool,
        out: &mut Vec<(TemplateId, ElemId)>,
        varies: &mut bool,
        rows: &mut bool,
        seen: &mut HashSet<(TemplateId, ElemId)>,
    ) {
        let row = self.seal.view(t).row(k);
        match row.body {
            Body::Repeat { template } => {
                // A `<p>` the build makes for each paragraph, as many as its
                // count (#5507).
                *varies |= row
                    .component_type
                    .writes_gathered_paragraphs(component_type);
                self.gather(
                    template,
                    None,
                    component_type,
                    true,
                    out,
                    varies,
                    rows,
                    seen,
                );
            }
            Body::Choice(cid) => {
                // What a case holds is gathered while it is
                // shown (#3848).
                let def = &self.seal.choices[cid.index()];
                let varying = in_repeat || def.reactive;
                for &b in &def.branches {
                    self.gather(b, None, component_type, varying, out, varies, rows, seen);
                }
            }
            Body::Collect {
                component_type: ct, ..
            } => {
                // Its children are copies of what it gathered.
                if ct == component_type && seen.insert((t, k)) {
                    let (items, v) = self.collected(t, k, ct);
                    *varies |= v;
                    *rows |= self.math_rows.contains(&(t, k));
                    out.extend(items);
                }
            }
            Body::Plain if row.component_type.collected_through() => {
                self.gather(
                    t,
                    Some(k),
                    component_type,
                    in_repeat,
                    out,
                    varies,
                    rows,
                    seen,
                );
            }
            Body::Plain => {}
        }
    }

    /// No collect gathers from itself (`<collect name="c" from="$c"/>`, one
    /// in the group or the repeat it gathers from), nor through another: a
    /// loop, whose items would hold themselves, marked at each `from`
    /// written on it and boxing the collects (NAMES-1.7).
    fn check_collects(&mut self) -> std::result::Result<(), Failure> {
        for t in self.seal.template_ids() {
            for e in ElemId::below(self.seal.view(t).elems.len()) {
                let tpl = self.seal.view(t);
                let Body::Collect { component_type, .. } = tpl.row(e).body else {
                    continue;
                };
                if tpl.is_box(e) {
                    continue;
                }
                self.collected(t, e, component_type);
                let on = std::mem::take(&mut self.collect_loop);
                let Some(&(lt, le)) = on.first() else {
                    continue;
                };
                let mut marks = Vec::new();
                for &(t, e) in &on {
                    if let Some(from) = self.seal.view(t).plan(e).from {
                        marks.push(self.seal.ar.refs[from.index()].node);
                    }
                }
                marks.order();
                marks.dedup();
                let nodes = on.iter().map(|&(t, e)| self.row(t, e).node);
                return Err(Failure {
                    error: Error::CycleAt {
                        label: elem_label(self.seal.dast, self.row(lt, le)),
                        marks,
                        boxes: nodes.skip(1).collect(),
                    },
                    node: Some(self.row(lt, le).node),
                });
            }
        }
        Ok(())
    }

    /// Every interface name a reference uses holds one kind of value per
    /// prop in every branch, and so does the one component of every option
    /// a whole pick names.
    fn check_interfaces(&mut self) -> std::result::Result<(), Failure> {
        for (ci, def) in self.seal.choices.iter().enumerate() {
            let (t, e) = def.at;
            if self.seal.view(t).is_box(e) {
                continue;
            }
            let seal = &self.seal.choice_seals[ci];
            for name in &seal.used {
                let Some((component_type, elems)) = seal.iface.get(name) else {
                    continue;
                };
                // A select or conditional standing for one component is
                // each component it may show (CHOICES-1.5).
                let members: Vec<(TemplateId, ElemId)> = def
                    .branches
                    .iter()
                    .copied()
                    .zip(elems.iter().copied())
                    .flat_map(|(b, x)| self.seal.shown_members(b, x))
                    .collect();
                self.members_agree(t, e, *component_type, &members, &format!("'{name}'"))?;
            }
        }
        Ok(())
    }

    /// `members`, the components an interface name or a whole pick stands
    /// for, hold one kind of value per prop: text in every branch or in
    /// none. A math cell and a number join to a math cell.
    fn members_agree(
        &mut self,
        t: TemplateId,
        e: ElemId,
        component_type: ComponentType,
        members: &[(TemplateId, ElemId)],
        what: &str,
    ) -> std::result::Result<(), Failure> {
        // Each member's own count, by its own type (one read by prop name
        // may be of another: a letters `<selectFromSequence>` as a text).
        let n_public = |&(mt, me): &(TemplateId, ElemId)| {
            let own = self.seal.view(mt).row(me).component_type;
            self.seal
                .view(mt)
                .plan(me)
                .n_public(own)
                .unwrap_or(own.prop_defs().len())
        };
        let ty_of = |&(mt, me): &(TemplateId, ElemId)| self.seal.view(mt).row(me).component_type;
        // Members of other types (a choice's cases joined, ADR 0076 §5)
        // are read by prop name.
        let n = if members.iter().all(|m| ty_of(m) == component_type) {
            members.iter().map(n_public).max().unwrap_or(0)
        } else {
            component_type.prop_defs().len()
        };
        // A list's cells sit where its length puts them, another in each
        // branch where the lengths differ.
        // A selection of one read as its value is no list.
        let shape = |m: &(TemplateId, ElemId)| {
            if ty_of(m) == component_type {
                self.seal.view(m.0).plan(m.1).shape(component_type)
            } else {
                component_type.shape()
            }
        };
        let whole = members
            .iter()
            .max_by_key(|m| n_public(m))
            .map(shape)
            .unwrap_or_else(|| component_type.shape());
        let ports: Vec<Vec<Option<usize>>> = (0..n)
            .map(|pi| {
                members
                    .iter()
                    .map(|m| {
                        if ty_of(m) == component_type {
                            let n_m = n_public(m);
                            return match whole.same_cell(n, pi, shape(m), n_m) {
                                SameCell::At(q) => Some(q).filter(|&q| q < n_m),
                                SameCell::Past | SameCell::PastHidden | SameCell::Is(_) => None,
                            };
                        }
                        component_type
                            .stand_in_prop(ty_of(m), pi)
                            .filter(|&q| q < n_public(m))
                    })
                    .collect()
            })
            .collect();
        for (pi, at) in ports.iter().enumerate() {
            // A member whose type has no such prop holds the missing
            // value there, which is of any kind (a number's `text` beside
            // a math's, #2987).
            let kinds: Vec<PortType> = members
                .iter()
                .zip(at)
                .filter_map(|(m, q)| q.map(|q| self.port(m.0, m.1, q)))
                .collect();
            let text = kinds.iter().filter(|&&k| k == PortType::Text).count();
            if text != 0 && text != kinds.len() {
                return Err(self.fail(
                    t,
                    e,
                    LegacyCheck::InterfaceKinds {
                        what: what.into(),
                        prop: component_type
                            .prop_name(n, pi)
                            .unwrap_or_default()
                            .to_string(),
                    },
                ));
            }
        }
        Ok(())
    }
}

/// What a collect gathers ([`Types::collected`]): the elements, and whether
/// any sits in a repeat's body.
type Collected = (Vec<(TemplateId, ElemId)>, bool);

/// The author diagnostics this pass still raises: a closed list.
///
/// The pass is an analysis (representation selection, ADR 0105 §1), and an
/// analysis raises no author diagnostic (ADR 0105 §2). Each of these is a
/// check that reads how a value is held where it should read what the
/// value is, and belongs to the typing stage (ADR 0076 §8; ADR 0105, "What
/// does not hold the rule yet"). **Do not add to this list.** A new rule
/// about what an author may write is a check on the written form
/// (`components/types.rs`, `compile/read/types.rs`,
/// `compile/read/written.rs`); what this pass finds that no check refused
/// is a bug in the core, an [`Error::Internal`].
enum LegacyCheck {
    /// A reference held as text, read by an operator or aliased into a
    /// port its type shows as a number or a boolean.
    TextAsNumber(String),
    /// A reference of several cells inside math, one of them held as text.
    TextInMath(String),
    /// A reference inside math whose candidates have different shapes.
    MixedShapes(String),
    /// A reference inside math lowered to numbers that names several cells.
    LeafCells(String),
    /// A reference a prop reads as `expected` cells (a point's coordinates,
    /// at least two) that names `got`.
    Cells {
        /// The type of the element that reads it.
        component_type: ComponentType,
        /// The prop that reads it.
        prop: String,
        /// How many cells the prop reads.
        expected: usize,
        /// How many the reference names.
        got: usize,
    },
    /// An interface name, or a whole pick, held as text in some branches
    /// and not in others.
    InterfaceKinds {
        /// The name, quoted, or the pick.
        what: String,
        /// The prop that differs.
        prop: String,
    },
}

impl LegacyCheck {
    /// The author's error for it.
    fn into_error(self) -> Error {
        match self {
            LegacyCheck::TextAsNumber(display) => {
                Error::Unsupported(format!("a text value (${display}) used as a number"))
            }
            LegacyCheck::TextInMath(display) => Error::UnsupportedFor {
                reason: "textInMath",
                message: format!("a text value (${display}) inside math"),
            },
            LegacyCheck::MixedShapes(display) => Error::BadMath {
                text: display,
                reason: crate::error::MIXED_SHAPES.into(),
            },
            LegacyCheck::LeafCells(display) => Error::BadMath {
                text: display,
                reason: crate::error::NOT_ONE_CELL.into(),
            },
            LegacyCheck::Cells {
                component_type,
                prop,
                expected,
                got,
            } => Error::ArityMismatch {
                component_type: component_type.tag().into(),
                prop,
                expected,
                got,
            },
            LegacyCheck::InterfaceKinds { what, prop } => Error::Unsupported(format!(
                "{what} holds a different kind of value (number, text or math) in different branches: its '{prop}' must be the same kind in each"
            )),
        }
    }
}

/// What a reference's shape is checked for.
#[derive(Clone, Copy)]
enum ArityOf {
    /// The prop at this port of the element reads it as one cell.
    Prop(usize),
    /// A point's coordinates.
    Coords,
    /// A leaf inside math.
    MathLeaf,
}

/// The cells a reference names.
struct Cells {
    plan: RefId,
    /// Their types, in order; as many as the most candidate has.
    types: Vec<PortType>,
    /// Each candidate's table port when the reference names one.
    at: Vec<(TemplateId, ElemId, usize)>,
    /// Whether every build is sure to land on a component.
    lands: bool,
    /// Whether every candidate's cell count is known to the compile.
    known: bool,
    /// How the cells sit in an expression, as one value of several (ADR
    /// 0089): a tuple, or a list of entries; `None` for one cell.
    shape: Option<LeafShape>,
    /// Whether the candidates say different shapes.
    mixed: bool,
}

impl Cells {
    /// One more candidate's shape.
    fn join_shape(&mut self, shape: Option<LeafShape>, first: bool) {
        if first {
            self.shape = shape;
        } else if self.shape != shape {
            self.mixed = true;
        }
    }
}

/// How the cells `sel` names sit in an expression (ADR 0089), on an
/// element of list shape `shape` whose entries are `width` cells: a
/// point's coordinates (`Parts`) and an entry of more than one cell a
/// tuple, a list's points or values a list of entries `width` cells each
/// (a named sequence's, its own: ADR 0091); one cell none.
fn sel_shape(sel: PropSel, width: usize, shape: ListShape) -> Option<LeafShape> {
    match sel {
        PropSel::At(PropAt::Position(_) | PropAt::Coord(..)) => None,
        // A table's points whole (a segment's `endpoints`).
        PropSel::TableList => Some(LeafShape::List {
            width: 2,
            bracket: Bracketed::None,
        }),
        PropSel::At(PropAt::Item(_)) => {
            (width > 1).then_some(LeafShape::Tuple { len: byte(width) })
        }
        // A capped list read whole is its live entries (ADR 0041).
        PropSel::At(PropAt::List) if shape.capped() => Some(LeafShape::Live {
            width: byte(width),
            bracket: Bracketed::None,
        }),
        PropSel::At(PropAt::List) => Some(LeafShape::List {
            width: byte(width),
            bracket: Bracketed::None,
        }),
        // So is a named sequence of a live length of its own
        // (`$ci.selectedIndices`, #3691).
        PropSel::At(PropAt::Sequence(s))
            if matches!(shape.live_of(sel), Some(crate::components::Live::Prop(_))) =>
        {
            Some(LeafShape::Live {
                width: byte(shape.sequence_width(s)),
                bracket: Bracketed::None,
            })
        }
        PropSel::At(PropAt::Sequence(s)) => Some(LeafShape::List {
            width: byte(shape.sequence_width(s)),
            bracket: Bracketed::None,
        }),
        // A point's `xs` is a list of its coordinates (#2989).
        PropSel::Parts { list: true, .. } => Some(LeafShape::List {
            width: 1,
            bracket: Bracketed::None,
        }),
        PropSel::Parts { len, .. } => Some(LeafShape::Tuple { len }),
        PropSel::Derived { .. } => None,
    }
}

/// How many cells `sel` is on an element of list shape `shape` whose
/// entries are `width` cells, given how many points its list holds (`None`
/// when only a build knows).
fn sel_len(sel: PropSel, width: usize, shape: ListShape, n_points: Option<usize>) -> Option<usize> {
    Some(match sel {
        PropSel::At(PropAt::Position(_)) | PropSel::At(PropAt::Coord(..)) => 1,
        PropSel::At(PropAt::Item(_)) => width,
        PropSel::At(PropAt::List) => width * n_points?,
        PropSel::At(PropAt::Sequence(s)) => shape.sequence_width(s) * n_points?,
        PropSel::Parts { len, .. } => len as usize,
        PropSel::Derived { .. } => 1,
        // Its type's table says (`ref_cells`).
        PropSel::TableList => 0,
    })
}

/// Whether expression `id` is, or has among an operator's operands, math
/// text with no reference that is no number as written (`pi/2`, `6/2`,
/// `sqrt(2)`; ADR 0043): math the current core keeps as written, so a
/// `<math>` of it, or an operator over it, is symbolic. A number literal
/// (`3`, `-2.5`) is not, and text with a reference is decided by its
/// leaves.
pub(in crate::compile) fn written_math(ar: &Arenas, dast: &Dast, id: ExprId) -> bool {
    if let Expr::Operator(args) = ar.arena.get(id) {
        return args.iter().any(|&a| written_math(ar, dast, a));
    }
    let mut leaves = Vec::new();
    ar.arena.cell_leaves(id, &mut leaves);
    if !leaves.is_empty() {
        return false;
    }
    ar.sym_text
        .get(&id)
        .is_some_and(|text| !is_number_literal(text.spell(dast).trim()))
}

/// Whether `text` is a finite number as written: a sign, digits and a
/// point, as the engine reads a number (`number_as_math`), and nothing
/// else.
fn is_number_literal(text: &str) -> bool {
    crate::compile::ir::expr::number_as_math(text).is_some_and(f64::is_finite)
}
