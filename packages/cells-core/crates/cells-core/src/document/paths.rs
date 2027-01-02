//! Dotted paths as the current core's tests write them (`g.Ps[2]`,
//! `r[3].p`), resolved against the built component table: for tests, the
//! golden dump and the wasm test adapter.

use crate::fx::HashSet;

use super::*;

/// How a walk looks names up: which components it may find, whether a
/// case that is not the active one hides what it holds, and, when a walk
/// looks up many names (`root_names`), an index of the components by name
/// made for it. Without one, a name is found by a scan of the table, and
/// the build keeps no index.
#[derive(Clone, Copy)]
struct Lookup<'a> {
    keep: &'a dyn Fn(CompIdx) -> bool,
    gates: bool,
    index: Option<&'a HashMap<&'a str, Vec<CompIdx>>>,
    /// Whether a name visible nowhere falls back to the first component of
    /// that name inside a repeat, as a test's path reaches into one
    /// (`resolve_path`). A root name does not: what a repeat makes is
    /// reached only through it (NAMES-1.2), as `$path` resolves.
    into_repeats: bool,
    /// Each repeat's and select's components by the iteration or pick
    /// they are in, for a search that looks up many (`root_names`): an
    /// iteration found without scanning its repeat's children.
    iterations: Option<&'a HashMap<(CompIdx, ScopeId), Vec<CompIdx>>>,
    /// The source document each component came from (NAMES-1.6), for a
    /// root name, which steps into another document's content only from
    /// its edge; none for any other search.
    doc_of: &'a dyn Fn(CompIdx) -> Option<u32>,
}

/// What a path as a test or a reference writes it is looked up with.
const PLAIN: Lookup<'static> = Lookup {
    doc_of: &|_| None,
    keep: &|_| true,
    gates: true,
    index: None,
    into_repeats: true,
    iterations: None,
};

/// What a path from the document resolves to, as `$path` resolves it
/// ([`Built::resolve_root_path`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootPath {
    /// The one component it names.
    Resolved(CompIdx),
    /// Nothing it names.
    NotFound,
    /// More than one component bears its name.
    NotUnique,
}

