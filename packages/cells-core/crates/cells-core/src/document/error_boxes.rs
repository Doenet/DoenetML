//! Where each error shows as a box in the rendered document (DIAGNOSTICS-1.2):
//! every error does, so an author can't miss it. An element that could
//! not be built already stands as an `_error` component where it was
//! written; this places the box of every other error, decided from the
//! source and the components the load made.

use crate::fx::HashMap;

use serde::Serialize;

use super::*;
use crate::components::{Role, TablePart, TextKind};
use crate::dast::{Dast, NodeKind};
use crate::diagnostics::Kind;

/// Where an error's box goes: in place of a component, before it or
/// after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BoxPlace {
    /// Instead of the component: a reference that names nothing, in
    /// prose (DIAGNOSTICS-2.7, DIAGNOSTICS-2.5).
    Instead,
    /// Before the component, which is shown as it is: content that isn't
    /// shown now (a `<setup>`, a hidden component, a case not chosen),
    /// whose place the box marks.
    Before,
    /// After the component: the tag with an attribute in error (DIAGNOSTICS-2.8),
    /// or one that can't show a box inside it (a `<math>`, a graph).
    After,
}

/// What an error is about, which decides where its box goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cause {
    /// A reference: its box in its place when it names nothing.
    Reference,
    /// An `<award>` or a `<choice>` made with `extend` or `copyWithState`
    /// (ANSWERS-2.2): its box before the answer or choice input holding
    /// it, which draws none among its own.
    MadeChild,
    /// Something in this `<option>` of a `<select>`: its box where the
    /// option was written when the select didn't pick it (CHOICES-2.8).
    InOption,
    /// Anything else.
    Other,
}

/// One error's box: the diagnostic it shows, by its index in
/// [`Document::diagnostics`], and where it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ErrorBox {
    /// The error, by its index in the document's diagnostics.
    pub diagnostic: usize,
    /// The component the box goes in place of or after.
    pub at: CompIdx,
    /// In place of `at`, or after it.
    pub place: BoxPlace,
    /// Whether it goes beside an `_error` component that stands for
    /// another error of the same tag, which is shown too.
    #[serde(skip)]
    pub(crate) beside: bool,
}

