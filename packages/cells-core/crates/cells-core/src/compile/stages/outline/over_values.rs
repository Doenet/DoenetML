//! Outlining, a list over a math value (ADR 0063): a `<mathList>`,
//! `<numberList>` or `<pointList>` whose content is one reference is
//! settled once every name is in the table, by the type of what the
//! reference names: over a math value (a math's or a math input's, a
//! prop holding an expression, an entry inside one) it is a list whose
//! count follows the value, a repeat-like type of its own; over anything
//! else (another list) it stays the static list it is.

use super::Outlining;
use crate::compile::*;

/// The type a list of type `ty` written as a whole has: a list of texts or
/// booleans holds what is written, a text (#4107), any other a math value.
/// None for a type no list written whole has.
fn whole_type(ty: ComponentType) -> Option<ComponentType> {
    if ty == Role::TextValues.ty() || ty == Role::WrittenTexts.ty() {
        Some(Role::WrittenTexts.ty())
    } else if ty == Role::BooleanValues.ty() || ty == Role::WrittenBooleans.ty() {
        Some(Role::WrittenBooleans.ty())
    } else {
        ty.over_value()
    }
}

/// The typed list that capped list `ty` is the capped one of, or `ty`.
fn uncapped_or(ty: ComponentType) -> ComponentType {
    crate::components::values::list::uncapped_of(ty).unwrap_or(ty)
}

/// A piece of a list of points that is one point or vector: a reference
/// to it, or the element written in the list.
#[derive(Clone, Copy)]
enum Piece {
    Ref(NodeId),
    Elem(ElemId),
}

/// Whether `ty` is a list over a value, one written whole.
pub(in crate::compile) fn is_whole(ty: ComponentType) -> bool {
    crate::components::values::over_value::is_over_value(ty)
        || ty == Role::WrittenTexts.ty()
        || ty == Role::WrittenBooleans.ty()
}

/// Whether attribute `name` of a list is one a list over a value reads. A
/// `<list>`'s `type` says what it settled as; a list over a value reads
/// `maxNumber` too (ACTIONS-1.4), and passes its `styleNumber` to its items
/// (CORE-REQUESTS row 192), as its display settings (LISTS-1.5).
fn over_value_reads(name: &str) -> bool {
    matches!(
        name,
        "name" | "type" | "maxNumber" | "styleNumber" | "hide" | "asList"
    ) || crate::document::DISPLAY_SETTINGS.contains(&name)
}

/// Whether a list of type `over` can be over the value a list of type
/// `held` is over: both over a math, both over a text of one kind, one of
/// maths over a text (the expressions its items write), or one of texts
/// over a math (REFERENCES-2.2).
fn same_whole(held: ComponentType, over: ComponentType) -> bool {
    use crate::components::values::over_value::is_over_value;
    let text = Role::WrittenTexts.ty();
    held == over || (is_over_value(held) || held == text) && (is_over_value(over) || over == text)
}

