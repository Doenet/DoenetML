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
        // The module it is in: its parent's parent, or, for a clone, the
        // copy that made it, the nearest element written in the source.
        let module = if el.node != NodeId::NONE {
            elems[el.name_scope.index()].name_scope
        } else {
            let mut m = el.name_scope;
            while m != ROOT_SCOPE && elems[m.index()].node == NodeId::NONE {
                m = elems[m.index()].name_scope;
            }
            m
        };
        if module == ROOT_SCOPE {
            return None;
        }
        let row = &elems[module.index()];
        if !row.component_type.plays(Role::Module)
            || row.node == NodeId::NONE
            || (row.extend.is_some() && row.copy == CopyKind::Extend)
        {
            return None;
        }
        let d = self.dast;
        let name = d.strings.get(el.name).trim();
        // Matched exactly (NAME-0, D51), as the current core does.
        match d.attrs(row.node).find(|&a| d.attr_name(a) == name) {
            Some(written) => {
                d.attr(row.node, d.attr_name(written))?;
                Some((module, written))
            }
            // A copy that writes none keeps what its referent was given: a
            // clone, its original's (a copy of a copy, or of a module that
            // writes it).
            None if el.cloned => {
                let original = self.plan_elem_target(ar, t, el.extend?)?;
                (original != e)
                    .then(|| self.module_attr(ar, t, original))
                    .flatten()
            }
            None => None,
        }
    }

    /// Where the module attribute that is element `e`'s content is read
    /// (ADR 0117): from the parent of the module `e` is in, the one written
    /// or the clone of it that holds `e`, so a reference there finds
    /// neither that module's own components nor another copy's. A clone of
    /// an unnamed module is not on `e`'s scope chain, so when the module
    /// around it is itself a module, that one's parent is read instead.
    pub(in crate::compile) fn module_attr_scope(&self, t: TemplateId, e: ElemId) -> ElemId {
        let elems = &self.outlined(t).elems;
        let mut s = elems[e.index()].name_scope;
        while s != ROOT_SCOPE
            && elems[s.index()]
                .component_type
                .plays(Role::ModuleAttributes)
        {
            s = elems[s.index()].name_scope;
        }
        if s != ROOT_SCOPE && elems[s.index()].component_type.plays(Role::Module) {
            s = elems[s.index()].name_scope;
        }
        s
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
