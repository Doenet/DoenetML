//! The inputs a component owns (ADR 0045), made when outlining where the
//! source has none: the normalizer writes them as the owner's children
//! (`<_fractionInputComponent part="numerator">`), outlined as its
//! components; one its type declares (`inner { .. }`) and the source does
//! not write (a DAST the normalizer did not see) is a synthetic element,
//! in its place among them. The owner's planner plans each.

use super::Outlining;
use crate::compile::*;

/// Whether `el` is a spreadsheet, whose places are its grid.
fn is_sheet(el: &Elem) -> bool {
    crate::components::containers::spreadsheet::placement::Sheet::of(el.component_type).is_some()
}

/// Whether `el` is a spreadsheet in a copy of what holds it (`<group
/// copy="$g"/>`): its places are its own, unlinked from its original's
/// (COPIES-1.1), as those of a `<spreadsheet copy="$s"/>` are. One in an
/// extend shares its original's.
fn copied_sheet(el: &Elem) -> bool {
    el.cloned && el.copy.unlinked() && is_sheet(el)
}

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
        self.add_inner_inputs_of(|el| (el.extend.is_none() || copied_sheet(el)) && is_sheet(el));
    }

    /// Add the boxes the normalizer doesn't write, before copies are made,
    /// so a copy has the boxes its original has by then: a pretzel's
    /// problem's, and those of an extend of a fraction input (#4905).
    pub(super) fn add_unwritten_boxes(&mut self) {
        let dast = self.dast;
        self.add_inner_inputs_of(|el| {
            el.component_type
                .plays(crate::components::Role::PretzelProblem)
                || el.node != NodeId::NONE && dast.extends_fraction_input(el.node)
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
                    && ((!el.cloned && el.node != NodeId::NONE) || copied_sheet(el))
                    // A linked extend that writes no element of its own is
                    // its referent again (a spreadsheet's extend shares its
                    // grid, ADR 0134): it makes none. One an adder targets
                    // has elements of its own, what it adds (#5319).
                    && !(el.extend.is_some()
                        && el.copy == crate::dast::CopyKind::Extend
                        && !self.writes_elements(el.node)
                        && !self.has_added_children(t, e))
                    && !self.tables[t.index()].is_box(e)
            })
            .collect();
        for (t, e) in owners {
            let ty = self.outlined(t).elems[e.index()].component_type;
            // What a copied spreadsheet was cloned from, and in which copy:
            // one with no grid of its own, an extend, shares its source's,
            // and so does its clone the clone of that source.
            let original = match copied_sheet(&self.outlined(t).elems[e.index()]) {
                false => None,
                true => {
                    let found = self.work.clones.of.get(&(t, e)).copied();
                    let Some(((ft, fe), root)) = found else {
                        continue;
                    };
                    let Some(grid) = self.grid_of(ft, fe) else {
                        continue;
                    };
                    Some((ft, grid, root))
                }
            };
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
                // Its copy's plans read it where the original's read the
                // original's grid.
                if let Some((ft, grid, root)) = original {
                    self.work.clones.of.insert((t, x), ((ft, grid), root));
                    if let Some(map) = self.work.clones.maps.get_mut(&(t, root)) {
                        map.elems.insert(grid, x);
                    }
                }
            }
        }
    }

    /// Whether element `e` of template `t` holds what adders add to it
    /// (an `_addedChildren`, ADR 0138).
    fn has_added_children(&self, t: TemplateId, e: ElemId) -> bool {
        let added = crate::components::ComponentType::added_children();
        self.rd()
            .elem_children(t, e)
            .into_iter()
            .any(|x| self.outlined(t).elems[x.index()].component_type == added)
    }

    /// The grid outlining made in spreadsheet `e` of template `t`.
    fn grid_of(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        use crate::components::containers::spreadsheet::placement::is_grid;
        self.rd()
            .elem_children(t, e)
            .into_iter()
            .find(|&x| is_grid(self.outlined(t).elems[x.index()].component_type))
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