impl Document {
    /// Where the box of every error that no shown `_error` component
    /// already stands for goes (DIAGNOSTICS-1.2), in the diagnostics' order: at the
    /// nearest component the load made for its cause or an element around
    /// it, moved out to the nearest place the document shows. An error
    /// about the whole document (no node) has no box.
    pub fn error_boxes(&self) -> Vec<ErrorBox> {
        let chains = &self.loaded.error_chains;
        if chains.is_empty() {
            return Vec::new();
        }
        let n = self.n_components();
        // Every component made from a node: one per iteration of a repeat
        // around it, each of which shows the error (DIAGNOSTICS-1.2).
        let mut by_node: HashMap<NodeId, Vec<CompIdx>> = HashMap::default();
        for c in CompIdx::below(n) {
            let node = self.components.dast_node[c.index()];
            if node != NodeId::NONE {
                by_node.entry(node).or_default().push(c);
            }
        }
        let rendered = self.shown_components();
        let shown_box = |node: NodeId| {
            CompIdx::below(n).any(|c| {
                self.components.dast_node[c.index()] == node
                    && self.component_type(c).plays(Role::Refused)
                    && rendered[c.index()]
                    && !self.made_blank(c)
            })
        };
        // A box drawn with no node of its own (a reference on a cycle boxed
        // where it is copied, NAMES-1.7), not yet standing for an error.
        let mut orphans: Vec<CompIdx> = CompIdx::below(n)
            .filter(|&c| {
                self.components.dast_node[c.index()] == NodeId::NONE
                    && self.component_type(c).plays(Role::Refused)
                    && rendered[c.index()]
            })
            .collect();
        let within = |c: CompIdx, outer: CompIdx| {
            let mut at = Some(c);
            while let Some(k) = at {
                if k == outer {
                    return true;
                }
                at = self.parent(k);
            }
            false
        };
        // Whether a component is in the document's tree, under its root.
        let attached = |c: CompIdx| {
            let mut at = c;
            while let Some(p) = self.parent(at) {
                at = p;
            }
            self.component_type(at).plays(Role::Root)
        };
        // Whether `x` is `of`, or refers to it through references.
        let refers_to = |x: CompIdx, of: CompIdx| {
            let mut at = x;
            for _ in 0..n {
                if at == of {
                    return true;
                }
                let r = self.components.referent[at.index()];
                if r == CompIdx::NONE {
                    return false;
                }
                at = r;
            }
            false
        };
        // The error each shown box stands for: the first at its own tag,
        // whose message it says, else the first inside it.
        let mut stands: HashMap<NodeId, usize> = HashMap::default();
        for (i, chain, _) in chains.iter() {
            if let Some(&node) = chain.first() {
                stands.entry(node).or_insert(*i);
            }
        }
        let mut out = Vec::new();
        for (i, chain, cause) in chains.iter() {
            if chain.is_empty() {
                continue;
            }
            // An error inside an element shown as a box (a reference on a
            // cycle the element's box stands for, NAMES-1.7) is shown by
            // that box; an award or a choice made by reference is boxed
            // before its owner instead, unless its owner is a box too
            // (#4943).
            let inside = if *cause == Cause::MadeChild { 1 } else { 0 };
            if let Some(&boxed) = chain.iter().skip(inside).find(|&&a| shown_box(a)) {
                // One error is one box (DIAGNOSTICS-1.2): a tag not made
                // for two errors shows two, the others after its own, an
                // extend that would change what it makes among them
                // (REFERENCES-1.9, #5968).
                let stands = *stands.entry(boxed).or_insert(*i);
                // One in a math or a number that is an entry of a list of
                // values: after the list, which draws its entries
                // (DIAGNOSTICS-2.5, #5255).
                if stands == *i && chain.first() == Some(&boxed) {
                    for &c in by_node.get(&boxed).into_iter().flatten() {
                        if rendered[c.index()]
                            && let Some(at) = self.list_of_the_entry_around(c)
                            && rendered[at.index()]
                        {
                            out.push(ErrorBox {
                                diagnostic: *i,
                                at,
                                place: BoxPlace::After,
                                beside: false,
                            });
                        }
                    }
                }
                if stands != *i {
                    for &c in by_node.get(&boxed).into_iter().flatten() {
                        if rendered[c.index()] && self.component_type(c).plays(Role::Refused) {
                            let (at, place) = self.move_out(c, BoxPlace::After, &rendered);
                            out.push(ErrorBox {
                                diagnostic: *i,
                                at,
                                place,
                                beside: true,
                            });
                        }
                    }
                }
                continue;
            }
            // The component made for the cause, else for the nearest
            // element around it (an attribute's tag, a case not made).
            // One the document holds: an argument of `$$f(...)` is made
            // as an input of the function's evaluate and placed nowhere,
            // so its box goes with the evaluate's, around it (#5081).
            let Some((k, cs)) = chain
                .iter()
                .enumerate()
                .find_map(|(k, a)| {
                    by_node
                        .get(a)
                        .filter(|cs| cs.iter().any(|&c| attached(c)))
                        .map(|cs| (k, cs))
                })
                .or_else(|| {
                    chain
                        .iter()
                        .enumerate()
                        .find_map(|(k, a)| by_node.get(a).map(|cs| (k, cs)))
                })
            else {
                continue;
            };
            // A reference whose component is not made, inside one that
            // draws a box of no node of its own (a reference on a cycle):
            // that box shows the error, one error for each box.
            if *cause == Cause::Reference
                && k > 0
                && let Some(at) = orphans
                    .iter()
                    .position(|&o| cs.iter().any(|&c| within(o, c)))
            {
                orphans.swap_remove(at);
                continue;
            }
            // One error is one box (DIAGNOSTICS-1.2): where the document
            // shows a component made for the cause, there, and not again
            // for its clones not shown (in an award's copy, say); else at
            // each, moved out to where it would be.
            let shown: Vec<CompIdx> = cs.iter().copied().filter(|c| rendered[c.index()]).collect();
            let mut cs: Vec<CompIdx> = if shown.is_empty() { cs.clone() } else { shown };
            // None shown: not again at a clone, one inside a copy of an
            // element around another of them (a conditional's case naming
            // a second one whose case not shown holds the cause, #5013).
            if !(cs.iter()).any(|c| rendered[c.index()]) && cs.len() > 1 {
                let around = |c: CompIdx| {
                    let mut out = Vec::new();
                    let mut at = self.parent(c);
                    while let Some(k) = at {
                        out.push(k);
                        at = self.parent(k);
                    }
                    out
                };
                let clone_of = |x: CompIdx, c: CompIdx| {
                    let of = around(c);
                    around(x).into_iter().any(|ax| {
                        !of.contains(&ax) && of.iter().any(|&ac| ax != ac && refers_to(ax, ac))
                    })
                };
                let originals: Vec<CompIdx> = (cs.iter().copied())
                    .filter(|&x| !cs.iter().any(|&c| c != x && clone_of(x, c)))
                    .collect();
                if !originals.is_empty() {
                    cs = originals;
                }
            }
            // An extend or a copy of an element around the cause shows its
            // box again, at the clone of the cause it holds; a reference
            // to the cause alone shows none (#5081).
            let clones: Vec<CompIdx> = CompIdx::below(n)
                .filter(|&x| rendered[x.index()] && !cs.contains(&x))
                .filter(|&x| {
                    cs.iter().any(|&c| {
                        x != c
                            && refers_to(x, c)
                            && matches!(
                                (self.parent(x), self.parent(c)),
                                (Some(px), Some(pc)) if px != pc && refers_to(px, pc)
                            )
                    })
                })
                .collect();
            cs.extend(clones);
            let place = match cause {
                Cause::Reference if k == 0 => BoxPlace::Instead,
                Cause::MadeChild => BoxPlace::Before,
                _ => BoxPlace::After,
            };
            for &c in &cs {
                // Before the answer or the choice input holding it.
                let c = match cause {
                    Cause::MadeChild if k == 0 => self.parent(c).unwrap_or(c),
                    _ => c,
                };
                // In an option a select didn't pick, written before every
                // option it picked: before the select, where the option
                // was written (CHOICES-2.8). Nodes number in source order.
                let place = match (cause, k.checked_sub(1).and_then(|k| chain.get(k))) {
                    // The option of this select, whichever one further in
                    // the error is written in.
                    (Cause::InOption, Some(&option))
                        if place == BoxPlace::After
                            && self.component_type(c).tag() == "select"
                            && self.component_children(c).all(|p| {
                                let node = self.components.dast_node[p.index()];
                                node != NodeId::NONE && node > option
                            })
                            && self.component_children(c).next().is_some() =>
                    {
                        BoxPlace::Before
                    }
                    _ => place,
                };
                let (at, place) = self.move_out(c, place, &rendered);
                let error_box = ErrorBox {
                    diagnostic: *i,
                    at,
                    place,
                    beside: false,
                };
                // Iterations a box moves out of to one place share it.
                if !out.contains(&error_box) {
                    out.push(error_box);
                }
            }
        }
        out
    }

