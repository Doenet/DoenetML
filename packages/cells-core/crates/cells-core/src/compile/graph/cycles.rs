//! The count-independent cycle check over the template graph (ADR 0012,
//! ADR 0032 step 8): a document is rejected at load when a dependency loop
//! would close at any iteration count a repeat can reach.
//!
//! Every repeat is stamped once and every read labelled with how it moves
//! through the iterations, one entry per level of nesting of its target:
//! `$r[$i-2].x` inside `r` keeps the position and shifts it by minus two,
//! `$r[2].x` resets it, a bare `$x` keeps it. A loop is a cycle when its
//! shifts sum to zero in every coordinate it keeps; a lagged recurrence is
//! not. A coordinate some read of the loop resets is taken as free, which
//! can only over-report.
//!
//! A count whose inputs reach a value inside a repeat's iterations is a
//! cycle of structure: a loop on the graph of repeats, a self-loop
//! included, is rejected too. Without one, the same graph gives the
//! document's structural depth.
//!
//! A cycle is named by the first of its nodes, in the order the stamping
//! made them, that is a port of a named component, else of any component:
//! a choice that depends on the source alone (ADR 0014). It fails on that
//! component's node, which the compile boxes (ADR 0013's amendment).

use super::*;
use crate::diagnostics::Diagnostic;
use crate::error::Error;

/// What the checks find of a document that passes them.
#[derive(Debug, Default)]
pub(crate) struct CycleFindings {
    /// How many repeats must be expanded in sequence before a count can be
    /// computed, plus one; 0 without a repeat.
    pub(crate) structural_depth: u32,
    /// A warning for each repeat whose count reads another repeat's
    /// iterations.
    pub(crate) warnings: Vec<Diagnostic>,
}

/// The cycle and count checks over `g`, the template graph of `c`. A
/// cycle fails on the node of the component it names, which the compile
/// boxes so the rest of the document renders (DIAGNOSTICS-2.5); one with no
/// component the author wrote fails with no node.
pub(crate) fn check_cycles(
    g: &TemplateGraph,
    c: CompiledRef<'_>,
) -> std::result::Result<CycleFindings, Failure> {
    // A loop through a section's number is marked where its reference is
    // written, even where the repeats' loop closes too (a count inside a
    // repeat of sections, #4346).
    let findings = check_counts(g, c).or_else(|failure| {
        check_number_counts(g, c)?;
        Err(failure)
    })?;
    check_loops(g, c)?;
    check_number_counts(g, c)?;
    check_gates(g, c)?;
    check_copies(c)?;
    Ok(CycleFindings {
        // A case shown may decide another's: a pass each at most.
        structural_depth: findings.structural_depth + g.gates.len() as u32,
        ..findings
    })
}

/// A case whose condition reads what a collect gathers through it
/// (`<case condition="$c[1] > 0">`, `c` collecting from the case): what is
/// gathered would decide itself (DIAGNOSTICS-2.5).
fn check_gates(g: &TemplateGraph, c: CompiledRef<'_>) -> std::result::Result<(), Failure> {
    for (gate, made) in &g.gates {
        let made: HashSet<GraphNode> = made.iter().copied().collect();
        if let Some(members) = path_to(g, *gate, |v| made.contains(&v)) {
            return Err(loop_failure(g, c, &members));
        }
    }
    Ok(())
}

/// The nodes from the first `found` accepts among what `from` reads, by
/// however many steps, back to `from`; none where it accepts none.
fn path_to(
    g: &TemplateGraph,
    from: GraphNode,
    found: impl Fn(GraphNode) -> bool,
) -> Option<Vec<GraphNode>> {
    let mut prev: FxMap<GraphNode, GraphNode> = FxMap::default();
    prev.insert(from, from);
    let mut stack = vec![from];
    while let Some(v) = stack.pop() {
        if found(v) {
            let mut members = vec![v];
            let mut v = v;
            while v != from {
                v = prev[&v];
                members.push(v);
            }
            return Some(members);
        }
        for &w in g.reads(v) {
            if let std::collections::hash_map::Entry::Vacant(slot) = prev.entry(w) {
                slot.insert(v);
                stack.push(w);
            }
        }
    }
    None
}

/// A count of a repeat or a load-time choice that reads a number its own
/// count decides: a section's after it in the same sequence (NAMES-1.7,
/// DIAGNOSTICS-2.5). A number past a repeat or a choice is a scope
/// constant the graph does not hold (ADR 0037), so the loop is not among
/// its reads and is found here, marked where it is written (#4346).
fn check_number_counts(g: &TemplateGraph, c: CompiledRef<'_>) -> std::result::Result<(), Failure> {
    for (s, counts) in &g.number_counts {
        for &k in counts {
            let Some(members) = path_to(g, k, |v| v == *s) else {
                continue;
            };
            return Err(loop_failure(g, c, &members));
        }
    }
    Ok(())
}

