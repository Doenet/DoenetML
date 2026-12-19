//! Choices finished when sealing: every choice's branch interface, which
//! reads every branch's plans.

use super::Seal;
use crate::compile::*;

/// Sealing, choices: every choice's branch interface, which reads every
/// branch's plans.
impl Seal<'_> {
    /// Every choice's `used`: the interface names reference plans step
    /// into, in the order the plans first name them, and where each is.
    pub(super) fn gather_used_names(&mut self) {
        for r in &self.ar.refs {
            for step in &r.steps {
                if let Step::Iface(cid, id) = step {
                    let def = &mut self.choice_seals[cid.index()];
                    if let std::collections::hash_map::Entry::Vacant(v) =
                        def.used_at.entry(id.clone())
                    {
                        v.insert(IfaceIdx::from_index(def.used.len()));
                        def.used.push(self.names.path_text(id));
                    }
                }
            }
        }
    }

    /// The branch interface of every choice, once every element is planned
    /// (a tuple-valued `<math>` only becomes a point when planned), then the
    /// check that every interface name a reference uses is in it.
    pub(super) fn finish_choices(&mut self) -> std::result::Result<(), Failure> {
        for cid in 0..self.choices.len() {
            let def = &self.choices[cid];
            // A boxed choice has no branches to read.
            if self.view(def.at.0).is_box(def.at.1) {
                continue;
            }
            // A conditional content without an else has an implicit empty
            // branch: a name every case declares is the missing value while
            // it is active (CHOICES-1.5), but the choice itself holds no
            // one component an extend of it could be.
            let empty_branch = def.reactive && def.conditions.last().is_some_and(|c| c.is_some());
            let mut iface = HashMap::new();
            if !def.branches.is_empty() {
                let b0 = def.branches[0];
                let first = self.view(b0);
                // The names visible from the first branch's root that name
                // one element each.
                for (e0, el) in first.rows().enumerate() {
                    if el.name == StrId::NONE {
                        continue;
                    }
                    let name = self.dast.strings.get(el.name).trim();
                    if !matches!(self.names.at(b0, ROOT_SCOPE, name), NameHit::One(e) if e == ElemId::from_index(e0))
                    {
                        continue;
                    }
                    // Of one type in every branch: the type they join at,
                    // a number beside a math a math (CHOICES-1.5, ADR 0076
                    // §5).
                    let per_branch: Option<Vec<ElemId>> = def
                        .branches
                        .iter()
                        .map(|&b| match self.names.at(b, ROOT_SCOPE, name) {
                            NameHit::One(x) => Some(x),
                            _ => None,
                        })
                        .collect();
                    let joined = per_branch.as_ref().and_then(|elems| {
                        let types: Vec<ComponentType> = def
                            .branches
                            .iter()
                            .zip(elems)
                            .map(|(&b, &x)| self.view(b).row(x).component_type)
                            .collect();
                        crate::components::types::join(&types)
                    });
                    if let (Some(per_branch), Some(ty)) = (per_branch, joined) {
                        iface.insert(name.to_string(), (ty, per_branch));
                    }
                }
                // A path a reference uses (`$cc.h.P`): the element it names
                // in each branch, all of one type.
                #[allow(
                    clippy::iter_over_hash_type,
                    reason = "each inserts its own path's entry"
                )]
                for path in self.choice_seals[cid].used_at.keys() {
                    // The empty path: each case's one element, of the type
                    // theirs join at (an extend of the choice, ADR 0076 §5).
                    if path.is_empty() {
                        if empty_branch {
                            continue;
                        }
                        let per_branch: Option<Vec<ElemId>> = def
                            .branches
                            .iter()
                            .map(|&b| {
                                let mut comps = self.templates[b.index()]
                                    .children
                                    .iter()
                                    .filter(|c| !matches!(c, Child::Text(_)));
                                match (comps.next(), comps.next()) {
                                    (Some(&Child::Elem(x)), None) => Some(x),
                                    _ => None,
                                }
                            })
                            .collect();
                        let joined = per_branch.as_ref().and_then(|elems| {
                            let types: Vec<ComponentType> = def
                                .branches
                                .iter()
                                .zip(elems)
                                .map(|(&b, &x)| self.view(b).row(x).component_type)
                                .collect();
                            crate::components::types::join(&types)
                        });
                        if let (Some(per_branch), Some(ty)) = (per_branch, joined) {
                            iface.insert(String::new(), (ty, per_branch));
                        }
                        continue;
                    }
                    if path.len() < 2 {
                        continue;
                    }
                    let mut component_type = None;
                    let per_branch: Option<Vec<ElemId>> = def
                        .branches
                        .iter()
                        .map(|&b| match self.names.at_path(b, path) {
                            NameHit::One(x) => {
                                let ty = self.view(b).row(x).component_type;
                                (*component_type.get_or_insert(ty) == ty).then_some(x)
                            }
                            _ => None,
                        })
                        .collect();
                    if let (Some(per_branch), Some(ty)) = (per_branch, component_type) {
                        iface.insert(self.names.path_text(path), (ty, per_branch));
                    }
                }
            }
            let mut failure = None;
            for name in &self.choice_seals[cid].used {
                match iface.get(name) {
                    Some((component_type, _))
                        if !component_type.copyable() || component_type.symbolic() =>
                    {
                        failure = Some(Error::Unsupported(format!(
                            "a <{}> in a branch interface ('{name}')",
                            component_type.tag()
                        )));
                        break;
                    }
                    Some(_) => {}
                    None => {
                        failure = Some(self.not_in_interface(
                            ChoiceId::from_index(cid),
                            name,
                            empty_branch && name.is_empty(),
                        ));
                        break;
                    }
                }
            }
            if let Some(error) = failure {
                // Reported on the choice element.
                let (t, e) = self.choices[cid].at;
                let node = self.view(t).row(e).node;
                return Err(Failure {
                    error,
                    node: (node != NodeId::NONE).then_some(node),
                });
            }
            self.choice_seals[cid].iface = iface;
        }
        Ok(())
    }

    /// Why `name` is not in a choice's branch interface.
    fn not_in_interface(&self, cid: ChoiceId, name: &str, empty_branch: bool) -> Error {
        let def = &self.choices[cid.index()];
        let choice = elem_label(
            self.dast,
            &self.templates[def.at.0.index()].elems[def.at.1.index()],
        );
        let what = if def.reactive { "case" } else { "option" };
        let mut types_differ = false;
        let reason = if empty_branch {
            "it has no <else>, so no branch is active when every condition fails".to_string()
        } else {
            let mut first: Option<(usize, ComponentType)> = None;
            let mut reason = String::new();
            // The path a reference spelled the name by.
            let path = self.choice_seals[cid.index()]
                .used_at
                .keys()
                .find(|p| self.names.path_text(p) == name);
            for (b, &tpl) in def.branches.iter().enumerate() {
                let hit = match path {
                    Some(path) => self.names.at_path(tpl, path),
                    None => self.names.at(tpl, ROOT_SCOPE, name),
                };
                match hit {
                    NameHit::One(x) => {
                        let component_type = self.view(tpl).row(x).component_type;
                        match first {
                            None => first = Some((b, component_type)),
                            Some((b0, type0)) if type0 != component_type => {
                                reason = format!(
                                    "'{name}' is a <{}> in {what} {} but a <{}> in {what} {}",
                                    type0.tag(),
                                    b0 + 1,
                                    component_type.tag(),
                                    b + 1
                                );
                                types_differ = true;
                                break;
                            }
                            _ => {}
                        }
                    }
                    NameHit::Ambiguous => {
                        reason = format!("{what} {} has several components named '{name}'", b + 1);
                        break;
                    }
                    NameHit::None => {
                        reason = format!("{what} {} has no '{name}'", b + 1);
                        break;
                    }
                }
            }
            reason
        };
        Error::NotInInterface {
            choice,
            name: name.to_string(),
            reason,
            types_differ,
        }
    }
}