    /// The list of values that has as an entry the math or the number
    /// component `c` is written in; None for any other.
    fn list_of_the_entry_around(&self, c: CompIdx) -> Option<CompIdx> {
        let mut up = self.parent(c);
        while let Some(p) = up {
            up = self.parent(p);
            let value = matches!(
                self.component_type(p).text_kind(),
                Some(TextKind::Math(..) | TextKind::Number(_))
            );
            if value {
                return up.filter(|&l| self.component_type(l).list_entry().is_some());
            }
        }
        None
    }

    /// The error the box of `node` shows where none is at the tag itself:
    /// the first in its attributes or content that no box inside it shows.
    pub(crate) fn error_inside(&self, node: NodeId) -> Option<usize> {
        let boxed = |a: &NodeId| {
            CompIdx::below(self.n_components()).any(|c| {
                self.components.dast_node[c.index()] == *a
                    && self.component_type(c).plays(Role::Refused)
            })
        };
        (self.loaded.error_chains.iter())
            .find(|(_, chain, _)| chain.iter().find(|a| boxed(a)) == Some(&node))
            .map(|(i, ..)| *i)
    }

    /// Whether component `c` is a box made for a tag made from a reference
    /// in error, which shows the blank (DIAGNOSTICS-2.7, #4900).
    pub(crate) fn made_blank(&self, c: CompIdx) -> bool {
        self.component_type(c).plays(Role::Refused)
            && (self.loaded.made_from_error)
                .binary_search(&self.components.dast_node[c.index()])
                .is_ok()
    }