/// A copy of itself, by its name or through others
/// (`<math name="a" copy="$a"/>`): it reads no cell of its own, since a
/// copy holds what its source is given, so the graph has no loop.
fn check_copies(c: CompiledRef<'_>) -> std::result::Result<(), Failure> {
    let tpls = &c.plans.templates;
    // What `e` is a copy of, where a name alone says it.
    let source = |(t, e): (TemplateId, ElemId)| -> Option<(TemplateId, ElemId)> {
        let p = &c.plans.refs[tpls[t.index()].plan(e).extend?.index()];
        let mut at = t;
        for _ in 0..p.hops {
            at = tpls[at.index()].parent?.0;
        }
        match p.steps[..] {
            [Step::Elem(x)] if p.entries.is_empty() && p.then.is_none() => Some((at, x)),
            _ => None,
        }
    };
    let mut done: crate::fx::HashSet<(TemplateId, ElemId)> = Default::default();
    let mut chain = Vec::new();
    for t in TemplateId::below(tpls.len()) {
        for e in ElemId::below(tpls[t.index()].view().rows().count()) {
            // Most are no copy, and end no chain of one.
            if source((t, e)).is_none() {
                continue;
            }
            chain.clear();
            let mut at = Some((t, e));
            while let Some(k) = at {
                if let Some(from) = chain.iter().position(|&x| x == k) {
                    let on_loop = &chain[from..];
                    let rows = || on_loop.iter().map(|&(t, e)| tpls[t.index()].row(e));
                    let written = |n: &NodeId| *n != NodeId::NONE;
                    let mut boxes: Vec<NodeId> = rows().map(|r| r.node).filter(written).collect();
                    let named = rows().find(|r| written(&r.node));
                    let named = named.or_else(|| rows().next()).expect("a loop has one");
                    let label = elem_label(c.dast, named);
                    let reference = |&(t, e): &(TemplateId, ElemId)| {
                        let p = tpls[t.index()].plan(e).extend?;
                        Some(c.plans.refs[p.index()].node).filter(written)
                    };
                    let mut marks: Vec<NodeId> = on_loop.iter().filter_map(reference).collect();
                    marks.order();
                    marks.dedup();
                    let node = (!boxes.is_empty()).then(|| boxes.remove(0));
                    let error = if marks.is_empty() {
                        Error::Cycle(label)
                    } else {
                        Error::CycleAt {
                            label,
                            marks,
                            boxes,
                        }
                    };
                    return Err(Failure { error, node });
                }
                if !done.insert(k) {
                    break;
                }
                chain.push(k);
                at = source(k);
            }
        }
    }
    Ok(())
}

/// The node the author wrote for component `k`: its own, else that of the
/// nearest element around it that has one.
pub(super) fn written_around(c: CompiledRef<'_>, g: &TemplateGraph, k: Comp) -> Option<NodeId> {
    let mut at = Some(k);
    while let Some(comp) = at {
        let (t, e) = match comp {
            Comp::Made(m) => {
                let made = &g.made[m as usize];
                at = made.owner.or_else(|| {
                    let (t, e) = c.plans.templates[made.template.index()].parent?;
                    Some(Comp::Elem(t, e))
                });
                continue;
            }
            Comp::Elem(t, e) => (t, e),
        };
        let tpl = &c.plans.templates[t.index()];
        let row = tpl.row(e);
        if !row.node.is_none() {
            return Some(row.node);
        }
        at = match row.name_scope {
            scope if scope != ROOT_SCOPE && scope != e => Some(Comp::Elem(t, scope)),
            _ => tpl.parent.map(|(t, e)| Comp::Elem(t, e)),
        };
    }
    None
}

/// Whatever reads the entries of a `<sort>` or a `<shuffle>` of components
/// (LISTS-2.5) as values, its own copies aside: those are the positions the
/// components are written at, which no author's value is. Refused at the
/// element that reads them, whichever way it came to.
pub(crate) fn check_component_orders(
    g: &TemplateGraph,
    c: CompiledRef<'_>,
) -> std::result::Result<(), Failure> {
    let orders_itself = |k: Comp| match k {
        Comp::Elem(t, e) => {
            let tpl = &c.plans.templates[t.index()];
            tpl.plan(e).keeps_children
                && (tpl.row(e).component_type)
                    .resolve_prop("componentOrder")
                    .is_some()
        }
        Comp::Made(_) => false,
    };
    // So is whichever of several an index from a value names.
    let orders = |k: Comp| match k {
        Comp::Made(m) => match &g.made[m as usize].kind {
            MadeKind::StandIn { members } => members.iter().all(|&m| orders_itself(m)),
            _ => false,
        },
        k => orders_itself(k),
    };
    let shows = |k: Comp| match k {
        Comp::Elem(t, e) => {
            let ty = c.plans.templates[t.index()].row(e).component_type;
            ty.container()
        }
        Comp::Made(_) => false,
    };
    // A repeat over one alone, which the plan lets by where each reference
    // to its item goes on to a name (CHOICES-1.5).
    let iterates = |k: Comp| {
        written_around(c, g, k)
            .and_then(|n| c.dast.attr_peek(n, "for"))
            .is_some_and(|a| matches!(c.dast.attr_children(a), [one] if c.dast.is_macro(*one)))
    };
    let mut positions: Vec<bool> = Vec::new();
    for comp in &g.comps {
        let Some((t, e)) = comp.elem else { continue };
        if !orders(Comp::Elem(t, e)) {
            continue;
        }
        positions.resize(g.nodes.len(), false);
        let (shape, n) = (comp.shape(), comp.n_public as usize);
        for k in 1..=shape.list_len(n) {
            if let Some(pi) = shape.list_slot(n, k, 0) {
                positions[g.port(t, e, pi).index()] = true;
            }
        }
    }
    if positions.is_empty() {
        return Ok(());
    }
    // A value a read goes through holds them too: found by going over the
    // nodes until no more is.
    loop {
        let mut more = false;
        for u in 0..g.nodes.len() {
            let read = |v: &GraphNode| positions[v.index()];
            if positions[u] || !g.reads(GraphNode::from_index(u)).iter().any(read) {
                continue;
            }
            let owner = match g.nodes[u].kind {
                NodeKind::Read => None,
                NodeKind::Port { elem, .. } => Some(Comp::Elem(g.nodes[u].template, elem)),
                NodeKind::Made { made, .. } => Some(Comp::Made(made)),
            };
            match owner {
                Some(k) if !orders(k) && !shows(k) && !iterates(k) => {
                    let error = Error::Unsupported(
                        "a <sort> or <shuffle> of components read where values are".into(),
                    );
                    return Err(Failure {
                        error,
                        node: written_around(c, g, k),
                    });
                }
                // Its own order, read from its entries.
                Some(k) if orders(k) => {}
                // What shows its content (a cell, a title) shows the
                // components: refused where its text is read as a value.
                _ => {
                    positions[u] = true;
                    more = true;
                }
            }
        }
        if !more {
            return Ok(());
        }
    }
}

