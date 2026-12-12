//! Dotted paths as the current core's tests write them (`g.Ps[2]`,
//! `r[3].p`), resolved against the built component table: for tests, the
//! golden dump and the wasm test adapter.

use super::*;

/// Paths, for tests: dotted paths (`g.Ps[2]`, `r[3].p`) resolved against the
/// component table.
impl Built {
    /// Resolve a dotted path as the current core's tests write it
    /// (`"g.Ps[2]"`, `"circle1"`, `"r[3].p"`): a name is visible from the
    /// scope of its nearest named ancestor outward; `[k]` picks the k-th
    /// iteration of a repeat or the k-th child of a collect or point list.
    pub fn resolve_path(&self, path: &str) -> Option<CompIdx> {
        self.resolve_path_from(path, None)
    }

    /// Resolve a dotted path as [`resolve_path`](Self::resolve_path) does,
    /// but its first name as the component `origin` sees it, as the
    /// current core resolves a reference from where it is written (#2947):
    /// the nearest of `origin` and its ancestors under which the name is
    /// visible, and inside a repeat (or a select's pick) the iteration
    /// `origin` is in, so a `<ref>` in an iteration names its own
    /// iteration's section. With no `origin`, or where nothing around it
    /// holds the name, the name is resolved from the document.
    pub fn resolve_path_from(&self, path: &str, origin: Option<CompIdx>) -> Option<CompIdx> {
        let mut cur: Option<CompIdx> = None;
        let mut first = true;
        // After `r[3]` on a repeat: the iteration a following name picks from.
        let mut iteration: Option<ScopeId> = None;
        for part in path.split('.') {
            let (name, indices) = match part.find('[') {
                Some(i) => (&part[..i], &part[i..]),
                None => (part, ""),
            };
            if first
                && !name.is_empty()
                && let Some(o) = origin
            {
                first = false;
                cur = Some(self.find_from(o, name)?);
            } else if !name.is_empty() {
                first = false;
                cur = Some(match (cur, iteration.take()) {
                    // A component of the iteration by its name, or one
                    // named inside one of them (`r[1].ans` of an answer in
                    // the iteration's `<p>`).
                    (Some(repeat), Some(scope)) => {
                        let comps = self.iteration(repeat, scope);
                        comps
                            .iter()
                            .copied()
                            .find(|&c| self.name(c) == Some(name))
                            .or_else(|| {
                                comps
                                    .iter()
                                    .find_map(|&c| self.find_in_scope(Some(c), name))
                            })?
                    }
                    (scope, None) => self.find_in_scope(scope, name)?,
                    (None, Some(_)) => unreachable!("an iteration always follows a repeat"),
                });
            }
            for idx in indices
                .trim_end_matches(']')
                .split(']')
                .filter(|s| !s.is_empty())
            {
                let k: usize = idx.trim_start_matches('[').parse().ok()?;
                let c = cur?;
                // `s[1][2]`: the second component of the first pick.
                if let Some(scope) = iteration.take() {
                    cur = Some(
                        self.iteration(c, scope)
                            .into_iter()
                            .nth(k.checked_sub(1)?)?,
                    );
                    continue;
                }
                match self.component_type(c) {
                    ct if ct.count_prop().is_some() => {
                        let r = self.structure.repeats.iter().find(|r| r.comp == c)?;
                        iteration = Some(*r.iter_scopes.get(k.checked_sub(1)?)?);
                    }
                    ct if ct.chooses_at_load() => {
                        let mut picks: Vec<ScopeId> = Vec::new();
                        for ch in self.children(c) {
                            if let Child::Component(x) = ch
                                && !picks.contains(&self.components.scope[x.index()])
                            {
                                picks.push(self.components.scope[x.index()]);
                            }
                        }
                        iteration = Some(*picks.get(k.checked_sub(1)?)?);
                    }
                    // A capped list names no entry past its live length
                    // (ADR 0041, decision 2).
                    ct if ct
                        .live_len()
                        .and_then(|pi| self.comp_cells(c).get(pi).copied())
                        .is_some_and(|cell| {
                            self.cells[cell.index()].is_nan() || k as f64 > self.cells[cell.index()]
                        }) =>
                    {
                        return None;
                    }
                    // An element built as an error (a boxed repeat) has no
                    // iterations or entries to index.
                    ct if ct.plays(Role::Refused) => return None,
                    _ => {
                        cur = self
                            .children(c)
                            .filter_map(|ch| match ch {
                                Child::Component(cc) => Some(cc),
                                _ => None,
                            })
                            .nth(k.checked_sub(1)?);
                    }
                }
            }
        }
        // A path ending at `r[3]` names the iteration's single component.
        match (cur, iteration) {
            (Some(repeat), Some(scope)) => match self.iteration(repeat, scope).as_slice() {
                [c] => Some(*c),
                _ => None,
            },
            _ => cur,
        }
    }

    /// The component named `name` that `origin` sees: the nearest of
    /// `origin` and its ancestors under which the name is visible
    /// ([`find_in_scope`](Self::find_in_scope)); at a repeat, or a select,
    /// among the components of the iteration the walk came up through;
    /// else from the document.
    fn find_from(&self, origin: CompIdx, name: &str) -> Option<CompIdx> {
        let mut at = Some(origin);
        while let Some(a) = at {
            if let Some(c) = self.find_in_scope(Some(a), name) {
                return Some(c);
            }
            let parent = self.parent(a);
            if let Some(p) = parent
                && (self.component_type(p).count_prop().is_some()
                    || self.component_type(p).chooses_at_load())
            {
                let comps = self.iteration(p, self.components.scope[a.index()]);
                let found = comps
                    .iter()
                    .copied()
                    .find(|&c| self.name(c) == Some(name))
                    .or_else(|| {
                        comps
                            .iter()
                            .find_map(|&c| self.find_in_scope(Some(c), name))
                    });
                if found.is_some() {
                    return found;
                }
            }
            at = parent;
        }
        self.find_in_scope(None, name)
    }