    /// Whether `c` is an `<answer>`, or made from one, left with nothing to
    /// check by an error of the author's (an unknown tag for its award), so
    /// that it can never be graded: it has no button to submit it with, and
    /// shows what it holds (#5979).
    pub(crate) fn checks_nothing(&self, c: CompIdx) -> bool {
        !self.loaded.unscored.is_empty()
            && self.component_type(c).tag() == "answer"
            && std::iter::successors(Some(c), |&k| self.referent(k))
                .take(64)
                .any(|k| {
                    let node = self.components.dast_node[k.index()];
                    !node.is_none() && self.loaded.unscored.binary_search(&node).is_ok()
                })
    }

    /// Whether each component is shown now: rendered or drawn as its value,
    /// not hidden, and not in a case not chosen.
    fn shown_components(&self) -> Vec<bool> {
        let n = self.n_components();
        // Rendered, or drawn in text as its value: a function, a derivative
        // or a line outside a graph, whose box then follows it as another
        // component's does (#4825).
        let (placed, _, as_value) = self.components.placement(self.root);
        let value_of = |c: CompIdx, prop: &str| {
            self.prop_cells(c, prop)
                .and_then(|v| v.first().map(|&cell| self.cells[cell.index()]))
        };
        CompIdx::below(n)
            .map(|c| {
                let mut at = Some(c);
                while let Some(k) = at {
                    let hidden = value_of(k, "hide").is_some_and(|h| h != 0.0 && !h.is_nan());
                    let inactive = self.component_type(k).plays(Role::Case)
                        && value_of(k, "active").is_some_and(|a| a != 1.0);
                    if !(placed[k.index()] || as_value[k.index()]) || hidden || inactive {
                        return false;
                    }
                    at = self.parent(k);
                }
                true
            })
            .collect()
    }

    /// The cells [`Document::shown_components`] reads that can change:
    /// where the error boxes go is the same until one of them does.
    pub(crate) fn shown_by(&self) -> crate::fx::HashSet<CellIdx> {
        let first = |c: CompIdx, prop: &str| self.prop_cells(c, prop)?.first().copied();
        CompIdx::below(self.n_components())
            .flat_map(|c| {
                let active = (self.component_type(c).plays(Role::Case))
                    .then(|| first(c, "active"))
                    .flatten();
                [first(c, "hide"), active]
            })
            .flatten()
            .filter(|&cell| !self.is_const(cell))
            .collect()
    }