/// A cycle named by component `k`, failing on the node the author wrote
/// for it: its own, else its owner's.
fn cycle_at(c: CompiledRef<'_>, g: &TemplateGraph, k: Option<Comp>, label: String) -> Failure {
    let mut k = k;
    let mut node = None;
    while let Some(comp) = k {
        match comp {
            Comp::Elem(t, e) => {
                let n = c.plans.templates[t.index()].row(e).node;
                node = (n != NodeId::NONE).then_some(n);
                break;
            }
            Comp::Made(m) => k = g.made[m as usize].owner,
        }
    }
    Failure {
        error: Error::Cycle(label),
        node,
    }
}

/// A loop on the repeat graph: an edge from repeat `r` to repeat `s` when
/// `r`'s count reads a value inside `s`'s iterations, unless `r` itself
/// sits inside them (an inner count reading its outer iteration is legal).
/// A self-loop is a count reading its own iterations.
///
/// Without a loop, the same edges give the document's structural depth:
/// nesting adds one, and so does an edge of the graph, which is warned
/// about.
fn check_counts(
    g: &TemplateGraph,
    c: CompiledRef<'_>,
) -> std::result::Result<CycleFindings, Failure> {
    let tpls = &c.plans.templates;
    let n = g.repeats.len();
    let index_of: FxMap<(TemplateId, ElemId), usize> =
        g.repeats.iter().enumerate().map(|(i, &r)| (r, i)).collect();
    let body = |(t, e): (TemplateId, ElemId)| match tpls[t.index()].row(e).body {
        Body::Repeat { template } => template,
        _ => unreachable!("a repeat"),
    };
    // The repeats whose iterations enclose template `t`, innermost first.
    let enclosing = |mut t: TemplateId| {
        let mut out = Vec::new();
        while let Some((pt, pe)) = tpls[t.index()].parent {
            if let Some(&i) = index_of.get(&(pt, pe)) {
                out.push(i);
            }
            t = pt;
        }
        out
    };
    // Whether template `t` is `of` or inside it.
    let within = |mut t: TemplateId, of: TemplateId| loop {
        if t == of {
            return true;
        }
        match g.parent[t.index()] {
            Some(p) => t = p,
            None => return false,
        }
    };
    let label = |i: usize| {
        let k = Comp::Elem(g.repeats[i].0, g.repeats[i].1);
        let ty = tpls[g.repeats[i].0.index()]
            .row(g.repeats[i].1)
            .component_type;
        let count = ty.count_prop().expect("a repeat has a count");
        let member = g.port(g.repeats[i].0, g.repeats[i].1, count);
        marked(
            c,
            g,
            &[member],
            cycle_at(c, g, Some(k), comp_label(c, g, k)),
        )
    };

    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut seen = vec![false; g.nodes.len()];
    let mut touched = Vec::new();
    for (ri, &(rt, re)) in g.repeats.iter().enumerate() {
        let ty = tpls[rt.index()].row(re).component_type;
        let count = g.port(rt, re, ty.count_prop().expect("a repeat has a count"));
        let mut stack = g.reads(count).to_vec();
        touched.clear();
        while let Some(v) = stack.pop() {
            if v == count {
                // A loop of values through the count (a collect's count
                // over its own iterations); the repeat names it best.
                return Err(label(ri));
            }
            if std::mem::replace(&mut seen[v.index()], true) {
                continue;
            }
            touched.push(v);
            for si in enclosing(g.nodes[v.index()].template) {
                let nested = si != ri && within(rt, body(g.repeats[si]));
                if !nested && !adj[ri].contains(&si) {
                    adj[ri].push(si);
                }
            }
            stack.extend_from_slice(g.reads(v));
        }
        for &v in &touched {
            seen[v.index()] = false;
        }
    }
    // A back edge in a depth-first walk closes a loop at its target.
    let mut color = vec![0u8; n]; // 0 unseen, 1 open, 2 done
    let mut walk: Vec<(usize, usize)> = Vec::new();
    for root in 0..n {
        if color[root] != 0 {
            continue;
        }
        color[root] = 1;
        walk.push((root, 0));
        while let Some(&mut (v, ref mut pos)) = walk.last_mut() {
            if *pos < adj[v].len() {
                let w = adj[v][*pos];
                *pos += 1;
                match color[w] {
                    0 => {
                        color[w] = 1;
                        walk.push((w, 0));
                    }
                    1 => return Err(label(w)),
                    _ => {}
                }
                continue;
            }
            color[v] = 2;
            walk.pop();
        }
    }
    // No loop: depth is the longest path, nesting edges included.
    let nests: Vec<Option<usize>> = g
        .repeats
        .iter()
        .map(|&(rt, _)| enclosing(rt).first().copied())
        .collect();
    fn depth(ri: usize, adj: &[Vec<usize>], nests: &[Option<usize>], memo: &mut [u32]) -> u32 {
        if memo[ri] != 0 {
            return memo[ri];
        }
        let d = 1 + adj[ri]
            .iter()
            .copied()
            .chain(nests[ri])
            .map(|o| depth(o, adj, nests, memo))
            .max()
            .unwrap_or(0);
        memo[ri] = d;
        d
    }
    let mut memo = vec![0u32; n];
    let mut findings = CycleFindings::default();
    // The depth bounds the build's passes, and is no author's concern: a
    // count read from another repeat's iterations has no warning (#4875).
    for ri in 0..g.repeats.len() {
        let d = depth(ri, &adj, &nests, &mut memo);
        findings.structural_depth = findings.structural_depth.max(d);
    }
    Ok(findings)
}

/// The strongly connected components of what `roots` read, by `reads`, of a
/// graph of `n` nodes: their members one after the other, and where each
/// ends. Each comes after those it reads.
pub(super) fn components<R: std::ops::Deref<Target = [GraphNode]>>(
    n: usize,
    roots: impl Iterator<Item = GraphNode>,
    reads: impl Fn(GraphNode) -> R,
) -> (Vec<GraphNode>, Vec<usize>) {
    let (mut members, mut ends) = (Vec::new(), Vec::new());
    each_component(n, roots, reads, |found| {
        members.extend_from_slice(found);
        ends.push(members.len());
    });
    (members, ends)
}

