//! Outlining, an index that is an expression (`$l[round($s+3)]`,
//! CORE-REQUESTS row 134): a hidden `<number>` of its text, which the
//! index reads as a cell, rounded as any index read from a cell is
//! (NAMES-1.3).

use super::Outlining;
use crate::compile::read::is_index_expr;
use crate::compile::*;

/// Outlining, expression indices: reads the source of every element
/// outlined and the `$ref` children, and makes a hidden `<number>` beside
/// each reference for each of its indices that is an expression.
impl Outlining<'_> {
    pub(super) fn add_index_exprs(&mut self) {
        let d = self.dast;
        let indexed = |n: NodeId| d.kind(n) == NodeKind::Macro && d.macro_has_index(n);
        let mut ti = 0;
        while ti < self.settled.templates.len() {
            let t = TemplateId::from_index(ti);
            ti += 1;
            // Of what is written, then of the components written in its
            // indices, which are made on the way.
            let (mut elems, mut refs) = (0, 0);
            loop {
                let tpl = self.outlined(t);
                if elems == tpl.elems.len() && refs == tpl.ref_children.len() {
                    break;
                }
                // Each place a reference is written: an element's attributes
                // and its own content (an element whose content is a template
                // of its own holds it there), and the template's `$ref`
                // children.
                let mut found: Vec<(NodeId, ElemId)> = Vec::new();
                for (i, el) in tpl.elems.iter().enumerate().skip(elems) {
                    if el.node == NodeId::NONE || el.cloned {
                        continue;
                    }
                    for a in d.attrs(el.node) {
                        found.extend(
                            d.attr_children(a)
                                .iter()
                                .filter(|&&n| indexed(n))
                                .map(|&n| (n, el.name_scope)),
                        );
                    }
                    if matches!(el.body, Body::Plain) {
                        let scope = ElemId::from_index(i);
                        found.extend(
                            d.children(el.node)
                                .iter()
                                .filter(|&&n| indexed(n))
                                .map(|&n| (n, scope)),
                        );
                    }
                }
                for rc in tpl.ref_children.iter().skip(refs).filter(|rc| rc.has_index) {
                    found.push((rc.node, rc.owner.unwrap_or(ROOT_SCOPE)));
                }
                (elems, refs) = (tpl.elems.len(), tpl.ref_children.len());
                for (n, scope) in found {
                    self.add_index_exprs_in(t, scope, n);
                }
            }
        }
    }

    /// The expression indices of reference `n`, if it is one, and of the
    /// references in its indices.
    fn add_index_exprs_in(&mut self, t: TemplateId, scope: ElemId, n: NodeId) {
        let d = self.dast;
        if d.kind(n) != NodeKind::Macro {
            return;
        }
        for part in d.macro_parts(n) {
            for index in d.part_indices(part) {
                let Some(&first) = index.first() else {
                    continue;
                };
                // A component there is one a `<number>` reads as a value; any
                // other is refused where the index is read.
                let refused = index.iter().any(|&k| {
                    d.kind(k) == NodeKind::Element
                        && d.str(k) != "evaluate"
                        && !self.rd().is_value_element(Role::Value.ty(), k)
                });
                if is_index_expr(d, index)
                    && !refused
                    && !self.settled.index_exprs.contains_key(&(t, first))
                {
                    let Ok(x) =
                        self.push_elem(t, NodeId::NONE, Role::Value.ty(), StrId::NONE, scope)
                    else {
                        continue;
                    };
                    // Reported at the reference.
                    self.outlined_mut(t).elems[x.index()].set_source(n);
                    self.settled.index_exprs.insert((t, first), x);
                    self.settled.index_expr_nodes.insert((t, x), index.into());
                    // A component in it is a value the number reads; an
                    // evaluation of a plain function is written out in it.
                    for &k in index
                        .iter()
                        .filter(|&&k| self.rd().is_value_element(Role::Value.ty(), k))
                        .collect::<Vec<_>>()
                    {
                        let kid = Child::Elem(self.add_elem(t, k, x));
                        self.mark_values(t, &[kid]);
                    }
                    self.work.to_plan.push((t, x));
                }
                for &m in index {
                    self.add_index_exprs_in(t, scope, m);
                }
            }
        }
    }
}