    /// An error box at `c`, `place`, moved out to where the document shows
    /// one: after a list of values around an item it doesn't draw; before
    /// the outermost component not shown around a component not shown;
    /// after the tabular around a row, a cell or a column; and after the
    /// outermost graph around one in a graph, which shows no error box
    /// among its objects.
    fn move_out(
        &self,
        mut c: CompIdx,
        mut place: BoxPlace,
        rendered: &[bool],
    ) -> (CompIdx, BoxPlace) {
        // An item of a list of values, which draws its entries and not its
        // children: after the list (LISTS-2.11). So too a list written in
        // a `<boolean>`'s comparison, which draws its value (LISTS-1.7).
        if !rendered[c.index()]
            && let Some(p) = self.parent(c)
            && rendered[p.index()]
            && (self.component_type(p).list_entry().is_some()
                || self.component_type(p).plays(Role::BooleanValue))
        {
            c = p;
            place = BoxPlace::After;
        }
        if !rendered[c.index()] {
            while let Some(p) = self.parent(c) {
                if rendered[p.index()] {
                    break;
                }
                c = p;
            }
            place = BoxPlace::Before;
            // A list of values shows its entries, not the children they
            // are read from: the box of an error at an item follows the
            // list (DIAGNOSTICS-2.5, LISTS-2.11).
            if let Some(p) = self.parent(c)
                && rendered[p.index()]
                && self.component_type(p).list_entry().is_some()
            {
                c = p;
                place = BoxPlace::After;
            }
        }
        // What a math or a number holds in a composite (a group, a case) is
        // in its value, which draws no children: after it, as what it holds
        // itself.
        let mut up = self.parent(c);
        while let Some(p) = up {
            let value = matches!(
                self.component_type(p).text_kind(),
                Some(TextKind::Math(..) | TextKind::Number(_))
            );
            if value && rendered[p.index()] {
                c = p;
                place = BoxPlace::After;
            }
            up = self.parent(p);
        }
        // A row, a cell or a column of a tabular, or what is in one, draws
        // no box among the table's rows and cells: after the tabular
        // (`tabular.md`'s DIAGNOSTICS-1.2 and DIAGNOSTICS-2.8 cases, #5088).
        let in_table = |k: CompIdx| {
            (self.component_type(k).table_part()).is_some_and(|part| part != TablePart::Tabular)
        };
        let mut up = Some(c);
        let mut table_part = false;
        while let Some(k) = up {
            if in_table(k) {
                table_part = true;
                break;
            }
            up = self.parent(k);
        }
        if table_part {
            let mut up = self.parent(c);
            while let Some(t) = up {
                if self.component_type(t).table_part() == Some(TablePart::Tabular) {
                    c = t;
                    place = BoxPlace::After;
                    break;
                }
                up = self.parent(t);
            }
        }
        // A feedback is a box of its own, and a list of values draws its
        // entries: neither shows a box inside it, so the box follows it,
        // the outermost (DIAGNOSTICS-1.2, #5081, #5088). A feedback not
        // shown now has its box at its place.
        let mut up = self.parent(c);
        while let Some(p) = up {
            if self.written_tag(p) == Some("feedback") {
                c = p;
                let choice = self
                    .prop_cells(p, "choice")
                    .and_then(|v| v.first().copied());
                let shown = choice.is_some_and(|cell| self.cells[cell.index()] != 0.0);
                place = if shown && rendered[p.index()] {
                    BoxPlace::After
                } else {
                    BoxPlace::Before
                };
            } else if rendered[p.index()] && self.component_type(p).plays(Role::ItemList) {
                c = p;
                place = BoxPlace::After;
            }
            up = self.parent(p);
        }
        let mut up = self.parent(c);
        while let Some(g) = up {
            if self.component_type(g).graph_bounds().is_some() {
                c = g;
                place = BoxPlace::After;
            }
            up = self.parent(g);
        }
        (c, place)
    }
}

/// For each error diagnostic about a node, by its index in `diagnostics`,
/// the nodes from that node up to the root, and what it is about
/// ([`Cause`]): what [`Document::error_boxes`] places boxes by.
pub(crate) fn error_chains(
    dast: &Dast,
    diagnostics: &[crate::Diagnostic],
) -> Vec<(usize, Vec<NodeId>, Cause)> {
    if !diagnostics.iter().any(|d| d.kind == Kind::Error) {
        return Vec::new();
    }
    let parents = node_parents(dast);
    diagnostics
        .iter()
        .enumerate()
        .filter(|(_, d)| d.kind == Kind::Error)
        .filter_map(|(i, d)| {
            let node = d.node?;
            let mut chain = vec![node];
            let mut at = node;
            while let Some(&p) = parents.get(at.index()) {
                if p == NodeId::NONE {
                    break;
                }
                chain.push(p);
                at = p;
            }
            // The function of `$$f(x)`: its box stands for the whole.
            if dast.is_function_macro(node) {
                chain.remove(0);
            }
            let cause = if dast.kind(node) == NodeKind::Macro {
                Cause::Reference
            } else if dast.kind(node) == NodeKind::Element
                && crate::components::ComponentType::from_tag(dast.str(node))
                    .is_some_and(|ty| ty.plays(Role::Award) || ty.plays(Role::Choice))
                && dast.attrs(node).any(|a| {
                    let name = dast.attr_name(a);
                    name.eq_ignore_ascii_case("extend")
                        || name.eq_ignore_ascii_case("copyWithState")
                })
            {
                Cause::MadeChild
            } else if chain.windows(2).any(|w| {
                dast.kind(w[0]) == NodeKind::Element
                    && dast.str(w[0]) == "option"
                    && dast.str(w[1]) == "select"
            }) {
                Cause::InOption
            } else {
                Cause::Other
            };
            Some((i, chain, cause))
        })
        .collect()
}

