//! An analysis: the names of a source, resolved without evaluating it, for
//! the language server (ADR 0120, Decision 7). It runs the compile as far
//! as outlining, where every name is final, then walks the references for
//! the name diagnostics. Parse, plan, link and seal never run, and a
//! failure is reported, never compiled again around.

use crate::api::{AnalysisResolution, FlatPathPart, SourceNodeIdx};
use crate::compile::*;
use ir::boxes::Boxes;

/// The names of a source, resolved as a document resolves them, and its
/// name-level diagnostics: the lint, the reference checks, outlining's
/// errors and those of the walk of its references.
pub struct Analysis {
    dast: Dast,
    /// What outlining made; none when the reference checks failed.
    outline: Option<Outlining>,
    diagnostics: Vec<Diagnostic>,
}

/// What outlining made, and where each source node stands in it.
struct Outlining {
    settled: Settled,
    clones: Clones,
    /// Each element written in the source, by its node.
    elems: HashMap<NodeId, (TemplateId, ElemId)>,
    /// The nodes whose children are the top of a template (the root, a
    /// repeat, a case or an option), by node.
    tops: HashMap<NodeId, TemplateId>,
    /// Each node's parent; `NONE` for the root.
    parents: Vec<NodeId>,
}

impl Analysis {
    /// Analyze `dast`: outline it and walk its references.
    pub fn new(dast: Dast) -> Analysis {
        if let Err(error) = dast.check_references() {
            return Analysis {
                dast,
                outline: None,
                diagnostics: vec![Diagnostic::error(None, &error)],
            };
        }
        let mut list = stages::lint::lint(&dast);
        let prior = HashSet::default();
        let (mut settled, tables, mut ar, mut boxes, work) =
            stages::outline::outline(&dast, Boxes::new(&prior));
        // A failure no element carries ends the analysis here: the compile
        // would box its node and outline again, which an analysis does not.
        match boxes.restart_if_needed() {
            Err(failure) => list.push(Diagnostic::error(failure.node, &failure.error)),
            Ok(()) => {
                ar.freeze_walks();
                let (same_as, cycles) =
                    read::same_as::resolve(Reader::new(&dast, &settled), &mut ar);
                settled.same_as = same_as;
                ar.warnings.extend(cycles);
                list.extend(walk(Reader::new(&dast, &settled), &tables, &work, &mut ar));
            }
        }
        list.extend(boxes.into_errors());
        list.append(&mut ar.warnings);
        crate::diagnostics::sort(&mut list);
        list.dedup_by(|a, b| a.node == b.node && a.code == b.code && a.message == b.message);
        let outline = Outlining::new(&dast, settled, work.clones);
        Analysis {
            dast,
            outline: Some(outline),
            diagnostics: list,
        }
    }

    /// The source analyzed.
    pub fn dast(&self) -> &Dast {
        &self.dast
    }

    /// The name-level diagnostics, sorted.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// Resolve `path` from the source node `origin`, as a reference
    /// written there resolves its names: its first from `origin` outward,
    /// or, with `skip_parent_search`, under `origin`, and each after it
    /// under the one before. `notUnique` when several elements answer a
    /// step; the rest of the path it does not follow (a prop, an index
    /// that is not into a repeat or a select, a name that more than one of
    /// a choice's branches hold, which the document decides) left
    /// unresolved.
    pub fn resolve_path(
        &self,
        path: &[FlatPathPart],
        origin: SourceNodeIdx,
        skip_parent_search: bool,
    ) -> AnalysisResolution {
        let Some(o) = &self.outline else {
            return AnalysisResolution::NotFound;
        };
        let origin = NodeId::new(origin);
        let Some(from) = o.place(origin) else {
            return AnalysisResolution::NotFound;
        };
        Reader::new(&self.dast, &o.settled).resolve_flat_path(
            &o.clones,
            from,
            origin,
            path,
            skip_parent_search,
        )
    }

    /// The names a step after the source node `node` reaches, in document
    /// order: `$node.name` for each.
    pub fn names_under(&self, node: SourceNodeIdx) -> Vec<String> {
        let Some(o) = &self.outline else {
            return Vec::new();
        };
        let node = NodeId::new(node);
        let place = match (o.elems.get(&node), o.tops.get(&node)) {
            (Some(&(t, e)), _) => Place::Elem(t, e),
            (None, Some(&t)) => Place::Top(t),
            (None, None) => return Vec::new(),
        };
        Reader::new(&self.dast, &o.settled).names_under(place)
    }
}

