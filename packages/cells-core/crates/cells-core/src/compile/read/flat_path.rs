//! A path as the language server writes it (a name and its indices a part),
//! followed from a place in the templates through the name table, for an
//! analysis (ADR 0120, Decision 7). It takes the steps a reference's walk
//! ([`refs`](super::refs)) takes by name, and plans nothing: where the walk
//! would read a prop, an entry or a value, it stops and leaves the rest.

use super::refs::{names_nothing, parse_index, rounded_index};
use crate::api::{AnalysisResolution, FlatPathPart};
use crate::compile::*;

/// A place a flat path is followed from or has reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::compile) enum Place {
    /// An element.
    Elem(TemplateId, ElemId),
    /// The top of a template: the document's, a repeat's iteration or a
    /// choice's branch, which no one element stands for.
    Top(TemplateId),
    /// A pick of a select, reached by an index.
    Pick(ChoiceId),
}

/// What a step through a choice's branches reaches.
enum Branch {
    /// The choice has one branch, and it has the name.
    One(TemplateId, ElemId),
    /// Several branches, at least one with the name: which element it
    /// names is the branch the document chooses.
    Several,
}

/// Where a path that stops at a place with no source node of its own is
/// reported from: the node before it, and the part and index it was
/// reached by.
#[derive(Clone, Copy)]
struct Stop {
    node: NodeId,
    part: usize,
    index: usize,
}