/// Gives `each` the members of each of the [`components`], as it is found.
fn each_component<R: std::ops::Deref<Target = [GraphNode]>>(
    n: usize,
    roots: impl Iterator<Item = GraphNode>,
    reads: impl Fn(GraphNode) -> R,
    mut each: impl FnMut(&[GraphNode]),
) {
    // Tarjan, iterative.
    let none = u32::MAX;
    let mut index = vec![none; n];
    let mut low = vec![0u32; n];
    let mut on_stack = vec![false; n];
    let mut stack: Vec<GraphNode> = Vec::new();
    let mut call: Vec<(GraphNode, R, usize)> = Vec::new();
    let mut next = 0u32;
    // One buffer for every component's members: most are single nodes.
    let mut members: Vec<GraphNode> = Vec::new();
    for root in roots {
        let mut enter = (index[root.index()] == none).then_some(root);
        loop {
            if let Some(v) = enter.take() {
                index[v.index()] = next;
                low[v.index()] = next;
                next += 1;
                stack.push(v);
                on_stack[v.index()] = true;
                call.push((v, reads(v), 0));
            }
            let Some((v, read, pos)) = call.last_mut() else {
                break;
            };
            let v = *v;
            if let Some(&w) = read.get(*pos) {
                *pos += 1;
                if index[w.index()] == none {
                    enter = Some(w);
                } else if on_stack[w.index()] {
                    low[v.index()] = low[v.index()].min(index[w.index()]);
                }
                continue;
            }
            call.pop();
            if let Some((u, ..)) = call.last() {
                low[u.index()] = low[u.index()].min(low[v.index()]);
            }
            if low[v.index()] == index[v.index()] {
                members.clear();
                loop {
                    let w = stack.pop().expect("tarjan stack");
                    on_stack[w.index()] = false;
                    members.push(w);
                    if w == v {
                        break;
                    }
                }
                each(&members);
            }
        }
    }
}

/// Strongly connected components of the template graph, each tested for
/// a loop that closes at some count.
fn check_loops(g: &TemplateGraph, c: CompiledRef<'_>) -> std::result::Result<(), Failure> {
    let n = g.nodes.len();
    let depth: Vec<u32> = g
        .nodes
        .iter()
        .map(|node| g.depth[node.template.index()])
        .collect();
    let none = u32::MAX;
    let mut scc_of = vec![none; n];
    let mut local = vec![none; n];
    let mut n_sccs = 0u32;
    // Each loop's failure.
    let mut found: Vec<Failure> = Vec::new();
    each_component(
        n,
        GraphNode::below(n),
        |v| g.reads(v),
        |members| {
            for m in members {
                scc_of[m.index()] = n_sccs;
            }
            n_sccs += 1;
            let looped = members.len() > 1 || g.reads(members[0]).contains(&members[0]);
            if looped && let Err(f) = check_scc(g, c, members, &scc_of, &depth, &mut local) {
                found.push(f);
            }
        },
    );
    match found_first(c, found) {
        Some(f) => Err(f),
        None => Ok(()),
    }
}

/// The failure of the first of the loops `found`, with the references of
/// each other loop written inside what it boxes marked too: once it is
/// boxed, they are compiled no more, and each is an error of its own
/// (`$h.fixed` on a number in a group whose `fixed` reads its own,
/// DIAGNOSTICS-2.4, #5130).
fn found_first(c: CompiledRef<'_>, found: Vec<Failure>) -> Option<Failure> {
    let mut found = found.into_iter();
    let first = found.next()?;
    let Some(node) = first.node else {
        return Some(first);
    };
    let d = c.dast;
    let mut inside: crate::fx::HashSet<NodeId> = Default::default();
    let mut todo = vec![node];
    while let Some(k) = todo.pop() {
        if inside.len() > 65536 || !inside.insert(k) {
            continue;
        }
        if d.kind(k) == crate::dast::NodeKind::Element {
            todo.extend(d.attrs(k).flat_map(|a| d.attr_children(a).iter().copied()));
            todo.extend(d.children(k).iter().copied());
        }
    }
    if !matches!(first.error, Error::CycleAt { .. }) {
        return Some(first);
    }
    let mut several = Vec::new();
    for f in found {
        if let Error::CycleAt { label, marks, .. } = f.error
            && f.node.is_some_and(|n| n != node && inside.contains(&n))
        {
            let marks: Vec<NodeId> = marks.into_iter().filter(|m| inside.contains(m)).collect();
            if !marks.is_empty() {
                several.push(Error::CycleAt {
                    label,
                    marks,
                    boxes: Vec::new(),
                });
            }
        }
    }
    if several.is_empty() {
        return Some(first);
    }
    several.insert(0, first.error);
    Some(Failure {
        error: Error::Several(several),
        node: Some(node),
    })
}

/// Whether a strongly connected component holds a loop that closes at
/// some iteration count. Every coordinate shared by all its nodes that no
/// read resets must admit a closed walk of zero total shift; a coordinate
/// of one dimension does so exactly when the component has a loop of
/// non-positive and a loop of non-negative total shift.
fn check_scc(
    g: &TemplateGraph,
    c: CompiledRef<'_>,
    members: &[GraphNode],
    scc_of: &[u32],
    depth: &[u32],
    local: &mut [u32],
) -> std::result::Result<(), Failure> {
    let this = scc_of[members[0].index()];
    for (i, &m) in members.iter().enumerate() {
        local[m.index()] = i as u32;
    }
    let min_depth = members
        .iter()
        .map(|&m| depth[m.index()] as usize)
        .min()
        .unwrap_or(0);
    let mut edges: Vec<(u32, u32)> = Vec::new();
    let mut shifts: Vec<Vec<i64>> = vec![Vec::new(); min_depth];
    let mut free = vec![false; min_depth];
    for &u in members {
        for &v in g.reads(u) {
            if scc_of[v.index()] != this {
                continue;
            }
            let label = g.label(u, v);
            edges.push((local[u.index()], local[v.index()]));
            for j in 0..min_depth {
                match label.get(j) {
                    Some(Coord::Keep(s)) => shifts[j].push(*s),
                    _ => {
                        free[j] = true;
                        shifts[j].push(0);
                    }
                }
            }
        }
    }
    let cycle = (0..min_depth).filter(|&j| !free[j]).all(|j| {
        shifts[j].iter().all(|&s| s == 0)
            || (has_nonpositive_cycle(members.len(), &edges, &shifts[j], 1)
                && has_nonpositive_cycle(members.len(), &edges, &shifts[j], -1))
    });
    for &m in members {
        local[m.index()] = u32::MAX;
    }
    if !cycle {
        return Ok(());
    }
    Err(loop_failure(g, c, members))
}

