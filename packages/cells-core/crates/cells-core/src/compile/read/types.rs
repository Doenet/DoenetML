//! The typing stage's reads (ADR 0076 §8): every element's author type and
//! every reference's, from what outlining settled and the declarations,
//! and no value.
//!
//! A reference's type is walked along its path element by element: a name,
//! an iteration of a repeat, an item of a collection, a pick, an interface
//! name, each typed by §5 (one component stands in as it; several branches
//! join at the one type each *is a*), then the prop by its declared type
//! and each `[k]` by §6. Planning's own type question
//! ([`SourceReader::ref_value_kind`]) checks its answers against these in
//! debug builds, so every document a test loads compares the two (ADR
//! 0076, Migration step 3).

use crate::compile::*;
use crate::components::{PropType, ResponseKind, TypeDecl, types::join};

/// What a reference reads, to an author.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::compile) enum Typed {
    /// A value of the type.
    Is(PropType),
    /// It names nothing: the missing value (ADR 0046), of whatever type
    /// its place wants.
    Missing,
    /// The templates alone do not tell: a whole iteration of several
    /// components, a branch interface the branches disagree on, a group of
    /// several components.
    Unknown,
}

impl SourceReader<'_> {
    /// The kind of entry element `node`, of type `ty`, lists: what its
    /// `type` names where the type's entries follow it (ADR 0074: a
    /// `<sequence type="math">` lists maths), else the type's own.
    pub(in crate::compile) fn own_entry_kind(
        &self,
        ty: ComponentType,
        node: NodeId,
    ) -> Option<EntryKind> {
        if !ty.entries_by_type() {
            return ty.list_entry();
        }
        let written = (node != NodeId::NONE)
            .then(|| self.dast.attr_peek(node, "type"))
            .flatten()
            .and_then(|a| self.attr_text(a));
        ty.entry_by_type(written.as_deref())
    }

    /// The node element `e` of template `t` is written at: its own, else
    /// for a clone, made of none, that of what it was made from.
    fn written_node(&self, ar: &Arenas, mut t: TemplateId, mut e: ElemId) -> Option<NodeId> {
        for _ in 0..16 {
            let el = self.elem(t, e);
            if let Some(n) = [el.node, el.source()]
                .into_iter()
                .find(|&n| n != NodeId::NONE)
            {
                return Some(n);
            }
            (t, e) = self.static_target(ar, t, el.extend?)?;
        }
        None
    }

    /// The `type` attribute that decides element `e` of template `t`'s
    /// entries: its own where written, else that of what it extends, an
    /// extend being the same element again.
    pub(in crate::compile) fn type_written(
        &self,
        ar: &Arenas,
        mut t: TemplateId,
        mut e: ElemId,
    ) -> Option<crate::dast::AttrId> {
        for _ in 0..16 {
            let n = self.written_node(ar, t, e)?;
            if let Some(a) = self.dast.attr_peek(n, "type") {
                return Some(a);
            }
            (t, e) = self.static_target(ar, t, self.elem(t, e).extend?)?;
        }
        None
    }

    /// The type of element `e` of template `t` (ADR 0076 §5): its
    /// declared type, or for a composite the type of what is written in
    /// it. `None` where that is no one type.
    pub(in crate::compile) fn elem_author_type(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ComponentType> {
        let el = self.elem(t, e);
        let ty = el.component_type;
        if ty.type_decl() != TypeDecl::ByElement || ty.structure_kind().is_none() {
            return Some(ty);
        }
        match el.body {
            // A select's pick, a conditional's case: the one type each
            // branch is.
            Body::Choice(cid) => self.branches_type(&self.choice(cid).branches),
            // A repeat holds any number of iterations: a list, not a value.
            Body::Repeat { .. } => None,
            Body::Collect { .. } => None,
            // A group of one stands in as it.
            Body::Plain => self.elem_author_type(t, self.alone(&el.children, t)?),
        }
    }

    /// The one element `children` hold, nothing shown beside it: text there
    /// (`2<math>x</math>`) makes them content, read whole (PLACEMENT-1.1).
    fn alone(&self, children: &[Child], t: TemplateId) -> Option<ElemId> {
        let mut shown = children.iter().filter(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            c => !self.uncounted(t, c),
        });
        match (shown.next(), shown.next()) {
            (Some(&Child::Elem(e)), None) => Some(e),
            _ => None,
        }
    }

    /// The one element template `t` holds, no text beside it.
    pub(in crate::compile) fn only_elem(&self, t: TemplateId) -> Option<ElemId> {
        self.alone(&self.outlined(t).children, t)
    }

    /// The one element a group of one (or a group of one group of one, ...)
    /// stands in as (ADR 0076 §5): `None` for any other element.
    pub(in crate::compile) fn stands_in_element(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let el = self.elem(t, e);
        if el.component_type.type_decl() != TypeDecl::ByElement
            || el.component_type.structure_kind().is_none()
            || !matches!(el.body, Body::Plain)
        {
            return None;
        }
        let c = self.alone(&el.children, t)?;
        Some(self.stands_in_element(t, c).unwrap_or(c))
    }

    /// Whether choice `cid` is a reactive one whose every case, an else
    /// among them, holds one element, the elements' types joining: one
    /// that stands in as the component of the case chosen (§5).
    pub(in crate::compile) fn one_component_cases(&self, cid: ChoiceId) -> bool {
        self.choice(cid)
            .conditions
            .last()
            .is_some_and(|c| c.is_none())
            && self.one_component_each_case(cid)
    }

    /// The same, whether or not the last case is an else: with none, what
    /// a tag made from it is made of is missing while no case is shown.
    pub(in crate::compile) fn one_component_each_case(&self, cid: ChoiceId) -> bool {
        let def = self.choice(cid);
        def.reactive
            && !def.branches.is_empty()
            && def.branches.iter().all(|&b| self.one_elem(b).is_some())
            && self.branches_type(&def.branches).is_some()
    }

    /// The plan of the component reference `p`, planned from template
    /// `t`, stands in as (§5), where it names a group of one or a reactive
    /// choice whose cases each hold one: the group's one element, or the
    /// chosen case's through the choice's interface. None for any other
    /// reference, a prop or an index included.
    pub(in crate::compile) fn stand_in_plan(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<RefId> {
        self.stand_in_plan_of(ar, t, p, false)
    }

    /// [`stand_in_plan`](Self::stand_in_plan), of a conditional with no
    /// else too: its props are missing while no case is shown.
    pub(in crate::compile) fn stand_in_plan_each_case(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<RefId> {
        self.stand_in_plan_of(ar, t, p, true)
    }

    /// The component types reference `p`, planned from template `t`, may
    /// name through the choice its path ends at: each case's or option's.
    /// Empty where it ends at none.
    pub(in crate::compile) fn chosen_types(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Vec<ComponentType> {
        let plan = &ar.refs[p.index()];
        let member = |b: TemplateId, x: Option<ElemId>| {
            x.map(|x| {
                let x = self.stands_in_element(b, x).unwrap_or(x);
                self.outlined(b).elems[x.index()].component_type
            })
        };
        match &plan.steps[..] {
            [.., Step::Iface(cid, path)] => (self.choice(*cid).branches.iter())
                .filter_map(|&b| match path.is_empty() {
                    true => member(b, self.one_elem(b)),
                    false => member(b, self.iface_member(b, path)),
                })
                .collect(),
            [
                ..,
                Step::Elem(x),
                Step::Item(crate::components::Collection::Picks, _),
            ] => {
                let Ok((_, Some((rt, re)))) = self.ref_target(ar, t, p) else {
                    return Vec::new();
                };
                // The path's last element: the select, or its pick's.
                let at = match self.outlined(rt).elems.get(x.index()) {
                    Some(el) if re == *x && matches!(el.body, Body::Choice(_)) => (rt, *x),
                    _ => match self.outlined(rt).parent {
                        Some(up) => up,
                        None => return Vec::new(),
                    },
                };
                match self.outlined(at.0).elems[at.1.index()].body {
                    Body::Choice(cid) => (self.choice(cid).branches.iter())
                        .filter_map(|&b| member(b, self.one_elem(b)))
                        .collect(),
                    _ => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }

    fn stand_in_plan_of(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        with_no_else: bool,
    ) -> Option<RefId> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let Ok((_, Some((rt, re)))) = self.ref_target(ar, t, p) else {
            return None;
        };
        if !matches!(plan.steps.last(), Some(&Step::Elem(x)) if x == re) {
            return None;
        }
        let mut stand_in = plan.clone();
        if let Some(one) = self.stands_in_element(rt, re) {
            *stand_in.steps.last_mut().expect("a last step") = Step::Elem(one);
        } else if let Body::Choice(cid) = self.outlined(rt).elems[re.index()].body
            && let one = self.settled.case_ones.get(&cid).copied()
            && match one {
                Some(_) => with_no_else || self.choice(cid).conditions.ends_with(&[None]),
                None if with_no_else => self.one_component_each_case(cid),
                None => self.one_component_cases(cid),
            }
        {
            (stand_in.steps).push(Step::Iface(cid, one.into_iter().collect()));
        } else {
            return None;
        }
        Some(ar.push_ref(stand_in))
    }

    /// The type of a template that holds one component and no text beside
    /// it.
    fn template_type(&self, t: TemplateId) -> Option<ComponentType> {
        self.elem_author_type(t, self.only_elem(t)?)
    }

    /// The reference that is all template `t` holds, blank text aside.
    fn bare_reference(&self, t: TemplateId) -> Option<NodeId> {
        let mut kids = self.outlined(t).children.iter().filter(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            c => !self.uncounted(t, c),
        });
        let (Some(&Child::Macro(id)), None) = (kids.next(), kids.next()) else {
            return None;
        };
        let child = self.outlined(t).ref_children[id.index()];
        child.owner.is_none().then_some(child.node)
    }

    /// The one type every branch is, each branch holding one component.
    pub(in crate::compile) fn branches_type(
        &self,
        branches: &[TemplateId],
    ) -> Option<ComponentType> {
        let types: Option<Vec<ComponentType>> =
            branches.iter().map(|&b| self.template_type(b)).collect();
        join(&types?)
    }

    /// Whether reference `p`, planned from template `t`, names a repeat, a
    /// collect or a list whose content decides its entries' type (a
    /// `<sort>`) itself, whole: no prop, no entry. That is a list, not one
    /// value (ADR 0076 §5), which [`ref_type`](Self::ref_type) leaves
    /// [`Typed::Unknown`].
    pub(in crate::compile) fn ref_names_a_list(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let mut t = t;
        for _ in 0..plan.hops {
            let Some((pt, _)) = self.outlined(t).parent else {
                return false;
            };
            t = pt;
        }
        match plan.steps.last() {
            Some(Step::Elem(e)) if plan.steps.len() == 1 => {
                let el = &self.outlined(t).elems[e.index()];
                matches!(el.body, Body::Repeat { .. } | Body::Collect { .. })
                    // A list whose entries' type its content decides (a
                    // `<sort>`), not a selection that may draw one.
                    || el.component_type.lists_entries()
                        && crate::components::structure::one_draw_count_attr(el.component_type)
                            .is_none()
                        && el
                            .component_type
                            .default_sel()
                            .and_then(|sel| el.component_type.sel_type(sel))
                            == Some(PropType::ByElement)
            }
            _ => false,
        }
    }

    /// The kind of the value response `r` of template `t` records (ADR
    /// 0098), when it is one: a text a when reads by name as no text is a
    /// math, as the condition reads it there.
    pub(in crate::compile) fn value_response_kind(
        &self,
        ar: &Arenas,
        t: TemplateId,
        r: ElemId,
    ) -> Option<ValueKind> {
        let (p, _) = self
            .settled
            .value_responses
            .iter()
            .filter(|((at, _), _)| *at == t)
            .flat_map(|(_, made)| made.iter())
            .find(|&&(_, x)| x == r)?;
        let mut reads = self
            .settled
            .submitted
            .iter()
            .filter(|&(&(at, _, _), &x)| at == t && x == r)
            .map(|(&key, _)| key)
            .peekable();
        let read_as_math = reads.peek().is_some()
            && !reads.any(|(at, scope, m)| {
                // One in a case, or in what holds one, is the text it is.
                self.node_reads_text(at, scope, m) || self.dast.names_by_what_holds_it(m)
            });
        match self.ref_value_kind(ar, t, *p)? {
            ValueKind::Text if read_as_math => Some(ValueKind::Math),
            kind => Some(kind),
        }
    }

    /// The kind of response the component an answer in template `t` records,
    /// element `x` `hops` templates up, makes; none for no input.
    fn recorded_kind(&self, t: TemplateId, (hops, x): (u32, ElemId)) -> Option<ResponseKind> {
        self.outlined(self.template_up(t, hops)).elems[x.index()]
            .component_type
            .response()
    }

    /// The type of reference `p`, planned from template `t`, walked along
    /// its path (ADR 0076 §8).
    pub(in crate::compile) fn ref_type(&self, ar: &Arenas, t: TemplateId, p: RefId) -> Typed {
        let plan = &ar.refs[p.index()];
        // A math's text or LaTeX after its prop is a text (#4417).
        if let Some(then) = plan.then {
            return Typed::Is(crate::components::PropType::Is(then.role().ty()));
        }
        // A prop of a made row an index into a list names, of the row's
        // type (`$c[2].anchor`, #4176).
        if let (Some(rp), Some(Step::Item(Collection::Items | Collection::ListPoints, _))) =
            (plan.prop, plan.steps.last())
            && plan.entries.is_empty()
            && let Some(ty) = rp.of.sel_type(rp.sel)
            && [
                EntryKind::Math,
                EntryKind::Number,
                EntryKind::Text,
                EntryKind::Boolean,
            ]
            .iter()
            .any(|&k| rp.of == crate::components::entry_row_type(k))
        {
            return Typed::Is(ty);
        }
        let mut t = t;
        for _ in 0..plan.hops {
            let Some((pt, _)) = self.outlined(t).parent else {
                return Typed::Unknown;
            };
            t = pt;
        }
        let mut cur: Option<ElemId> = None;
        let mut ty: Option<ComponentType> = None;
        // The element the path is at, whose own props a named prop may be
        // (a collect's `count`), where `ty` is what is written in it.
        let mut own: Option<ComponentType> = None;
        for (k, step) in plan.steps.iter().enumerate() {
            own = None;
            match step {
                Step::Nothing => return Typed::Missing,
                Step::Elem(e) => {
                    cur = Some(*e);
                    ty = self.elem_author_type(t, *e);
                    own = Some(self.elem(t, *e).component_type);
                }
                Step::Iter(_) => {
                    let Some(Body::Repeat { template }) =
                        cur.map(|c| &self.outlined(t).elems[c.index()].body)
                    else {
                        return Typed::Unknown;
                    };
                    t = *template;
                    cur = None;
                    ty = self.template_type(t);
                    // An iteration that is one bare reference (`$v`), named
                    // whole: what that reference reads (CORE-REQUESTS row 3).
                    if ty.is_none()
                        && k + 1 == plan.steps.len()
                        && plan.prop.is_none()
                        && plan.entries.is_empty()
                        && let Some(id) = self.bare_reference(t)
                    {
                        // Planned apart: the iteration's own plan reports it.
                        let mut apart = ar.apart();
                        return match self.plan_ref_naming(&mut apart, t, ROOT_SCOPE, id) {
                            // A property's cell is not reached through it.
                            Ok(q)
                                if apart.refs[q.index()].prop.is_none()
                                    && apart.refs[q.index()].entries.is_empty() =>
                            {
                                self.ref_type(&apart, t, q)
                            }
                            _ => Typed::Unknown,
                        };
                    }
                }
                Step::Item(Collection::Gathered, _) => {
                    let Some(Body::Collect { component_type, .. }) =
                        cur.map(|c| &self.outlined(t).elems[c.index()].body)
                    else {
                        return Typed::Unknown;
                    };
                    ty = Some(*component_type);
                }
                Step::Item(Collection::ListPoints, _) => {
                    ty = Some(match cur {
                        Some(c) => super::refs::list_row_type(
                            self.outlined(t).elems[c.index()].component_type,
                        ),
                        None => Role::ListPoint.ty(),
                    })
                }
                Step::Item(Collection::Items, _) => {
                    ty = cur.and_then(|c| self.item_type(t, c));
                }
                Step::Item(Collection::Picks, _) => {
                    let Some(Body::Choice(cid)) =
                        cur.map(|c| &self.outlined(t).elems[c.index()].body)
                    else {
                        return Typed::Unknown;
                    };
                    cur = None;
                    let branches = &self.choice(*cid).branches;
                    ty = self.branches_type(branches);
                    // What follows is in the option, the only one.
                    if let [only] = branches[..] {
                        t = only;
                    }
                }
                Step::Item(..) => return Typed::Unknown,
                // The pick as one option's: that option's template.
                Step::InOption(b) => {
                    t = *b;
                    cur = None;
                    ty = self.template_type(t);
                }
                // A name in a gathered item: its one type (planning refuses
                // names of several), read as the first item's.
                Step::Named(map) => {
                    let Some(&(nt, _, ne)) = map.first() else {
                        return Typed::Unknown;
                    };
                    t = nt;
                    cur = Some(ne);
                    ty = self.elem_author_type(t, ne);
                    own = Some(self.elem(t, ne).component_type);
                }
                Step::Iface(cid, id) => {
                    // Typed over every component of the name (CHOICES-1.5).
                    let hits: Vec<(TemplateId, ElemId)> = self
                        .choice(*cid)
                        .branches
                        .iter()
                        .filter_map(|&b| match self.iface_hit(b, id) {
                            NameHit::One(x) => Some((b, x)),
                            _ => None,
                        })
                        .collect();
                    let types: Option<Vec<ComponentType>> = hits
                        .iter()
                        .map(|&(b, x)| self.elem_author_type(b, x))
                        .collect();
                    let Some(&(bt, be)) = hits.first() else {
                        return Typed::Unknown;
                    };
                    t = bt;
                    cur = Some(be);
                    ty = types.and_then(|types| join(&types));
                }
            }
        }
        // A prop the element itself has is its own; anything else is of
        // what is written in it.
        let ty = match (plan.prop, own) {
            (Some(rp), Some(o)) if rp.sel_on(o).is_some() => Some(o),
            _ => ty,
        };
        let Some(ty) = ty else {
            return Typed::Unknown;
        };
        let read = match plan.prop {
            None => match ty.default_sel() {
                Some(sel) => ty.sel_type(sel),
                // A bare reference to an object is the object.
                None => Some(PropType::Is(ty)),
            },
            Some(rp) => rp.sel_on(ty).and_then(|sel| {
                ty.sel_type(sel).or_else(|| {
                    // A private prop that holds a text (a choice input's
                    // `submittedValue`, which `$a.submittedResponse` of a
                    // choice answer reads, #4487): no author names it, but
                    // a reference reaches it as its text.
                    let pi = ty.prop_index(&ty.sel_name(sel))?;
                    ty.prop_defs()[pi]
                        .text
                        .then(|| PropType::Is(Role::TextValue.ty()))
                })
            }),
        };
        // A list's entries a literal `type` names (ADR 0074).
        let read = match read {
            Some(PropType::ByElement) if ty.entries_by_type() => {
                let written = cur
                    .and_then(|c| self.type_written(ar, t, c))
                    .and_then(|a| self.attr_text(a));
                match ty
                    .entry_by_type(written.as_deref())
                    .and_then(|k| k.author_type())
                {
                    Some(PropType::Is(entry)) => Some(PropType::ListOf(entry)),
                    _ => read,
                }
            }
            // What an answer's input decides (ANSWERS-1.3): a text answer's
            // response is a text, a boolean answer's a boolean, any other
            // answer's a math.
            Some(PropType::ByElement)
                if (ty.def().machinery == Some(crate::components::Machinery::Answer)
                    || ty.plays(Role::Response))
                    && let Some(c) = cur =>
            {
                // A response record is of the kind of the input it records
                // (#3706): a boolean input's a boolean, a text input's a
                // text; any other's what the declaration reads.
                if ty.plays(Role::Response) {
                    let input = self
                        .settled
                        .answer_responses
                        .iter()
                        .filter(|((at, _), _)| *at == t)
                        .flat_map(|(_, made)| made.iter())
                        .find(|&&(_, r)| r == c)
                        .map(|&(of, _)| self.recorded_kind(t, of));
                    let typed = match input {
                        Some(Some(ResponseKind::Boolean(_))) => {
                            Some(PropType::Is(Role::BooleanValue.ty()))
                        }
                        Some(Some(ResponseKind::Text(_))) => {
                            Some(PropType::Is(Role::TextValue.ty()))
                        }
                        Some(Some(ResponseKind::Math(_))) => {
                            Some(PropType::Is(Role::MathValue.ty()))
                        }
                        // A line it records, a line (TYPES-2.2, #4481).
                        None if let Some((_, ty)) = self.object_response(ar, t, c) => {
                            Some(PropType::Is(ty))
                        }
                        // A value it records (ADR 0098), of its value's
                        // kind: a text a text, as it holds it (#3680).
                        None => (self.value_response_kind(ar, t, c))
                            .and_then(recorded_type)
                            .map(PropType::Is)
                            .or(read),
                        _ => read,
                    };
                    let Some(mut typed) = typed else {
                        return Typed::Unknown;
                    };
                    for _ in &plan.entries {
                        match typed.entry() {
                            Some(entry) => typed = entry,
                            None => return Typed::Unknown,
                        }
                    }
                    return Typed::Is(typed);
                }
                // A clone (an answer in a copy of a section) is read as the
                // answer it was copied from, followed back.
                let (mut at, mut node) = ((t, c), self.elem(t, c).node);
                for _ in 0..16 {
                    if node != NodeId::NONE {
                        break;
                    }
                    let Some(p) = self.elem(at.0, at.1).extend else {
                        break;
                    };
                    let Ok((_, Some(next))) = self.ref_target(ar, at.0, p) else {
                        break;
                    };
                    at = next;
                    node = self.elem(at.0, at.1).node;
                }
                if node == NodeId::NONE {
                    return Typed::Unknown;
                }
                let (t, c) = at;
                // Its one response, where no input of its own decides it.
                if let Some(ty) = self.one_response_type(ar, t, c) {
                    return Typed::Is(PropType::Is(ty));
                }
                // The one input written in it says what its response is.
                let mut inputs = (self.elem_children(t, c).into_iter())
                    .filter_map(|k| self.outlined(t).elems[k.index()].component_type.response());
                let own = inputs.next().filter(|_| inputs.next().is_none());
                match self.answer_is_text(t, c, node) {
                    Ok(_) if matches!(own, Some(ResponseKind::Text(_))) => {
                        Some(PropType::Is(Role::TextValue.ty()))
                    }
                    Ok(true) => Some(PropType::Is(Role::TextValue.ty())),
                    Ok(false) if self.answer_is_boolean(t, c, node) => {
                        Some(PropType::Is(Role::BooleanValue.ty()))
                    }
                    Ok(false) => Some(PropType::Is(Role::MathValue.ty())),
                    Err(_) => read,
                }
            }
            other => other,
        };
        // An entry two cells wide is a point (an entry of a sort of
        // points, #4313), and an entry after it a coordinate.
        if let Some(k) = plan.entries.iter().position(|x| x.width == 2) {
            let mut read = PropType::Is(Role::ListPoint.ty());
            for _ in &plan.entries[k + 1..] {
                match read.entry() {
                    Some(entry) => read = entry,
                    None => return Typed::Unknown,
                }
            }
            return Typed::Is(read);
        }
        let Some(mut read) = read else {
            return Typed::Unknown;
        };
        // A piece of a text (`$t.list[2]`, #2988) is a text, as the pieces
        // joined are.
        let pieces = (plan.prop).is_some_and(|rp| {
            rp.sel_on(ty).is_some_and(|sel| {
                sel.derived()
                    .is_some_and(|(op, _)| crate::components::derived::pieces_split(op).is_some())
            })
        });
        if pieces && read.entry().is_none() && plan.entries.len() == 1 {
            return Typed::Is(PropType::Is(Role::TextValue.ty()));
        }
        for _ in &plan.entries {
            match read.entry() {
                Some(entry) => read = entry,
                None => return Typed::Unknown,
            }
        }
        Typed::Is(read)
    }
}

/// The type of a value of `kind` an answer records (ADR 0098); none for a
/// list.
pub(in crate::compile) fn recorded_type(kind: ValueKind) -> Option<ComponentType> {
    Some(match kind {
        ValueKind::Text => Role::TextValue.ty(),
        ValueKind::Boolean => Role::BooleanValue.ty(),
        ValueKind::Number => Role::Value.ty(),
        ValueKind::Math => Role::MathValue.ty(),
        // A point (`$c.center`), which a text can't be made from
        // (TYPES-2.1).
        ValueKind::Point => Role::ListPoint.ty(),
        ValueKind::List => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::ir::boxes::Boxes;
    use crate::components::{ComponentType as C, PropType::*};

    /// Each `$ref` child of `src`, as written, with its type: the compile
    /// run through planning, which plans them.
    fn typed(src: &str) -> Vec<(String, Typed)> {
        let json = crate::testing::test_utils::dast_json(src);
        let dast = crate::dast::load(json.as_bytes()).unwrap();
        let boxed = HashSet::default();
        let (settled, tables, mut ar, mut boxes, mut work) =
            stages::outline::outline(&dast, Boxes::new(&boxed));
        boxes.enter(Stage::Parse);
        let parsed = stages::parse::parse(
            Reader::new(&dast, &settled),
            &tables,
            &mut ar,
            std::mem::take(&mut work.math_texts),
            &work.to_plan,
        );
        boxes.enter(Stage::Plan);
        let (tables, ar, _, _) = stages::plan::plan(
            Reader::new(&dast, &settled),
            &parsed,
            tables,
            ar,
            boxes,
            work,
            crate::compile::HostSettings::default(),
        );
        let rd = Reader::new(&dast, &settled);
        let mut out = Vec::new();
        for (t, tpl) in tables.iter().enumerate() {
            let t = TemplateId::new(t as u32);
            for plan in &tpl.ref_child_plans {
                if let RefChildPlan::Ref(p) = plan {
                    let shown = display_of(&dast, &ar.refs[p.index()]);
                    out.push((shown, rd.ref_type(&ar, t, *p)));
                }
            }
        }
        out
    }

    /// The types of `src`'s `$ref` children, in document order.
    fn types(src: &str) -> Vec<Typed> {
        typed(src).into_iter().map(|(_, ty)| ty).collect()
    }

    #[test]
    fn a_name_its_prop_and_an_entry() {
        let src = r#"<point name="P">(1,2)</point><list type="number" name="l">1 2</list>
            <math name="m">x+1</math><boolean name="b">true</boolean>
            <p>$P $P.x $l $l[2] $m $b $P[1] $nothing</p>"#;
        assert_eq!(
            types(src),
            [
                Typed::Is(Is(C::Point)),
                Typed::Is(Is(C::Number)),
                Typed::Is(ListOf(C::Number)),
                Typed::Is(Is(C::Number)),
                Typed::Is(Is(C::Math)),
                Typed::Is(Is(C::Boolean)),
                // A coordinate (§6).
                Typed::Is(Is(C::Number)),
                Typed::Missing,
            ]
        );
    }

    #[test]
    fn an_iteration_a_gathered_item_and_a_pick() {
        let src = r#"<repeatForSequence name="r" length="3"><number name="x">1</number></repeatForSequence>
            <repeatForSequence name="two" length="2" exclude="9"><number>1</number><text>a</text></repeatForSequence>
            <collect name="c" from="$r" componentType="number"/>
            <select name="s" numToSelect="2"><option><number>1</number></option><option><math>x</math></option></select>
            <select name="pv"><option><point>(1,2)</point></option><option><vector>(1,2)</vector></option></select>
            <p>$r[2].x $r[2] $two[1] $c[1] $c.count $s[1] $pv[1]</p>"#;
        assert_eq!(
            types(src),
            [
                Typed::Is(Is(C::Number)),
                Typed::Is(Is(C::Number)),
                // An iteration of several components is no one value (one
                // the repeat surely has is copied, #3794).
                Typed::Unknown,
                Typed::Is(Is(C::Number)),
                // A collect's own prop.
                Typed::Is(Is(C::Integer)),
                // A number beside a math is a math (§5).
                Typed::Is(Is(C::Math)),
                // A point beside a vector is no one type: an index after
                // a select of one reaching into its pick is an error
                // (doenet-e0095, CHOICES-1.8), naming nothing.
                Typed::Missing,
            ]
        );
    }

    #[test]
    fn an_interface_name_over_every_branch() {
        let src = r#"<booleanInput name="bi"/>
            <conditionalContent name="cc">
              <case condition="$bi"><number name="v">1</number></case>
              <else><math name="v">x</math></else>
            </conditionalContent>
            <p>$cc.v</p>"#;
        assert_eq!(types(src), [Typed::Is(Is(C::Math))]);
    }

    #[test]
    fn a_bare_group_in_prose_is_a_copy_not_a_reference() {
        // `$g` among a `<p>`'s children is a container copy of the group
        // (REFERENCES-1.3), as `$p` of a `<p>` is: no `$ref` child is left
        // to type. Where a value is read, a group of one stands in as its
        // component (`elem_author_type`).
        let src = r#"<group name="g"><text>hi</text></group><p>$g</p>"#;
        assert_eq!(types(src), []);
    }
}