impl Outlining {
    fn new(dast: &Dast, settled: Settled, clones: Clones) -> Outlining {
        let mut elems = HashMap::default();
        let mut tops = HashMap::default();
        let parents = parents(dast);
        let parent = |n: NodeId| parents.get(n.index()).copied().unwrap_or(NodeId::NONE);
        for (i, tpl) in settled.templates.iter().enumerate() {
            let t = TemplateId::from_index(i);
            for (j, el) in tpl.elems.iter().enumerate() {
                if el.node == NodeId::NONE || el.cloned {
                    continue;
                }
                elems.entry(el.node).or_insert((t, ElemId::from_index(j)));
                if el.name_scope == ROOT_SCOPE && parent(el.node) != NodeId::NONE {
                    tops.entry(parent(el.node)).or_insert(t);
                }
            }
            for rc in &tpl.ref_children {
                if rc.owner.is_none() && parent(rc.node) != NodeId::NONE {
                    tops.entry(parent(rc.node)).or_insert(t);
                }
            }
        }
        tops.insert(Dast::ROOT, TemplateId::new(0));
        Outlining {
            settled,
            clones,
            elems,
            tops,
            parents,
        }
    }

    /// Where a reference at node `n` is resolved from: its element, or,
    /// for another node, the template top or element it is written in.
    /// `None` for a node the source does not have.
    fn place(&self, n: NodeId) -> Option<Place> {
        if n.index() >= self.parents.len() {
            return None;
        }
        if let Some(&(t, e)) = self.elems.get(&n) {
            return Some(Place::Elem(t, e));
        }
        let mut at = self.parents[n.index()];
        while at != NodeId::NONE {
            if let Some(&t) = self.tops.get(&at) {
                return Some(Place::Top(t));
            }
            if let Some(&(t, e)) = self.elems.get(&at) {
                return Some(Place::Elem(t, e));
            }
            at = self.parents[at.index()];
        }
        Some(Place::Top(TemplateId::new(0)))
    }
}

/// Each node's parent in `dast`, by node: through an element's children
/// and attributes and a reference's indices; `NONE` for the root and any
/// node none of those reach.
fn parents(dast: &Dast) -> Vec<NodeId> {
    let mut out = vec![NodeId::NONE; dast.len()];
    let mut stack = vec![Dast::ROOT];
    while let Some(n) = stack.pop() {
        let mut kids: Vec<NodeId> = dast.children(n).to_vec();
        for a in dast.attrs(n) {
            kids.extend_from_slice(dast.attr_children(a));
        }
        for part in dast.macro_parts(n) {
            for index in dast.part_indices(part) {
                kids.extend_from_slice(index);
            }
        }
        for k in kids {
            if let Some(slot) = out.get_mut(k.index())
                && *slot == NodeId::NONE
            {
                *slot = n;
                stack.push(k);
            }
        }
    }
    out
}

/// The walk of the references written in the source for the name
/// diagnostics: each `$ref` child, and each reference in a math's text and
/// in an attribute, planned from where the compile plans it. A reference
/// that names nothing is an error in `ar`; one that cannot be planned
/// otherwise is returned, as the box it would make.
fn walk(rd: Reader<'_>, tables: &[Tables], work: &Outline, ar: &mut Arenas) -> Vec<Diagnostic> {
    let dast = rd.dast;
    let mut boxed = Vec::new();
    let mut plan = |ar: &mut Arenas, t: TemplateId, scope: ElemId, m: NodeId| {
        if dast.kind(m) != NodeKind::Macro {
            return;
        }
        if let Err(error) = rd.plan_ref(ar, t, scope, m) {
            boxed.push(Diagnostic::error(Some(m), &error));
        }
    };
    let hidden = |t: TemplateId, e: Option<ElemId>| match e {
        Some(e) => tables[t.index()].is_box(e) || rd.elem(t, e).cloned,
        None => rd
            .outlined(t)
            .parent
            .is_some_and(|(pt, pe)| tables[pt.index()].hides_contents(pe)),
    };
    for &(t, id) in &work.macros {
        // A clone's is its original's, walked where that is written.
        if work.clones.ref_child_origin(t, id).is_some() {
            continue;
        }
        let rc = rd.outlined(t).ref_children[id.index()];
        if rc
            .owner
            .is_some_and(|e| tables[t.index()].hides_contents(e))
            || hidden(t, None)
        {
            continue;
        }
        let scope = rc.owner.map_or(ROOT_SCOPE, |e| rd.child_scope(t, e));
        plan(ar, t, scope, rc.node);
    }
    for ((t, e), mt) in &work.math_texts {
        let (t, e) = (*t, *e);
        let Ok(mt) = mt else { continue };
        if hidden(t, Some(e)) {
            continue;
        }
        let scope = match rd.module_attr(ar, t, e) {
            Some(_) => rd.module_attr_scope(ar, t, e),
            None => rd.elem(t, e).name_scope,
        };
        for &m in &mt.macros {
            plan(ar, t, scope, m);
        }
    }
    for &(t, e) in &work.to_plan {
        let el = rd.elem(t, e);
        if hidden(t, Some(e)) || el.node == NodeId::NONE {
            continue;
        }
        for a in dast.attrs(el.node) {
            // An `extend`'s reference was planned while outlining.
            if CopyKind::of_attr(dast.attr_name(a)).is_some() {
                continue;
            }
            for &m in dast.attr_children(a) {
                plan(ar, t, el.name_scope, m);
            }
        }
    }
    boxed
}