/// Outlining, a list over a math value: reads the name table and the type
/// of what the one reference names, and writes the element's type and its
/// body.
impl Outlining<'_> {
    /// Whether element `e` of template `t`, of a type with an
    /// [`over_value`](ComponentType::over_value) type, reads as one
    /// reference alone: an `extend` and no children, or no `extend` and one
    /// reference or element among its children, and no attribute beside that
    /// a list over a value does not read.
    /// Such an element is settled once names resolve.
    pub(super) fn may_be_over_value(&self, el: NodeId, component_type: ComponentType) -> bool {
        if whole_type(uncapped_or(component_type)).is_none() {
            return false;
        }
        let d = self.dast;
        let mut extend = false;
        for a in d.attrs(el) {
            match d.attr_name(a) {
                n if over_value_reads(n) => {}
                n if crate::dast::is_extend_attr(n) => extend = true,
                _ => return false,
            }
        }
        let mut macros = 0;
        for &n in d.children(el) {
            match d.kind(n) {
                // One list or select written in it is read as a reference
                // to it is.
                NodeKind::Macro | NodeKind::Element => macros += 1,
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                _ => return false,
            }
        }
        if extend { macros == 0 } else { macros == 1 }
    }

    /// Each list outlining found that reads as one reference
    /// ([`may_be_over_value`](Self::may_be_over_value)), made a list over
    /// a math value when what the reference names is one: its type the
    /// one its type declares, and a body with its item, as a repeat-like
    /// type's (ADR 0041, step 4). The read of the referent's type is
    /// recorded, so a box it names boxes the list (ADR 0032).
    pub(super) fn settle_over_values(&mut self) {
        self.settle_written_maths();
        let mut settled = self.settle_written_lists();
        // One may extend another written after it, and one of a shape's
        // points take its dimension from one, so until none settles.
        let mut left = std::mem::take(&mut self.over_values);
        let mut joins = self.lists_of_several();
        loop {
            let before = settled.len();
            let spatial = self.settle_spatial_point_lists(&settled);
            let none = spatial.is_empty();
            settled.extend(spatial);
            joins.retain(|&(t, e)| {
                let made = !settled.contains(&(t, e)) && self.settle_joined(t, e);
                if made {
                    settled.insert((t, e));
                }
                !made
            });
            left.retain(|&(t, e)| {
                let made = self.settle_held_copy(t, e) || self.settle_over_value(t, e);
                if made {
                    settled.insert((t, e));
                }
                !made
            });
            // The clones a container copy holds of them, which a list
            // written beside one may name in turn: what an adder adds, made
            // again in the copy (#5602).
            self.hold_clones_of_lists(&mut settled);
            self.settle_clones(&mut settled);
            self.link_clones_of_lists(&mut settled);
            if none && settled.len() == before {
                break;
            }
        }
        // A row linked to a list settled so (a linked rebuild's, ADR
        // 0128) is that list again: of its type, over its value (#5178).
        let mut linked: Vec<_> = (self.work.clones.linked.iter())
            .filter(|&(_, x)| settled.contains(x))
            .map(|(&y, &x)| (y, x))
            .collect();
        linked.order_by_key(|&((t, e), _)| (t.index(), e.index()));
        for ((t, e), (xt, x)) in linked {
            let over = self.outlined(xt).elems[x.index()].component_type;
            if self.outlined(t).elems[e.index()].component_type != over {
                self.make_list_over(t, e, over);
            }
        }
        if !settled.is_empty() {
            self.retype_extended_props();
            self.restep_extended_entries();
        }
        // A container copy holding a clone of one (`<section
        // extend="$s"/>`) is refused, as one holding a repeat is: a
        // repeat-like element no clone stands for (ADR 0041, step 4), its
        // count keyed by a node a clone has none of. The clones are made
        // before the settling, so the copy is boxed here. One settled
        // just above is a list of its own.
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let el = &self.outlined(t).elems[e.index()];
                let Some(ep) = el.extend.filter(|_| el.cloned) else {
                    continue;
                };
                let plan = &self.ar.refs[ep.index()];
                let [Step::Elem(c)] = plan.steps[..] else {
                    continue;
                };
                if plan.hops != 0
                    || plan.prop.is_some()
                    || !settled.contains(&(t, c))
                    || settled.contains(&(t, e))
                {
                    continue;
                }
                let tag = self.outlined(t).elems[c.index()].component_type.tag();
                // The copy: the nearest element around the clone that is
                // no clone.
                let mut copy = e;
                while self.outlined(t).elems[copy.index()].cloned {
                    let up = self.outlined(t).elems[copy.index()].name_scope;
                    if up == ROOT_SCOPE || up == copy {
                        break;
                    }
                    copy = up;
                }
                if self.tables[t.index()].is_box(copy) {
                    continue;
                }
                self.boxes.box_in_place(
                    &self.settled.templates,
                    &mut self.tables,
                    t,
                    copy,
                    Error::UncopyableType(format!(
                        "{tag} over a math value inside a copied container"
                    )),
                );
            }
        }
    }

    /// Settle each clone an extended container holds of a list in `settled`
    /// that [`Self::settle_clones`] leaves, one of its own text or of
    /// components: a list over that list's value, which a write to either
    /// changes (COPIES-1.1, #5602). Each joins `settled`.
    fn link_clones_of_lists(&mut self, settled: &mut HashSet<(TemplateId, ElemId)>) {
        loop {
            let mut found = Vec::new();
            for t in (0..self.settled.templates.len()).map(TemplateId::from_index) {
                for e in ElemId::below(self.outlined(t).elems.len()) {
                    let el = &self.outlined(t).elems[e.index()];
                    if let Some(ep) = el.extend.filter(|_| el.cloned && !el.copy.unlinked())
                        && !settled.contains(&(t, e))
                        && !self.tables[t.index()].is_box(e)
                        && let Some((rt, c)) = self.rd().made_from(&self.ar, t, ep)
                        && settled.contains(&(rt, c))
                    {
                        let over = self.outlined(rt).elems[c.index()].component_type;
                        if is_whole(over) {
                            found.push((t, e, ep, over));
                        }
                    }
                }
            }
            if found.is_empty() {
                return;
            }
            for (t, e, ep, over) in found {
                settled.insert((t, e));
                crate::compile::read::record_read(&mut self.work.reads, t, e, ep);
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.cloned = false;
                el.extend = None;
                self.work.clones.of.remove(&(t, e));
                self.settled.linked_lists.insert((t, e), ep);
                self.make_over_value(t, e, over);
            }
        }
    }

    /// Settle again each clone a container copy holds of a list in
    /// `settled` whose content is a reference: read from the DoenetML of
    /// the list it is a clone of, by what the reference names where the
    /// clone stands, as a cloned collect is (#3868). Each settled joins
    /// `settled`, as a clone of it can be next.
    fn settle_clones(&mut self, settled: &mut HashSet<(TemplateId, ElemId)>) {
        loop {
            let mut clones = Vec::new();
            for t in (0..self.settled.templates.len()).map(TemplateId::from_index) {
                for (ei, el) in self.outlined(t).elems.iter().enumerate() {
                    let e = ElemId::from_index(ei);
                    let Some(ep) = el.extend.filter(|_| el.cloned) else {
                        continue;
                    };
                    let plan = &self.ar.refs[ep.index()];
                    if let ([Step::Elem(c)], 0, None) = (&plan.steps[..], plan.hops, plan.prop)
                        && settled.contains(&(t, *c))
                        && !settled.contains(&(t, e))
                    {
                        clones.push((t, e, *c));
                    }
                }
            }
            let before = settled.len();
            for (t, e, c) in clones {
                let source = self.source_node(t, c);
                let root = self.work.clones.of.get(&(t, e)).map(|&(_, root)| root);
                let Some(root) = root.filter(|_| source != NodeId::NONE) else {
                    continue;
                };
                let was = self.outlined(t).elems[e.index()].clone();
                self.outlined_mut(t).elems[e.index()].set_source(source);
                if self.settle_over_value(t, e) {
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.cloned = false;
                    self.work.clones.of.remove(&(t, e));
                    self.work.clones.rebuilt.insert((t, e), root);
                    settled.insert((t, e));
                } else {
                    self.outlined_mut(t).elems[e.index()] = was;
                }
            }
            if settled.len() == before {
                break;
            }
        }
    }

    /// Each `<indexOf>` or `<searchSorted>` whose `target` is one
    /// reference to a list of values, or text of other than one piece,
    /// settled as a list of positions, one per target entry (#3984,
    /// #3005): the current core answers a list target with a list,
    /// whatever its count. The read of the target's type is recorded,
    /// so a box it names boxes the indexOf.
    pub(super) fn settle_index_of_lists(&mut self) {
        let d = self.dast;
        let positions = Role::IndexPositions.ty();
        for ti in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(ti);
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let el = &self.outlined(t).elems[e.index()];
                let node = if el.source() != NodeId::NONE {
                    el.source()
                } else {
                    el.node
                };
                if node == NodeId::NONE
                    || d.kind(node) != NodeKind::Element
                    || !matches!(d.str(node), "indexOf" | "searchSorted")
                    || self.tables[t.index()].is_box(e)
                {
                    continue;
                }
                let name_scope = el.name_scope;
                let Some(a) = d.attr_peek(el.attr_node(d, "target"), "target") else {
                    continue;
                };
                // Written as text: a list when it is several pieces, or
                // none (`target="3 1"`, `target=""`); one piece is one
                // target, one value.
                if let Some(text) = self.rd().attr_text(a) {
                    if text.split_whitespace().count() != 1 {
                        let el = &mut self.outlined_mut(t).elems[e.index()];
                        el.component_type = positions;
                        el.planned_as = positions;
                    }
                    continue;
                }
                // Text and references, of other than one piece
                // (`target="y $e"`): a list, a reference one piece, joined
                // to text written against it (#1965).
                let pieces = d
                    .attr_children(a)
                    .iter()
                    .map(|&n| match d.kind(n) {
                        NodeKind::Text => d.str(n).to_string(),
                        _ => "@".to_string(),
                    })
                    .collect::<String>()
                    .split_whitespace()
                    .count();
                if pieces > 1 {
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.component_type = positions;
                    el.planned_as = positions;
                    continue;
                }
                let Some(m) = self.rd().single_macro(a) else {
                    continue;
                };
                let rd = Reader::new(self.dast, &self.settled);
                let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, name_scope, m) else {
                    continue;
                };
                // The values a choice input of several has chosen, by their
                // name or its own (#3984).
                if self.rd().live_sequence(&self.ar, t, p).is_some() {
                    crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.component_type = positions;
                    el.planned_as = positions;
                    continue;
                }
                let plan = &self.ar.refs[p.index()];
                // One in an iteration or a case too (`$r[2].q`, `$cc.l`,
                // #5359), read through its path.
                let reached = |s: &Step| {
                    matches!(
                        s,
                        Step::Elem(_)
                            | Step::Iter(_)
                            | Step::Iface(..)
                            | Step::Item(Collection::Picks, _)
                    )
                };
                if plan.prop.is_some()
                    || !plan.entries.is_empty()
                    || !plan.steps.iter().all(reached)
                {
                    continue;
                }
                let whole = matches!(plan.steps.last(), Some(Step::Elem(_)));
                let Ok((read, Some((rt, x)))) = self.rd().ref_target(&self.ar, t, p) else {
                    continue;
                };
                // What a name in a case or a pick reads is no element of its
                // own: `x` is the choice.
                let ty = match read {
                    Some(ty) if !whole => ty,
                    _ => self.outlined(rt).elems[x.index()].component_type,
                };
                // A list of values, or a repeat (a structural sequence
                // among them) or a collect, whose items are a capped list
                // of targets (ADR 0129, amended).
                let collection = whole
                    && matches!(
                        self.outlined(rt).elems[x.index()].body,
                        Body::Repeat { .. } | Body::Collect { .. }
                    );
                // A sampler or a selection that draws one is one value.
                let one = ty.list_entry().is_none() || ty.lists_items();
                if !collection && one && !self.rd().is_list_input(&self.ar, rt, x)
                    || self.rd().draws_one(&self.ar, t, p)
                    || self.rd().draws_one_within(&self.ar, p, (rt, x))
                {
                    continue;
                }
                crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.component_type = positions;
                el.planned_as = positions;
            }
        }
        while self.settle_made_of_positions(positions) {}
    }

    /// Each `<indexOf>` or `<searchSorted>` that writes no `target` of its
    /// own and extends or copies one of its own tag settled as `positions`,
    /// settled as one too: the same component again (REFERENCES-1.9,
    /// COPIES-1.1, #5358). True when one was.
    fn settle_made_of_positions(&mut self, positions: ComponentType) -> bool {
        let d = self.dast;
        let mut settled = false;
        for t in (0..self.settled.templates.len()).map(TemplateId::from_index) {
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let el = &self.outlined(t).elems[e.index()];
                let node = el.node;
                if node == NodeId::NONE
                    || el.component_type == positions
                    || !matches!(d.str(node), "indexOf" | "searchSorted")
                    || d.attr_peek(node, "target").is_some()
                    || self.tables[t.index()].is_box(e)
                {
                    continue;
                }
                let of = ["extend", "copy"]
                    .iter()
                    .find_map(|a| d.attr_peek(node, a))
                    .and_then(|a| self.rd().single_macro(a));
                let (Some(m), scope) = (of, el.name_scope) else {
                    continue;
                };
                let n = self.ar.refs.len();
                let named = Reader::new(self.dast, &self.settled)
                    .plan_ref_naming(&mut self.ar, t, scope, m)
                    .ok()
                    .filter(|p| {
                        let plan = &self.ar.refs[p.index()];
                        plan.prop.is_none() && plan.entries.is_empty()
                    })
                    .and_then(|p| self.rd().ref_target(&self.ar, t, p).ok()?.1);
                self.ar.truncate_refs(n);
                let same = named.is_some_and(|(rt, r)| {
                    self.outlined(rt).elems[r.index()].component_type == positions && {
                        let source = self.source_node(rt, r);
                        source != NodeId::NONE && d.str(source) == d.str(node)
                    }
                });
                if same {
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.component_type = positions;
                    el.planned_as = positions;
                    settled = true;
                }
            }
        }
        settled
    }

    /// An extend planned before the lists were settled names a prop of
    /// the type its referent had then (`<number extend="$w.numItems"/>` of
    /// a `<list>` settled over a math value): the prop of that name on the
    /// type it has now, which the build reaches.
    fn retype_extended_props(&mut self) {
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let Some(p) = self.outlined(t).elems[e.index()].extend else {
                    continue;
                };
                let Some(rp) = self.ar.refs[p.index()].prop else {
                    continue;
                };
                let rd = Reader::new(self.dast, &self.settled);
                let Ok(Some(ty)) = rd.ref_target_type(&self.ar, t, p) else {
                    continue;
                };
                if ty == rp.of || !ty.is_over_value() {
                    continue;
                }
                if let Some(now) = RefProp::named(ty, &rp.name()) {
                    self.ar.refs[p.index()].prop = Some(now);
                }
            }
        }
    }

    /// An extend of an entry, planned before the lists were settled, steps
    /// to one of its list's points (`<point extend="$l[2]"/>`): in a list
    /// settled over a value since, whose entries are a repeat's iterations,
    /// to that iteration's item, as a reference planned now steps. The
    /// template graph makes one iteration for them all, so a step to a
    /// second point there would find none.
    fn restep_extended_entries(&mut self) {
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let Some(p) = self.outlined(t).elems[e.index()].extend else {
                    continue;
                };
                let plan = &self.ar.refs[p.index()];
                let listed = |s: &Step| matches!(s, Step::Item(Collection::ListPoints, _));
                if !plan.steps.iter().any(listed) {
                    continue;
                }
                let mut cur = Some(self.rd().template_up(t, plan.hops));
                let mut at: Option<ElemId> = None;
                let mut steps = Vec::with_capacity(plan.steps.len() + 1);
                for step in &plan.steps {
                    let body = cur
                        .zip(at)
                        .map(|(c, x)| &self.outlined(c).elems[x.index()].body);
                    match (step, body) {
                        (Step::Elem(x), _) => {
                            at = Some(*x);
                            steps.push(step.clone());
                        }
                        (Step::Iter(_), Some(&Body::Repeat { template })) => {
                            (cur, at) = (Some(template), None);
                            steps.push(step.clone());
                        }
                        (
                            Step::Item(Collection::ListPoints, ip),
                            Some(&Body::Repeat { template }),
                        ) => {
                            let item = ElemId::from_index(0);
                            (cur, at) = (Some(template), Some(item));
                            steps.extend([Step::Iter(ip.clone()), Step::Elem(item)]);
                        }
                        // Any other step ends what is followed here.
                        _ => {
                            (cur, at) = (None, None);
                            steps.push(step.clone());
                        }
                    }
                }
                self.ar.refs[p.index()].steps = steps;
            }
        }
    }

    /// Each list of points of its own literal pieces with a piece of other
    /// than two entries (`<list type="point">(1,2,3) (4,5,6)</list>`,
    /// #2989, ADR 0137 amended): a list over a value of its own, so each
    /// entry keeps its own dimension, which a list of points of two cells
    /// each could not. So is one of such pieces and references to points or
    /// vectors, one of either of another dimension or of as many as a value
    /// gives (`$P (1,2)`). Returns the lists made so.
    fn settle_spatial_point_lists(
        &mut self,
        made: &HashSet<(TemplateId, ElemId)>,
    ) -> HashSet<(TemplateId, ElemId)> {
        let d = self.dast;
        let mut lists = Vec::new();
        for ti in 0..self.settled.templates.len() {
            for ei in 0..self.outlined(TemplateId::from_index(ti)).elems.len() {
                let (t, x) = (TemplateId::from_index(ti), ElemId::from_index(ei));
                if made.contains(&(t, x)) || self.tables[t.index()].is_box(x) {
                    continue;
                }
                let el = &self.outlined(t).elems[x.index()];
                let Some(over) = el.component_type.over_value() else {
                    continue;
                };
                // A copy (unlinked) holds its source's entries before the
                // pieces written in it (LISTS-2.10, #4971).
                if !el.component_type.lists_points()
                    || (el.extend.is_some() && !el.copy.unlinked())
                    || el.node == NodeId::NONE
                    || !d.attrs(el.node).all(|a| {
                        matches!(
                            d.attr_name(a),
                            "name" | "type" | "asList" | "maxNumber" | "copy"
                        )
                    })
                {
                    continue;
                }
                let scope = el.name_scope;
                let kids = d.children(el.node);
                if kids.is_empty()
                    || !kids.iter().all(|&n| {
                        matches!(
                            d.kind(n),
                            NodeKind::Text | NodeKind::Macro | NodeKind::Element
                        )
                    })
                {
                    continue;
                }
                // Each element child, a point or a vector (`<point>(7,8,9)</point>`),
                // in order: a piece of its own, as a reference to it is.
                let elems: Vec<ElemId> = el
                    .children
                    .iter()
                    .filter_map(|c| match c {
                        Child::Elem(k) => Some(*k),
                        _ => None,
                    })
                    .collect();
                let written = kids
                    .iter()
                    .filter(|&&n| d.kind(n) == NodeKind::Element)
                    .count();
                if elems.len() != written
                    || elems.iter().any(|&k| {
                        // A group of one component is that one (LISTS-2.4).
                        let k = self.rd().stands_in_element(t, k).unwrap_or(k);
                        let ty = self.outlined(t).elems[k.index()].component_type;
                        !matches!(
                            ty.text_kind(),
                            Some(crate::components::TextKind::Coords(..))
                        ) && !piece_coordinate(ty)
                            && !self.sequence_of_numbers(t, k)
                    })
                {
                    continue;
                }
                let elem_of: Vec<(NodeId, ElemId)> = kids
                    .iter()
                    .copied()
                    .filter(|&n| d.kind(n) == NodeKind::Element)
                    .zip(elems)
                    .collect();
                // A reference as a blank name: one alone is a piece of its
                // own, and one inside brackets an entry of that piece.
                const REF: &str = "\u{ff3f}";
                let text: String = kids
                    .iter()
                    .map(|&n| match d.kind(n) {
                        NodeKind::Text => d.str(n),
                        // An element is a piece of its own, with no space
                        // around it written.
                        NodeKind::Element => " \u{ff3f} ",
                        _ => REF,
                    })
                    .collect();
                // An array or a set (`[5,6]`) is no coordinates, which the
                // list's own planner reports, and an angle-bracket tuple
                // (`⟨3,4⟩`) it reads itself: such a list is left to it.
                if text.contains(['[', ']', '{', '}', '⟨', '⟩']) {
                    continue;
                }
                // Brackets that don't match are ignored, with a warning: each
                // piece is a math, as in a list of maths (LISTS-1.6, #4389).
                if !crate::components::values::list::brackets_balance(text.chars()) {
                    lists.push((t, x, over, scope, Vec::new(), true));
                    continue;
                }
                let pieces = crate::components::values::list::split_pieces(&text);
                let mut macros = kids
                    .iter()
                    .copied()
                    .filter(|&n| matches!(d.kind(n), NodeKind::Macro | NodeKind::Element));
                let pieces: Vec<(String, Vec<NodeId>)> = pieces
                    .into_iter()
                    .map(|p| {
                        let held = macros.by_ref().take(p.matches(REF).count()).collect();
                        (p, held)
                    })
                    .collect();
                // The references that are pieces of their own; a piece that
                // holds one inside brackets and is no pair is left to the
                // list's planner, and one that holds it outside them is one
                // coordinate (`$a+1`, #4389).
                let (mut refs, mut planned, mut spatial) = (Vec::new(), false, false);
                for (piece, held) in pieces {
                    // An element child is a piece of its own, or the list is
                    // left to its planner.
                    if piece.trim() != REF && held.iter().any(|&n| d.kind(n) == NodeKind::Element) {
                        planned = true;
                        break;
                    }
                    if piece.trim() == REF {
                        refs.extend(held);
                    } else if crate::compile::tuple_dims(&piece) == Some(2) {
                        planned |= !held.is_empty();
                    } else if !self.is_pair_arithmetic((t, scope), &piece, REF, &held) {
                        planned |= !held.is_empty() && piece.contains(['(', ')']);
                        spatial = true;
                    }
                }
                if planned {
                    continue;
                }
                let refs: Vec<Piece> = refs
                    .into_iter()
                    .map(|n| match elem_of.iter().find(|&&(m, _)| m == n) {
                        Some(&(_, k)) => Piece::Elem(k),
                        None => Piece::Ref(n),
                    })
                    .collect();
                if spatial || !refs.is_empty() {
                    lists.push((t, x, over, scope, refs, spatial));
                }
            }
        }
        let mut out = HashSet::default();
        // One made so may be read by another, written before it.
        loop {
            let mut left = Vec::new();
            let before = out.len();
            for (t, x, over, scope, refs, spatial) in lists {
                // Each reference a point or a vector.
                let dims: Option<Vec<bool>> = refs
                    .iter()
                    .map(|&m| match m {
                        Piece::Ref(m) => self.other_dims(t, scope, m, 0),
                        Piece::Elem(k) => self.elem_other_dims(t, k, 0),
                    })
                    .collect();
                if dims.is_some_and(|dims| spatial || dims.contains(&true)) {
                    self.make_over_value(t, x, over);
                    out.insert((t, x));
                } else {
                    left.push((t, x, over, scope, refs, spatial));
                }
            }
            lists = left;
            if out.len() == before {
                return out;
            }
        }
    }

    /// Whether `piece` of a list of points in `scope` of template `t` is
    /// arithmetic that gives a pair (`(1,2)+(1,1)`, `2$P`); each `mark` in it
    /// stands for the next of the references `held`.
    fn is_pair_arithmetic(
        &mut self,
        (t, scope): (TemplateId, ElemId),
        piece: &str,
        mark: &str,
        held: &[NodeId],
    ) -> bool {
        use crate::compile::ir::expr::{Token, tokenize};
        let rd = Reader::new(self.dast, &self.settled);
        let mut toks = Vec::new();
        for (k, text) in piece.split(mark).enumerate() {
            if let Some(&m) = k.checked_sub(1).and_then(|k| held.get(k)) {
                let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, scope, m) else {
                    return false;
                };
                toks.push(Token::Cell(p));
            }
            if tokenize(text, &mut toks).is_err() {
                return false;
            }
        }
        matches!(rd.vector_point(&mut self.ar, t, &toks), Ok(Some(_)))
    }

    /// Whether reference `m`, written in `scope` of template `t`, names a
    /// point or a vector of other than two coordinates, as far as its
    /// DoenetML tells: one written so, one whose coordinates are one
    /// reference to such a point, or to a math, which holds as many as its
    /// value has. None where it names neither (#2989). `depth` is how many
    /// references led here, which a cycle would not end.
    fn other_dims(&mut self, t: TemplateId, scope: ElemId, m: NodeId, depth: u8) -> Option<bool> {
        let rd = Reader::new(self.dast, &self.settled);
        let p = rd.plan_ref_naming(&mut self.ar, t, scope, m).ok()?;
        // A math is one entry, a point of as many coordinates as its value.
        if self.rd().names_live_math(&self.ar, t, p) {
            return Some(true);
        }
        // A shape's points, or one, which has its points' dimension.
        let rd = Reader::new(self.dast, &self.settled);
        if rd.names_live_shape(&mut self.ar, t, p) {
            return Some(true);
        }
        self.other_dims_of(t, p, depth)
    }

    /// [`other_dims`](Self::other_dims) of the reference planned as `p`.
    fn other_dims_of(&mut self, t: TemplateId, p: RefId, depth: u8) -> Option<bool> {
        const DEEPEST: u8 = 32;
        if depth > DEEPEST {
            return None;
        }
        let plan = self.ar.refs[p.index()].clone();
        if !plan.entries.is_empty() || plan.then.is_some() {
            return None;
        }
        // An entry of a list over a value: as many as its value has.
        if let [Step::Elem(list), Step::Iter(_)]
        | [Step::Elem(list), Step::Iter(_), Step::Elem(_)]
        | [Step::Elem(list), Step::Item(Collection::ListPoints, _)] = plan.steps[..]
        {
            let list = &self.outlined(self.rd().template_up(t, plan.hops)).elems[list.index()];
            let over = crate::components::values::over_value::is_over_value(list.component_type);
            // Of another repeat, its body's one component, known no further.
            return (plan.prop.is_none() && (over || list.component_type.lists_points()))
                .then_some(over);
        }
        let (rt, e) = self.rd().static_target(&self.ar, t, p)?;
        if plan
            .prop
            .is_some_and(|rp| matches!(rp.sel, PropSel::Parts { list: true, .. }))
            || plan
                .prop
                .is_some_and(|rp| rp.sel.parts().len() != crate::limits::MAX_POINT_DIMS)
        {
            return None;
        }
        self.elem_other_dims(rt, e, depth)
    }

    /// Whether element `e` of template `t` is a `<sequence>` of numbers,
    /// not of letters or of maths.
    fn sequence_of_numbers(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        el.component_type.tag() == "sequence"
            && el.extend.is_none()
            && el.node != NodeId::NONE
            && self.dast.attr_peek(el.node, "type").is_none()
            && !self.tables[t.index()].is_box(e)
    }

    /// [`other_dims`](Self::other_dims) of element `e` of template `rt`,
    /// a point or a vector written so or referred to.
    fn elem_other_dims(&mut self, rt: TemplateId, e: ElemId, depth: u8) -> Option<bool> {
        use crate::components::TextKind;
        let el = &self.outlined(rt).elems[e.index()];
        let (node, scope, extend, ty) = (el.node, el.name_scope, el.extend, el.component_type);
        // One value: a point of one coordinate (#4971); as a piece, a text
        // or an input too.
        if (one_coordinate(ty) || depth == 0 && piece_coordinate(ty))
            && !self.tables[rt.index()].is_box(e)
        {
            return Some(true);
        }
        // A sequence of numbers: each is a point of one coordinate (#5126).
        if depth == 0 && self.sequence_of_numbers(rt, e) {
            return Some(true);
        }
        // A group of one component is that one (LISTS-2.4).
        if let Some(only) = self.rd().stands_in_element(rt, e)
            && only != e
        {
            // As a piece of its own still.
            return self.elem_other_dims(rt, only, depth);
        }
        // A list of points, each an entry, whose dimensions another piece
        // decides (#4971).
        if ty.lists_points() && !self.tables[rt.index()].is_box(e) {
            return Some(false);
        }
        if !matches!(ty.text_kind(), Some(TextKind::Coords(..)))
            || self.tables[rt.index()].is_box(e)
        {
            return None;
        }
        if node == NodeId::NONE {
            let rd = Reader::new(self.dast, &self.settled);
            return Some(rd.is_item_of_a_value(&mut self.ar, rt, e, 0));
        }
        let d = self.dast;
        if d.attr_peek(node, "z").is_some() {
            return Some(true);
        }
        if let Some(n) = self.rd().written_dims(rt, e) {
            return Some(n != 2);
        }
        let given = ["coords", "displacement", "head", "tail"]
            .iter()
            .find_map(|a| d.attr_peek(node, a));
        // What gives its coordinates: an attribute, else its content.
        let m = match given {
            Some(a) => self.rd().single_macro(a),
            None => self.one_reference_content(node),
        };
        let Some(m) = m else {
            return match extend {
                Some(q) if given.is_none() => self.other_dims_of(rt, q, depth + 1),
                _ => Some(false),
            };
        };
        let rd = Reader::new(self.dast, &self.settled);
        let Ok(q) = rd.plan_ref_naming(&mut self.ar, rt, scope, m) else {
            return Some(false);
        };
        if let Some(dims) = self.other_dims_of(rt, q, depth + 1) {
            return Some(dims);
        }
        Some(self.rd().names_live_math(&self.ar, rt, q))
    }

    /// Each list of its own literal pieces that an element writes as a
    /// whole (ACTIONS-1.4): what a `target` names, or a `<mathInput list>`'s
    /// `bindValueTo`, with no prop or index. It is made a list over a
    /// value of its own, the list of its pieces, an essential math cell,
    /// so a write may change its count. Returns the lists made so.
    fn settle_written_lists(&mut self) -> HashSet<(TemplateId, ElemId)> {
        let mut made = HashSet::default();
        for (t, x) in self.lists_written_whole() {
            let (t, x) = self.source_to_settle(t, x);
            if made.contains(&(t, x)) {
                continue;
            }
            let el = &self.outlined(t).elems[x.index()];
            let Some(over) = whole_type(el.component_type) else {
                continue;
            };
            let Some(copied) = self.whole_pieces(t, x) else {
                continue;
            };
            if let Some(node) = copied {
                self.outlined_mut(t).elems[x.index()].extend = None;
                self.settled.copied_lists.insert((t, x), node);
            }
            self.make_over_value(t, x, over);
            made.insert((t, x));
        }
        made
    }

    /// The list to make one over a value for a write to list `x` of template
    /// `t`: `x`, or for what a copied or extended container holds, and a copy
    /// of a copy, the nearest list it comes from that can be, by which `x` is
    /// settled after it (COPIES-1.1).
    fn source_to_settle(&self, t: TemplateId, x: ElemId) -> (TemplateId, ElemId) {
        let mut at = (t, x);
        for _ in 0..16 {
            if self.whole_pieces(at.0, at.1).is_some() {
                return at;
            }
            let el = &self.outlined(at.0).elems[at.1.index()];
            let from = (el.extend)
                .filter(|_| el.cloned || el.copy.unlinked())
                .and_then(|p| self.rd().made_from(&self.ar, at.0, p));
            let Some(from) = from else { break };
            at = from;
        }
        (t, x)
    }

    /// The lists a write to a whole list lands on
    /// ([`Self::settle_written_lists`]), a list as often as it is written.
    pub(super) fn lists_written_whole(&mut self) -> Vec<(TemplateId, ElemId)> {
        let d = self.dast;
        let mut lists = Vec::new();
        for (t, x) in self.written_whole(|rd, el| {
            // An action's `target` is what it writes; an operator's
            // (`<indexOf target>`) is what it reads.
            let acts = el.component_type.def().triggers.is_some();
            if let Some(a) = d.attr_peek(el.node, "target") {
                return acts.then(|| rd.single_macro(a))?;
            }
            d.says_list(el.node).filter(|&list| list)?;
            // A list input bound by its content, one reference
            // (`<mathInput list>$l</mathInput>`), writes it, before its
            // `bindValueTo` (INTERACTION-1.1, INTERACTION-1.7, #3610).
            one_content_macro(d, el.node)
                .or_else(|| rd.single_macro(d.attr_peek(el.node, "bindValueTo")?))
        }) {
            // A bare extend of a list passes the write to the list it
            // extends (#4106): that list is the one written, and the
            // extend is settled over the same value.
            // A wrapper of one written is its component (LISTS-2.4).
            self.lists_written(t, x, 0, &mut lists);
        }
        lists
    }

    /// The maths written as a pair that something writes whole, so that one
    /// may come to have another number of entries (INTERACTION-1.6, #3444):
    /// what an input is bound to, by `bindValueTo` or its content, or what
    /// an update names, but one whose new value is written as a pair.
    fn settle_written_maths(&mut self) {
        let d = self.dast;
        let pair = |nodes: &[NodeId]| {
            let text = |&n: &NodeId| (d.kind(n) == NodeKind::Text).then(|| d.str(n));
            let text: Option<String> = nodes.iter().map(text).collect();
            text.is_some_and(|t| crate::compile::tuple_dims(&t) == Some(2))
        };
        let written = self.written_whole(|rd, el| {
            let def = el.component_type.def();
            if def.triggers.is_some() {
                let new = d.attr_peek(el.node, "newValue")?;
                return (!pair(d.attr_children(new)))
                    .then(|| rd.single_macro(d.attr_peek(el.node, "target")?))?;
            }
            if !def.attributes.iter().any(|a| a.name == "bindValueTo") {
                return None;
            }
            match d.attr_peek(el.node, "bindValueTo") {
                Some(a) => rd.single_macro(a),
                None if d.attr_peek(el.node, "prefill").is_some() => None,
                None => one_content_macro(d, el.node),
            }
        });
        for (t, x) in written {
            let node = self.outlined(t).elems[x.index()].node;
            if node != NodeId::NONE && d.str(node) == "math" && pair(d.children(node)) {
                self.settled.rewritten_maths.insert((t, x));
            }
        }
    }

    /// The elements named whole by the reference `writes` finds in each
    /// element, one as often as it is named.
    fn written_whole(
        &mut self,
        writes: impl Fn(&Reader<'_>, &Elem) -> Option<NodeId>,
    ) -> Vec<(TemplateId, ElemId)> {
        let d = self.dast;
        let mut writers: Vec<(TemplateId, ElemId, NodeId)> = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element {
                    continue;
                }
                if let Some(m) = writes(&self.rd(), el) {
                    writers.push((TemplateId::from_index(ti), ElemId::from_index(ei), m));
                }
            }
        }
        let mut found = Vec::new();
        for (t, e, m) in writers {
            let scope = self.outlined(t).elems[e.index()].name_scope;
            let rd = Reader::new(self.dast, &self.settled);
            let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, scope, m) else {
                continue;
            };
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() {
                continue;
            }
            // From an iteration, or in one (`$r[1].l`).
            if let Some(at) = self.rd().target_in_iterations(&self.ar, t, p) {
                found.push(at);
                continue;
            }
            if plan.hops != 0 {
                continue;
            }
            // By a name each case declares: that list of each (CHOICES-1.8,
            // #4273).
            if let Some(Step::Iface(cid, path)) = plan.steps.last() {
                let (cid, path) = (*cid, path.clone());
                found.extend(self.lists_in_cases(cid, &path, 0).unwrap_or_default());
                continue;
            }
            // By a path of names, or the one pick of a select.
            let path = match &plan.steps[..] {
                [
                    path @ ..,
                    Step::Item(crate::components::Collection::Picks, _),
                ] => path,
                path => path,
            };
            let Some(&Step::Elem(x)) = path.last() else {
                continue;
            };
            if !path.iter().all(|s| matches!(s, Step::Elem(_))) {
                continue;
            }
            found.push((t, x));
        }
        found
    }

    /// The lists the cases of conditional `cid` declare by the name `path`,
    /// where each can be written whole and all are of one type of maths, and
    /// what reads them reads such a list; None for any others.
    fn lists_in_cases(
        &mut self,
        cid: ChoiceId,
        path: &[NameId],
        depth: u8,
    ) -> Option<Vec<(TemplateId, ElemId)>> {
        let def = &self.settled.choices[cid.index()];
        // With no else, a list of it has a blank or nothing while no case is
        // shown, which the value is not.
        if !def.reactive || path.is_empty() {
            return None;
        }
        let (at, branches) = (def.at, def.branches.clone());
        let members = (branches.iter())
            .map(|&b| Some((b, self.rd().iface_member(b, path)?)))
            .collect::<Option<Vec<_>>>()?;
        // A list made in each case of what it holds has a count of its own,
        // which the value it is written over is to give.
        let was: Vec<_> = (members.iter()).map(|&(t, x)| self.uncap(t, x)).collect();
        let mut lists = Vec::new();
        // The cases that hold what is a list of values already, which a write
        // reaches as it can, or not at all.
        let mut given = Vec::new();
        for &(t, x) in &members {
            let before = lists.len();
            self.lists_written(t, x, depth + 1, &mut lists);
            if let [at] = lists[before..]
                && self.holds_given_list(at.0, at.1)
            {
                lists.truncate(before);
                given.push(at);
            }
        }
        if self.write_whole_in_cases(at, &branches, &lists, given.len()) {
            let over_of = |this: &Self, t, x: ElemId| {
                this.outlined(t).elems[x.index()]
                    .component_type
                    .over_value()
            };
            let over = lists.first().and_then(|&(t, x)| over_of(self, t, x));
            for (t, x) in given {
                self.uncap(t, x);
                let ty = self.outlined(t).elems[x.index()].component_type;
                if !crate::components::values::over_value::is_over_value(ty)
                    && let Some(over) = over.or_else(|| over_of(self, t, x))
                {
                    self.make_over_value(t, x, over);
                }
            }
            return Some(lists);
        }
        for (&(t, x), ty) in members.iter().zip(was) {
            self.set_list_type(t, x, ty);
        }
        None
    }

    /// Give list `x` of template `t`, capped, the type of its entries' plain
    /// list; the type it had.
    fn uncap(&mut self, t: TemplateId, x: ElemId) -> ComponentType {
        let was = self.outlined(t).elems[x.index()].component_type;
        if let Some(ty) = crate::components::values::list::uncapped_of(was) {
            self.set_list_type(t, x, ty);
        }
        was
    }

    fn set_list_type(&mut self, t: TemplateId, x: ElemId, ty: ComponentType) {
        let el = &mut self.outlined_mut(t).elems[x.index()];
        (el.component_type, el.planned_as) = (ty, ty);
    }

    /// Whether list `x` of template `t` is one again of what is a list of
    /// values with no pieces of its own: a list input, or a sequence of
    /// numbers, which no write reaches.
    fn holds_given_list(&mut self, t: TemplateId, x: ElemId) -> bool {
        let el = &self.outlined(t).elems[x.index()];
        let (node, scope) = (el.node, el.name_scope);
        if node == NodeId::NONE || el.extend.is_some() {
            return false;
        }
        let Some(m) = self.one_reference_content(node) else {
            return false;
        };
        let rd = Reader::new(self.dast, &self.settled);
        let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, scope, m) else {
            return false;
        };
        let hops = self.ar.refs[p.index()].hops;
        self.names_whole(p).is_some_and(|x| {
            let t = self.rd().template_up(t, hops);
            self.rd().is_list_input(&self.ar, t, x) || self.sequence_of_numbers(t, x)
        })
    }

    /// Whether `lists`, what a write to a list each of `branches` of the
    /// conditional `at` holds lands on, are one of each but the `given` that
    /// hold a list of values of its own, each of which can be written whole.
    fn write_whole_in_cases(
        &self,
        (t, x): (TemplateId, ElemId),
        branches: &[TemplateId],
        lists: &[(TemplateId, ElemId)],
        given: usize,
    ) -> bool {
        let over = |&(t, x): &(TemplateId, ElemId)| {
            let over = self.outlined(t).elems[x.index()]
                .component_type
                .over_value();
            over.filter(|ty| !ty.lists_points() && self.whole_pieces(t, x).is_some())
        };
        let first = lists.first().and_then(over);
        (first.is_some() || lists.is_empty() && given > 0)
            && lists.len() + given == branches.len()
            && lists.iter().all(|l| over(l) == first)
            && !self.copied_from_options(branches)
            && self.read_as_lists_written_whole(t, x, lists)
    }

    /// Whether list `x` of template `t` can be one over a value of its own:
    /// Some(None) for one of its own pieces, Some of the list whose pieces
    /// it takes for a bare copy of one; None for any other.
    fn whole_pieces(&self, t: TemplateId, x: ElemId) -> Option<Option<NodeId>> {
        if self.tables[t.index()].is_box(x) {
            return None;
        }
        let d = self.dast;
        let el = &self.outlined(t).elems[x.index()];
        // Its own pieces alone: text, no reference, element or extend, and
        // no attribute a list over a value does not read (`maxNumber`, a
        // display setting), so it keeps those.
        let own = el.extend.is_none()
            && el.node != NodeId::NONE
            && d.children(el.node)
                .iter()
                .all(|&n| d.kind(n) == NodeKind::Text)
            && d.attrs(el.node).all(|a| over_value_reads(d.attr_name(a)));
        // A bare copy of such a list has one of its own, of the same pieces
        // (#4106): its extend dropped, the list it copies kept.
        match own {
            true => Some(None),
            false => self.copied_own_pieces(t, x).map(Some),
        }
    }

    /// The one list a value list `x` of template `t` holds and nothing
    /// else, a name and a type aside (`<list><list>1 2</list></list>`): the
    /// list it stands for where it is written whole (#4106).
    fn one_list_held(&self, t: TemplateId, x: ElemId) -> Option<ElemId> {
        let d = self.dast;
        let el = &self.outlined(t).elems[x.index()];
        if el.node == NodeId::NONE
            || el.extend.is_some()
            || el.component_type.over_value().is_none()
            || !d
                .attrs(el.node)
                .all(|a| matches!(d.attr_name(a), "name" | "type"))
        {
            return None;
        }
        let k = self.rd().lone_elem(t, &el.children)?;
        let ty = self.outlined(t).elems[k.index()].component_type;
        (ty.over_value().is_some() || crate::components::values::over_value::is_over_value(ty))
            .then_some(k)
    }

    /// Whether `x` of template `t` is a bare `copy` of a list whose only
    /// content is its own pieces of text, through lists that hold one list
    /// (`<list copy="$w"/>`), which it then has as its own (#4106).
    fn copied_own_pieces(&self, t: TemplateId, x: ElemId) -> Option<NodeId> {
        let d = self.dast;
        let el = &self.outlined(t).elems[x.index()];
        let ep = el.extend?;
        if el.copy != crate::dast::CopyKind::Copy
            || el.node == NodeId::NONE
            || !d
                .children(el.node)
                .iter()
                .all(|&n| self.rd().is_not_content(n))
        {
            return None;
        }
        let plan = &self.ar.refs[ep.index()];
        let [Step::Elem(mut src)] = plan.steps[..] else {
            return None;
        };
        if plan.hops != 0 || plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        while let Some(k) = self.one_list_held(t, src) {
            src = k;
        }
        let s = &self.outlined(t).elems[src.index()];
        let own = s.extend.is_none()
            && s.node != NodeId::NONE
            && d.children(s.node)
                .iter()
                .all(|&n| d.kind(n) == NodeKind::Text)
            && d.attrs(s.node)
                .all(|a| matches!(d.attr_name(a), "name" | "type"));
        own.then_some(s.node)
    }

    /// The list element `x` of template `t` passes a write to, through
    /// bare extends (an `extend` in this template or one around it, no
    /// children, and no attribute but `name` and `type`) and lists that are one list again
    /// (`<list name="l3">$l</list>`: its content one reference to a list,
    /// and no attribute but `name` and `type`), when `x` is one; else `x`.
    fn bare_list_extend_source(&mut self, t: TemplateId, x: ElemId) -> (TemplateId, ElemId) {
        let d = self.dast;
        let mut at = (t, x);
        for _ in 0..16 {
            let (t, x) = at;
            let el = &self.outlined(t).elems[x.index()];
            if el.node == NodeId::NONE
                || whole_type(el.component_type).is_none()
                || !d.attrs(el.node).all(|a| {
                    let n = d.attr_name(a);
                    matches!(n, "name" | "type") || crate::dast::is_extend_attr(n)
                })
                // A copy has a list of its own (#4106): only an extend passes
                // the write to the list it extends.
                || d.attrs(el.node).any(|a| d.attr_name(a).eq_ignore_ascii_case("copy"))
            {
                break;
            }
            let ep = match el.extend {
                Some(ep)
                    if d.children(el.node)
                        .iter()
                        .all(|&n| self.rd().is_not_content(n)) =>
                {
                    ep
                }
                Some(_) => break,
                None => {
                    let Some(m) = self.one_reference_content(el.node) else {
                        break;
                    };
                    let scope = el.name_scope;
                    let rd = Reader::new(self.dast, &self.settled);
                    let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, scope, m) else {
                        break;
                    };
                    p
                }
            };
            let plan = &self.ar.refs[ep.index()];
            let [Step::Elem(src)] = plan.steps[..] else {
                break;
            };
            if plan.prop.is_some() || !plan.entries.is_empty() {
                break;
            }
            let t = self.rd().template_up(t, plan.hops);
            if whole_type(self.outlined(t).elems[src.index()].component_type).is_none() {
                break;
            }
            at = (t, src);
        }
        at
    }

    /// The one reference that is all of `node`'s content, with nothing but
    /// blank text beside it; None otherwise.
    pub(super) fn one_reference_content(&self, node: NodeId) -> Option<NodeId> {
        let d = self.dast;
        let mut one = None;
        for &n in d.children(node) {
            if self.rd().is_not_content(n)
                || (d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty())
            {
                continue;
            }
            if d.kind(n) != NodeKind::Macro || one.is_some() {
                return None;
            }
            one = Some(n);
        }
        one
    }

    /// Make element `e` of template `t` a list over a math value of type
    /// `over`, with a body holding its item.
    fn make_over_value(&mut self, t: TemplateId, e: ElemId, over: ComponentType) {
        // It holds what it copies by itself, with no clones to make.
        if self.ref_copies.remove(&(t, e)) {
            self.container_copies.retain(|&c| c != (t, e));
            self.outlined_mut(t).elems[e.index()].clones_pending = false;
        }
        self.make_list_over(t, e, over);
    }

    /// Give list `e` of template `t` type `over`, over a value, with a
    /// body holding its item.
    fn make_list_over(&mut self, t: TemplateId, e: ElemId, over: ComponentType) {
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.component_type = over;
        el.planned_as = over;
        let item = over.def().item.expect("a list over a value has an item").ty;
        let sub = self.push_template(Some((t, e)));
        let it = self.add_synthetic(sub, item, StrId::NONE);
        self.outlined_mut(sub).children = vec![Child::Elem(it)];
        self.outlined_mut(t).elems[e.index()].body = Body::Repeat { template: sub };
    }

    /// Settle each clone a copy holds of a list in `settled` whose content
    /// is its own text as a list holding what that loads with, as a copy
    /// written of it is (COPIES-1.1): added to `settled`, a copy of the
    /// copy holding a clone of it. One with components written in it is a
    /// list over its clones of them.
    fn hold_clones_of_lists(&mut self, settled: &mut HashSet<(TemplateId, ElemId)>) {
        loop {
            let mut held = Vec::new();
            for t in (0..self.settled.templates.len()).map(TemplateId::from_index) {
                for e in ElemId::below(self.outlined(t).elems.len()) {
                    let el = &self.outlined(t).elems[e.index()];
                    if let Some(ep) = el.extend.filter(|_| el.cloned && el.copy.unlinked())
                        && let Some((rt, c)) = self.rd().made_from(&self.ar, t, ep)
                        && settled.contains(&(rt, c))
                        && !settled.contains(&(t, e))
                    {
                        let of = &self.outlined(rt).elems[c.index()];
                        if of.children.iter().any(|c| matches!(c, Child::Elem(_)))
                            && is_whole(of.component_type)
                        {
                            held.push((t, e, None, of.component_type));
                        } else if let Some(over) = self.holds_own_text(rt, c, 0) {
                            held.push((t, e, Some(ep), over));
                        }
                    }
                }
            }
            if held.is_empty() {
                return;
            }
            for (t, e, ep, over) in held {
                settled.insert((t, e));
                // One with a component written in it is over its clones.
                let Some(ep) = ep else {
                    self.make_list_over(t, e, over);
                    continue;
                };
                self.outlined_mut(t).elems[e.index()].cloned = false;
                self.work.clones.of.remove(&(t, e));
                self.hold_copy(t, e, ep, over);
            }
        }
    }

    /// The list a copy of one, element `e` of template `t`, was made of,
    /// where components are written in it, which `e` holds clones of.
    fn list_with_components(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, ElemId)> {
        let map = self.work.clones.maps.get(&(t, e))?;
        #[allow(clippy::iter_over_hash_type, reason = "one element maps to the copy")]
        let x = (map.elems.iter()).find_map(|(&x, &y)| (y == e).then_some(x))?;
        (self.outlined(map.from).elems[x.index()].children)
            .iter()
            .any(|c| matches!(c, Child::Elem(_)))
            .then_some((map.from, x))
    }

    /// Settle element `e` of template `t`, a bare `copy` of a list over a
    /// value whose content is its own text, of a select's that picks one,
    /// or of a list input, as a list of its own, holding what that loads
    /// with: a later change to one doesn't reach the other (COPIES-1.1). A
    /// copy of one whose content is a reference reads that reference, as
    /// the list does.
    fn settle_held_copy(&mut self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let Some(over) = whole_type(el.component_type).filter(|_| {
            el.copy.unlinked()
                && !el.component_type.lists_points()
                && !self.tables[t.index()].is_box(e)
        }) else {
            return false;
        };
        let (node, scope, extend) = (el.node, el.name_scope, el.extend);
        // One of a list with components written in it holds its clones of
        // them, and is over them as that list is over its own (#4438).
        if let Some(from) = self.list_with_components(t, e) {
            let of = self.outlined(from.0).elems[from.1.index()].component_type;
            let joins = of == over;
            if joins {
                self.make_list_over(t, e, over);
            }
            return joins;
        }
        // One of a value (an input's) isn't planned as an extend.
        let planned = extend.or_else(|| {
            let d = self.dast;
            let a = (node != NodeId::NONE)
                .then(|| {
                    d.attrs(node)
                        .find(|&a| crate::dast::is_extend_attr(d.attr_name(a)))
                })
                .flatten()?;
            let m = self.rd().single_macro(a)?;
            Reader::new(self.dast, &self.settled)
                .plan_ref_naming(&mut self.ar, t, scope, m)
                .ok()
        });
        let Some(p) = planned else {
            return false;
        };
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.then.is_some() {
            return false;
        }
        let rt = self.rd().template_up(t, plan.hops);
        let holds = match (self.names_whole(p), self.rd().static_target(&self.ar, t, p)) {
            (Some(x), _) if self.rd().is_list_input(&self.ar, rt, x) => {
                return self.hold_copy(t, e, p, over);
            }
            (Some(x), _) => self.holds_own_text(rt, x, 0),
            (None, Some((rt, x))) => self.holds_own_text(rt, x, 0),
            // A name each option of a select declares (`$s.q`).
            (None, None) => match &plan.steps[..] {
                [.., Step::Iface(cid, _)] => {
                    let last = self.dast.macro_path(plan.node).last().copied();
                    let options = &self.settled.choices[cid.index()].branches;
                    let mut tys = options.iter().map(|&b| {
                        let k = self.named_in(b, last?)?;
                        self.holds_own_text(b, k, 0)
                    });
                    let first = tys.next().flatten();
                    first.filter(|_| tys.all(|ty| ty == first))
                }
                _ => None,
            },
        };
        holds
            .filter(|&ty| same_whole(ty, over))
            .is_some_and(|_| self.hold_copy(t, e, p, over))
    }

    /// The element of template `t` with the name `name`.
    fn named_in(&self, t: TemplateId, name: StrId) -> Option<ElemId> {
        let text = |id: StrId| self.dast.strings.get(id).trim();
        let elems = &self.outlined(t).elems;
        ElemId::below(elems.len()).find(|k| {
            let own = elems[k.index()].name;
            own != StrId::NONE && text(own).eq_ignore_ascii_case(text(name))
        })
    }

    /// The type of list `x` of template `t`, when it is over a value and
    /// its content is its own text, or it is one list or a select of one
    /// that is.
    fn holds_own_text(&self, t: TemplateId, x: ElemId, depth: u8) -> Option<ComponentType> {
        if depth > 16 {
            return None;
        }
        if let Some(options) = self.options_of_one_pick(t, x) {
            let mut tys = options
                .iter()
                .map(|&b| self.holds_own_text(b, self.rd().only_elem(b)?, depth + 1));
            let first = tys.next().flatten();
            return first.filter(|_| tys.all(|ty| ty == first));
        }
        let ty = self.whole_named(t, x)?;
        let made = self.settled.copied_lists.contains_key(&(t, x))
            || self.settled.held_copies.contains_key(&(t, x));
        let el = &self.outlined(t).elems[x.index()];
        let d = self.dast;
        if made
            || el.extend.is_none()
                && el.node != NodeId::NONE
                && !d
                    .attrs(el.node)
                    .any(|a| crate::dast::is_extend_attr(d.attr_name(a)))
                && d.children(el.node)
                    .iter()
                    .all(|&n| d.kind(n) == NodeKind::Text)
        {
            return Some(ty);
        }
        self.holds_own_text(t, self.only_element(t, x)?, depth + 1)
    }

    /// Make `e` a list of type `over` holding what `p` names loads with.
    fn hold_copy(&mut self, t: TemplateId, e: ElemId, p: RefId, over: ComponentType) -> bool {
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.outlined_mut(t).elems[e.index()].extend = None;
        self.settled.held_copies.insert((t, e), p);
        self.make_over_value(t, e, over);
        true
    }

    /// Settle element `e` of template `t` ([`settle_over_values`](
    /// Self::settle_over_values)): whether it is a list over a math value.
    fn settle_over_value(&mut self, t: TemplateId, e: ElemId) -> bool {
        // One linked to its counterpart in the repeat it is rebuilt from
        // is that list, which settles itself (ADR 0128): read again from
        // its DoenetML, it lost its link (#5178).
        if self.tables[t.index()].is_box(e) || self.work.clones.linked.contains_key(&(t, e)) {
            return false;
        }
        let node = self.source_node(t, e);
        let el = &self.outlined(t).elems[e.index()];
        let (name_scope, ty) = (el.name_scope, el.component_type);
        // A list of live length over a list now written whole, as what a
        // conditional shows is (`<sum>$cc 5</sum>`), is that list (#4273);
        // one made in a case is so with its other cases' alone
        // (`lists_in_cases`).
        let uncapped = crate::components::values::list::uncapped_of(ty)
            .filter(|_| node == NodeId::NONE || !self.dast.is_whole_case_list(node));
        let Some(over) = whole_type(uncapped.unwrap_or(ty)) else {
            return false;
        };
        // One of texts or booleans is over the text another holds, not over
        // a math.
        let of_text = uncapped.unwrap_or(ty).over_value().is_none();
        // Its one reference: its `extend`, else its child.
        let d = self.dast;
        let m = match d.attr_peek(node, "extend") {
            Some(a) => self.rd().single_macro(a),
            None => d
                .children(node)
                .iter()
                .copied()
                .find(|&n| d.kind(n) == NodeKind::Macro),
        };
        let Some(m) = m else {
            return uncapped.is_none() && self.settle_over_held(t, e, over);
        };
        let rd = Reader::new(self.dast, &self.settled);
        let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, name_scope, m) else {
            return false;
        };
        let p = rd.sequence_of_an_iteration(&mut self.ar, t, p);
        // One entry of a point list (`$l.points[$n]`): a list of it, or
        // of none, by the index (ADR 0074).
        if !of_text
            && uncapped.is_none()
            && let Some(entry) = ty.over_entry()
            && d.attr_peek(node, "extend").is_some()
            && self.names_point_entry(p)
        {
            crate::compile::read::record_read(&mut self.work.reads, t, e, p);
            self.outlined_mut(t).elems[e.index()].extend = None;
            self.make_over_value(t, e, entry);
            return true;
        }
        // An extend of a list settled over a value is a list over that
        // same value, as the list it extends reads (#4106); so is a list
        // that is that list again, its content one reference to it.
        let one_list =
            d.attr_peek(node, "extend").is_some() || self.one_reference_content(node) == Some(m);
        let extends_over_value = one_list
            && self
                .whole_type_of(t, p)
                .is_some_and(|source| same_whole(source, over));
        // A repeat whose iterations may show nothing: its items are the
        // values shown, which that repeat's own value holds (#5955).
        let at_times = !of_text && one_list && self.names_shown_at_times(t, p);
        if uncapped.is_some() && !extends_over_value && !at_times {
            return false;
        }
        let of_shape = !of_text
            && one_list
            && ty.lists_points()
            && Reader::new(self.dast, &self.settled).names_live_shape(&mut self.ar, t, p);
        // What holds several in one iteration, by its index (`$r[2].i` of a
        // `<mathInput list>`).
        let of_items = !of_text
            && one_list
            && !ty.lists_points()
            && (at_times || self.rd().static_target(&self.ar, t, p).is_none())
            && self.rd().names_what_holds_several(&self.ar, t, p);
        if !extends_over_value
            && !of_shape
            && !of_items
            && (of_text || !self.names_math_value(t, p))
        {
            return false;
        }
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        // One that extends a list is that list again, hidden as it is.
        if extends_over_value && d.attr_peek(node, "extend").is_some() {
            self.settled.linked_lists.insert((t, e), p);
        }
        // It reads the reference itself, as its `extend` attribute or its
        // child: no copy of what it names.
        self.outlined_mut(t).elems[e.index()].extend = None;
        self.make_over_value(t, e, over);
        true
    }

    /// Whether reference `p` names whole a repeat whose iterations may show
    /// nothing.
    fn names_shown_at_times(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && (self.rd().static_target(&self.ar, t, p))
                .is_some_and(|(rt, x)| self.rd().iterations_may_show_none(rt, x))
    }

    /// The lists of maths or numbers that hold references or elements among
    /// other items, with no attribute a list over a value does not read:
    /// what [`settle_joined`](Self::settle_joined) may settle.
    fn lists_of_several(&self) -> Vec<(TemplateId, ElemId)> {
        let d = self.dast;
        let mut out = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                let ty = el.component_type;
                if whole_type(uncapped_or(ty)).is_none()
                    || ty.lists_points()
                    || el.extend.is_some()
                    || el.node == NodeId::NONE
                    || d.kind(el.node) != NodeKind::Element
                    || !d.attrs(el.node).all(|a| over_value_reads(d.attr_name(a)))
                {
                    continue;
                }
                if self.holds_several_items(el.node) {
                    out.push((TemplateId::from_index(ti), ElemId::from_index(ei)));
                }
            }
        }
        out
    }

    /// Settle list `e` of template `t`, of several items, as one over the
    /// value they join to, where one of them is a list written whole: that
    /// list is its items here, of a count a value gives (LISTS-2.4,
    /// ACTIONS-1.4), not one entry.
    fn settle_joined(&mut self, t: TemplateId, e: ElemId) -> bool {
        if self.tables[t.index()].is_box(e) {
            return false;
        }
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let (node, scope) = (el.node, el.name_scope);
        let ty = uncapped_or(el.component_type);
        // One of a live length, only where it joins what its entries can't
        // tell apart.
        let (capped, mut at_times) = (ty != el.component_type, false);
        let Some(over) = whole_type(ty) else {
            return false;
        };
        // A list of maths alone joins a list input's or a repeat's.
        let of_maths = ty.over_value().is_some();
        let held: Vec<ElemId> = el
            .children
            .iter()
            .filter_map(|c| match c {
                Child::Elem(k) => Some(*k),
                _ => None,
            })
            .collect();
        let mut whole = Vec::new();
        for k in held {
            if let Some(&r) = self.settled.pick_repeats.get(&(t, k))
                && of_maths
            {
                whole.push(self.ar.push_ref(RefPlan::made(
                    0,
                    vec![Step::Elem(r)],
                    None,
                    RefDisplay::Spelled("<select>".into()),
                )));
                continue;
            }
            if self
                .whole_named(t, k)
                .is_some_and(|ty| same_whole(ty, over))
            {
                whole.push(self.ar.push_ref(RefPlan::made(
                    0,
                    vec![Step::Elem(k)],
                    None,
                    RefDisplay::Spelled("(the list written in it)".into()),
                )));
            }
        }
        // A reference alone, not one inside an entry's brackets (`($e, 1)`).
        let mut depth = 0i32;
        for &n in d.children(node) {
            match d.kind(n) {
                NodeKind::Text => {
                    for c in d.str(n).chars() {
                        match c {
                            '(' | '[' | '{' | '⟨' => depth += 1,
                            ')' | ']' | '}' | '⟩' => depth -= 1,
                            _ => {}
                        }
                    }
                }
                NodeKind::Macro if depth == 0 => {
                    let rd = Reader::new(self.dast, &self.settled);
                    let p = match rd.plan_ref_naming(&mut self.ar, t, scope, n) {
                        Ok(p) => p,
                        // A select whose count only the check knows: the
                        // repeat over its picks (#4531).
                        Err(_) => match rd.select_picks(&mut self.ar, t, scope, n).as_deref() {
                            Some(&[p]) => p,
                            _ => continue,
                        },
                    };
                    let rd = Reader::new(self.dast, &self.settled);
                    let p = rd.sequence_of_an_iteration(&mut self.ar, t, p);
                    let several = of_maths && self.rd().names_what_holds_several(&self.ar, t, p);
                    at_times |= several && self.names_shown_at_times(t, p);
                    if several
                        || self
                            .whole_type_of(t, p)
                            .is_some_and(|ty| same_whole(ty, over))
                    {
                        whole.push(p);
                    }
                }
                _ => {}
            }
        }
        if whole.is_empty() || capped && !at_times {
            return false;
        }
        for p in whole {
            crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        }
        self.make_over_value(t, e, over);
        true
    }

    /// Settle element `e` of template `t`, whose content is one element
    /// written in it (`<list><list>1 2</list></list>`, `<list><select>…`),
    /// over the value of the list that element is, where that list is over
    /// one: the outer list is that list (LISTS-2.4, #4106, #4531), its count
    /// included.
    fn settle_over_held(&mut self, t: TemplateId, e: ElemId, over: ComponentType) -> bool {
        let Some(k) = self.only_element(t, e) else {
            return false;
        };
        if !self
            .whole_named(t, k)
            .is_some_and(|ty| same_whole(ty, over))
        {
            return false;
        }
        let p = self.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(k)],
            None,
            RefDisplay::Spelled("(the list written in it)".into()),
        ));
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.make_over_value(t, e, over);
        true
    }

    /// The one element that is all of element `e`'s content but blank text.
    fn only_element(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        (self.rd()).lone_elem(t, &self.outlined(t).elems[e.index()].children)
    }

    /// The element of this template reference `p` names whole: by a path
    /// of names in it, or as the one pick of the select that is there.
    fn one_named(&self, p: RefId) -> Option<ElemId> {
        (self.ar.refs[p.index()].hops == 0)
            .then(|| self.names_whole(p))
            .flatten()
    }

    /// The type of the list written whole that reference `p` of template `t`
    /// names whole, in it or in one around it (an iteration's `$l`).
    fn whole_type_of(&self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        // The list each case of a conditional declares by one name.
        let plan = &self.ar.refs[p.index()];
        if let Some(Step::Iface(cid, path)) = plan.steps.last()
            && !path.is_empty()
            && plan.prop.is_none()
            && plan.entries.is_empty()
        {
            let mut tys = (self.settled.choices[cid.index()].branches.iter()).map(|&b| {
                let ty =
                    self.outlined(b).elems[self.rd().iface_member(b, path)?.index()].component_type;
                crate::components::values::over_value::is_over_value(ty).then_some(ty)
            });
            let first = tys.next()??;
            return tys.all(|ty| ty == Some(first)).then_some(first);
        }
        if self.names_whole(p).is_none()
            && plan.prop.is_none()
            && plan.entries.is_empty()
            && let Some((rt, x)) = self.rd().target_in_iterations(&self.ar, t, p)
        {
            return self.whole_named(rt, x);
        }
        let x = self.names_whole(p)?;
        let rt = self.rd().template_up(t, self.ar.refs[p.index()].hops);
        self.whole_named(rt, x)
    }

    /// [`one_named`](Self::one_named), in this template or one around it.
    fn names_whole(&self, p: RefId) -> Option<ElemId> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        // A path of names (`$s.l`) ends at the last.
        let path = match &plan.steps[..] {
            [
                path @ ..,
                Step::Item(crate::components::Collection::Picks, _),
            ] => path,
            path => path,
        };
        let named = path.iter().map(|s| match s {
            Step::Elem(x) => Some(*x),
            _ => None,
        });
        named.collect::<Option<Vec<_>>>()?.last().copied()
    }

    /// The options of element `x`, a `<select>` that picks one by its tag
    /// or a conditional with an else (CHOICES-1.8), which shows one always,
    /// as their templates; None for any other.
    fn options_of_one_pick(&self, t: TemplateId, x: ElemId) -> Option<Vec<TemplateId>> {
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return None;
        };
        let def = &self.settled.choices[cid.index()];
        def.always_one().then(|| def.branches.clone())
    }

    /// Whether every reference to select `x` of template `t`, to one of
    /// `lists` its options hold, or to a list that is one of these is where
    /// a list written whole reads right: such a list's count is a cell, so
    /// an operator that orders or pairs entries (`<indexOf>`, `<shuffle>`),
    /// a computed index or a write of one entry would lose what a list of
    /// written entries gives there (#4531). By name: a reference to
    /// another component of the same name counts too.
    fn read_as_lists_written_whole(
        &self,
        t: TemplateId,
        x: ElemId,
        lists: &[(TemplateId, ElemId)],
    ) -> bool {
        let d = self.dast;
        let text = |id: StrId| d.strings.get(id).trim().to_ascii_lowercase();
        let mut names: HashSet<String> = HashSet::default();
        let select = self.outlined(t).elems[x.index()].node;
        for &(t, x) in [(t, x)].iter().chain(lists) {
            let name = self.outlined(t).elems[x.index()].name;
            if name != StrId::NONE {
                names.insert(text(name));
            }
        }
        let nodes = || (0..d.len()).map(NodeId::from_index);
        let names_one = |names: &HashSet<String>, m: NodeId| {
            d.kind(m) == NodeKind::Macro
                && d.macro_path(m)
                    .iter()
                    .any(|&part| names.contains(&text(part)))
        };
        let is_list = |n: NodeId| {
            matches!(
                d.str(n).to_ascii_lowercase().as_str(),
                "list" | "mathlist" | "numberlist"
            )
        };
        // The lists these are again, by their content or what they extend.
        loop {
            let before = names.len();
            for n in nodes().filter(|&n| d.kind(n) == NodeKind::Element && is_list(n)) {
                let is_one = d
                    .children(n)
                    .iter()
                    .any(|&k| k == select || names_one(&names, k))
                    || d.attrs(n).any(|a| {
                        crate::dast::is_extend_attr(d.attr_name(a))
                            && d.attr_children(a).iter().any(|&k| names_one(&names, k))
                    });
                if is_one
                    && let Some(name) = d.attr_peek(n, "name")
                    && let Some(name) = self.rd().attr_text(name)
                {
                    names.insert(name.trim().to_ascii_lowercase());
                }
            }
            if names.len() == before {
                break;
            }
        }
        // By its names, `numItems`, and at most one index, a number, after
        // the names it is in by (`$r[1].w`), an index of which, a number
        // too, is an iteration and not an entry.
        let plain = |m: NodeId, indexed: bool| {
            let (mut indices, mut reached) = (0, false);
            let written = d.macro_parts(m).zip(d.macro_path(m)).all(|(part, &name)| {
                let name = text(name);
                let inside = reached;
                reached |= names.contains(&name);
                (!inside
                    || names.contains(&name)
                    || matches!(name.as_str(), "numitems" | "numcomponents"))
                    && d.part_indices(part).all(|index| {
                        indices += usize::from(reached);
                        matches!(index, [k] if d.kind(*k) == NodeKind::Text
                            && d.str(*k).trim().parse::<u32>().is_ok())
                    })
            });
            written && indices <= usize::from(indexed) && !d.is_function_macro(m)
        };
        let mut right = HashSet::default();
        for n in nodes().filter(|&n| d.kind(n) == NodeKind::Element) {
            let tag = d.str(n).to_ascii_lowercase();
            let reads = matches!(
                tag.as_str(),
                "document"
                    | "p"
                    | "div"
                    | "section"
                    | "problem"
                    | "li"
                    | "math"
                    | "text"
                    | "number"
                    | "boolean"
                    | "sum"
                    | "product"
                    | "max"
                    | "min"
                    | "count"
                    | "median"
                    | "when"
                    | "case"
                    | "mathinput"
            ) || is_list(n)
                || n == crate::dast::Dast::ROOT;
            // Several operands are no one list there.
            let several = d
                .children(n)
                .iter()
                .filter(|&&k| !self.rd().is_blank(k))
                .count()
                > 1;
            let operator = matches!(
                tag.as_str(),
                "sum" | "product" | "max" | "min" | "count" | "median"
            );
            if reads && !(operator && several) {
                right.extend(
                    d.children(n)
                        .iter()
                        .copied()
                        .filter(|&m| names_one(&names, m) && plain(m, true)),
                );
            }
            for a in d.attrs(n) {
                let name = d.attr_name(a);
                let whole = (crate::dast::is_extend_attr(name)
                    && (is_list(n) || tag.starts_with("select")))
                    || name.eq_ignore_ascii_case("bindValueTo") && tag == "mathinput"
                    || name.eq_ignore_ascii_case("target") && tag == "updatevalue";
                if whole
                    && let Some(m) = self.rd().single_macro(a)
                    && names_one(&names, m)
                    && plain(m, false)
                {
                    right.insert(m);
                }
            }
        }
        nodes()
            .filter(|&m| names_one(&names, m))
            .all(|m| right.contains(&m))
    }

    /// Whether an element is made from something in one of `options`, a
    /// select's: a copy of a select's pick or of a name in it, which cannot
    /// be made from a list over a value.
    fn copied_from_options(&self, options: &[TemplateId]) -> bool {
        let rd = self.rd();
        let choices = &self.settled.choices;
        let reactive = choices.iter().any(|c| c.reactive && c.branches == options);
        self.settled.templates.iter().enumerate().any(|(ti, tpl)| {
            let t = TemplateId::from_index(ti);
            tpl.elems.iter().any(|el| {
                let Some(p) = el.extend else { return false };
                let plan = &self.ar.refs[p.index()];
                // A list that copies one is a list of its own, holding
                // what it loads with (`settle_held_copy`); a conditional's,
                // where a reference shows it, is that list again.
                if (el.copy.unlinked() || reactive)
                    && whole_type(el.component_type).is_some()
                    && !el.component_type.lists_points()
                    && plan.prop.is_none()
                    && plan.entries.is_empty()
                {
                    return false;
                }
                options.contains(&rd.template_up(t, plan.hops))
                    || plan.steps.iter().any(|s| match s {
                        Step::InOption(b) => options.contains(b),
                        Step::Iface(cid, _) => {
                            self.settled.choices[cid.index()].branches == options
                        }
                        _ => false,
                    })
            })
        })
    }

    /// The type of the list written whole that element `x` of template `t`
    /// is, or stands for: through a wrapper of one, and a select of one each
    /// of whose options holds one. None where it is none.
    fn whole_named(&self, t: TemplateId, mut x: ElemId) -> Option<ComponentType> {
        while let Some(k) = self.rd().one_held(t, x) {
            x = k;
        }
        if let Some(options) = self.options_of_one_pick(t, x) {
            let mut tys = options.iter().map(|&b| {
                let k = self.rd().only_elem(b)?;
                self.whole_named(b, k)
            });
            let first = tys.next()??;
            return (crate::components::values::over_value::is_over_value(first)
                && tys.all(|ty| ty == Some(first)))
            .then_some(first);
        }
        let ty = self.outlined(t).elems[x.index()].component_type;
        is_whole(ty).then_some(ty)
    }

    /// The lists a write to element `x` of template `t` as a whole lands
    /// on, in `out`: `x` or the list it stands for or passes the write to,
    /// through bare extends, lists of one list and wrappers of one, and
    /// the one of each option of a select of one (ACTIONS-1.4, #4531).
    fn lists_written(
        &mut self,
        t: TemplateId,
        mut x: ElemId,
        depth: u8,
        out: &mut Vec<(TemplateId, ElemId)>,
    ) {
        if depth > 16 {
            return;
        }
        while let Some(k) = self
            .rd()
            .one_held(t, x)
            .or_else(|| self.one_list_held(t, x))
        {
            x = k;
        }
        let (t, x) = self.bare_list_extend_source(t, x);
        let (list, was) = ((t, x), self.uncap(t, x));
        let before = out.len();
        self.list_written(t, x, depth, out);
        if out.len() == before || out.last() == Some(&list) {
            self.set_list_type(t, x, was);
        }
    }

    /// The lists a write to `x` of template `t`, which passes it on by no
    /// extend, lands on ([`lists_written`](Self::lists_written)).
    fn list_written(
        &mut self,
        t: TemplateId,
        x: ElemId,
        depth: u8,
        out: &mut Vec<(TemplateId, ElemId)>,
    ) {
        if let Some(options) = self.options_of_one_pick(t, x) {
            // Each option's list, where each can be written whole, all of
            // one type, of math values; else the select's entries are
            // written one by one.
            let mut lists = Vec::new();
            for &b in &options {
                let Some(k) = self.rd().only_elem(b) else {
                    return;
                };
                self.lists_written(b, k, depth + 1, &mut lists);
            }
            let over = |s: &Self, &(t, x): &(TemplateId, ElemId)| {
                let over = s.outlined(t).elems[x.index()].component_type.over_value();
                over.filter(|_| s.whole_pieces(t, x).is_some())
            };
            let first = lists.first().and_then(|l| over(self, l));
            if lists.len() == options.len()
                && first.is_some()
                && !self.copied_from_options(&options)
                && self.read_as_lists_written_whole(t, x, &lists)
                && lists.iter().all(|l| over(self, l) == first)
            {
                out.extend(lists);
            }
            return;
        }
        // A list whose content is a select of one, written or named there.
        let d = self.dast;
        let el = &self.outlined(t).elems[x.index()];
        let (node, scope) = (el.node, el.name_scope);
        if node != NodeId::NONE
            && el.extend.is_none()
            && whole_type(el.component_type).is_some()
            && d.attrs(node)
                .all(|a| matches!(d.attr_name(a), "name" | "type"))
        {
            let before = out.len();
            let select = match self.only_element(t, x) {
                Some(k) => Some(k),
                None => self.one_reference_content(node).and_then(|m| {
                    let rd = Reader::new(self.dast, &self.settled);
                    let p = rd.plan_ref_naming(&mut self.ar, t, scope, m).ok()?;
                    let plan = &self.ar.refs[p.index()];
                    if let Some(Step::Iface(cid, path)) = plan.steps.last()
                        && plan.prop.is_none()
                        && plan.entries.is_empty()
                    {
                        let (cid, path) = (*cid, path.clone());
                        out.extend(self.lists_in_cases(cid, &path, depth).unwrap_or_default());
                        return None;
                    }
                    self.one_named(p)
                }),
            };
            if out.len() > before {
                return;
            }
            if let Some(k) = select.filter(|&k| self.options_of_one_pick(t, k).is_some()) {
                return self.lists_written(t, k, depth + 1, out);
            }
        }
        out.push((t, x));
    }

    /// Each `$ref` child drawn in a graph that names a property holding
    /// points as one math (`$f.maxima`, `$c.xCriticalPoints[1]`) or a
    /// math's `vector` (CORE-REQUESTS row 221): the points, or the vector,
    /// drawn there as `<list extend="$f.maxima"/>` draws them, where the
    /// value alone would be drawn as a label. A linked copy of what holds
    /// the reference holds that `$ref` child too, so each of its holders
    /// that is drawn in a graph gets an element of its own.
    ///
    /// So is a bare reference to every item a component makes, by their
    /// name on it (a `<regularPolygon>`'s `$rp.vertices`), in a graph or
    /// where its holder only shows it: the points, not another polygon.
    ///
    /// So is a bare reference to a joined list (`$e $h`), or to one with a
    /// `hide`, where its holder only shows it: the list or an item of it
    /// that is hidden is not shown there (LISTS-1.5), which the list's one
    /// value can't say.
    ///
    /// So is a bare reference to a function in a `<piecewiseFunction>`
    /// (#4296): a piece, as `<function extend="$f"/>` is.
    pub(super) fn make_drawn_refs(&mut self) {
        for (t, id) in std::mem::take(&mut self.work.macros) {
            if let Some((holder, p, ty)) = self.piece_ref(t, id) {
                let e = self.make_drawn(t, Some(holder), p, ty);
                self.replace_ref_child(t, id, e);
                continue;
            }
            let holds = |kids: &[Child]| {
                kids.iter()
                    .any(|c| matches!(c, Child::Macro(k) if *k == id))
            };
            let warned = self.ar.warnings.len();
            let items = self.items_ref(t, id);
            let all = items.is_some();
            let list = items.or_else(|| self.joined_list_ref(t, id));
            let in_graph = all || list.is_none();
            let shown = list.is_some();
            let Some((p, over)) = list.or_else(|| self.drawn_ref(t, id)) else {
                // Planned only to ask what it names: what is wrong with it
                // is said where it is read. A clone's index (`$l[$i]` in a
                // copied iteration) names nothing where the copy stands.
                self.ar.warnings.truncate(warned);
                self.work.macros.push((t, id));
                continue;
            };
            let mut left = false;
            let at_top = holds(&self.outlined(t).children).then_some(None);
            let holders: Vec<Option<ElemId>> = ElemId::below(self.outlined(t).elems.len())
                .filter(|&e| holds(&self.outlined(t).elems[e.index()].children))
                .map(Some)
                .chain(at_top)
                .collect();
            for holder in holders {
                let drawn = in_graph && self.drawn_in_graph(t, holder)
                    || shown && self.shown_there(t, holder);
                if drawn {
                    let e = self.make_drawn(t, holder, p, over);
                    let kids = match holder {
                        Some(h) => &mut self.outlined_mut(t).elems[h.index()].children,
                        None => &mut self.outlined_mut(t).children,
                    };
                    for c in kids {
                        if matches!(c, Child::Macro(k) if *k == id) {
                            *c = Child::Elem(e);
                        }
                    }
                } else {
                    left = true;
                }
            }
            // A reference site, in no element's children, is built after the
            // document and is no element: it stays the reference.
            left |= (self.outlined(t).sites.iter())
                .any(|s| matches!(s.child, Child::Macro(k) if k == id));
            if left {
                self.work.macros.push((t, id));
            }
        }
    }

    /// The function `$ref` child `id` of template `t` names whole, when it
    /// is a piece of a piecewise function, with that one and its type.
    fn piece_ref(
        &mut self,
        t: TemplateId,
        id: RefChildId,
    ) -> Option<(ElemId, RefId, ComponentType)> {
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        let holder = owner?;
        let of = self.outlined(t).elems[holder.index()].component_type;
        if !of.plays(Role::PiecewiseFunction) || self.boxes.prior.contains(&m) {
            return None;
        }
        let scope = self.rd().child_scope(t, holder);
        let n = self.ar.refs.len();
        let found = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .and_then(|p| {
                let plan = &self.ar.refs[p.index()];
                if plan.prop.is_some() || !plan.entries.is_empty() {
                    return None;
                }
                let (rt, r) = self.rd().static_target(&self.ar, t, p)?;
                let ty = self.outlined(rt).elems[r.index()].component_type;
                ty.is_function().then_some((p, ty))
            });
        if found.is_none() {
            self.ar.truncate_refs(n);
        }
        found.map(|(p, ty)| (holder, p, ty))
    }

    /// What `$ref` child `id` of template `t` names and is drawn as, when
    /// a graph draws it so somewhere and it is no reference site.
    fn drawn_ref(&mut self, t: TemplateId, id: RefChildId) -> Option<(RefId, ComponentType)> {
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        // A property is named after a dot: nothing is planned for the rest.
        if self.dast.macro_path(m).len() < 2
            || self.boxes.prior.contains(&m)
            || self
                .outlined(t)
                .sites
                .iter()
                .any(|s| matches!(s.child, Child::Macro(k) if k == id))
        {
            return None;
        }
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        let found = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .and_then(|p| Some((p, self.drawn_as(p)?)));
        if found.is_none() {
            self.ar.truncate_refs(n);
        }
        found
    }

    /// What `$ref` child `id` of template `t` names when that is every
    /// point a component makes, by their name on it, with the list of
    /// points it is shown as.
    fn items_ref(&mut self, t: TemplateId, id: RefChildId) -> Option<(RefId, ComponentType)> {
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        // The name follows a dot: nothing is planned for the rest.
        if self.dast.macro_path(m).len() < 2 || self.boxes.prior.contains(&m) {
            return None;
        }
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        let found = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .filter(|&p| self.rd().names_all_items(&self.ar, t, p).is_some())
            .map(|p| (p, Role::PointValues.ty()));
        if found.is_none() {
            self.ar.truncate_refs(n);
        }
        found
    }

    /// What `$ref` child `id` of template `t` names when that is a joined
    /// list, or one with a `hide`, whole, a vertex's coordinates or a
    /// derivative's variables of differentiation, with the list's type.
    fn joined_list_ref(&mut self, t: TemplateId, id: RefChildId) -> Option<(RefId, ComponentType)> {
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        if self.boxes.prior.contains(&m) {
            return None;
        }
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        let found = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .and_then(|p| {
                // A vertex's coordinates (`$pg.vertices[2].xs`), planned as
                // the vertex: a list of maths (#2989).
                if self.rd().names_coordinates(&self.ar, p)
                    && !(self.ar.refs[p.index()].prop).is_some_and(|rp| rp.sel.is_list_parts())
                {
                    // One that may be in space is refused where it is read.
                    let space =
                        Reader::new(self.dast, &self.settled).is_in_space(&mut self.ar, t, p);
                    let ty = whole_type(Role::MathValues.ty())?;
                    return (!space).then_some((p, ty));
                }
                // A derivative's variables of differentiation (#5184).
                let plan = &self.ar.refs[p.index()];
                if plan.entries.is_empty()
                    && plan.prop.is_some_and(|rp| {
                        rp.sel.derived().is_some() && &*rp.name() == "derivVariables"
                    })
                {
                    return Some((p, whole_type(Role::MathValues.ty())?));
                }
                let x = self.names_whole(p)?;
                let up = self.rd().template_up(t, self.ar.refs[p.index()].hops);
                let ty = self.outlined(up).elems[x.index()].component_type;
                let whole = ty.is_over_value() || whole_type(ty) == Some(ty);
                (whole && !ty.lists_points() && self.may_hide_items(up, x, 0)).then_some((p, ty))
            });
        if found.is_none() {
            self.ar.truncate_refs(n);
        }
        found
    }

    /// Whether list `x` of template `t`, or the list it is again, joins
    /// several items or writes a `hide`.
    fn may_hide_items(&mut self, t: TemplateId, x: ElemId, depth: usize) -> bool {
        let el = &self.outlined(t).elems[x.index()];
        let (node, scope, extend) = (el.node, el.name_scope, el.extend);
        if depth > 16 {
            return false;
        }
        if node == NodeId::NONE {
            // The one a copied or an extended container holds, as the one it
            // is of (#5602).
            let lists = &self.settled;
            return (lists.held_copies.get(&(t, x)))
                .or_else(|| lists.linked_lists.get(&(t, x)))
                .copied()
                .and_then(|p| self.rd().static_target(&self.ar, t, p))
                .is_some_and(|(rt, of)| self.may_hide_items(rt, of, depth + 1));
        }
        if self.holds_several_items(node) || self.dast.attr_peek(node, "hide").is_some() {
            return true;
        }
        let n = self.ar.refs.len();
        let again = match (extend, self.only_element(t, x)) {
            (Some(p), _) => Some(p),
            (None, Some(k)) => return self.may_hide_items(t, k, depth + 1),
            (None, None) => {
                // An extend a list over a value was made from is no longer
                // the element's: read as written.
                let d = self.dast;
                d.attrs(node)
                    .find(|&a| crate::dast::is_extend_attr(d.attr_name(a)))
                    .map_or_else(
                        || {
                            d.children(node)
                                .iter()
                                .copied()
                                .find(|&n| d.kind(n) == NodeKind::Macro)
                        },
                        |a| self.rd().single_macro(a),
                    )
                    .and_then(|m| {
                        Reader::new(self.dast, &self.settled)
                            .plan_ref_naming(&mut self.ar, t, scope, m)
                            .ok()
                    })
            }
        };
        let found = again
            .and_then(|p| Some((self.names_whole(p)?, self.ar.refs[p.index()].hops)))
            .is_some_and(|(of, hops)| {
                let up = self.rd().template_up(t, hops);
                self.may_hide_items(up, of, depth + 1)
            });
        self.ar.truncate_refs(n);
        found
    }

    /// Whether list `node` holds a reference or an element among other
    /// items.
    fn holds_several_items(&self, node: NodeId) -> bool {
        let d = self.dast;
        let kids = d.children(node);
        let blank = |n: NodeId| d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty();
        kids.iter().any(|&n| d.kind(n) != NodeKind::Text)
            && kids.iter().filter(|&&n| !blank(n)).count() > 1
    }

    /// Whether the children of `owner` (the template's own when None) are
    /// only shown: the document's, a block's, or those of a group, a repeat
    /// or a choice that are.
    fn shown_there(&self, mut t: TemplateId, mut owner: Option<ElemId>) -> bool {
        loop {
            let Some(e) = owner else {
                let Some((pt, pe)) = self.outlined(t).parent else {
                    return true;
                };
                (t, owner) = (pt, Some(pe));
                continue;
            };
            let el = &self.outlined(t).elems[e.index()];
            if matches!(
                el.component_type.tag(),
                "document" | "p" | "span" | "div" | "li" | "section"
            ) {
                return true;
            }
            if !el.component_type.plays(Role::Group)
                && !matches!(el.body, Body::Repeat { .. } | Body::Choice(_))
            {
                return false;
            }
            owner = Some(el.name_scope).filter(|&s| s != ROOT_SCOPE && s != e);
        }
    }

    /// The list of type `over` reading reference `p`, made among the
    /// children of `holder`.
    fn make_drawn(
        &mut self,
        t: TemplateId,
        holder: Option<ElemId>,
        p: RefId,
        over: ComponentType,
    ) -> ElemId {
        let scope = holder.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let node = self.ar.refs[p.index()].node;
        let e = self
            .push_elem(t, node, over, StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        if over.is_over_value() {
            self.make_over_value(t, e, over);
        } else {
            // A list of the points a component makes, settled next.
            self.over_iterations.push((t, e));
        }
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.extend = Some(p);
        el.copy = CopyKind::Extend;
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        e
    }

    /// Whether the children of `owner` (the template's own when None) are
    /// drawn in a graph: a graph's, or those of a group, a repeat or a
    /// choice that is.
    fn drawn_in_graph(&self, mut t: TemplateId, mut owner: Option<ElemId>) -> bool {
        loop {
            let Some(e) = owner else {
                let Some((pt, pe)) = self.outlined(t).parent else {
                    return false;
                };
                (t, owner) = (pt, Some(pe));
                continue;
            };
            let el = &self.outlined(t).elems[e.index()];
            if el.component_type.graph_bounds().is_some() {
                return true;
            }
            if !el.component_type.plays(Role::Group)
                && !matches!(el.body, Body::Repeat { .. } | Body::Choice(_))
            {
                return false;
            }
            owner = Some(el.name_scope).filter(|&s| s != ROOT_SCOPE && s != e);
        }
    }

    /// What reference `p`, planned from template `t`, is drawn as in a
    /// graph: a list of points, for a property holding points or one of
    /// them; a list of one vector, for a math's `vector`. None for
    /// anything else, a coordinate of a point among them.
    fn drawn_as(&self, p: RefId) -> Option<ComponentType> {
        let plan = &self.ar.refs[p.index()];
        if plan.then.is_some() {
            return None;
        }
        let rp = plan.prop?;
        let (over, entries) = crate::components::values::over_value::drawn_as(rp.of, &rp.name())?;
        if plan.entries.len() > entries || !plan.entries.iter().all(EntryIndex::in_handle) {
            return None;
        }
        Some(over)
    }

    /// Whether reference `p` names one entry of a list of points by an
    /// index that is no literal (`$l.points[$n]`, `$pg.vertices[$k]`): an
    /// entry step of a point's width, the path's last, through elements
    /// alone. (A literal index names a point prop, no entry.)
    fn names_point_entry(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        matches!(&plan.entries[..], [entry] if entry.width == 2)
            && plan.then.is_none()
            && plan.prop.is_some()
            && plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
    }

    /// Whether reference `p`, planned from template `t`, names a math
    /// value by the type of what it names: a prop of an element that
    /// stands for an expression (`$f.minima`), or an entry inside one
    /// (`$f.minima[2]`). A `<math>`'s or a `<mathInput>`'s value is one
    /// value, one entry (LISTS-1.7).
    fn names_math_value(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if !plan.entries.iter().all(EntryIndex::in_handle) {
            return false;
        }
        let mut whole = plan.clone();
        whole.entries.clear();
        let mut last = None;
        for step in &whole.steps {
            match step {
                Step::Elem(x) => last = Some(*x),
                _ => return false,
            }
        }
        let Some(x) = last else {
            return false;
        };
        let rt = self.rd().template_up(t, whole.hops);
        let ty = self.outlined(rt).elems[x.index()].component_type;
        // A math, or a math input, is one value, so one entry (LISTS-1.7): a
        // list over its value reads it as one; a `<mathInput list>`'s value
        // is a list, whose items it reads (LISTS-1.7).
        let node = self.outlined(rt).elems[x.index()].node;
        let list_input = node != NodeId::NONE && self.dast.says_list(node) == Some(true);
        match whole.prop {
            None => list_input && ty.handle_sel().is_some(),
            Some(rp) if Some(rp.sel) == ty.handle_sel() => rp.of == ty && list_input,
            Some(rp) if rp.of != ty => false,
            // A math's `list`, its entries as a list, and its `matrixSize`
            // (#2996, #2987): a list over one reads its items.
            Some(rp) if rp.sel.derived().is_some() => {
                matches!(
                    &*rp.of.sel_name(rp.sel),
                    "list" | "matrixSize" | "derivVariables"
                )
            }
            Some(rp) => match rp.sel {
                // A declared prop that holds an expression, also of a type
                // that lists entries (a curve's `xCriticalPoints`, CORE-REQUESTS
                // row 192), not one of its entries.
                PropSel::At(PropAt::Position(i)) => {
                    (!ty.lists_entries() || i < ty.prop_defs().len()) && ty.expr_of(i).is_some()
                }
                _ => false,
            },
        }
    }
}

/// The one reference that is all of `n`'s content, a label or description
/// aside, and blank text.
fn one_content_macro(d: &crate::dast::Dast, n: NodeId) -> Option<NodeId> {
    let mut found = None;
    for &c in d.children(n) {
        match d.kind(c) {
            NodeKind::Text if d.str(c).trim().is_empty() => {}
            NodeKind::Element if matches!(d.str(c), "label" | "shortDescription") => {}
            NodeKind::Macro if found.is_none() => found = Some(c),
            _ => return None,
        }
    }
    found
}

/// Whether an element of type `ty` is one value, a math or a number: a
/// point of one coordinate (#4971).
fn one_coordinate(ty: crate::components::ComponentType) -> bool {
    crate::components::values::list::one_coordinate(ty, false)
}

/// Whether an element of type `ty`, a piece of a list of points or vectors,
/// is an entry of one coordinate: also a text, a boolean, or an input
/// ([`crate::components::values::list::one_coordinate`]). Not what gives a
/// point its coordinates, where an input gives them all.
fn piece_coordinate(ty: crate::components::ComponentType) -> bool {
    crate::components::values::list::one_coordinate(ty, true)
}
