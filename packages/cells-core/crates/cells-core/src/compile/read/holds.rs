//! What a wrapper, an iteration or a branch holds ([`held`]), read from what
//! outlining settled.

use crate::compile::held::{self, components, lone, lone_elem};
use crate::compile::*;

impl SourceReader<'_> {
    /// The components among `children` of template `t`.
    pub(in crate::compile) fn components<'c>(
        &self,
        t: TemplateId,
        children: &'c [Child],
    ) -> impl Iterator<Item = &'c Child> {
        components(self.dast, children, move |c| self.uncounted(t, c))
    }

    /// The one element `children` of template `t` hold, nothing shown beside
    /// it: text there (`2<math>x</math>`) makes them content, read whole
    /// (PLACEMENT-1.1).
    pub(in crate::compile) fn lone_elem(
        &self,
        t: TemplateId,
        children: &[Child],
    ) -> Option<ElemId> {
        lone_elem(self.components(t, children))
    }

    /// The one `$ref` `children` of template `t` hold, nothing beside it.
    pub(in crate::compile) fn lone_ref(
        &self,
        t: TemplateId,
        children: &[Child],
    ) -> Option<RefChildId> {
        match lone(self.components(t, children)) {
            Some(&Child::Macro(id)) => Some(id),
            _ => None,
        }
    }

    /// The one element template `t` holds, nothing shown beside it.
    pub(in crate::compile) fn only_elem(&self, t: TemplateId) -> Option<ElemId> {
        self.lone_elem(t, &self.outlined(t).children)
    }

    /// The one element template `t` holds, whatever text is beside it.
    pub(in crate::compile) fn one_elem(&self, t: TemplateId) -> Option<ElemId> {
        lone_elem(self.beside_text(t, &self.outlined(t).children))
    }

    /// The elements and references among `children` of template `t` that are
    /// components, whatever text is beside them.
    pub(in crate::compile) fn beside_text<'c>(
        &self,
        t: TemplateId,
        children: &'c [Child],
    ) -> impl Iterator<Item = &'c Child> {
        held::beside_text(children, move |c| self.uncounted(t, c))
    }
}