/// The failure for a loop through `members`: named at its first named
/// member, marked at the references written on it (NAMES-1.7).
fn loop_failure(g: &TemplateGraph, c: CompiledRef<'_>, members: &[GraphNode]) -> Failure {
    // The first member made that is a named component's port, else any
    // component's.
    let mut by_order = members.to_vec();
    by_order.order();
    let comp = |n: GraphNode| comp_of_node(g, n);
    let named = |n: &&GraphNode| comp(**n).is_some_and(|(k, _)| comp_name(c, k).is_some());
    let at = by_order
        .iter()
        .find(named)
        .or_else(|| by_order.iter().find(|n| comp(**n).is_some()))
        .unwrap_or(&by_order[0]);
    let failure = cycle_at(
        c,
        g,
        comp_of_node(g, *at).map(|(k, _)| k),
        node_label(c, g, *at),
    );
    let mut failure = marked(c, g, members, failure);
    // A loop through elements a reference among a component's children made,
    // none written (a cell of itself in a spreadsheet, #2970): marked at
    // those references, boxing the component that holds them.
    if failure.node.is_none()
        && let Error::Cycle(label) = &failure.error
    {
        let mut marks = Vec::new();
        for &n in members {
            let Some((k @ Comp::Elem(t, e), _)) = comp_of_node(g, n) else {
                continue;
            };
            let row = c.plans.templates[t.index()].row(e);
            let made_by = row.extend.map(|p| c.plans.refs[p.index()].node);
            if row.node == NodeId::NONE
                && let Some(m) = made_by.filter(|&m| m != NodeId::NONE)
                && let Some(around) = written_around(c, g, k)
            {
                failure.node.get_or_insert(around);
                marks.push(m);
            }
        }
        marks.order();
        marks.dedup();
        if !marks.is_empty() {
            failure.error = Error::CycleAt {
                label: label.clone(),
                marks,
                boxes: Vec::new(),
            };
        }
        // Made by none (the cells of `$t.rangeE1F2` in `t` itself): at what
        // is written around the first, never the whole document's.
        if failure.node.is_none() {
            failure.node =
                (members.iter()).find_map(|&n| written_around(c, g, comp_of_node(g, n)?.0));
        }
    }
    failure
}

/// `failure`, of a loop through `members`, marked at the references
/// written on it ([`loop_references`]), where any is found.
fn marked(
    c: CompiledRef<'_>,
    g: &TemplateGraph,
    members: &[GraphNode],
    mut failure: Failure,
) -> Failure {
    let (marks, mut boxes) = loop_references(c, g, members, failure.node);
    if !marks.is_empty()
        && let Error::Cycle(label) = &failure.error
    {
        // Boxed at the first element a mark is written on, the others
        // with it, unless the one it names is among them.
        if !failure.node.is_some_and(|n| boxes.contains(&n)) {
            failure.node = Some(boxes.remove(0));
        } else {
            boxes.retain(|&n| Some(n) != failure.node);
        }
        failure.error = Error::CycleAt {
            label: label.clone(),
            marks,
            boxes,
        };
    }
    failure
}

/// What is written in the element children of `node` that have no row of
/// their own, sugar it was made from (a conditional content's `condition`,
/// a point's `<constrainTo>`, #5137): their attributes and content, and
/// so on down through such children.
fn sugar_written(
    d: &crate::dast::Dast,
    rows: &crate::fx::HashSet<NodeId>,
    node: NodeId,
) -> Vec<NodeId> {
    let mut out = Vec::new();
    let mut todo: Vec<NodeId> = d.children(node).to_vec();
    while let Some(k) = todo.pop() {
        if d.kind(k) != crate::dast::NodeKind::Element || rows.contains(&k) {
            continue;
        }
        out.extend(d.attrs(k).flat_map(|a| d.attr_children(a).iter().copied()));
        out.extend(d.children(k).iter().copied());
        todo.extend(d.children(k).iter().copied());
    }
    out
}

