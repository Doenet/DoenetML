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

/// Outlining, a list over a math value: reads the name table and the type
/// of what the one reference names, and writes the element's type and its
/// body.
impl Outlining<'_> {
    /// Whether element `e` of template `t`, of a type with an
    /// [`over_value`](ComponentType::over_value) type, reads as one
    /// reference alone: an `extend` and no children, or no `extend` and one
    /// reference among its children, and no attribute beside that a list
    /// over a value does not read.
    /// Such an element is settled once names resolve.
    pub(super) fn may_be_over_value(&self, el: NodeId, component_type: ComponentType) -> bool {
        if whole_type(component_type).is_none() {
            return false;
        }
        let d = self.dast;
        let mut extend = false;
        for a in d.attrs(el) {
            match d.attr_name(a) {
                // A `<list>`'s `type` says what it settled as; a list over
                // a value reads `maxNumber` too (ACTIONS-1.4), and passes
                // its `styleNumber` to its items (CORE-REQUESTS row 192), as
                // its display settings (LISTS-1.5).
                "name" | "type" | "maxNumber" | "styleNumber" | "hide" | "asList" => {}
                n if crate::document::DISPLAY_SETTINGS.contains(&n) => {}
                n if crate::dast::is_extend_attr(n) => extend = true,
                _ => return false,
            }
        }
        let mut macros = 0;
        for &n in d.children(el) {
            match d.kind(n) {
                NodeKind::Macro => macros += 1,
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
        let mut settled = self.settle_written_lists();
        settled.extend(self.settle_spatial_point_lists(&settled));
        // One may extend another written after it, so until none settles.
        let mut left = std::mem::take(&mut self.over_values);
        loop {
            let before = left.len();
            left.retain(|&(t, e)| {
                let made = self.settle_over_value(t, e);
                if made {
                    settled.insert((t, e));
                }
                !made
            });
            if left.is_empty() || left.len() == before {
                break;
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
        // before the settling, so the copy is boxed here.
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
                if plan.hops != 0 || plan.prop.is_some() || !settled.contains(&(t, c)) {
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
                let node = if el.source != NodeId::NONE {
                    el.source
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
                let Some(m) = self.rd().single_macro(a) else {
                    continue;
                };
                let rd = Reader::new(self.dast, &self.settled);
                let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, name_scope, m) else {
                    continue;
                };
                let plan = &self.ar.refs[p.index()];
                if plan.prop.is_some()
                    || !plan.entries.is_empty()
                    || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
                {
                    continue;
                }
                let Some(&Step::Elem(x)) = plan.steps.last() else {
                    continue;
                };
                let rt = self.rd().template_up(t, plan.hops);
                let ty = self.outlined(rt).elems[x.index()].component_type;
                // A list of values, or a repeat (a structural sequence
                // among them) or a collect, whose items are a capped list
                // of targets (ADR 0129, amended).
                let collection = matches!(
                    self.outlined(rt).elems[x.index()].body,
                    Body::Repeat { .. } | Body::Collect { .. }
                );
                if !collection && (ty.list_entry().is_none() || ty.lists_items()) {
                    continue;
                }
                crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.component_type = positions;
                el.planned_as = positions;
            }
        }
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
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, _) in tpl.elems.iter().enumerate() {
                let (t, x) = (TemplateId::from_index(ti), ElemId::from_index(ei));
                if made.contains(&(t, x)) || self.tables[t.index()].is_box(x) {
                    continue;
                }
                let el = &self.outlined(t).elems[x.index()];
                let Some(over) = el.component_type.over_value() else {
                    continue;
                };
                if !el.component_type.lists_points()
                    || el.extend.is_some()
                    || el.node == NodeId::NONE
                    || !d
                        .attrs(el.node)
                        .all(|a| matches!(d.attr_name(a), "name" | "type" | "asList" | "maxNumber"))
                {
                    continue;
                }
                let kids = d.children(el.node);
                if kids.is_empty()
                    || !kids
                        .iter()
                        .all(|&n| matches!(d.kind(n), NodeKind::Text | NodeKind::Macro))
                {
                    continue;
                }
                // A reference as a blank name: one alone is a piece of its
                // own, and one inside brackets an entry of that piece.
                const REF: &str = "\u{ff3f}";
                let text: String = kids
                    .iter()
                    .map(|&n| match d.kind(n) {
                        NodeKind::Text => d.str(n),
                        _ => REF,
                    })
                    .collect();
                // An array or a set (`[5,6]`) is no coordinates, which the
                // list's own planner reports, and an angle-bracket tuple
                // (`⟨3,4⟩`) it reads itself: such a list is left to it.
                if text.contains(['[', ']', '{', '}', '⟨', '⟩']) {
                    continue;
                }
                let pieces = crate::components::values::list::split_pieces(&text);
                let written = |piece: &str| crate::compile::tuple_dims(piece) != Some(2);
                let alone = pieces.iter().filter(|p| p.trim() == REF).count();
                let refs: Vec<NodeId> = kids
                    .iter()
                    .copied()
                    .filter(|&n| d.kind(n) == NodeKind::Macro)
                    .collect();
                // Each reference a piece of its own.
                if alone != refs.len() {
                    continue;
                }
                let spatial = pieces.iter().any(|p| p.trim() != REF && written(p));
                if spatial || !refs.is_empty() {
                    lists.push((t, x, over, el.name_scope, refs, spatial));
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
                    .map(|&m| self.other_dims(t, scope, m, 0))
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

    /// Whether reference `m`, written in `scope` of template `t`, names a
    /// point or a vector of other than two coordinates, as far as its
    /// DoenetML tells: one written so, one whose coordinates are one
    /// reference to such a point, or to a math, which holds as many as its
    /// value has. None where it names neither (#2989). `depth` is how many
    /// references led here, which a cycle would not end.
    fn other_dims(&mut self, t: TemplateId, scope: ElemId, m: NodeId, depth: u8) -> Option<bool> {
        let rd = Reader::new(self.dast, &self.settled);
        let p = rd.plan_ref_naming(&mut self.ar, t, scope, m).ok()?;
        self.other_dims_of(t, p, depth)
    }

    /// [`other_dims`](Self::other_dims) of the reference planned as `p`.
    fn other_dims_of(&mut self, t: TemplateId, p: RefId, depth: u8) -> Option<bool> {
        use crate::components::TextKind;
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
        let el = &self.outlined(rt).elems[e.index()];
        let (node, scope, extend, ty) = (el.node, el.name_scope, el.extend, el.component_type);
        if !matches!(ty.text_kind(), Some(TextKind::Coords(..)))
            || self.tables[rt.index()].is_box(e)
        {
            return None;
        }
        if plan
            .prop
            .is_some_and(|rp| matches!(rp.sel, PropSel::Parts { list: true, .. }))
            || plan
                .prop
                .is_some_and(|rp| rp.sel.parts().len() != crate::limits::MAX_POINT_DIMS)
        {
            return None;
        }
        if node == NodeId::NONE {
            return Some(false);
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
        // A math of one literal tuple of two has two; any other may have as
        // many as its value.
        let math = self.rd().ref_value_kind(&self.ar, rt, q)
            == Some(crate::compile::read::ValueKind::Math);
        let two = self
            .rd()
            .static_target(&self.ar, rt, q)
            .is_some_and(|(mt, me)| {
                let node = self.outlined(mt).elems[me.index()].node;
                node != NodeId::NONE
                    && !d.children(node).is_empty()
                    && d.children(node)
                        .iter()
                        .all(|&n| d.kind(n) == NodeKind::Text)
                    && crate::compile::tuple_dims(
                        &d.children(node)
                            .iter()
                            .map(|&n| d.str(n))
                            .collect::<String>(),
                    ) == Some(2)
            });
        Some(math && !two)
    }

    /// Each list of its own literal pieces that an element writes as a
    /// whole (ACTIONS-1.4): what a `target` names, or a `<mathInput list>`'s
    /// `bindValueTo`, with no prop or index. It is made a list over a
    /// value of its own, the list of its pieces, an essential math cell,
    /// so a write may change its count. Returns the lists made so.
    fn settle_written_lists(&mut self) -> HashSet<(TemplateId, ElemId)> {
        let d = self.dast;
        let mut writers: Vec<(TemplateId, ElemId, NodeId)> = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element {
                    continue;
                }
                // An action's `target` is what it writes; an operator's
                // (`<indexOf target>`) is what it reads.
                let acts = el.component_type.def().triggers.is_some();
                let attr = match d.attr_peek(el.node, "target") {
                    Some(a) if acts => Some(a),
                    Some(_) => None,
                    None if d.attr_peek(el.node, "list").is_some() => {
                        d.attr_peek(el.node, "bindValueTo")
                    }
                    None => None,
                };
                let m = attr.and_then(|a| self.rd().single_macro(a)).or_else(|| {
                    // A list input bound by its content, one reference
                    // (`<mathInput list>$l</mathInput>`), writes it as by
                    // `bindValueTo` (INTERACTION-1.7, #3610).
                    (acts_on_content(d, el.node)).then(|| one_content_macro(d, el.node))?
                });
                if let Some(m) = m {
                    writers.push((TemplateId::from_index(ti), ElemId::from_index(ei), m));
                }
            }
        }
        let mut made = HashSet::default();
        for (t, e, m) in writers {
            let scope = self.outlined(t).elems[e.index()].name_scope;
            let rd = Reader::new(self.dast, &self.settled);
            let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, scope, m) else {
                continue;
            };
            let plan = &self.ar.refs[p.index()];
            if plan.hops != 0 || plan.prop.is_some() || !plan.entries.is_empty() {
                continue;
            }
            let Some(&Step::Elem(x)) = plan.steps.last() else {
                continue;
            };
            if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
                continue;
            }
            // A bare extend of a list passes the write to the list it
            // extends (#4106): that list is the one written, and the
            // extend is settled over the same value.
            // A wrapper of one written is its component (LISTS-2.4).
            let mut x = x;
            while let Some(k) = self
                .rd()
                .one_held(t, x)
                .or_else(|| self.one_list_held(t, x))
            {
                x = k;
            }
            let x = self.bare_list_extend_source(t, x).unwrap_or(x);
            if made.contains(&(t, x)) {
                continue;
            }
            let el = &self.outlined(t).elems[x.index()];
            let Some(over) = whole_type(el.component_type) else {
                continue;
            };
            // Its own pieces alone: text, no reference, element or extend,
            // and no attribute a list over a value does not read
            // (`maxNumber`, a display setting), so it keeps those.
            let own = el.extend.is_none()
                && el.node != NodeId::NONE
                && d.children(el.node)
                    .iter()
                    .all(|&n| d.kind(n) == NodeKind::Text)
                && d.attrs(el.node)
                    .all(|a| matches!(d.attr_name(a), "name" | "type" | "asList" | "maxNumber"));
            // A bare copy of such a list has one of its own, of the same
            // pieces (#4106): its extend dropped, the list it copies kept.
            let copied = if own {
                None
            } else {
                self.copied_own_pieces(t, x)
            };
            if !(own || copied.is_some()) || self.tables[t.index()].is_box(x) {
                continue;
            }
            if let Some(node) = copied {
                self.outlined_mut(t).elems[x.index()].extend = None;
                self.settled.copied_lists.insert((t, x), node);
            }
            self.make_over_value(t, x, over);
            made.insert((t, x));
        }
        made
    }

    /// The list element `x` of template `t` passes a write to, through
    /// bare extends (an `extend` in this template, no children, and no
    /// attribute but `name` and `type`) and lists that are one list again
    /// (`<list name="l3">$l</list>`: its content one reference to a list,
    /// and no attribute but `name` and `type`), when `x` is one; None
    /// otherwise.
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
        let mut held = None;
        for child in &el.children {
            match child {
                Child::Text(s) if d.strings.get(*s).trim().is_empty() => {}
                Child::Elem(k) if held.is_none() => held = Some(*k),
                _ => return None,
            }
        }
        let k = held?;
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

    fn bare_list_extend_source(&mut self, t: TemplateId, x: ElemId) -> Option<ElemId> {
        let d = self.dast;
        let mut at = x;
        let mut found = None;
        for _ in 0..16 {
            let el = &self.outlined(t).elems[at.index()];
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
            if plan.hops != 0 || plan.prop.is_some() || !plan.entries.is_empty() {
                break;
            }
            if whole_type(self.outlined(t).elems[src.index()].component_type).is_none() {
                break;
            }
            at = src;
            found = Some(src);
        }
        found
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
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.component_type = over;
        el.planned_as = over;
        let item = over.def().item.expect("a list over a value has an item").ty;
        let sub = self.push_template(Some((t, e)));
        let it = self.add_synthetic(sub, item, StrId::NONE);
        self.outlined_mut(sub).children = vec![Child::Elem(it)];
        self.outlined_mut(t).elems[e.index()].body = Body::Repeat { template: sub };
    }

    /// Settle element `e` of template `t` ([`settle_over_values`](
    /// Self::settle_over_values)): whether it is a list over a math value.
    fn settle_over_value(&mut self, t: TemplateId, e: ElemId) -> bool {
        if self.tables[t.index()].is_box(e) {
            return false;
        }
        let el = &self.outlined(t).elems[e.index()];
        let (node, name_scope, ty) = (el.node, el.name_scope, el.component_type);
        let Some(over) = whole_type(ty) else {
            return false;
        };
        // One of texts or booleans is over the text another holds, not over
        // a math.
        let of_text = ty.over_value().is_none();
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
            return false;
        };
        let rd = Reader::new(self.dast, &self.settled);
        let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, name_scope, m) else {
            return false;
        };
        // One entry of a point list (`$l.points[$n]`): a list of it, or
        // of none, by the index (ADR 0074).
        if !of_text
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
        let extends_over_value = one_list && {
            let plan = &self.ar.refs[p.index()];
            matches!(plan.steps[..], [Step::Elem(x)]
            if plan.hops == 0
                && plan.prop.is_none()
                && plan.entries.is_empty()
                && {
                    let source = self.outlined(t).elems[x.index()].component_type;
                    match of_text {
                        true => source == over,
                        false => crate::components::values::over_value::is_over_value(source),
                    }
                })
        };
        if !extends_over_value && (of_text || !self.names_math_value(t, p)) {
            return false;
        }
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        // It reads the reference itself, as its `extend` attribute or its
        // child: no copy of what it names.
        self.outlined_mut(t).elems[e.index()].extend = None;
        self.make_over_value(t, e, over);
        true
    }

    /// Each `$ref` child drawn in a graph that names a property holding
    /// points as one math (`$f.maxima`, `$c.xCriticalPoints[1]`) or a
    /// math's `vector` (CORE-REQUESTS row 221): the points, or the vector,
    /// drawn there as `<list extend="$f.maxima"/>` draws them, where the
    /// value alone would be drawn as a label. A linked copy of what holds
    /// the reference holds that `$ref` child too, so each of its holders
    /// that is drawn in a graph gets an element of its own.
    pub(super) fn make_drawn_refs(&mut self) {
        for (t, id) in std::mem::take(&mut self.work.macros) {
            let holds = |kids: &[Child]| {
                kids.iter()
                    .any(|c| matches!(c, Child::Macro(k) if *k == id))
            };
            let Some((p, over)) = self.drawn_ref(t, id) else {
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
                if self.drawn_in_graph(t, holder) {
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
            if left {
                self.work.macros.push((t, id));
            }
        }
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
        self.make_over_value(t, e, over);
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
        let list_input = node != NodeId::NONE
            && self.dast.attr_peek(node, "list").is_some_and(|a| {
                !self
                    .rd()
                    .attr_text(a)
                    .is_some_and(|v| v.trim().eq_ignore_ascii_case("false"))
            });
        match whole.prop {
            None => list_input && ty.handle_sel().is_some(),
            Some(rp) if Some(rp.sel) == ty.handle_sel() => rp.of == ty && list_input,
            Some(rp) if rp.of != ty => false,
            // A math's `list`, its entries as a list, and its `matrixSize`
            // (#2996, #2987): a list over one reads its items.
            Some(rp) if rp.sel.derived().is_some() => {
                matches!(&*rp.of.sel_name(rp.sel), "list" | "matrixSize")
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

/// Whether `n` is a list input with no binding but its content: `list`
/// on, no `bindValueTo` and no `prefill`.
fn acts_on_content(d: &crate::dast::Dast, n: NodeId) -> bool {
    d.attr_peek(n, "list").is_some()
        && d.attr_peek(n, "bindValueTo").is_none()
        && d.attr_peek(n, "prefill").is_none()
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
