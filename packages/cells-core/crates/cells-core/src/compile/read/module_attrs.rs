//! A `<module>`'s attributes (ADR 0117): an attribute written on a module,
//! or on a `copy` or `copyWithState` of one, that names a component its
//! `<moduleAttributes>` holds is that component's content.

use crate::compile::*;
use crate::dast::Rejected;

/// Reading a module's attributes: which attribute, if any, is an element's
/// content. Read-only.
impl Reader<'_> {
    /// The attribute whose content is element `e`'s instead of what `e`
    /// wrote (ADR 0117), and the `<module>` written with it: `e` is a named
    /// child of a `<moduleAttributes>` directly in a module (or a clone of
    /// one), and the module it is in, as written or as the `copy` that
    /// cloned it, writes an attribute of `e`'s name. An `extend` of a
    /// module shows the same module and is given none. Finding it marks
    /// the attribute read.
    pub(in crate::compile) fn module_attr(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(ElemId, AttrId)> {
        self.module_attr_from(ar, t, e, false)
    }

    /// [`Self::module_attr`]; `through_extend` for an element's original,
    /// which an `extend` holding it shows as its referent's: an extend is
    /// given no attribute, but a clone of what it holds keeps what its
    /// referent was given.
    fn module_attr_from(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        through_extend: bool,
    ) -> Option<(ElemId, AttrId)> {
        let elems = &self.outlined(t).elems;
        let el = &elems[e.index()];
        if el.name == StrId::NONE || !self.declares_module_attr(ar, t, e) {
            return None;
        }
        // A value's content only: what plans a container, machinery or an
        // owned component reads more than its content, so the attribute is
        // left unread, which reports it.
        let def = el.planned_as.def();
        if def.machinery.is_some() || def.flags.owned || def.flags.container {
            return None;
        }
        // The module instance that holds it, as written or as a clone; a
        // clone writes no attribute, and one that writes none keeps what
        // its referent was given: a clone, its original's (a copy of a
        // copy, or a module copied inside a container that is copied).
        if let Some(module) = self.module_holding(ar, t, e) {
            let row = &elems[module.index()];
            if row.node != NodeId::NONE && is_extend(row) && !through_extend {
                return None;
            }
            if let Some(written) = self.written_module_attr(ar, t, module, e) {
                // An attribute whose reference names the component it would
                // give the content of is left unread, which reports it
                // (NAMES-1.5, NAMES-1.7): the component keeps its default.
                if self.attr_reads_itself(ar, t, e, written).is_some() {
                    return None;
                }
                let d = self.dast;
                d.attr(row.node, d.attr_name(written))?;
                return Some((module, written));
            }
        }
        if !el.cloned {
            return None;
        }
        let original = self.plan_elem_target(ar, t, el.extend?)?;
        (original != e)
            .then(|| self.module_attr_from(ar, t, original, true))
            .flatten()
    }

    /// The attribute whose content is the children of element `e`, read as
    /// its text (a `<label>`), and the module `e` is in, which writes it
    /// (ADR 0117, #4207). A clone whose module writes none
    /// has its original's, so none are given here. Finding it marks the
    /// attribute read.
    pub(in crate::compile) fn module_children(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(ElemId, AttrId)> {
        let elems = &self.outlined(t).elems;
        let el = &elems[e.index()];
        let def = el.component_type.def();
        // One made from another shows that one's.
        let made = el.extend.is_some() && !el.cloned;
        if el.name == StrId::NONE
            || made
            || !def.flags.container
            || def.reads_as != Some(Role::TextValue.ty())
            || !self.declares_module_attr(ar, t, e)
        {
            return None;
        }
        let module = self.module_holding(ar, t, e)?;
        let a = self.written_module_attr(ar, t, module, e)?;
        let d = self.dast;
        // A component named inside the default would be named by nothing:
        // the attribute is left unread, which reports it.
        let mut within = d.children(self.clone_source(ar, t, e)?).to_vec();
        while let Some(n) = within.pop() {
            if d.kind(n) == NodeKind::Element {
                if d.attr_peek(n, "name").is_some() {
                    return None;
                }
                within.extend(d.children(n));
            }
        }
        if self.attr_reads_itself(ar, t, e, a).is_some() {
            return None;
        }
        d.attr(elems[module.index()].node, d.attr_name(a))?;
        Some((module, a))
    }

    /// The component of `module`'s `<moduleAttributes>` that declares an
    /// attribute named `name`, written in the module or cloned into it by
    /// the `copy` or `extend` it is. What reports an attribute nothing
    /// read on a module asks it (DIAGNOSTICS-2.8, REFERENCES-1.9).
    pub(in crate::compile) fn module_declared(
        &self,
        ar: &Arenas,
        t: TemplateId,
        module: ElemId,
        name: &str,
    ) -> Option<ElemId> {
        let elems = &self.outlined(t).elems;
        let strings = &self.dast.strings;
        // As written, else in another letter case, as the attribute is
        // applied (NAMES-2.2, #4991).
        let declared = |same: &dyn Fn(&str) -> bool| {
            (0..elems.len()).map(ElemId::from_index).find(|&e| {
                let el = &elems[e.index()];
                el.name != StrId::NONE
                    && same(strings.get(el.name).trim())
                    && self.declares_module_attr(ar, t, e)
                    && self.module_holding(ar, t, e) == Some(module)
            })
        };
        declared(&|n| n == name).or_else(|| declared(&|n| n.eq_ignore_ascii_case(name)))
    }

    /// Whether attribute `a`, which gives element `e` its content, holds a
    /// reference that names `e` itself, read where the attribute is read
    /// (ADR 0117): `Some(true)` when the reference is the attribute's own
    /// name alone (`xmin="$xmin"`, `doenet-e0055`), `Some(false)` when it
    /// reaches `e` by a longer path (`xmin="$m4.xmin"` on the copy `m4`, a
    /// cycle).
    pub(in crate::compile) fn attr_reads_itself(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        a: AttrId,
    ) -> Option<bool> {
        let d = self.dast;
        let scope = self.module_attr_scope(ar, t, e);
        d.attr_children(a).iter().find_map(|&n| {
            let path = d.macro_path(n);
            let (&first, rest) = path.split_first()?;
            // A name of an outer template (an iteration's value, what is
            // outside the repeat) is none of this one's.
            let here = |s: ElemId, name| match self.lookup(t, s, name).ok()?? {
                (0, at) => Some(at),
                _ => None,
            };
            let mut at =
                (self.owners_child(ar, t, scope, n, first)).or_else(|| here(scope, first))?;
            for &part in rest {
                at = here(at, part)?;
            }
            (at == e).then_some(path.len() == 1)
        })
    }

    /// Whether element `e` is written as an `extend`, which shows its
    /// referent.
    pub(in crate::compile) fn is_extend_elem(&self, t: TemplateId, e: ElemId) -> bool {
        is_extend(&self.outlined(t).elems[e.index()])
    }

    /// The attribute `module`, as written, writes of element `e`'s name;
    /// none on a clone or an `extend`. Matched exactly (NAME-0, D51), as
    /// the current core does, else in another case (NAMES-2.2). One whose
    /// value `e` can't take is as not written ([`Self::unfit_for_module`]).
    fn written_module_attr(
        &self,
        ar: &Arenas,
        t: TemplateId,
        module: ElemId,
        e: ElemId,
    ) -> Option<AttrId> {
        let elems = &self.outlined(t).elems;
        let row = &elems[module.index()];
        if row.node == NodeId::NONE || is_extend(row) {
            return None;
        }
        let d = self.dast;
        let name = d.strings.get(elems[e.index()].name).trim();
        // Written in another case, it is applied with a warning, for one
        // release (NAMES-2.2, #4462): the record's parse gives it.
        d.attrs(row.node)
            .find(|&a| d.attr_name(a) == name)
            .or_else(|| {
                // Not one that names another it declares as written (#5344).
                let strings = &d.strings;
                let declared_as = |written: &str| {
                    elems.iter().enumerate().any(|(x, el)| {
                        el.name != StrId::NONE
                            && strings.get(el.name).trim() == written
                            && self.declares_module_attr(ar, t, ElemId::from_index(x))
                            && self.module_holding(ar, t, ElemId::from_index(x)) == Some(module)
                    })
                };
                d.attrs(row.node).find(|&a| {
                    d.attr_name(a).eq_ignore_ascii_case(name) && !declared_as(d.attr_name(a))
                })
            })
            .filter(|&a| self.unfit_for_module(ar, t, e, a).is_none())
    }

    /// Why the value attribute `a` gives element `e`, which a module's
    /// attributes declare, is none `e` takes, so that `a` is read as not
    /// written (module.types, PLACEMENT-1.3, DIAGNOSTICS-2.8): empty,
    /// which only a text and a list have as a value (a boolean written
    /// bare is true), or literal text that is no number or no boolean.
    pub(in crate::compile) fn unfit_for_module(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        a: AttrId,
    ) -> Option<Rejected> {
        let d = self.dast;
        let tag = d.str(self.clone_source(ar, t, e)?);
        if d.attr_is_blank(a) {
            let bare = d.attr_children(a).is_empty();
            let has_one = matches!(tag, "text" | "list")
                || (ComponentType::from_tag(tag))
                    .is_some_and(|ty| ty.reads_as() == Some(Role::TextValue.ty()))
                || tag.ends_with("List")
                || tag == "boolean" && bare;
            return (!has_one).then_some(Rejected::Blank);
        }
        // Written with no value, it is `true`, which a boolean alone takes
        // (ATTRIBUTES-1.1, #5065).
        if tag != "boolean" && matches!(d.attr_children(a), &[n] if d.is_bare_true(n)) {
            return Some(Rejected::NoValue);
        }
        let text = self.attr_text(a)?;
        let text = text.trim();
        match tag {
            "number" | "integer" => {
                let mut engine = crate::sym::Engine::new();
                let reads = crate::compile::ir::expr::number_as_math(text).is_some()
                    || super::scientific_literal(text).is_some()
                    || engine
                        .parse(text)
                        .is_ok_and(|h| !engine.evaluate(h, None).is_nan());
                (!reads).then_some(Rejected::Number)
            }
            "boolean" => (!["true", "false"]
                .iter()
                .any(|b| b.eq_ignore_ascii_case(text)))
            .then_some(Rejected::Boolean),
            _ => None,
        }
    }

    /// Where the module attribute that is element `e`'s content is read
    /// (ADR 0117): where it is written, from the parent of the module that
    /// writes it, so a reference there finds neither that module's own
    /// components nor another copy's. A copy (or extend) that holds `e`
    /// but writes none keeps what its referent was given, read there. A
    /// clone of a module, made by a copy of what is around it, reads it in
    /// that copy where the copy cloned the place it is read, else in the
    /// same place. A clone of an unnamed module is no scope: its clones
    /// are named in the scope around it, which is where its attribute is
    /// read.
    pub(in crate::compile) fn module_attr_scope(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> ElemId {
        let elems = &self.outlined(t).elems;
        let el = &elems[e.index()];
        let Some(module) = self.module_holding(ar, t, e) else {
            return self.past_module_attributes(t, e);
        };
        let row = &elems[module.index()];
        let original = el
            .extend
            .filter(|_| el.cloned)
            .and_then(|p| self.plan_elem_target(ar, t, p))
            .filter(|&o| o != e);
        let Some(original) = original else {
            return row.name_scope;
        };
        if row.node != NodeId::NONE {
            return match self.written_module_attr(ar, t, module, e) {
                Some(_) => row.name_scope,
                None => self.module_attr_scope(ar, t, original),
            };
        }
        // `module` is a clone of the module that holds `original`, made by
        // a copy of what is around it: walk both outwards together, up to
        // that copy and its referent, to find the clone of where the
        // original's attribute is read. Read elsewhere outside what the
        // copy cloned, it is read there; elsewhere inside, from the
        // clone's parent, whose names reach the clones below it.
        let read_at = self.module_attr_scope(ar, t, original);
        let Some(held_by) = row.extend.and_then(|p| self.plan_elem_target(ar, t, p)) else {
            return row.name_scope;
        };
        let mut cloned = Vec::new();
        let (mut clone, mut of) = (module, held_by);
        loop {
            if of == read_at {
                return clone;
            }
            cloned.push(of);
            if clone == ROOT_SCOPE || of == ROOT_SCOPE || !elems[clone.index()].cloned {
                break;
            }
            clone = elems[clone.index()].name_scope;
            of = elems[of.index()].name_scope;
        }
        let mut at = read_at;
        while at != ROOT_SCOPE {
            if cloned.contains(&at) {
                return row.name_scope;
            }
            at = elems[at.index()].name_scope;
        }
        read_at
    }

    /// Element `e`'s scope, past a `<moduleAttributes>` it is named in.
    fn past_module_attributes(&self, t: TemplateId, e: ElemId) -> ElemId {
        let elems = &self.outlined(t).elems;
        let mut s = elems[e.index()].name_scope;
        while s != ROOT_SCOPE
            && elems[s.index()]
                .component_type
                .plays(Role::ModuleAttributes)
        {
            s = elems[s.index()].name_scope;
        }
        s
    }

    /// The module whose `<moduleAttributes>` holds element `e`, when it is
    /// `e`'s scope: always for an element written there; for a clone, when
    /// that scope's original holds `e`'s original. A clone of an unnamed
    /// module is not: its clones are named in the scope around it.
    fn module_holding(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let elems = &self.outlined(t).elems;
        let s = self.past_module_attributes(t, e);
        if s == ROOT_SCOPE || !elems[s.index()].component_type.plays(Role::Module) {
            return None;
        }
        let el = &elems[e.index()];
        if !el.cloned {
            return Some(s);
        }
        // The originals may be in an outer template: a copy in an
        // iteration of a module outside it (#3801).
        let (ot, original) = self.static_target(ar, t, el.extend?)?;
        let held_by = self.static_target(ar, t, elems[s.index()].extend?)?;
        ((ot, original) != (t, e)
            && self.module_holding(ar, ot, original).map(|h| (ot, h)) == Some(held_by))
        .then_some(s)
    }

    /// Whether element `e` is a named child of a `<moduleAttributes>`
    /// directly in a `<module>`, or a clone of one.
    pub(in crate::compile) fn declares_module_attr(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> bool {
        let elems = &self.outlined(t).elems;
        let el = &elems[e.index()];
        if el.node != NodeId::NONE {
            let parent = el.name_scope;
            if parent == ROOT_SCOPE
                || el.name == StrId::NONE
                || !elems[parent.index()]
                    .component_type
                    .plays(Role::ModuleAttributes)
            {
                return false;
            }
            // One of the module's own names is the module's attribute
            // (`doenet-w0075`, #4226).
            if crate::components::containers::module::own_attribute(
                self.dast.strings.get(el.name).trim(),
            ) {
                return false;
            }
            let module = elems[parent.index()].name_scope;
            return module != ROOT_SCOPE
                && elems[module.index()].component_type.plays(Role::Module);
        }
        el.cloned
            && el
                .extend
                .and_then(|p| self.static_target(ar, t, p))
                .is_some_and(|(ot, original)| {
                    (ot, original) != (t, e) && self.declares_module_attr(ar, ot, original)
                })
    }
}

/// Whether `row` is written as an `extend`, which shows its referent.
fn is_extend(row: &Elem) -> bool {
    row.extend.is_some() && row.copy == CopyKind::Extend
}