/// The references written on the loop of `members` (NAMES-1.7,
/// DIAGNOSTICS-2.4): those written directly in a member element's
/// attributes or content whose path names another member element, in
/// document order; and the member elements' nodes other than `named`,
/// which the cycle boxes too. A reference to a declared module attribute
/// is read through the attribute, whose own reference is the one marked,
/// so it is left out when another is found. No reference is found for a
/// loop through a made component alone, or a path the plans don't name by
/// element: the cycle is then marked where it is boxed. Searched only when
/// a document has a cycle.
fn loop_references(
    c: CompiledRef<'_>,
    g: &TemplateGraph,
    members: &[GraphNode],
    named: Option<NodeId>,
) -> (Vec<NodeId>, Vec<NodeId>) {
    let tpls = &c.plans.templates;
    let mut elems: Vec<(TemplateId, ElemId)> = members
        .iter()
        .filter_map(|&n| match comp_of_node(g, n)? {
            (Comp::Elem(t, e), _) => Some((t, e)),
            (Comp::Made(_), _) => None,
        })
        .collect();
    elems.order();
    elems.dedup();
    let d = c.dast;
    // Each macro node's plan.
    let plan_of: FxMap<NodeId, &RefPlan> = c
        .plans
        .refs
        .iter()
        .filter(|p| p.node != NodeId::NONE)
        .map(|p| (p.node, p))
        .collect();
    // Each macro node's plans, all of them.
    let mut plans_of: FxMap<NodeId, Vec<&RefPlan>> = FxMap::default();
    for p in c.plans.refs.iter().filter(|p| p.node != NodeId::NONE) {
        plans_of.entry(p.node).or_default().push(p);
    }
    // Whether template `t` has element `x`. A macro planned in several
    // templates (an option of a select, each copy of it) has one plan
    // here, which may be another's: none where it names past its rows.
    let has = |t: TemplateId, x: ElemId| x.index() < tpls[t.index()].outlined.elems.len();
    // The element plan `p`, read from template `t`, names: the last
    // element step, in the template `p.hops` levels up.
    let target = |t: TemplateId, p: &RefPlan| -> Option<(TemplateId, ElemId)> {
        let mut at = t;
        for _ in 0..p.hops {
            at = tpls[at.index()].parent?.0;
        }
        if !p.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        match p.steps.last()? {
            Step::Elem(x) => Some((at, *x)),
            _ => None,
        }
        .filter(|&(at, x)| has(at, x))
    };
    // The element whose entry or item plan `p` names by an index
    // (`$a[1]` of a sequence): asked where no path names an element on
    // the loop itself.
    let indexed = |t: TemplateId, p: &RefPlan| -> Option<(TemplateId, ElemId)> {
        let named = p.steps.iter().take_while(|s| matches!(s, Step::Elem(_)));
        let last = named.last()?;
        let mut at = t;
        for _ in 0..p.hops {
            at = tpls[at.index()].parent?.0;
        }
        match last {
            Step::Elem(x) => Some((at, *x)),
            _ => None,
        }
        .filter(|&(at, x)| has(at, x))
    };
    // The source in document order (an element's attributes, then its
    // children), and the elements a `<moduleAttributes>` declares.
    let mut order: FxMap<NodeId, usize> = FxMap::default();
    // Each declared module attribute's node, with its module's node.
    let mut declared_nodes: FxMap<NodeId, NodeId> = FxMap::default();
    let mut module_of: FxMap<NodeId, NodeId> = FxMap::default();
    // Each element's parent, for the attributes of what holds a member.
    let mut parent_of: FxMap<NodeId, NodeId> = FxMap::default();
    let mut todo = vec![crate::dast::Dast::ROOT];
    while let Some(n) = todo.pop() {
        order.insert(n, order.len());
        if d.kind(n) != crate::dast::NodeKind::Element {
            continue;
        }
        if d.str(n) == "moduleAttributes" {
            let module = module_of.get(&n).copied().unwrap_or(NodeId::NONE);
            declared_nodes.extend(d.children(n).iter().map(|&k| (k, module)));
        }
        for &k in d.children(n) {
            module_of.insert(k, n);
            parent_of.insert(k, n);
        }
        let below: Vec<NodeId> = d
            .attrs(n)
            .flat_map(|a| d.attr_children(a).iter().copied())
            .chain(d.children(n).iter().copied())
            .collect();
        todo.extend(below.into_iter().rev());
    }
    // Whether element `x` is a declared module attribute.
    let declared =
        |(t, x): (TemplateId, ElemId)| declared_nodes.contains_key(&tpls[t.index()].row(x).node);
    // The nodes of the elements the templates have rows for: an element
    // child of a member that has none is written sugar it was made from
    // (a conditional content's `condition`, read as a `<case>`'s), whose
    // attributes are written on the member.
    let rows: crate::fx::HashSet<NodeId> = tpls
        .iter()
        .flat_map(|tpl| tpl.view().rows().map(|r| r.node))
        .collect();
    // Whether element `x` of template `t` holds an element on the loop: in
    // what it holds, or in a template made inside it (a repeat's
    // iterations, a choice's cases). Asked where no path names an element
    // on the loop itself (`<math extend="$g"/>` of a group holding the
    // next on the loop, #5013).
    let holds_member = |t: TemplateId, x: ElemId| -> bool {
        let mut todo = vec![(t, x)];
        let mut seen: crate::fx::HashSet<(TemplateId, ElemId)> = Default::default();
        while let Some((u, y)) = todo.pop() {
            if !seen.insert((u, y)) {
                continue;
            }
            if (u, y) != (t, x) && elems.binary_search(&(u, y)).is_ok() {
                return true;
            }
            for k in &tpls[u.index()].row(y).children {
                if let Child::Elem(k) = *k {
                    todo.push((u, k));
                }
            }
            for v in TemplateId::below(tpls.len()) {
                if tpls[v.index()].parent == Some((u, y)) {
                    let n = tpls[v.index()].view().rows().count();
                    todo.extend(ElemId::below(n).map(|k| (v, k)));
                }
            }
        }
        false
    };
    let mut marks: Vec<(bool, NodeId)> = Vec::new();
    let mut by_index: Vec<(bool, NodeId, NodeId)> = Vec::new();
    let mut by_holder: Vec<(bool, NodeId, NodeId)> = Vec::new();
    // References deeper in a member's content, inside an element off the
    // loop (`<text name="t"><em>$t</em></text>`, #5130): marked where no
    // nearer one is found.
    let mut deep: Vec<(bool, NodeId, NodeId)> = Vec::new();
    // References in an attribute of what holds a member, naming one
    // (`<p fixed="$b.fixed"><number name="b"/></p>`, #5130): a container's
    // setting that what it holds takes, marked where no other is found.
    let mut outer: Vec<(bool, NodeId, NodeId)> = Vec::new();
    // References in a member's own attribute naming what it holds, which
    // takes the setting back (`<group hide="$f.hidden">` around `f`).
    let mut inner: Vec<(bool, NodeId, NodeId)> = Vec::new();
    // The member elements each mark is written on.
    let mut holders: Vec<(bool, NodeId)> = Vec::new();
    let mut boxes = Vec::new();
    for &(t, e) in &elems {
        let row = tpls[t.index()].row(e);
        // A copy with no node of its own (what `$g` makes of a group's
        // conditional) is marked where its original is written: the
        // references there are the ones on the loop (#3015, #4346).
        let node = match row.node {
            NodeId::NONE if row.source() != NodeId::NONE => row.source(),
            NodeId::NONE => continue,
            node => {
                if Some(node) != named {
                    boxes.push(node);
                }
                node
            }
        };
        // A declared module attribute's value is also written on its
        // module, as the attribute of its name.
        let given = declared_nodes
            .get(&node)
            .filter(|&&module| module != NodeId::NONE)
            .and_then(|&module| {
                let name = tpls[t.index()].row(e).name;
                (name != StrId::NONE)
                    .then(|| d.attr_peek(module, d.strings.get(name).trim()))
                    .flatten()
            })
            .map(|a| d.attr_children(a).to_vec())
            .unwrap_or_default();
        let mut written: Vec<NodeId> = d
            .attrs(node)
            .flat_map(|a| d.attr_children(a).iter().copied())
            .chain(d.children(node).iter().copied())
            .chain(given)
            .chain(sugar_written(d, &rows, node))
            .collect();
        // One made of what its source holds deeper (a math of a case's
        // text in a `<number>`, #3796): the references written there too.
        if row.node == NodeId::NONE {
            let mut todo: Vec<NodeId> = d.children(node).to_vec();
            while let Some(k) = todo.pop() {
                if d.kind(k) == crate::dast::NodeKind::Element {
                    written.extend(d.children(k).iter().copied());
                    todo.extend(d.children(k).iter().copied());
                }
            }
        }
        // A copy writes its source again, so one whose source reads the
        // copy (`<math name="a" copy="$b"/><math name="b">$a</math>`) is
        // on the loop by both references, though its source is on none
        // (NAMES-1.7, DIAGNOSTICS-2.5, #5233).
        for m in ["copy", "copyWithState"]
            .into_iter()
            .filter_map(|name| d.attr_peek(node, name))
            .flat_map(|a| d.attr_children(a).iter().copied())
        {
            let Some((xt, x)) = plan_of.get(&m).and_then(|p| target(t, p)) else {
                continue;
            };
            let of = tpls[xt.index()].row(x).node;
            if of == NodeId::NONE || elems.binary_search(&(xt, x)).is_ok() {
                continue;
            }
            let back = (d.attrs(of).flat_map(|a| d.attr_children(a).iter().copied()))
                .chain(d.children(of).iter().copied())
                .filter(|k| {
                    (plan_of.get(k).and_then(|p| target(xt, p)))
                        .is_some_and(|y| elems.binary_search(&y).is_ok())
                });
            for k in back {
                marks.extend([(false, m), (false, k)]);
                holders.extend([(false, node), (false, of)]);
            }
        }
        for m in d
            .attrs(node)
            .flat_map(|at| d.attr_children(at).iter().copied())
        {
            if d.kind(m) == crate::dast::NodeKind::Macro
                && let Some(p) = plan_of.get(&m)
                && let Some((xt, x)) = target(t, p)
                && let held = tpls[xt.index()].row(x).node
                && held != node
                && std::iter::successors(parent_of.get(&held).copied(), |n| {
                    parent_of.get(n).copied()
                })
                .take(64)
                .any(|n| n == node)
            {
                inner.push((false, m, node));
            }
        }
        let mut up = parent_of.get(&node).copied();
        let mut hops = 0;
        while let Some(a) = up
            && hops < 64
        {
            hops += 1;
            if d.kind(a) == crate::dast::NodeKind::Element {
                // The settings what a container holds takes from it
                // (INHERITANCE-1.5).
                let taken = ["fixed", "fixLocation", "hide", "disabled"]
                    .into_iter()
                    .filter_map(|name| d.attr_peek(a, name));
                for m in taken.flat_map(|at| d.attr_children(at).iter().copied()) {
                    if d.kind(m) == crate::dast::NodeKind::Macro
                        && let Some(p) = plan_of.get(&m)
                        && let Some(x) = target(t, p)
                        && elems.binary_search(&x).is_ok()
                    {
                        outer.push((declared(x), m, a));
                    }
                }
            }
            up = parent_of.get(&a).copied();
        }
        // Only inside its element children: what is written directly in
        // it is read above.
        let mut below: Vec<NodeId> = d
            .children(node)
            .iter()
            .copied()
            .filter(|&k| d.kind(k) == crate::dast::NodeKind::Element)
            .collect();
        let mut steps = 0;
        while let Some(k) = below.pop() {
            steps += 1;
            if steps > 4096 {
                break;
            }
            match d.kind(k) {
                crate::dast::NodeKind::Element => {
                    below.extend(d.attrs(k).flat_map(|a| d.attr_children(a).iter().copied()));
                    below.extend(d.children(k).iter().copied());
                }
                crate::dast::NodeKind::Macro => {
                    if let Some(p) = plan_of.get(&k)
                        && let Some(x) = target(t, p)
                        && elems.binary_search(&x).is_ok()
                    {
                        deep.push((declared(x), k, node));
                    }
                }
                _ => {}
            }
        }
        for m in written {
            if d.kind(m) != crate::dast::NodeKind::Macro {
                continue;
            }
            // Every plan of the macro: one planned in several templates
            // (a repeat's in a case, #5130) has a plan for each, and only
            // the one of `t` reads it rightly.
            let Some(plans) = plans_of.get(&m) else {
                continue;
            };
            let on_loop = |x: &(TemplateId, ElemId)| elems.binary_search(x).is_ok();
            if let Some(x) = plans.iter().find_map(|p| target(t, p).filter(on_loop)) {
                marks.push((declared(x), m));
                holders.push((declared(x), node));
            } else if let Some(x) = plans.iter().find_map(|p| indexed(t, p).filter(on_loop)) {
                by_index.push((declared(x), m, node));
            } else if let Some(x) = plans.iter().find_map(|p| {
                target(t, p)
                    .or_else(|| indexed(t, p))
                    .filter(|x| holds_member(x.0, x.1))
            }) {
                // Through a conditional's case too (`<math extend="$c2"/>`
                // of one whose case holds the next on the loop, #5013).
                by_holder.push((declared(x), m, node));
            }
            // An index on the loop (`$l[$i]` in `i`): an error at it and at
            // the reference it is written in (NAMES-1.7).
            for i in d
                .macro_parts(m)
                .flat_map(|part| d.part_indices(part).flatten().copied())
            {
                if d.kind(i) == crate::dast::NodeKind::Macro
                    && let Some(x) = plan_of.get(&i).and_then(|p| target(t, p))
                    && elems.binary_search(&x).is_ok()
                {
                    marks.extend([(declared(x), m), (declared(x), i)]);
                    holders.push((declared(x), node));
                }
            }
        }
    }
    if marks.is_empty() {
        for (declared, m, node) in by_index {
            marks.push((declared, m));
            holders.push((declared, node));
        }
    }
    if marks.is_empty() {
        for (declared, m, node) in by_holder {
            marks.push((declared, m));
            holders.push((declared, node));
        }
    }
    if marks.is_empty() {
        for (declared, m, node) in deep {
            marks.push((declared, m));
            holders.push((declared, node));
        }
    }
    if marks.is_empty() {
        for (declared, m, node) in outer {
            marks.push((declared, m));
            holders.push((declared, node));
        }
    }
    if marks.is_empty() {
        for (declared, m, node) in inner {
            marks.push((declared, m));
            holders.push((declared, node));
        }
    }
    if marks.iter().any(|&(d, _)| !d) {
        marks.retain(|&(d, _)| !d);
        holders.retain(|&(d, _)| !d);
    }
    let mut marks: Vec<NodeId> = marks.into_iter().map(|(_, m)| m).collect();
    marks.order_by_key(|m| order.get(m).copied().unwrap_or(usize::MAX));
    marks.dedup();
    // Where the loop is marked, what the marks are written on is boxed,
    // and the rest renders (NAMES-1.7, DIAGNOSTICS-2.5): a section whose
    // number a case's condition reads is shown, the case boxed.
    if !marks.is_empty() {
        let mut holders: Vec<NodeId> = holders.into_iter().map(|(_, n)| n).collect();
        holders.order_by_key(|n| order.get(n).copied().unwrap_or(usize::MAX));
        holders.dedup();
        return (marks, holders);
    }
    (marks, boxes)
}