/// Where a path has led: the component it names, and the iteration of a
/// repeat or a pick of a select a following step picks from.
#[derive(Debug, Clone, Copy)]
struct Walk {
    cur: Option<CompIdx>,
    iteration: Option<ScopeId>,
}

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
        let at = self.walk(path, origin, PLAIN)?;
        self.walk_end(at)
    }

    /// What `$path` written in `origin` names, as
    /// [`resolve_root_path`](Self::resolve_root_path) resolves it from the
    /// document; none for nothing, or for a name several bear.
    pub(crate) fn reaches(&self, path: &str, origin: Option<CompIdx>) -> Option<CompIdx> {
        let look = Lookup {
            into_repeats: false,
            ..PLAIN
        };
        self.walk(path, origin, look)
            .and_then(|at| self.walk_end(at))
    }

    /// Resolve a path from the document as `$path` resolves it (NAMES-1.2,
    /// REPEATS-1.2): a name that several components visible from where it
    /// is looked up bear names none of them, and what a repeat makes is
    /// reached only through an iteration (`r[2].a`, never `a`), unlike
    /// [`resolve_path`](Self::resolve_path). Not unique when the path is
    /// a bare name that reaches nothing and more than one component bears
    /// it.
    pub fn resolve_root_path(&self, path: &str) -> RootPath {
        let look = Lookup {
            into_repeats: false,
            ..PLAIN
        };
        if let Some(c) = self.walk(path, None, look).and_then(|at| self.walk_end(at)) {
            return RootPath::Resolved(c);
        }
        // Only a bare name is told not unique: after a step, where the
        // name is looked up is that step's, and a count of the whole
        // document would say nothing of it.
        if path.contains('.') {
            return RootPath::NotFound;
        }
        let last = &path[..path.find('[').unwrap_or(path.len())];
        if self.named(last, look).len() > 1 {
            RootPath::NotUnique
        } else {
            RootPath::NotFound
        }
    }

    /// Each component's root name: one of the shortest paths from the
    /// document that resolves to it, as `$path` would, with `:k` for an
    /// index so it is a valid HTML id (`a.b[2].c` is `a.b:2.c`). The
    /// paths are found breadth first, a level's names before its indices,
    /// so a name is preferred to an index; of a level's paths to one
    /// component, the one through its nearest named ancestor, as the
    /// current core names it (`prob1.ol`, not `exercises.ol` around it,
    /// CORE-REQUESTS row 114). None for a component no path
    /// names alone. Only components `keep` keeps are named, or count when
    /// a name is unique. A case that is not the active one hides nothing,
    /// so the names are those of the build, whatever a tick switches.
    pub fn root_names(
        &self,
        keep: &dyn Fn(CompIdx) -> bool,
        doc_of: &dyn Fn(CompIdx) -> Option<u32>,
    ) -> Vec<Option<String>> {
        // Many names are looked up: an index of them, for this search only.
        let mut index: HashMap<&str, Vec<CompIdx>> = HashMap::default();
        for c in CompIdx::below(self.components.len()) {
            if let Some(n) = self.name(c) {
                index.entry(n).or_default().push(c);
            }
        }
        // And each iteration's components, for the same reason.
        let mut by_iteration: HashMap<(CompIdx, ScopeId), Vec<CompIdx>> = HashMap::default();
        for c in CompIdx::below(self.components.len()) {
            let ct = self.component_type(c);
            if ct.count_prop().is_none() && !ct.chooses_at_load() {
                continue;
            }
            for ch in self.children(c) {
                if let Child::Component(k) = ch {
                    by_iteration
                        .entry((c, self.components.scope[k.index()]))
                        .or_default()
                        .push(k);
                }
            }
        }
        let look = Lookup {
            doc_of,
            keep,
            gates: false,
            index: Some(&index),
            into_repeats: false,
            iterations: Some(&by_iteration),
        };
        let mut names: Vec<Option<String>> = vec![None; self.components.len()];
        let mut iterations: HashSet<(CompIdx, ScopeId)> = HashSet::default();
        let mut level: Vec<(String, Walk)> = vec![(
            String::new(),
            Walk {
                cur: None,
                iteration: None,
            },
        )];
        while !level.is_empty() {
            let mut next = Vec::new();
            // Each component this level reaches, with its best path so far:
            // a name before an index, then the nearest ancestor it steps
            // from.
            let mut found: Vec<(CompIdx, (bool, usize), String, Walk)> = Vec::new();
            let mut found_at: HashMap<CompIdx, usize> = HashMap::default();
            for by_name in [true, false] {
                for (path, at) in &level {
                    let steps: Vec<String> = if by_name {
                        self.step_names(*at, look)
                            .into_iter()
                            .map(|n| {
                                if path.is_empty() {
                                    n
                                } else {
                                    format!("{path}.{n}")
                                }
                            })
                            .collect()
                    } else {
                        (1..=self.step_count(*at, look))
                            .map(|k| format!("{path}[{k}]"))
                            .collect()
                    };
                    for step in steps {
                        let Some(to) = self.walk(&step, None, look) else {
                            continue;
                        };
                        match self.walk_end_in(to, Some(&by_iteration)) {
                            Some(c) if (look.keep)(c) => {
                                if names.get(c.index()).is_some_and(|n| n.is_none()) {
                                    let key = (!by_name, self.ancestor_distance(c, at.cur));
                                    match found_at.get(&c) {
                                        Some(&i) if found[i].1 <= key => {}
                                        Some(&i) => found[i] = (c, key, step, to),
                                        None => {
                                            found_at.insert(c, found.len());
                                            found.push((c, key, step, to));
                                        }
                                    }
                                }
                            }
                            // An iteration of several: a later step picks.
                            None => {
                                if let (Some(c), Some(scope)) = (to.cur, to.iteration)
                                    && iterations.insert((c, scope))
                                {
                                    next.push((step, to));
                                }
                            }
                            Some(_) => {}
                        }
                    }
                }
            }
            for (c, _, step, to) in found {
                let own = self.named_in_iteration(c, &step, to, look);
                let ct = self.component_type(c);
                // An equation has its own name there, so a link to it goes
                // to `#r:2.eq` (#2934); any other is its iteration, `r:2`.
                let equation = ct.prop_defs().iter().any(|d| d.name == "equationTag");
                let name = (own.as_ref().filter(|_| equation)).map_or(&step, |(own, _)| own);
                names[c.index()] = Some(name.replace('[', ":").replace(']', ""));
                // What it holds goes on from the iteration, `r:2.a`; what a
                // repeat or a selection in it makes, only through that one:
                // `r:2.u:1`.
                let through = ct.count_prop().is_some() || ct.chooses_at_load();
                next.push(own.filter(|_| through).unwrap_or((step, to)));
            }
            level = next;
        }
        names
    }

    /// The path, and its walk, to component `c`, which `step`, walking to
    /// `at`, reaches as the one component of an iteration, by its own name:
    /// `r[2].eq`. None for one with no name, or not in an iteration.
    fn named_in_iteration(
        &self,
        c: CompIdx,
        step: &str,
        at: Walk,
        look: Lookup<'_>,
    ) -> Option<(String, Walk)> {
        at.iteration?;
        let named = format!("{step}.{}", self.name(c)?);
        let to = self.walk(&named, None, look)?;
        (self.walk_end_in(to, look.iterations) == Some(c)).then_some((named, to))
    }

    /// How many parents up from `c` the component `from` is: 0 for the
    /// document (`None`) only when nothing nearer is, `usize::MAX` when
    /// `from` is not an ancestor of `c` (a path through a reference).
    /// A plain `<group>` (not a copy of one) names nothing it holds, as
    /// DoenetViewer has it (`p1.n1` of a number in a group `grp` in a
    /// paragraph `p1`): a path through one counts as through the
    /// document, and its ancestors are counted past it.
    fn ancestor_distance(&self, c: CompIdx, from: Option<CompIdx>) -> usize {
        let Some(from) = from else {
            return usize::MAX - 1;
        };
        if self.plain_group(from) {
            return usize::MAX - 1;
        }
        std::iter::successors(self.parent(c), |&p| self.parent(p))
            .filter(|&p| p == from || !self.plain_group(p))
            .position(|p| p == from)
            .unwrap_or(usize::MAX)
    }

    /// Whether `x` is a `<group>` written as one, holding what it holds,
    /// not a copy of another.
    fn plain_group(&self, x: CompIdx) -> bool {
        self.component_type(x).plays(Role::Group) && !self.is_copy(x)
    }

    /// The names a step from `at` may take, in document order: of the
    /// components below it (of its iteration's, after `r[3]`).
    fn step_names(&self, at: Walk, look: Lookup<'_>) -> Vec<String> {
        let tops: Vec<CompIdx> = match at {
            Walk {
                cur: Some(c),
                iteration: Some(scope),
            } => self.iteration(c, scope, look),
            Walk { cur: Some(c), .. } => self.component_children(c),
            Walk { cur: None, .. } => vec![self.root],
        };
        let mut out: Vec<String> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::default();
        let mut stack: Vec<CompIdx> = tops.into_iter().rev().collect();
        while let Some(c) = stack.pop() {
            if (look.keep)(c)
                && let Some(n) = self.name(c)
                && seen.insert(n)
            {
                out.push(n.to_string());
            }
            // A choice's content is named through the choice, as the
            // current core's root names reach it: `m2.cc.a`, not `m2.a`
            // (CORE-REQUESTS row 213).
            if self.component_type(c).def().machinery == Some(crate::components::Machinery::Choice)
            {
                continue;
            }
            // Content another document gave is named only from the
            // element holding it, its edge (NAMES-1.6):
            // `gradedApplet.cc.a`, not `cc.a`.
            let doc = (look.doc_of)(c).unwrap_or(0);
            let mut kids: Vec<CompIdx> = self
                .component_children(c)
                .into_iter()
                .filter(|&k| (look.doc_of)(k).is_none_or(|d| d == doc))
                .collect();
            kids.reverse();
            stack.extend(kids);
        }
        out
    }

    /// How many indices a step from `at` may take: an iteration's
    /// components, a repeat's iterations, a select's picks, or the
    /// component children.
    fn step_count(&self, at: Walk, look: Lookup<'_>) -> usize {
        match at {
            Walk {
                cur: Some(c),
                iteration: Some(scope),
            } => self.iteration(c, scope, look).len(),
            Walk { cur: Some(c), .. } => {
                let ct = self.component_type(c);
                if ct.count_prop().is_some() {
                    self.structure
                        .repeats
                        .iter()
                        .find(|r| r.comp == c)
                        .map_or(0, |r| r.iter_scopes.len())
                } else if ct.chooses_at_load() {
                    self.picks(c).len()
                } else {
                    self.component_children(c)
                        .into_iter()
                        .filter(|&k| (look.keep)(k))
                        .count()
                }
            }
            Walk { cur: None, .. } => 0,
        }
    }

    /// The component children of `c`.
    fn component_children(&self, c: CompIdx) -> Vec<CompIdx> {
        self.children(c)
            .filter_map(|ch| match ch {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            })
            .collect()
    }

    /// Where `path` leads from `origin` (None: the document): the
    /// component it names, and, after `r[3]` on a repeat or a select, the
    /// iteration a following name or index picks from. Only components
    /// `keep` keeps are found; with `gates` false, a case that is not the
    /// active one hides nothing.
    fn walk(&self, path: &str, origin: Option<CompIdx>, look: Lookup<'_>) -> Option<Walk> {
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
                cur = Some(self.find_from(o, name, look)?);
            } else if !name.is_empty() {
                first = false;
                cur = Some(match (cur, iteration.take()) {
                    // A component of the iteration by its name, or one
                    // named inside one of them (`r[1].ans` of an answer in
                    // the iteration's `<p>`).
                    (Some(repeat), Some(scope)) => {
                        let comps = self.iteration(repeat, scope, look);
                        comps
                            .iter()
                            .copied()
                            .find(|&c| self.name(c) == Some(name))
                            .or_else(|| {
                                comps
                                    .iter()
                                    .find_map(|&c| self.find_in_scope(Some(c), name, look))
                            })
                            // The iteration's value or index by the name the
                            // repeat gives it (`r[1].v` of valueName="v"),
                            // which the iteration holds but shows nothing of.
                            .or_else(|| self.iteration_item(repeat, scope, name, look))?
                    }
                    (scope, None) => self.find_in_scope(scope, name, look)?,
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
                        self.iteration(c, scope, look)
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
                        iteration = Some(*self.picks(c).get(k.checked_sub(1)?)?);
                    }
                    // A capped list names no entry past its live length
                    // (ADR 0041, decision 2). Its root names are those of
                    // every entry it may have, as it grows with a value
                    // (#2970).
                    ct if look.gates
                        && ct
                            .live_len()
                            .and_then(|pi| self.comp_cells(c).get(pi).copied())
                            .is_some_and(|cell| {
                                self.cells[cell.index()].is_nan()
                                    || k as f64 > self.cells[cell.index()]
                            }) =>
                    {
                        return None;
                    }
                    // An element built as an error (a boxed repeat) has no
                    // iterations or entries to index.
                    ct if ct.plays(Role::Refused) => return None,
                    _ => {
                        // A collect among them, or a bare copy of one, is
                        // what it gathers (`<group>$col</group>`, lists.md);
                        // a bare copy of a group (`$g`), what it holds.
                        let mut items = Vec::new();
                        if self.component_type(c).gathers() {
                            items.extend(
                                self.component_children(c)
                                    .into_iter()
                                    .filter(|&g| (look.keep)(g)),
                            );
                        } else {
                            self.indexed_items(c, look, &mut items, 0);
                        }
                        cur = items.into_iter().nth(k.checked_sub(1)?);
                    }
                }
            }
        }
        Some(Walk { cur, iteration })
    }

    /// The component a walk ends at: a path ending at `r[3]` names the
    /// iteration's single component.
    fn walk_end(&self, at: Walk) -> Option<CompIdx> {
        self.walk_end_in(at, None)
    }

    /// [`Self::walk_end`], with each iteration's components when the
    /// search has them.
    fn walk_end_in(
        &self,
        at: Walk,
        iterations: Option<&HashMap<(CompIdx, ScopeId), Vec<CompIdx>>>,
    ) -> Option<CompIdx> {
        let look = Lookup {
            iterations,
            ..PLAIN
        };
        match at {
            Walk {
                cur: Some(repeat),
                iteration: Some(scope),
            } => match self.iteration(repeat, scope, look).as_slice() {
                [c] => Some(*c),
                _ => None,
            },
            Walk { cur, .. } => cur,
        }
    }

    /// The picks of a select, by the scope of each.
    fn picks(&self, c: CompIdx) -> Vec<ScopeId> {
        let mut picks: Vec<ScopeId> = Vec::new();
        for ch in self.children(c) {
            if let Child::Component(x) = ch
                && !picks.contains(&self.components.scope[x.index()])
            {
                picks.push(self.components.scope[x.index()]);
            }
        }
        picks
    }

    /// The components given the name `name`, in table order: from the
    /// lookup's index, else by a scan of the table.
    fn named(&self, name: &str, look: Lookup<'_>) -> Vec<CompIdx> {
        match look.index {
            Some(index) => index.get(name).cloned().unwrap_or_default(),
            None => CompIdx::below(self.components.len())
                .filter(|&c| self.name(c) == Some(name))
                .collect(),
        }
    }

    /// The component named `name` that `origin` sees: the nearest of
    /// `origin` and its ancestors under which the name is visible
    /// ([`find_in_scope`](Self::find_in_scope)); at a repeat, or a select,
    /// among the components of the iteration the walk came up through;
    /// else from the document.
    fn find_from(&self, origin: CompIdx, name: &str, look: Lookup<'_>) -> Option<CompIdx> {
        let mut at = Some(origin);
        while let Some(a) = at {
            if let Some(c) = self.find_in_scope(Some(a), name, look) {
                return Some(c);
            }
            let parent = self.parent(a);
            if let Some(p) = parent
                && (self.component_type(p).count_prop().is_some()
                    || self.component_type(p).chooses_at_load())
            {
                let comps = self.iteration(p, self.components.scope[a.index()], look);
                let found = comps
                    .iter()
                    .copied()
                    .find(|&c| self.name(c) == Some(name))
                    .or_else(|| {
                        comps
                            .iter()
                            .find_map(|&c| self.find_in_scope(Some(c), name, look))
                    });
                if found.is_some() {
                    return found;
                }
            }
            at = parent;
        }
        self.find_in_scope(None, name, look)
    }

    /// The components an index into `c` counts, in order: its children,
    /// a collect among them, or a bare copy of a group, read as what it
    /// gathers or holds (`<group>$col</group>`, `<group>$g</group>`).
    fn indexed_items(&self, c: CompIdx, look: Lookup<'_>, out: &mut Vec<CompIdx>, depth: u32) {
        for cc in self.component_children(c) {
            if !(look.keep)(cc) {
                continue;
            }
            let ty = self.component_type(cc);
            if depth < 16 && (ty.gathers() || (ty.plays(Role::Group) && self.is_copy(cc))) {
                self.indexed_items(cc, look, out, depth + 1);
            } else {
                out.push(cc);
            }
        }
    }

    /// The component named `name` that iteration `scope` of `repeat`
    /// makes and shows nothing of: its value or its index, by the name the
    /// repeat's `valueName` or `indexName` gives it.
    fn iteration_item(
        &self,
        repeat: CompIdx,
        scope: ScopeId,
        name: &str,
        look: Lookup<'_>,
    ) -> Option<CompIdx> {
        let item = CompIdx::below(self.components.len()).find(|&c| {
            self.components.scope[c.index()] == scope
                && self.parent(c) == Some(repeat)
                && self.name(c) == Some(name)
                && (look.keep)(c)
        })?;
        // The item shows nothing itself: a bare copy of it in the
        // iteration (`$v`) is what shows it and what a reader works, as
        // the current core's value is (repeats.md, a copy of an item).
        let copy = CompIdx::below(self.components.len()).find(|&c| {
            c != item
                && self.components.referent(c) == Some(item)
                && self.components.scope[c.index()] == scope
                && (look.keep)(c)
        });
        Some(copy.unwrap_or(item))
    }

    /// The components one iteration of a repeat (or one pick of a select)
    /// contributes.
    fn iteration(&self, repeat: CompIdx, scope: ScopeId, look: Lookup<'_>) -> Vec<CompIdx> {
        if let Some(by) = look.iterations {
            return by
                .get(&(repeat, scope))
                .map(|cs| cs.iter().copied().filter(|&c| (look.keep)(c)).collect())
                .unwrap_or_default();
        }
        self.children(repeat)
            .filter_map(|ch| match ch {
                Child::Component(c)
                    if self.components.scope[c.index()] == scope && (look.keep)(c) =>
                {
                    Some(c)
                }
                _ => None,
            })
            .collect()
    }

    /// The unique component named `name` visible from `scope` (None: the
    /// document): a descendant not hidden inside a repeat, or `scope`
    /// itself. Several visible matches are ambiguous and resolve to nothing,
    /// except that repeat iterations fall back to the first in document
    /// order.
    fn find_in_scope(
        &self,
        scope: Option<CompIdx>,
        name: &str,
        look: Lookup<'_>,
    ) -> Option<CompIdx> {
        if let Some(sc) = scope
            && self.name(sc) == Some(name)
        {
            return Some(sc);
        }
        // A name after a repeat with no index reaches nothing it makes:
        // `$r[2].x`, never `$r.x` (REPEATS-1.2), as `$path` resolves.
        if !look.into_repeats
            && scope.is_some_and(|sc| self.component_type(sc).count_prop().is_some())
        {
            return None;
        }
        let named = self.named(name, look);
        let matches: Vec<CompIdx> = named
            .iter()
            .copied()
            .filter(|&c| (look.keep)(c) && self.visible_from(scope, c, look.gates))
            .collect();
        match matches.as_slice() {
            [c] => Some(*c),
            [] => named
                .iter()
                .copied()
                .find(|&c| look.into_repeats && (look.keep)(c) && self.is_descendant(scope, c))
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
    fn visible_from(&self, scope: Option<CompIdx>, c: CompIdx, gates: bool) -> bool {
        let mut p = self.parent(c);
        while let Some(pc) = p {
            if Some(pc) == scope {
                return true;
            }
            if self.component_type(pc).count_prop().is_some() {
                return false;
            }
            // A built case that is not the active one is not there.
            if gates
                && let Some(active) = self.component_type(pc).gate_prop()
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
        let node = |x: CompIdx| self.components.dast_node[x.index()];
        let made =
            |x: CompIdx| node(x) == NodeId::NONE && !self.component_type(x).plays(Role::Root);
        let mut below: Option<CompIdx> = None;
        let mut cur = Some(c);
        while let Some(x) = cur {
            if Some(x) == scope {
                return false;
            }
            // An extend made case by case is written once: the component in
            // each case is the element the conditional around it is.
            let one = below.is_some_and(|b| {
                self.component_type(x).gate_prop().is_some()
                    && !made(b)
                    && self.parent(x).is_some_and(|p| node(p) == node(b))
            });
            if made(x) && !one && self.components.referent(x).is_none() {
                return true;
            }
            // A clone of a `copy`, whose referent is that copy's own, holds
            // clones of what the copy holds (#4558).
            let of_a_copy = |b: CompIdx| {
                let from = self.components.referent(b).and_then(|r| self.parent(r));
                let to = self.components.referent(x);
                to.is_some() && from.is_some_and(|f| self.components.referent(f) == to)
            };
            if below.is_some_and(|b| made(b) && (self.is_copy(x) || of_a_copy(b))) {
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