    /// The components one iteration of a repeat (or one pick of a select)
    /// contributes.
    fn iteration(&self, repeat: CompIdx, scope: ScopeId) -> Vec<CompIdx> {
        self.children(repeat)
            .filter_map(|ch| match ch {
                Child::Component(c) if self.components.scope[c.index()] == scope => Some(c),
                _ => None,
            })
            .collect()
    }

    /// The unique component named `name` visible from `scope` (None: the
    /// document): a descendant not hidden inside a repeat, or `scope`
    /// itself. Several visible matches are ambiguous and resolve to nothing,
    /// except that repeat iterations fall back to the first in document
    /// order.
    fn find_in_scope(&self, scope: Option<CompIdx>, name: &str) -> Option<CompIdx> {
        if let Some(sc) = scope
            && self.name(sc) == Some(name)
        {
            return Some(sc);
        }
        let matches: Vec<CompIdx> = (CompIdx::below(self.components.len()))
            .filter(|&c| self.name(c) == Some(name) && self.visible_from(scope, c))
            .collect();
        match matches.as_slice() {
            [c] => Some(*c),
            [] => (CompIdx::below(self.components.len()))
                .find(|&c| self.name(c) == Some(name) && self.is_descendant(scope, c))
                .or_else(|| self.collected_named(scope?, name)),
            many => {
                // Children of a container copy are reached through the copy's
                // name; among bare matches only originals count.
                let originals: Vec<CompIdx> = many
                    .iter()
                    .copied()
                    .filter(|&c| !self.inside_copy(scope, c))
                    .collect();
                if originals.len() == 1 {
                    Some(originals[0])
                } else {
                    None
                }
            }
        }
    }

    /// A collect's copy of the component named `name` (`c.A` of a
    /// collect that gathered `A`), as the current core names its
    /// replacements.
    fn collected_named(&self, collect: CompIdx, name: &str) -> Option<CompIdx> {
        if self.component_type(collect).def().machinery
            != Some(crate::components::Machinery::Collect)
        {
            return None;
        }
        self.children(collect).find_map(|ch| match ch {
            Child::Component(c)
                if self
                    .components
                    .referent(c)
                    .is_some_and(|r| self.name(r) == Some(name)) =>
            {
                Some(c)
            }
            _ => None,
        })
    }

    /// Whether `c` is below `scope` with no repeat strictly between them.
    fn visible_from(&self, scope: Option<CompIdx>, c: CompIdx) -> bool {
        let mut p = self.parent(c);
        while let Some(pc) = p {
            if Some(pc) == scope {
                return true;
            }
            if self.component_type(pc).count_prop().is_some() {
                return false;
            }
            // A built case that is not the active one is not there.
            if let Some(active) = self.component_type(pc).gate_prop()
                && self.cells[self.comp_cells(pc)[active].index()] != 1.0
            {
                return false;
            }
            p = self.parent(pc);
        }
        scope.is_none()
    }

    /// Whether `c` is inside a copy below `scope`: a component made from
    /// none written, or a clone in a container copy, which is a copy
    /// written with `extend` or a clone of one. A clone of an original
    /// that is no copy is where its original is, and so is a child written
    /// inside a copy: in a copy of a container holding a container copy,
    /// the clone of that copy's referent and of its own children are
    /// reached bare, the clones of its clones through its name.
    fn inside_copy(&self, scope: Option<CompIdx>, c: CompIdx) -> bool {
        let made = |x: CompIdx| {
            self.components.dast_node[x.index()] == NodeId::NONE
                && !self.component_type(x).plays(Role::Root)
        };
        let mut below: Option<CompIdx> = None;
        let mut cur = Some(c);
        while let Some(x) = cur {
            if Some(x) == scope {
                return false;
            }
            if made(x) && self.components.referent(x).is_none() {
                return true;
            }
            if below.is_some_and(made) && self.is_copy(x) {
                return true;
            }
            below = Some(x);
            cur = self.parent(x);
        }
        false
    }

    /// Whether `x` is a copy whose children are its referent's clones: an
    /// element written as an extend, a copy a bare reference makes, or a
    /// clone of either. A clone of an original that is no copy, which
    /// stands inside a copy, is none.
    fn is_copy(&self, x: CompIdx) -> bool {
        self.copy_flags(x).0
    }

    /// Whether `y` is a copy, and whether it is a copy or a clone inside
    /// one: each read once per ancestor.
    fn copy_flags(&self, y: CompIdx) -> (bool, bool) {
        let Some(r) = self.components.referent(y) else {
            return (false, false);
        };
        let written = self.components.dast_node[y.index()] != NodeId::NONE;
        let parent_in_copy = self.parent(y).is_some_and(|p| self.copy_flags(p).1);
        let copy = written || !parent_in_copy || self.is_copy(r);
        (copy, copy || (!written && parent_in_copy))
    }

    fn is_descendant(&self, scope: Option<CompIdx>, c: CompIdx) -> bool {
        let mut p = self.parent(c);
        while let Some(pc) = p {
            if Some(pc) == scope {
                return true;
            }
            p = self.parent(pc);
        }
        scope.is_none()
    }
}