/// Whether the graph has a cycle whose total of `sign * shift` is at most
/// zero: with weights `(n + 1) * sign * shift - 1`, such a cycle is
/// negative and every other is positive, so Bellman-Ford decides it.
fn has_nonpositive_cycle(n: usize, edges: &[(u32, u32)], shifts: &[i64], sign: i64) -> bool {
    let scale = (n as i128 + 1) * sign as i128;
    let w: Vec<i128> = shifts.iter().map(|&s| scale * s as i128 - 1).collect();
    let mut dist = vec![0i128; n];
    for _ in 0..n {
        let mut changed = false;
        for (e, &(u, v)) in edges.iter().enumerate() {
            let d = dist[u as usize] + w[e];
            if d < dist[v as usize] {
                dist[v as usize] = d;
                changed = true;
            }
        }
        if !changed {
            return false;
        }
    }
    edges
        .iter()
        .enumerate()
        .any(|(e, &(u, v))| dist[u as usize] + w[e] < dist[v as usize])
}

/// The component and port of node `n`, when it is a component's.
fn comp_of_node(g: &TemplateGraph, n: GraphNode) -> Option<(Comp, usize)> {
    let node = g.nodes[n.index()];
    match node.kind {
        NodeKind::Port { elem, port } => Some((Comp::Elem(node.template, elem), port as usize)),
        NodeKind::Made { made, port } => Some((Comp::Made(made), port as usize)),
        NodeKind::Read => None,
    }
}

