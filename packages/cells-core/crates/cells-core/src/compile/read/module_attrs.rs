//! A `<module>`'s attributes (ADR 0117): an attribute written on a module,
//! or on a `copy` or `copyWithState` of one, that names a component its
//! `<moduleAttributes>` holds is that component's content.

use crate::compile::*;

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
            if row.node != NodeId::NONE {
                if row.extend.is_some() && row.copy == CopyKind::Extend {
                    return None;
                }
                let d = self.dast;
                let name = d.strings.get(el.name).trim();
                // Matched exactly (NAME-0, D51), as the current core does.
                if let Some(written) = d.attrs(row.node).find(|&a| d.attr_name(a) == name) {
                    d.attr(row.node, d.attr_name(written))?;
                    return Some((module, written));
                }
            }
        }
        if !el.cloned {
            return None;
        }
        let original = self.plan_elem_target(ar, t, el.extend?)?;
        (original != e)
            .then(|| self.module_attr(ar, t, original))
            .flatten()
    }

    /// Where the module attribute that is element `e`'s content is read
    /// (ADR 0117): from the parent of the module `e` is in, the one written
    /// or the clone of it that holds `e`, so a reference there finds
    /// neither that module's own components nor another copy's. A clone
    /// of an unnamed module is no scope: its clones are named in the scope
    /// around it, which is where its attribute is read.
    pub(in crate::compile) fn module_attr_scope(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> ElemId {
        let elems = &self.outlined(t).elems;
        let s = self.past_module_attributes(t, e);
        match self.module_holding(ar, t, e) {
            Some(module) if module == s => elems[s.index()].name_scope,
            _ => s,
        }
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
        let original = self.plan_elem_target(ar, t, el.extend?)?;
        let held_by = self.plan_elem_target(ar, t, elems[s.index()].extend?)?;
        (original != e && self.module_holding(ar, t, original) == Some(held_by)).then_some(s)
    }

    /// Whether element `e` is a named child of a `<moduleAttributes>`
    /// directly in a `<module>`, or a clone of one.
    fn declares_module_attr(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> bool {
        let elems = &self.outlined(t).elems;
        let el = &elems[e.index()];
        if el.node != NodeId::NONE {
            let parent = el.name_scope;
            if parent == ROOT_SCOPE
                || !elems[parent.index()]
                    .component_type
                    .plays(Role::ModuleAttributes)
            {
                return false;
            }
            let module = elems[parent.index()].name_scope;
            return module != ROOT_SCOPE
                && elems[module.index()].component_type.plays(Role::Module);
        }
        el.cloned
            && el
                .extend
                .and_then(|p| self.plan_elem_target(ar, t, p))
                .is_some_and(|original| original != e && self.declares_module_attr(ar, t, original))
    }
}
