//! The "same as" relations (ADR 0076 §4, decided 2026-12-02): a place
//! that wants another place's type, ordered by a dependency graph.
//!
//! Once outlining is done and composites are typed (§5), each element's
//! place whose want is [`Want::SameAs`] is a node with an edge to the
//! place it takes its type from: on the same element, its owner
//! ([`Place::Owner`]), or the inputs written in it ([`Place::Inputs`]).
//! A literal `type` on the element names the type instead (TYPES-2.5), a
//! place that wants a type has it, and an attribute that wants a
//! component has its referent's. The graph is resolved in one pass, a
//! node once, in dependency order; a cycle is an error naming the chain.

use crate::compile::*;
use crate::components::{Place, PropType, StandsIn, Want};

/// A place on an element: the graph's node.
pub(in crate::compile) type Node = (TemplateId, ElemId, Place);

/// What a node resolves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::compile) enum Resolved<N = Node> {
    /// The type the chain ends at.
    Is(ComponentType),
    /// The chain ends where there is nothing to take a type from (an
    /// answer with no input written, which makes its own): the place's
    /// planner decides.
    Unknown,
    /// The chain ends at types that are no one type (an answer's inputs of
    /// several types): an error naming the chain, and the planner's
    /// default in its place.
    Several(Vec<N>, Vec<ComponentType>),
    /// The chain comes back to a node on it: the nodes of the cycle.
    Cycle(Vec<N>),
}

/// One node's own answer: a type, none, or the node it takes its type
/// from.
enum Edge<N> {
    Leaf(Option<ComponentType>),
    /// Types that join at no one type.
    Several(Vec<ComponentType>),
    To(N),
}

/// Every "same as" place of the document, resolved; and the errors for
/// the cycles found, one per cycle.
pub(in crate::compile) fn resolve(
    rd: Reader<'_>,
    ar: &mut Arenas,
) -> (HashMap<Node, Resolved>, Vec<Diagnostic>) {
    let mut starts = Vec::new();
    for (ti, tpl) in rd.settled().templates.iter().enumerate() {
        let t = TemplateId::from_index(ti);
        for e in ElemId::below(tpl.elems.len()) {
            let ty = tpl.elems[e.index()].component_type;
            for place in ty.places() {
                if matches!(ty.wants(place), Some(Want::SameAs(_))) {
                    starts.push((t, e, place));
                }
            }
        }
    }
    let (out, cycles) = order(starts, |n| edge(rd, ar, n));
    // Where a diagnostic goes: the place's element, or the nearest one
    // around it written in the source.
    let at = |n: &Node| {
        let (t, mut e) = (n.0, n.1);
        loop {
            let el = &rd.outlined(t).elems[e.index()];
            if el.written() != NodeId::NONE {
                return Some(el.written());
            }
            if el.name_scope == ROOT_SCOPE {
                return None;
            }
            e = el.name_scope;
        }
    };
    let mut errors: Vec<Diagnostic> = cycles
        .iter()
        .map(|cycle| Diagnostic::error(at(&cycle[0]), &Error::TypeCycle(describe(rd, cycle))))
        .collect();
    // Each chain ending at several types, at the outermost place on it
    // (each award, not again at its answer): a place no other such chain
    // passes through.
    let inner: HashSet<Node> = out
        .values()
        .filter_map(|r| match r {
            Resolved::Several(chain, _) => Some(chain.iter().skip(1).copied()),
            _ => None,
        })
        .flatten()
        .collect();
    let mut several: Vec<(&Node, &Vec<Node>, &Vec<ComponentType>)> = out
        .iter()
        .filter_map(|(n, r)| match r {
            // An answer's inputs of several types compare its content with
            // none of them: a warning the planner reports at the content
            // (`doenet-w0206`, ANSWERS-1.3), not an error here.
            Resolved::Several(chain, types)
                if !inner.contains(n)
                    && !compares_nothing(rd, n)
                    && !chain.last().is_some_and(|last| last.2 == Place::Inputs) =>
            {
                Some((n, chain, types))
            }
            _ => None,
        })
        .collect();
    several.sort_by_key(|(n, _, _)| (n.0, n.1));
    for (n, chain, types) in several {
        let mut tags: Vec<String> = types.iter().map(|t| format!("<{}>", t.tag())).collect();
        tags.sort_unstable();
        tags.dedup();
        errors.push(Diagnostic::error(
            at(n),
            &Error::TypeChainSeveral {
                chain: describe_chain(rd, chain),
                types: tags.join(", "),
            },
        ));
    }
    (out, errors)
}