/// The author's name of component `k`, if it has one: a made component
/// has none.
fn comp_name(c: CompiledRef<'_>, k: Comp) -> Option<String> {
    match k {
        Comp::Elem(t, e) => match c.plans.templates[t.index()].row(e).name {
            StrId::NONE => None,
            s => Some(c.dast.strings.get(s).trim().to_string()),
        },
        Comp::Made(_) => None,
    }
}

/// How component `k` is shown in an error: its name, else its tag.
fn comp_label(c: CompiledRef<'_>, g: &TemplateGraph, k: Comp) -> String {
    comp_name(c, k).unwrap_or_else(|| format!("<{}>", comp_type(c, g, k).tag()))
}

/// The type of component `k`.
fn comp_type(c: CompiledRef<'_>, g: &TemplateGraph, k: Comp) -> ComponentType {
    match k {
        Comp::Elem(t, e) => c.plans.templates[t.index()].row(e).component_type,
        Comp::Made(m) => g.made[m as usize].component_type,
    }
}

/// How node `n` is shown in an error: its component and prop (`p1.x`),
/// a hidden port by its position.
fn node_label(c: CompiledRef<'_>, g: &TemplateGraph, n: GraphNode) -> String {
    let Some((k, pi)) = comp_of_node(g, n) else {
        return "(a value no component holds)".to_string();
    };
    let n_public = match k {
        Comp::Elem(t, e) => g.list_copies.get(&(t, e)).copied().unwrap_or_else(|| {
            let tpl = &c.plans.templates[t.index()];
            let ty = tpl.row(e).component_type;
            tpl.plan(e)
                .n_public(ty)
                .unwrap_or_else(|| ty.prop_defs().len())
        }),
        Comp::Made(m) => g.made[m as usize].n_public,
    };
    let owner = comp_label(c, g, k);
    match comp_type(c, g, k).prop_name(n_public, pi) {
        Some(name) => format!("{owner}.{name}"),
        None => format!("{owner}.(hidden slot {pi})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_cycles() {
        // A self-loop of shift -1: non-positive yes, non-negative no.
        let e = [(0, 0)];
        assert!(has_nonpositive_cycle(1, &e, &[-1], 1));
        assert!(!has_nonpositive_cycle(1, &e, &[-1], -1));
        // Shifts -1 and +1 around a two-node loop: both.
        let e = [(0, 1), (1, 0)];
        assert!(has_nonpositive_cycle(2, &e, &[-1, 1], 1));
        assert!(has_nonpositive_cycle(2, &e, &[-1, 1], -1));
        // Loops of -2 and -1 only: never non-negative.
        let e = [(0, 1), (1, 0), (0, 0)];
        assert!(!has_nonpositive_cycle(2, &e, &[-1, -1, -1], -1));
    }
}
