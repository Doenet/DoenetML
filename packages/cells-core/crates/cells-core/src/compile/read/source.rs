//! Reading the source, which every stage does: an element's literal
//! attributes, its children, and which of them are content.

use crate::compile::*;

/// Reading the source: an element's literal attributes, its children and which
/// of them are content. Read-only; run by every stage.
/// A conditional or a repeat in a `<sideBySide>`, and how many panels each
/// of its cases, or an iteration, holds ([`SourceReader::live_panels_of`]).
pub(in crate::compile) type PanelsIn = (ElemId, Vec<usize>);

impl SourceReader<'_> {
    pub(in crate::compile) fn attr_name_str(&self, el: NodeId, attr: &str) -> Option<StrId> {
        let d = self.dast;
        let a = d.attr(el, attr)?;
        match d.attr_children(a) {
            [t] if d.kind(*t) == NodeKind::Text => Some(d.str_id(*t)),
            _ => None,
        }
    }

    /// Whether a child node is presentation a renderer reads rather than
    /// content a planner does: a `<label>`, `<shortDescription>` or
    /// `<description>` element (the last added by the markup-text group),
    /// or a child its element leaves out ([`Settled::left_out`]).
    ///
    /// [`Settled::left_out`]: crate::compile::ir::Settled
    pub(in crate::compile) fn is_presentation_child(&self, n: NodeId) -> bool {
        // A clone of a clone may stand for no node of its own.
        if n == NodeId::NONE {
            return false;
        }
        (self.dast.kind(n) == NodeKind::Element
            && matches!(
                self.dast.str(n),
                "label" | "shortDescription" | "description"
            )
            && !self.settled.content_labels.contains(&n))
            || self.names_description(n)
            || self.settled.left_out.contains(&n)
    }

    /// Whether `n` is a reference to a `<description>` (`$d`), told from
    /// the source alone ([`Settled::description_refs`]): it describes
    /// where it is written as `<description extend="$d"/>` would (#4134,
    /// description.setup).
    ///
    /// [`Settled::description_refs`]: crate::compile::ir::Settled
    pub(in crate::compile) fn names_description(&self, n: NodeId) -> bool {
        self.settled.description_refs.contains(&n)
    }

    /// Whether a child node is an input its element owns (ADR 0045): an
    /// element of an owned type its owner declares (`inner { .. }`), as the
    /// normalizer writes a fraction input's boxes. A component of its
    /// owner, which plans it; never content.
    pub(in crate::compile) fn is_owned_input(&self, n: NodeId) -> bool {
        self.dast.kind(n) == NodeKind::Element
            && ComponentType::from_tag(self.dast.str(n)).is_some_and(|ty| {
                ty.def()
                    .owner
                    .is_some_and(|o| o.inner().iter().any(|i| i.ty == ty))
            })
    }

    /// Whether a child node is no content of its element: layout
    /// (`is_blank`), presentation (`is_presentation_child`) or an owned
    /// input (`is_owned_input`).
    pub(in crate::compile) fn is_not_content(&self, n: NodeId) -> bool {
        self.is_blank(n) || self.is_presentation_child(n) || self.is_owned_input(n)
    }

    /// Where element `e`'s children are read: from `e`, their parent, but
    /// for those a module's attribute writes, where it is written.
    pub(in crate::compile) fn child_scope(&self, t: TemplateId, e: ElemId) -> ElemId {
        *self.settled.given_children.get(&(t, e)).unwrap_or(&e)
    }

    /// An on/off attribute that may also take a value: present and not
    /// `false` or `none` (`simplify`, `simplify="full"`).
    pub(in crate::compile) fn attr_on(&self, el: NodeId, name: &str) -> bool {
        match self.dast.attr(el, name) {
            None => false,
            Some(a) => {
                let text = self.attr_text(a).unwrap_or_default();
                !matches!(text.trim().to_ascii_lowercase().as_str(), "false" | "none")
            }
        }
    }

    /// A boolean attribute: present and empty, or `true`.
    pub(in crate::compile) fn attr_flag(&self, el: NodeId, name: &str) -> bool {
        match self.dast.attr(el, name) {
            None => false,
            Some(a) => {
                let text = self.attr_text(a).unwrap_or_default();
                let text = text.trim();
                text.is_empty() || text.eq_ignore_ascii_case("true")
            }
        }
    }

    pub(in crate::compile) fn attr_text(&self, a: AttrId) -> Option<String> {
        let d = self.dast;
        let mut s = String::new();
        for &n in d.attr_children(a) {
            match d.kind(n) {
                NodeKind::Text => s.push_str(d.str(n)),
                // A reference, or an element (an evaluation a function
                // macro `$$f(x)` stands for): no literal text.
                NodeKind::Macro | NodeKind::Element => return None,
                NodeKind::Other => {}
            }
        }
        Some(s)
    }

    /// Whether `v`, the value planned for attribute `a` that takes one
    /// value, is one reference alone to a list or a group of several: no one value,
    /// so a type mismatch, warned at the reference (VALUES-1.4, #3015).
    pub(in crate::compile) fn several_in_one(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        a: AttrId,
        v: &Source,
    ) -> bool {
        let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = *v else {
            return false;
        };
        let Some(m) = self.single_macro(a) else {
            return false;
        };
        // A list is no one value either, whatever its count (LISTS-1.7,
        // #4458); an `<updateValue>`'s `newValue` sets a list as a whole.
        // An `<indexOf>`'s or a `<searchSorted>`'s `target` takes several.
        let name = self.dast.attr_name(a);
        if !crate::dast::same_attr(name, "newValue")
            && (self.names_a_list_value(ar, t, p)
                || !crate::dast::same_attr(name, "target") && self.names_a_list_prop(ar, t, p))
        {
            let message = super::maths::list_as_one_value(&self.dast.macro_display(m));
            ar.type_mix(m, &message);
            return true;
        }
        if self.group_of_several(ar, t, p).is_none() {
            return false;
        }
        let display = self.dast.macro_display(m);
        ar.type_mix(
            m,
            &format!("{display} is a <group> of several components, not one value"),
        );
        true
    }

    pub(in crate::compile) fn single_macro(&self, a: AttrId) -> Option<NodeId> {
        let d = self.dast;
        let mut found = None;
        for &n in d.attr_children(a) {
            match d.kind(n) {
                NodeKind::Macro if found.is_none() => found = Some(n),
                NodeKind::Macro | NodeKind::Element => return None,
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                NodeKind::Text => return None,
                NodeKind::Other => {}
            }
        }
        found
    }

    pub(in crate::compile) fn is_blank(&self, n: NodeId) -> bool {
        match self.dast.kind(n) {
            NodeKind::Text => self.dast.str(n).trim().is_empty(),
            NodeKind::Other => true,
            // The normalizer's synthesized elements, which outlining
            // passes over too: a `<graph>`'s `_dynamicChildren`.
            NodeKind::Element => matches!(self.dast.str(n), "_dynamicChildren" | "_repeatSetup"),
            _ => false,
        }
    }

    pub(in crate::compile) fn literal_attr(&self, a: AttrId, name: &str) -> Result<f64> {
        let text = self.attr_text(a).ok_or_else(|| {
            Error::Banned(format!(
                "'{name}' must be a number written, or a reference to a component whose content is one: a count computed from a value is read before any value is computed"
            ))
        })?;
        written_number(&text).ok_or_else(|| Error::BadValue {
            attr: name.into(),
            text,
        })
    }

    /// The element children of template `t` itself: an iteration's.
    pub(in crate::compile) fn template_elems(&self, t: TemplateId) -> Vec<ElemId> {
        self.outlined(t)
            .children
            .iter()
            .filter_map(|c| match c {
                Child::Elem(k) => Some(*k),
                _ => None,
            })
            .collect()
    }

    /// The last child of type `ty` that describes element `e` of template
    /// `t` (its title, caption or short description, REFERENCES-1.7), one
    /// written in a group or a module there included, whose content `e`
    /// reads as if written in it (PLACEMENT-1.1).
    pub(in crate::compile) fn described_by(
        &self,
        t: TemplateId,
        e: ElemId,
        ty: ComponentType,
    ) -> Option<ElemId> {
        self.elem_children(t, e).into_iter().rev().find_map(|x| {
            let el = &self.outlined(t).elems[x.index()];
            if el.component_type == ty {
                Some(x)
            } else if stands_as_written(el) {
                self.described_by(t, x, ty)
            } else {
                None
            }
        })
    }

    /// What describes the element that holds `kids` of template `t`, as one
    /// of type `ty` (REFERENCES-1.7): the last there, one in a group or a
    /// module as if written in its place, one in every case or option of a
    /// choice read through that.
    pub(in crate::compile) fn description(
        &self,
        t: TemplateId,
        kids: &[Child],
        ty: ComponentType,
    ) -> Description {
        for c in kids.iter().rev() {
            let Child::Elem(x) = *c else { continue };
            let el = &self.outlined(t).elems[x.index()];
            if el.component_type == ty {
                return Description::Written(x);
            }
            let found = match el.body {
                Body::Plain if stands_as_written(el) => self.description(t, &el.children, ty),
                Body::Choice(cid) => self.described_in_each(cid, x, ty),
                Body::Repeat { template }
                    if self.may_describe(template, &self.outlined(template).children, ty, true) =>
                {
                    Description::Unknown
                }
                _ => Description::Nothing,
            };
            if !matches!(found, Description::Nothing) {
                return found;
            }
        }
        Description::Nothing
    }

    /// What the choice at element `at` describes with a `ty` of its cases or
    /// options (a section, of a title), where nothing else written there may:
    /// the component around it, past the groups it is written in.
    pub(in crate::compile) fn described_alone_by(
        &self,
        mut at: (TemplateId, ElemId),
        ty: ComponentType,
    ) -> Option<(TemplateId, ElemId)> {
        loop {
            let (t, e) = self.outlined_around(at)?;
            let holder = &self.outlined(t).elems[e.index()];
            if t != at.0 {
                return None;
            }
            let others = holder.children.iter().filter(|c| match **c {
                Child::Elem(x) => x != at.1,
                _ => false,
            });
            for c in others {
                let found = self.description(t, std::slice::from_ref(c), ty);
                if !matches!(found, Description::Nothing) {
                    return None;
                }
            }
            if !stands_as_written(holder) {
                return Some((t, e));
            }
            at = (t, e);
        }
    }

    /// [`Self::description`], of choice `cid`, element `x`: known where it
    /// always shows one case or option, and each writes one.
    fn described_in_each(&self, cid: ChoiceId, x: ElemId, ty: ComponentType) -> Description {
        let def = self.choice(cid);
        let mut known = true;
        let mut any = false;
        for &b in &def.branches {
            match self.description(b, &self.outlined(b).children, ty) {
                Description::Written(_) => {}
                // What is read there is what it is with none, where the
                // outline makes that (`name_case_descriptions`).
                Description::Nothing => continue,
                Description::InEach(..) | Description::Unknown => known = false,
            }
            any = true;
        }
        let one = match def.reactive {
            true => !def.may_show_none(),
            false => def.num_to_select == Some(1),
        };
        if !any {
            Description::Nothing
        } else if one && known {
            Description::InEach(cid, x)
        } else {
            Description::Unknown
        }
    }

    /// Whether a repeat, a select or a conditional among the children of
    /// element `e` of template `t` may give it a child of type `ty` that
    /// describes it, the last there: which one it is, the run decides.
    pub(in crate::compile) fn may_be_described_by(
        &self,
        t: TemplateId,
        e: ElemId,
        ty: ComponentType,
    ) -> bool {
        let kids = &self.outlined(t).elems[e.index()].children;
        matches!(
            self.description(t, kids, ty),
            Description::InEach(..) | Description::Unknown
        )
    }

    fn may_describe(&self, t: TemplateId, kids: &[Child], ty: ComponentType, made: bool) -> bool {
        kids.iter().any(|c| {
            let Child::Elem(x) = *c else {
                return false;
            };
            let el = &self.outlined(t).elems[x.index()];
            if el.component_type == ty {
                return made;
            }
            let within = |b: TemplateId| self.may_describe(b, &self.outlined(b).children, ty, true);
            match el.body {
                Body::Repeat { template } => within(template),
                Body::Choice(cid) => self.choice(cid).branches.iter().any(|&b| within(b)),
                Body::Plain if stands_as_written(el) => {
                    self.may_describe(t, &el.children, ty, made)
                }
                _ => false,
            }
        })
    }

    /// Whether element `e` of template `t` is superseded by a later child
    /// of its parent of its type (REFERENCES-1.7, `mark_superseded`).
    pub(in crate::compile) fn superseded(&self, t: TemplateId, e: ElemId) -> bool {
        self.outlined(t).superseded.contains(&e)
    }

    /// The element children of `e`.
    pub(in crate::compile) fn elem_children(&self, t: TemplateId, e: ElemId) -> Vec<ElemId> {
        self.outlined(t).elems[e.index()]
            .children
            .iter()
            .filter_map(|c| match c {
                Child::Elem(k) => Some(*k),
                _ => None,
            })
            .collect()
    }

    /// The items of list of components `e` of template `t` (LISTS-2.5), in
    /// order: its element and `$ref` children, a list of components among
    /// them flattened into its own (LISTS-2.5).
    pub(in crate::compile) fn list_items(&self, t: TemplateId, e: ElemId) -> Vec<Child> {
        let mut out = Vec::new();
        for c in &self.outlined(t).elems[e.index()].children {
            match c {
                Child::Text(_) => {}
                Child::Elem(x)
                    if self.outlined(t).elems[x.index()]
                        .component_type
                        .plays(Role::ItemList) =>
                {
                    out.extend(self.list_items(t, *x));
                }
                other => out.push(other.clone()),
            }
        }
        out
    }

    /// The panels element `e` of template `t`, a `<sideBySide>`, holds, as
    /// the view counts them (`num_panels`); None where the compile doesn't
    /// know how many one of its children gives.
    pub(in crate::compile) fn panels_of(&self, t: TemplateId, e: ElemId) -> Option<usize> {
        self.panels_among(t, &self.outlined(t).elems[e.index()].children)
    }

    /// The panels element `e` holds where a value counts some of them
    /// (#5554, #5540): how many it always has, and, of each conditional and
    /// each repeat in it, its element with how many each case, or each
    /// iteration, holds. None where a case or an iteration holds a number
    /// the compile doesn't know.
    pub(in crate::compile) fn live_panels_of(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(usize, Vec<PanelsIn>)> {
        let (mut always, mut counted) = (0, Vec::new());
        let mut held = vec![e];
        while let Some(x) = held.pop() {
            for c in &self.outlined(t).elems[x.index()].children {
                let among = self.panels_among(t, std::slice::from_ref(c));
                let Child::Elem(k) = *c else {
                    always += among?;
                    continue;
                };
                if let Some(n) = among {
                    always += n;
                    continue;
                }
                let row = &self.outlined(t).elems[k.index()];
                let tag = row.component_type.tag();
                let each = match &row.body {
                    Body::Plain if matches!(tag, "group" | "module" | "stickyGroup") => {
                        held.push(k);
                        continue;
                    }
                    Body::Repeat { template } if matches!(tag, "repeat" | "repeatForSequence") => {
                        vec![self.panels_among(*template, &self.outlined(*template).children)?]
                    }
                    Body::Choice(cid)
                        if let choice = self.choice(*cid)
                            && choice.reactive
                            && !choice.by_iteration
                            && choice.by_index.is_none()
                            && choice.follows.is_none() =>
                    {
                        (self.choice(*cid).branches.iter())
                            .map(|&b| self.panels_among(b, &self.outlined(b).children))
                            .collect::<Option<_>>()?
                    }
                    _ => return None,
                };
                counted.push((k, each));
            }
        }
        Some((always, counted))
    }

    fn panels_among(&self, t: TemplateId, children: &[Child]) -> Option<usize> {
        let mut n = 0;
        for c in children {
            let Child::Elem(k) = c else {
                let blank =
                    matches!(c, Child::Text(s) if self.dast.strings.get(*s).trim().is_empty());
                n += usize::from(!blank);
                continue;
            };
            let row = &self.outlined(t).elems[k.index()];
            let ty = row.component_type;
            n += match (&row.body, ty.tag()) {
                _ if ty.def().renders == crate::components::Renders::Never => 0,
                (Body::Repeat { template }, "repeat" | "repeatForSequence") => {
                    let times = usize::try_from(self.written_iterations(t, *k)?).ok()?;
                    times * self.panels_among(*template, &self.outlined(*template).children)?
                }
                (Body::Plain, "group" | "module" | "stickyGroup") => {
                    self.panels_among(t, &row.children)?
                }
                // One box, shown or not.
                (Body::Choice(_), _)
                    if row.node != NodeId::NONE && self.dast.str(row.node) == "feedback" =>
                {
                    1
                }
                // One case is always shown, and each holds as many (#5554).
                (Body::Choice(cid), "conditionalContent")
                    if let choice = self.choice(*cid)
                        && choice.reactive
                        && !choice.may_show_none()
                        && !choice.by_iteration
                        && choice.by_index.is_none()
                        && choice.follows.is_none() =>
                {
                    let mut held = (choice.branches.iter())
                        .map(|&b| self.panels_among(b, &self.outlined(b).children));
                    let first = held.next()??;
                    if held.any(|n| n != Some(first)) {
                        return None;
                    }
                    first
                }
                _ if ty.structure_kind().is_some() || ty.def().machinery.is_some() => return None,
                _ => 1,
            };
        }
        Some(n)
    }

    /// The list of components that is all branch `b` of a choice holds.
    pub(in crate::compile) fn list_of_components_in(&self, b: TemplateId) -> Option<ElemId> {
        match self.outlined(b).children[..] {
            [Child::Elem(x)]
                if self.outlined(b).elems[x.index()]
                    .component_type
                    .plays(Role::ItemList) =>
            {
                Some(x)
            }
            _ => None,
        }
    }

    /// Whether element `e` of template `t` orders components (a `<sort>`
    /// or `<shuffle>` of them, LISTS-2.5): its children are elements
    /// alone, each an object or content, and its type names a
    /// `componentOrder`, which it returns.
    pub(in crate::compile) fn orders_components(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<PropSel> {
        let el = self.outlined(t).elems[e.index()].clone();
        let order = el.component_type.resolve_prop("componentOrder")?;
        let d = self.dast;
        let written_text = el.node != NodeId::NONE
            && d.children(el.node).iter().any(|&n| match d.kind(n) {
                NodeKind::Text => !d.str(n).trim().is_empty(),
                // A reference is a child of it only where outlining made
                // it one (`add_ordered_refs`), its referent a component; a
                // value sort's references are pieces, no children.
                _ => false,
            });
        let kids = self.elem_children(t, e);
        // Compared by a prop (`sortByProp`), objects that share a type, read
        // elsewhere as their entries (a rectangle's vertices) are kept
        // whole too, as the sort plans them (`sort::component_operands`,
        // #4717).
        let by_prop = el.node != NodeId::NONE
            && d.attr_peek(el.node, "sortByProp")
                .and_then(|a| self.attr_text(a))
                .is_some_and(|s| !s.trim().is_empty());
        let types: Vec<ComponentType> = (kids.iter())
            .filter(|&&k| !self.kept_whole(t, k))
            .map(|&k| self.outlined(t).elems[k.index()].component_type)
            .collect();
        let by_prop = by_prop && crate::components::types::join(&types).is_some();
        // So are vectors alone that a graph draws in its order (#5818).
        let vectors = !by_prop
            && !types.is_empty()
            && types.iter().all(|&ty| is_drawn_with_a_tail(ty))
            && d.shows_its_items(el.node);
        let object = |k: ElemId| read_as_entries(self.outlined(t).elems[k.index()].component_type);
        // A shuffle moves a repeat's iterations whole, each one (#3163).
        let drawn = el.component_type.orders_by_draw();
        let all = !el.children.is_empty()
            && kids.iter().all(|&k| {
                self.kept_whole(t, k)
                    || vectors
                    || (by_prop && object(k))
                    || (drawn && self.iterations_kept_whole(t, k))
            });
        (all && !written_text).then_some(order)
    }

    /// Whether element `k` of template `t` is, in a list of components, one
    /// kept whole: one no value can be read of, a conditional (a
    /// `<feedback>`) with what it shows, or a group of several, of one
    /// such or of one beside text (LISTS-2.5).
    pub(in crate::compile) fn kept_whole(&self, t: TemplateId, k: ElemId) -> bool {
        use crate::components::types::TypeKind;
        let ty = self.outlined(t).elems[k.index()].component_type;
        if ty.plays(Role::Group) {
            return match self.elem_children(t, k)[..] {
                [] => false,
                [one] => self.kept_whole(t, one) || self.holds_text(t, k),
                _ => true,
            };
        }
        if ty.plays(Role::ItemList) || ty.choice_prop().is_some() {
            return true;
        }
        ty.response().is_none()
            && (ty.list_entry().is_none() || ty.is_function())
            && crate::components::PropType::Is(ty).value_kind().is_none()
            && ty.resolve_prop("displacement").is_none()
            && ty
                .typing()
                .is_some_and(|x| matches!(x.kind, TypeKind::Object | TypeKind::Content))
    }

    /// Whether text other than space is written beside what element `k` of
    /// template `t` holds.
    fn holds_text(&self, t: TemplateId, k: ElemId) -> bool {
        (self.outlined(t).elems[k.index()].children.iter())
            .any(|c| matches!(*c, Child::Text(s) if !self.dast.strings.get(s).trim().is_empty()))
    }

    /// Whether element `k` of template `t` is a repeat whose iterations
    /// each hold several components, or one kept whole, and text that is
    /// space: in a shuffle, each iteration is one, as a group of several
    /// is (LISTS-2.5, #3163).
    pub(in crate::compile) fn iterations_kept_whole(&self, t: TemplateId, k: ElemId) -> bool {
        let Body::Repeat { template } = self.outlined(t).elems[k.index()].body else {
            return false;
        };
        let kids = &self.outlined(template).children;
        let elems: Vec<ElemId> = kids
            .iter()
            .filter_map(|c| match *c {
                Child::Elem(x) => Some(x),
                _ => None,
            })
            .collect();
        let only = kids.iter().all(|c| match *c {
            Child::Elem(_) => true,
            Child::Text(s) => self.dast.strings.get(s).trim().is_empty(),
            _ => false,
        });
        only && match elems[..] {
            [] => false,
            [one] => self.kept_whole(template, one),
            _ => true,
        }
    }

    /// The type of the items of list of components `e` of template `t`,
    /// one type for all (LISTS-2.5): its first element item's.
    pub(in crate::compile) fn item_type(&self, t: TemplateId, e: ElemId) -> Option<ComponentType> {
        self.list_items(t, e).iter().find_map(|c| match c {
            Child::Elem(x) => Some(self.outlined(t).elems[x.index()].component_type),
            _ => None,
        })
    }

    /// [`item_type`](Self::item_type), its first item read through a
    /// reference where it is one (a copy a `<sort>` of components holds):
    /// what it names, or that list of components' first item.
    pub(in crate::compile) fn item_type_through(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ComponentType> {
        match self.list_items(t, e).first()? {
            Child::Elem(x) => Some(self.outlined(t).elems[x.index()].component_type),
            Child::Macro(id) => {
                let node = self.outlined(t).ref_children[id.index()].node;
                let p = self.plan_ref_naming(ar, t, e, node).ok()?;
                let (rt, x) = self.static_target(ar, t, p)?;
                let ty = self.outlined(rt).elems[x.index()].component_type;
                if ty.plays(Role::ItemList) {
                    self.item_type_through(ar, rt, x)
                } else {
                    Some(ty)
                }
            }
            Child::Text(_) => None,
        }
    }

    /// The type list of components `e` of template `t` writes for its
    /// items (`type="polygon"`), where it writes one this core knows.
    pub(in crate::compile) fn written_items_type(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ComponentType> {
        let node = self.outlined(t).elems[e.index()].node;
        if node == NodeId::NONE || self.dast.kind(node) != NodeKind::Element {
            return None;
        }
        let a = self.dast.attr_peek(node, "type")?;
        ComponentType::from_tag(self.attr_text(a)?.trim())
    }

    /// The type list of components `e` of template `t` holds its items as
    /// (LISTS-2.8, TYPES-2.1, #4719): the `type` it writes, else the
    /// nearest type every item is. An item has only that type's props. None
    /// where it can't tell.
    pub(in crate::compile) fn items_type(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ComponentType> {
        if let Some(ty) = self.written_items_type(t, e) {
            return Some(ty);
        }
        let mut types = Vec::new();
        for c in self.list_items(t, e) {
            let ty = match c {
                Child::Elem(x) => self.outlined(t).elems[x.index()].component_type,
                Child::Macro(id) => {
                    let node = self.outlined(t).ref_children[id.index()].node;
                    let p = self.plan_ref_naming(ar, t, e, node).ok()?;
                    let (rt, x) = self.static_target(ar, t, p)?;
                    let ty = self.outlined(rt).elems[x.index()].component_type;
                    if ty.plays(Role::ItemList) {
                        self.items_type(ar, rt, x)?
                    } else {
                        ty
                    }
                }
                Child::Text(_) => return None,
            };
            types.push(ty);
        }
        crate::components::types::join(&types)
    }

    /// The text and `$ref` nodes of an element, blanks left out.
    pub(in crate::compile) fn content_nodes(&self, el: NodeId) -> Vec<NodeId> {
        let d = self.dast;
        d.children(el)
            .iter()
            .copied()
            .filter(|&n| d.kind(n) != NodeKind::Element && !self.is_blank(n))
            .collect()
    }
}

/// Whether an object of type `ty` has a value its drawing says more than: a
/// vector, whose displacement tells no tail.
pub(in crate::compile) fn is_drawn_with_a_tail(ty: ComponentType) -> bool {
    ty.resolve_prop("displacement").is_some() && ty.resolve_prop("tail").is_some()
}

/// Whether a component of type `ty` is an object read elsewhere as its
/// entries (a rectangle, as its vertices), which a sort by a prop compares
/// as itself (LISTS-2.5, #4717).
pub(in crate::compile) fn read_as_entries(ty: ComponentType) -> bool {
    ty.response().is_none()
        && ty.list_entry().is_some()
        && ty
            .typing()
            .is_some_and(|x| x.kind == crate::components::types::TypeKind::Object)
}

/// Whether `el` is a group or a module, whose content its parent reads as
/// if it were written in its place (PLACEMENT-1.1).
fn stands_as_written(el: &Elem) -> bool {
    matches!(el.body, Body::Plain)
        && (el.component_type.plays(Role::Group) || el.component_type.plays(Role::Module))
}

/// What describes an element ([`SourceReader::description`]).
#[derive(Debug, Clone, Copy)]
pub(in crate::compile) enum Description {
    /// One written in its template.
    Written(ElemId),
    /// One in each case or option of a choice in its template, or in some
    /// of them and none in the others, the element given.
    InEach(ChoiceId, ElemId),
    /// None.
    Nothing,
    /// Whether there is one, or which it is, only the run says.
    Unknown,
}

/// The name, one no author can write, that what describes a component as
/// one of type `ty` bears in each case or option of a choice.
pub(in crate::compile) fn description_name(ty: ComponentType) -> String {
    format!(".={}", ty.tag())
}

/// The number `text` of an attribute writes, which may be math, `1+1`
/// (ATTRIBUTES-1.1); None where it is none.
pub(in crate::compile) fn written_number(text: &str) -> Option<f64> {
    let text = text.trim();
    (text.parse().ok())
        .or_else(|| crate::compile::stages::plan::constant_math(text).filter(|v| !v.is_nan()))
}