/// Whether node `n` is the content of an answer that has none to compare
/// with its inputs: no text of its own, and no element but its inputs,
/// its awards (each then decided by a `<when>`, which takes no type),
/// what it considers as responses and its presentation. Its inputs may
/// then be of several types (ANSWERS-1.3; `<when>$mi = x and $ti = hi</when>`).
fn compares_nothing(rd: Reader<'_>, &(t, e, place): &Node) -> bool {
    use crate::components::Role;
    let el = &rd.outlined(t).elems[e.index()];
    if place != Place::Children
        || el.component_type.wants(Place::Children) != Some(Want::SameAs(Place::Inputs))
        || el.written() == NodeId::NONE
        || !rd.content_nodes(el.written()).is_empty()
    {
        return false;
    }
    el.children.iter().all(|c| match c {
        Child::Elem(k) => {
            let kid = &rd.outlined(t).elems[k.index()];
            let ty = kid.component_type;
            // What outlining made for it (its responses) is no content.
            kid.written() == NodeId::NONE
                || ty.response().is_some()
                || ty.plays(Role::Award)
                || ty.plays(Role::ConsiderAsResponses)
                || rd.is_presentation_child(kid.written())
        }
        Child::Text(_) => true,
        _ => false,
    })
}

/// The graph's one pass: each node from `starts` followed along its edges
/// until a node already resolved, a leaf, or a node already on the chain
/// (a cycle), every node on the chain then resolved to where it ends. A
/// node is asked for its edge once. Returns the resolutions and each
/// cycle found.
fn order<N: Copy + Eq + std::hash::Hash>(
    starts: Vec<N>,
    mut edge: impl FnMut(N) -> Edge<N>,
) -> (HashMap<N, Resolved<N>>, Vec<Vec<N>>) {
    let mut out: HashMap<N, Resolved<N>> = HashMap::default();
    let mut cycles = Vec::new();
    for start in starts {
        if out.contains_key(&start) {
            continue;
        }
        let mut chain: Vec<N> = vec![start];
        let end = loop {
            let at = *chain.last().expect("a chain");
            match edge(at) {
                Edge::Leaf(Some(ty)) => break Resolved::Is(ty),
                Edge::Leaf(None) => break Resolved::Unknown,
                Edge::Several(types) => break Resolved::Several(chain.clone(), types),
                Edge::To(next) => {
                    if let Some(r) = out.get(&next) {
                        // Into a chain ending at several types: this one,
                        // to that end.
                        if let Resolved::Several(rest, types) = r {
                            let mut whole = chain.clone();
                            whole.extend(rest.iter().skip_while(|&&n| n != next));
                            break Resolved::Several(whole, types.clone());
                        }
                        break r.clone();
                    }
                    match chain.iter().position(|&n| n == next) {
                        Some(k) => {
                            let cycle = chain[k..].to_vec();
                            cycles.push(cycle.clone());
                            break Resolved::Cycle(cycle);
                        }
                        None => chain.push(next),
                    }
                }
            }
        };
        for (k, n) in chain.iter().enumerate() {
            // Each node on a chain ending at several types holds the chain
            // from itself.
            let r = match &end {
                Resolved::Several(whole, types) => Resolved::Several(
                    whole[whole.iter().position(|m| m == n).unwrap_or(k)..].to_vec(),
                    types.clone(),
                ),
                r => r.clone(),
            };
            out.insert(*n, r);
        }
    }
    (out, cycles)
}