impl SourceReader<'_> {
    /// Follow `path` from `from`, whose source node is `from_node`. Its
    /// first name is looked up as a reference's is (`lookup`), from `from`
    /// outward through the templates around it; with `skip_parent_search`,
    /// it is a name under `from`, as every name after it is. An index steps
    /// into a repeat's iteration or a select's pick; any other index, and a
    /// name that is not an element's, is left in the rest of the path.
    pub(in crate::compile) fn resolve_flat_path(
        &self,
        clones: &Clones,
        from: Place,
        from_node: NodeId,
        path: &[FlatPathPart],
        skip_parent_search: bool,
    ) -> AnalysisResolution {
        use AnalysisResolution::{NotFound, NotUnique};
        // The path from part `part` on: all of it, or, once its name is
        // followed, from its index `k` on.
        let rest = |part: usize, index: Option<usize>| -> Vec<FlatPathPart> {
            let mut out = Vec::new();
            if let Some(p) = path.get(part) {
                out.push(match index {
                    None => p.clone(),
                    Some(k) => FlatPathPart {
                        name: String::new(),
                        index: p.index[k..].to_vec(),
                    },
                });
                out.extend(path[part + 1..].iter().cloned());
            }
            out
        };
        let mut at = from;
        // Where the path stopped is reported from, while it stands at a
        // place no source node stands for.
        let mut stop = Stop {
            node: from_node,
            part: 0,
            index: 0,
        };
        // The path stops at `at` with the rest from `part`, `index` left.
        let resolved = |at: Place, stop: Stop, part: usize, index: Option<usize>| match at {
            Place::Elem(t, e) => AnalysisResolution::Resolved {
                node: self.source_node(clones, t, e).get(),
                unresolved: rest(part, index),
            },
            Place::Top(_) | Place::Pick(_) => AnalysisResolution::Resolved {
                node: stop.node.get(),
                unresolved: rest(stop.part, Some(stop.index)),
            },
        };
        for (i, part) in path.iter().enumerate() {
            let name = part.name.trim();
            if i == 0 && !skip_parent_search {
                let (t, scope) = match from {
                    Place::Elem(t, e) => (t, e),
                    Place::Top(t) => (t, ROOT_SCOPE),
                    Place::Pick(_) => return NotFound,
                };
                let Some(id) = self.names().id(name) else {
                    return NotFound;
                };
                // A path written in content another document gave sees
                // that document's names (NAMES-1.6), as a reference does.
                let doc =
                    crate::compile::ir::names::elem_doc(self.dast, &self.outlined(t).elems, scope);
                match self.lookup_id(t, scope, id, doc) {
                    Err(()) => return NotUnique,
                    Ok(None) => return NotFound,
                    Ok(Some((hops, e))) => at = Place::Elem(self.template_up(t, hops), e),
                }
                // A name a choice's branches declare is found at the choice
                // (CHOICES-1.5), and taken from there as `$cc.x` is.
                if let Place::Elem(ct, ce) = at
                    && let Body::Choice(cid) = self.elem(ct, ce).body
                    && self.elem(ct, ce).name != StrId::NONE
                    && self.names().id_of(self.dast, self.elem(ct, ce).name) != Some(id)
                {
                    at = match self.branch_step(cid, name) {
                        None => return NotFound,
                        Some(Branch::Several) => return resolved(at, stop, i, None),
                        Some(Branch::One(b, x)) => Place::Elem(b, x),
                    };
                }
            } else if !name.is_empty() {
                match at {
                    Place::Elem(t, e) => {
                        let el = self.elem(t, e);
                        // A box has no children or props: the path ends
                        // at it (ADR 0027).
                        if el.component_type.plays(Role::Refused) {
                            return resolved(at, stop, i, None);
                        }
                        if let Body::Choice(cid) = el.body
                            && el.component_type.prop_index(name).is_none()
                        {
                            // `$s.x` is `$s[1].x`, for a select that picks
                            // one; for any other, `x` is left to it.
                            let def = self.choice(cid);
                            if !def.reactive && def.num_to_select != Some(1) {
                                return resolved(at, stop, i, None);
                            }
                            at = match self.branch_step(cid, name) {
                                None => return NotFound,
                                // Which branch holds it is the document's
                                // to decide: the path stops at the choice,
                                // the rest unresolved, as the language
                                // server walks the branches itself.
                                Some(Branch::Several) => return resolved(at, stop, i, None),
                                Some(Branch::One(b, x)) => Place::Elem(b, x),
                            };
                        } else {
                            let hit = match self.names().id(name) {
                                Some(id) => self.names().at_id(t, e, id),
                                None => NameHit::None,
                            };
                            at = match hit {
                                NameHit::One(x) => Place::Elem(t, x),
                                NameHit::Ambiguous => return NotUnique,
                                // `$P.label`: its `<label>` child (ADR 0075).
                                NameHit::None => match self.prop_child(t, e, name) {
                                    Some(x) => Place::Elem(t, x),
                                    None => return resolved(at, stop, i, None),
                                },
                            };
                        }
                    }
                    Place::Top(t) => {
                        at = match self.name_at(t, ROOT_SCOPE, name) {
                            NameHit::One(x) => Place::Elem(t, x),
                            NameHit::Ambiguous => return NotUnique,
                            NameHit::None => return NotFound,
                        };
                    }
                    Place::Pick(cid) => {
                        at = match self.branch_step(cid, name) {
                            None => return NotFound,
                            Some(Branch::Several) => return resolved(at, stop, i, None),
                            Some(Branch::One(b, x)) => Place::Elem(b, x),
                        };
                    }
                }
            }
            for (k, index) in part.index.iter().enumerate() {
                // A literal below 1, rounded (NAMES-1.3), or a number that
                // is not finite, can never name anything.
                let text = index.trim();
                if let Some(n) = parse_index(text.chars()).or_else(|| rounded_index(text)) {
                    if n < 1 {
                        return NotFound;
                    }
                } else if names_nothing(text) {
                    return NotFound;
                }
                let Place::Elem(t, e) = at else {
                    return resolved(at, stop, i, Some(k));
                };
                let el = self.elem(t, e);
                let into = match el.body {
                    _ if el.component_type.plays(Role::Refused) => None,
                    Body::Repeat { template } => Some(Place::Top(template)),
                    Body::Choice(cid) if !self.choice(cid).reactive => Some(Place::Pick(cid)),
                    _ => None,
                };
                let Some(into) = into else {
                    return resolved(at, stop, i, Some(k));
                };
                stop = Stop {
                    node: self.source_node(clones, t, e),
                    part: i,
                    index: k,
                };
                at = into;
            }
        }
        resolved(at, stop, path.len(), None)
    }

    /// The names a step after `place` reaches, each once, in document
    /// order: those of the elements under an element, those every
    /// branch of a choice may name, and those at the top of a template. A
    /// repeat has none: its iterations' names follow an index.
    pub(in crate::compile) fn names_under(&self, place: Place) -> Vec<String> {
        let names = self.names();
        let mut found: Vec<((usize, ElemId), NameId)> = Vec::new();
        let mut add = |rank: usize, t: TemplateId, scope: ElemId| {
            found.extend(
                names
                    .by_scope
                    .iter()
                    .filter(|&(&(tt, s, _), &x)| tt == t && s == scope && x != AMBIGUOUS)
                    .map(|(&(_, _, id), &x)| ((rank, x), id)),
            );
        };
        match place {
            Place::Elem(t, e) => match self.elem(t, e).body {
                _ if self.elem(t, e).component_type.plays(Role::Refused) => {}
                Body::Choice(cid) => {
                    let def = self.choice(cid);
                    if def.reactive || def.num_to_select == Some(1) {
                        for (rank, &b) in def.branches.iter().enumerate() {
                            add(rank, b, ROOT_SCOPE);
                        }
                    }
                }
                Body::Repeat { .. } => {}
                _ => add(0, t, e),
            },
            Place::Top(t) => add(0, t, ROOT_SCOPE),
            Place::Pick(cid) => {
                for (rank, &b) in self.choice(cid).branches.iter().enumerate() {
                    add(rank, b, ROOT_SCOPE);
                }
            }
        }
        found.sort_unstable();
        let mut seen = HashSet::default();
        found
            .into_iter()
            .filter(|&(_, id)| seen.insert(id))
            .map(|(_, id)| names.text(id).to_string())
            .collect()
    }

    /// The source node that stands for element `e` of template `t`: its
    /// own, or for a container copy's clone its original's; for an element
    /// outlining made (a repeat's `valueName`), the nearest element around
    /// it with a node; the root when none has one.
    pub(in crate::compile) fn source_node(
        &self,
        clones: &Clones,
        mut t: TemplateId,
        mut e: ElemId,
    ) -> NodeId {
        loop {
            if let Some(((ot, oe), _)) = clones.origin(t, e) {
                (t, e) = (ot, oe);
            }
            let el = self.elem(t, e);
            if el.node != NodeId::NONE {
                return el.node;
            }
            if el.name_scope != ROOT_SCOPE {
                e = el.name_scope;
                continue;
            }
            match self.outlined(t).parent {
                Some((pt, pe)) => (t, e) = (pt, pe),
                None => return Dast::ROOT,
            }
        }
    }

    /// The element `name` names at the top of choice `cid`'s branches, as
    /// an interface step finds it (`iface_step`): `None` when no branch
    /// has it.
    fn branch_step(&self, cid: ChoiceId, name: &str) -> Option<Branch> {
        let def = self.choice(cid);
        let first = def
            .branches
            .iter()
            .find_map(|&b| match self.name_at(b, ROOT_SCOPE, name) {
                NameHit::One(x) => Some((b, x)),
                _ => None,
            })?;
        Some(if def.branches.len() == 1 {
            Branch::One(first.0, first.1)
        } else {
            Branch::Several
        })
    }
}
