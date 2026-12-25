//! The inputs a component owns (ADR 0045), made when outlining where the
//! source has none: the normalizer writes them as the owner's children
//! (`<_fractionInputComponent part="numerator">`), outlined as its
//! components; one its type declares (`inner { .. }`) and the source does
//! not write (a DAST the normalizer did not see) is a synthetic element,
//! in its place among them. The owner's planner plans each.

use super::Outlining;
use crate::compile::*;

/// Outlining, owned inputs: made for every element whose type declares
/// them. Makes elements; plans nothing (ADR 0030).
impl Outlining<'_> {
    /// Add the inputs every element of a type with `inner` owns and does
    /// not write, in the order the walk made the elements. A clone has none
    /// of its own: its props alias its original's.
    pub(super) fn add_inner_inputs(&mut self) {
        self.add_inner_inputs_of(|_| true);
    }

    /// Add the grid of each spreadsheet not written as an extend, before
    /// extends are planned: an extend may name a place of it
    /// (`<cell extend="$s.cells[$i][2]"/>`, ADR 0134), and a grid reads
    /// nothing an extend settles. The rest wait for `add_inner_inputs`,
    /// which adds none twice.
    pub(super) fn add_sheet_grids(&mut self) {
        self.add_inner_inputs_of(|el| {
            el.extend.is_none()
                && crate::components::containers::spreadsheet::placement::Sheet::of(
                    el.component_type,
                )
                .is_some()
        });
    }

    /// Add the box of each pretzel's problem, before copies are made: the
    /// normalizer doesn't write it, as it does a fraction input's, and a
    /// copy of the pretzel has the boxes its original has by then.
    pub(super) fn add_pretzel_boxes(&mut self) {
        self.add_inner_inputs_of(|el| {
            el.component_type
                .plays(crate::components::Role::PretzelProblem)
        });
    }

    fn add_inner_inputs_of(&mut self, which: impl Fn(&Elem) -> bool) {
        let owners: Vec<(TemplateId, ElemId)> = self
            .work
            .to_plan
            .iter()
            .copied()
            .filter(|&(t, e)| {
                let el = &self.outlined(t).elems[e.index()];
                which(el)
                    && !el.component_type.inner().is_empty()
                    && !el.cloned
                    && el.node != NodeId::NONE
                    // A linked extend that writes no element of its own is
                    // its referent again (a spreadsheet's extend shares its
                    // grid, ADR 0134): it makes none.
                    && !(el.extend.is_some()
                        && el.copy == crate::dast::CopyKind::Extend
                        && !self.writes_elements(el.node))
                    && !self.tables[t.index()].is_box(e)
            })
            .collect();
        for (t, e) in owners {
            let ty = self.outlined(t).elems[e.index()].component_type;
            for (k, inner) in ty.inner().iter().enumerate() {
                let written = self
                    .rd()
                    .elem_children(t, e)
                    .into_iter()
                    .filter(|&x| self.outlined(t).elems[x.index()].component_type == inner.ty)
                    .count();
                let declared = ty.inner()[..=k].iter().filter(|i| i.ty == inner.ty).count();
                if written >= declared {
                    continue;
                }
                let x = self
                    .push_elem(t, NodeId::NONE, inner.ty, StrId::NONE, e)
                    .expect("unnamed");
                self.outlined_mut(t).elems[e.index()]
                    .children
                    .insert(k, Child::Elem(x));
                // A repeat-like inner element (a spreadsheet's grid, ADR
                // 0134) gets its item's body, as a matrix input's row does.
                self.add_item_body(t, x);
            }
        }
    }

    /// Whether DAST element `n` has an element child, looking through the
    /// `_dynamicChildren` wrapper normalizing puts around some children.
    fn writes_elements(&self, n: NodeId) -> bool {
        let d = self.dast;
        d.children(n).iter().any(|&c| {
            d.kind(c) == crate::dast::NodeKind::Element
                && (d.str(c) != "_dynamicChildren" || self.writes_elements(c))
        })
    }
}