/// The element nodes made blank for a reference that names nothing
/// (`doenet-e0104` to `e0106`): a container whose `extend` or `copy` is
/// such a reference, with content of its own, which planning boxes
/// without an error of its own (DIAGNOSTICS-2.7, #4900), in node order
/// ([`Loaded::made_from_error`]).
pub(crate) fn made_from_error(
    dast: &Dast,
    diagnostics: &[crate::Diagnostic],
) -> std::sync::Arc<[NodeId]> {
    const NAMES_NOTHING: [&str; 3] = ["doenet-e0104", "doenet-e0105", "doenet-e0106"];
    let naming_nothing: crate::fx::HashSet<NodeId> = diagnostics
        .iter()
        .filter(|d| d.kind == Kind::Error && NAMES_NOTHING.contains(&d.code))
        .filter_map(|d| d.node)
        .collect();
    if naming_nothing.is_empty() {
        return std::sync::Arc::default();
    }
    let writes_content = |n: NodeId| {
        dast.children(n).iter().any(|&c| match dast.kind(c) {
            NodeKind::Element => true,
            NodeKind::Text => !dast.str(c).trim().is_empty(),
            _ => false,
        })
    };
    NodeId::below(dast.len())
        .filter(|&n| {
            dast.kind(n) == NodeKind::Element
                && crate::components::ComponentType::from_tag(dast.str(n))
                    .is_some_and(|ty| ty.container())
                && writes_content(n)
                && dast.attrs(n).any(|a| {
                    crate::dast::is_extend_attr(dast.attr_name(a))
                        && (dast.attr_children(a).iter()).any(|m| naming_nothing.contains(m))
                })
        })
        .collect()
}

/// Every node's parent in `dast`: an element's children and the value
/// nodes of its attributes, and a macro's index nodes; `NONE` for the
/// root.
fn node_parents(dast: &Dast) -> Vec<NodeId> {
    let mut parents = vec![NodeId::NONE; dast.len()];
    let mut stack = vec![Dast::ROOT];
    while let Some(n) = stack.pop() {
        let mut add = |k: NodeId, stack: &mut Vec<NodeId>| {
            if k.index() < parents.len() && parents[k.index()] == NodeId::NONE && k != Dast::ROOT {
                parents[k.index()] = n;
                stack.push(k);
            }
        };
        for &k in dast.children(n) {
            add(k, &mut stack);
        }
        for a in dast.attrs(n) {
            for &k in dast.attr_children(a) {
                add(k, &mut stack);
            }
        }
        // Those of an attribute read as not written for a type mix in it.
        for &(k, _) in dast.mixed_in().iter().filter(|&&(_, of)| of == n) {
            add(k, &mut stack);
        }
        // And of an `extend` or `copy` that calls a function at nothing.
        for &(_, a, _) in (dast.rejected().iter())
            .filter(|&&(of, _, why)| of == n && why == crate::dast::Rejected::NoInputs)
        {
            for &k in dast.attr_children(a) {
                add(k, &mut stack);
            }
        }
        if dast.kind(n) == NodeKind::Macro {
            for part in dast.macro_parts(n) {
                for index in dast.part_indices(part) {
                    for &k in index {
                        add(k, &mut stack);
                    }
                }
            }
        }
    }
    parents
}