/// What node `(t, e, place)` takes its type from.
fn edge(rd: Reader<'_>, ar: &mut Arenas, (t, e, place): Node) -> Edge<Node> {
    let el = rd.outlined(t).elems[e.index()].clone();
    let ty = el.component_type;
    // A literal `type` names the type the element's values are (TYPES-2.5).
    let written = el.written() != NodeId::NONE;
    if written
        && place == Place::Children
        && matches!(ty.wants(Place::Attr("type")), Some(Want::Literal(_)))
        && let Some(a) = rd.dast.attr_peek(el.written(), "type")
    {
        let written = rd.attr_text(a).unwrap_or_default();
        return Edge::Leaf(ComponentType::from_tag(
            &written.trim().to_ascii_lowercase(),
        ));
    }
    // An award decided by a `<when>` compares nothing with the answer's
    // inputs, so takes no type from them (ANSWERS-1.3: what a `<when>` reads is not
    // part of the type).
    if place == Place::Children
        && ty.plays(crate::components::Role::Award)
        && el.children.iter().any(|c| {
            matches!(c, Child::Elem(k)
                if rd.outlined(t).elems[k.index()].component_type.plays(crate::components::Role::When))
        })
    {
        return Edge::Leaf(None);
    }
    match place {
        Place::Owner => match el.name_scope {
            ROOT_SCOPE => Edge::Leaf(None),
            up => Edge::To((t, up, Place::Children)),
        },
        Place::Inputs => {
            let mut types = Vec::new();
            inputs_in(rd, t, &el.children, &mut types);
            // And the inputs outside it that name it (`forAnswer`, ADR
            // 0094).
            // A choice input among them types it no more than one written
            // in it does: its response is the text of the choice chosen,
            // read only by a `<when>` (#3879).
            for &(_, p) in rd.for_answer(t, e) {
                let choice = rd.static_target(ar, t, p).is_some_and(|(at, x)| {
                    matches!(
                        rd.outlined(at).elems[x.index()].component_type.response(),
                        Some(crate::components::ResponseKind::Index(_))
                    )
                });
                if choice {
                    continue;
                }
                if let Typed::Is(PropType::Is(x)) = rd.ref_type(ar, t, p) {
                    types.push(input_value(x).unwrap_or(x));
                }
            }
            match crate::components::types::join(&types) {
                Some(ty) => Edge::Leaf(Some(ty)),
                None if types.is_empty() => Edge::Leaf(None),
                None => Edge::Several(types),
            }
        }
        _ => match ty.wants(place) {
            Some(Want::SameAs(q)) => Edge::To((t, e, q)),
            Some(Want::Value(PropType::Is(x))) => Edge::Leaf(Some(x)),
            // What an attribute names: its referent's type.
            Some(Want::Component(_)) => {
                let Place::Attr(name) = place else {
                    return Edge::Leaf(None);
                };
                if !written {
                    return Edge::Leaf(None);
                }
                let Some(m) = rd
                    .dast
                    .attr_peek(el.written(), name)
                    .and_then(|a| rd.single_macro(a))
                else {
                    return Edge::Leaf(None);
                };
                let Ok(p) = rd.plan_ref_naming(ar, t, el.name_scope, m) else {
                    return Edge::Leaf(None);
                };
                Edge::Leaf(match rd.ref_type(ar, t, p) {
                    Typed::Is(PropType::Is(x)) => Some(x),
                    _ => None,
                })
            }
            _ => Edge::Leaf(None),
        },
    }
}

/// The value types of the inputs among `children` of template `t` and
/// below them, through composites, not into another element that has
/// inputs of its own (an answer in an answer).
fn inputs_in(rd: Reader<'_>, t: TemplateId, children: &[Child], out: &mut Vec<ComponentType>) {
    for c in children {
        let Child::Elem(c) = c else { continue };
        let el = &rd.outlined(t).elems[c.index()];
        let ty = el.component_type;
        if el.written() != NodeId::NONE && ty.response().is_some() {
            out.extend(input_value(ty));
            continue;
        }
        if ty.wants(Place::Children) == Some(Want::SameAs(Place::Inputs)) {
            continue;
        }
        inputs_in(rd, t, &el.children, out);
        match el.body {
            Body::Choice(cid) => {
                for &b in &rd.choice(cid).branches {
                    inputs_in(rd, b, &rd.outlined(b).children, out);
                }
            }
            Body::Repeat { template } => {
                inputs_in(rd, template, &rd.outlined(template).children, out);
            }
            _ => {}
        }
    }
}

/// The type an input of type `ty` is: the value it stands in as.
fn input_value(ty: ComponentType) -> Option<ComponentType> {
    match ty.typing()?.stands_in? {
        StandsIn::IsItsValue { ty, .. } => Some(ty),
        StandsIn::Shows { .. } => None,
    }
}

/// The chain of `cycle`, as an author reads it: each place, and the one
/// it takes its type from.
fn describe(rd: Reader<'_>, cycle: &[Node]) -> String {
    let one = |&(t, e, place): &Node| {
        let el = &rd.outlined(t).elems[e.index()];
        let name = if el.name == StrId::NONE {
            ""
        } else {
            rd.dast.strings.get(el.name)
        };
        let who = if name.is_empty() {
            format!("<{}>", el.component_type.tag())
        } else {
            format!("<{} name=\"{name}\">", el.component_type.tag())
        };
        match place {
            Place::Attr(a) => format!("{who}'s `{a}`"),
            Place::Children | Place::Group(_) => format!("{who}'s content"),
            Place::Owner => format!("{who}'s owner"),
            Place::Inputs => format!("the inputs written in {who}"),
        }
    };
    let mut parts: Vec<String> = cycle.iter().map(one).collect();
    parts.push(one(&cycle[0]));
    parts.join(" takes the type of ")
}

/// A chain, as an author reads it: each place taking the type of the
/// next.
fn describe_chain(rd: Reader<'_>, chain: &[Node]) -> String {
    // An owner is a step of the graph, not a place an author wrote.
    let chain: Vec<Node> = chain
        .iter()
        .copied()
        .filter(|n| n.2 != Place::Owner)
        .collect();
    let mut s = describe(rd, &chain);
    // `describe` closes a cycle; a chain ends where it ends.
    if let Some(i) = s.rfind(" takes the type of ") {
        s.truncate(i);
    }
    s
}

impl SourceReader<'_> {
    /// What the "same as" graph resolved place `place` of element `e` of
    /// template `t` to; `None` for a place that takes no other's type.
    pub(in crate::compile) fn same_as(
        &self,
        t: TemplateId,
        e: ElemId,
        place: Place,
    ) -> Option<&Resolved> {
        self.settled.same_as.get(&(t, e, place))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chain resolves to where it ends, each node asked once; a cycle
    /// resolves every node on it to the cycle, and is reported once.
    #[test]
    fn a_chain_ends_at_a_type_and_a_cycle_is_named() {
        // 1 -> 2 -> 3 (a type); 4 -> 5 -> 6 -> 4; 7 -> 5 (into the
        // cycle); 8 (no type).
        // Any type does: the pass never reads it.
        let some = ComponentType::ALL[0];
        let mut asked = Vec::new();
        let (out, cycles) = order(vec![1, 4, 7, 8, 2], |n: u32| {
            asked.push(n);
            match n {
                1 => Edge::To(2),
                2 => Edge::To(3),
                3 => Edge::Leaf(Some(some)),
                4 => Edge::To(5),
                5 => Edge::To(6),
                6 => Edge::To(4),
                7 => Edge::To(5),
                _ => Edge::Leaf(None),
            }
        });
        let number = Resolved::Is(some);
        assert_eq!(
            (out[&1].clone(), out[&2].clone(), out[&3].clone()),
            (number.clone(), number.clone(), number)
        );
        assert_eq!(cycles, vec![vec![4, 5, 6]]);
        for n in [4, 5, 6, 7] {
            assert_eq!(out[&n], Resolved::Cycle(vec![4, 5, 6]), "{n}");
        }
        assert_eq!(out[&8], Resolved::Unknown);
        asked.sort();
        assert_eq!(asked, [1, 2, 3, 4, 5, 6, 7, 8]);
    }

    /// A chain into types that join at no one type resolves, from each
    /// place on it, to the chain from that place and the types.
    #[test]
    fn a_chain_into_several_types_keeps_its_chain() {
        let some = ComponentType::ALL[0];
        let (out, cycles) = order(vec![1, 3], |n: u32| match n {
            1 => Edge::To(2),
            3 => Edge::To(2),
            _ => Edge::Several(vec![some, some]),
        });
        assert!(cycles.is_empty());
        assert_eq!(out[&1], Resolved::Several(vec![1, 2], vec![some, some]));
        assert_eq!(out[&3], Resolved::Several(vec![3, 2], vec![some, some]));
        assert_eq!(out[&2], Resolved::Several(vec![2], vec![some, some]));
    }
}
