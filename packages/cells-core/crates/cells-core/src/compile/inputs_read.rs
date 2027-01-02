//! An input is shown where it is written (REFERENCES-1.11), so one written
//! in a tag that reads its children is an error at the input, once. Most
//! tags find theirs as they are planned; the rest are found here, by where
//! each input is written, and what the tag or a wrapper on the way said of
//! it is left out (#5340).

use crate::components::{ChildrenKind, ComponentType, Machinery};
use crate::dast::{Dast, NodeId, NodeKind};
use crate::diagnostics::{Diagnostic, Kind};
use crate::error::Error;
use crate::fx::{HashMap, HashSet};

const CODE: &str = "doenet-e0100";

/// What a tag, or a wrapper in it, that can't use an input says of itself.
const SAID_AROUND: &[&str] = &[
    "cells-unsupported",
    "cells-bad-collect",
    "cells-no-default-prop",
    "cells-list-of-lists",
    "doenet-w0203",
];

/// Reports in `list` each input written where its value would be read that
/// has no error yet.
pub(super) fn report(dast: &Dast, list: &mut Vec<Diagnostic>) {
    let mut parents: HashMap<NodeId, NodeId> = HashMap::default();
    let mut inputs = Vec::new();
    let mut todo = vec![Dast::ROOT];
    while let Some(n) = todo.pop() {
        if dast.kind(n) != NodeKind::Element
            || ComponentType::from_tag(dast.str(n))
                .is_some_and(|t| t.def().flags.source_content || t.def().flags.shows_source)
        {
            continue;
        }
        if is_input(dast.str(n)) {
            inputs.push(n);
        }
        for &k in dast.children(n) {
            parents.insert(k, n);
            todo.push(k);
        }
    }
    let told: HashSet<NodeId> = (list.iter().filter(|d| d.code == CODE))
        .filter_map(|d| d.node)
        .collect();
    let mut around = HashSet::default();
    let mut found = Vec::new();
    for n in inputs {
        if told.contains(&n) || told.contains(&dast.original(n)) {
            continue;
        }
        let Some((reader, way)) = read_by(dast, &parents, n) else {
            continue;
        };
        // In what is an input in error itself: that one is said.
        if way.iter().any(|w| told.contains(w)) {
            continue;
        }
        around.extend(way);
        around.insert(reader);
        // A `<when>` that can't be read is said at the award or the answer.
        let mut up = (dast.str(reader) == "when")
            .then(|| parents.get(&reader).copied())
            .flatten();
        while let Some(n) = up.filter(|&n| matches!(dast.str(n), "award" | "answer")) {
            around.insert(n);
            up = parents.get(&n).copied();
        }
        found.push(Diagnostic::error(
            Some(n),
            &Error::InputNotShown {
                input: dast.str(n).into(),
                tag: crate::compile::stages::lint::tag_written(dast, reader),
            },
        ));
    }
    if found.is_empty() {
        return;
    }
    list.retain(|d| {
        d.kind == Kind::Info
            || d.node.is_none_or(|n| !around.contains(&n))
            || !(SAID_AROUND.contains(&d.code)
                // The content of an extend, where it is inputs alone.
                || d.code == "doenet-e0057"
                    && d.node.is_some_and(|n| only_inputs(dast, n)))
    });
    list.extend(found);
}

/// Whether `<tag>` is an input.
fn is_input(tag: &str) -> bool {
    ComponentType::from_tag(tag).is_some_and(|t| t.is_shown_input())
}

/// Whether the content of `n` is inputs and nothing else.
fn only_inputs(dast: &Dast, n: NodeId) -> bool {
    dast.children(n).iter().all(|&k| match dast.kind(k) {
        NodeKind::Text => dast.str(k).trim().is_empty(),
        NodeKind::Element => is_input(dast.str(k)),
        NodeKind::Macro => false,
        NodeKind::Other => true,
    })
}

/// The element that reads what input `n` is written in as a value, and the
/// wrappers between: None where it is shown.
fn read_by(
    dast: &Dast,
    parents: &HashMap<NodeId, NodeId>,
    n: NodeId,
) -> Option<(NodeId, Vec<NodeId>)> {
    let mut way = Vec::new();
    // Whether only wrappers of one component are between.
    let mut an_item = true;
    let mut at = *parents.get(&n)?;
    loop {
        let ty = ComponentType::from_tag(dast.str(at));
        match dast.str(at) {
            "label" | "title" | "shortDescription" | "ref" | "when" | "collect" => {
                return Some((at, way));
            }
            "setup" | "description" | "caption" | "choice" | "callAction" => return None,
            "list" | "sort" | "shuffle" if dast.attr_peek(at, "type").is_none() => {
                if an_item {
                    return None;
                }
            }
            _ => {
                let ty = ty?;
                if ty.def().machinery == Some(Machinery::Answer) {
                    return None;
                }
                // An input bound to what it holds reads it; one of choices
                // shows them.
                if is_input(dast.str(at)) {
                    return (!crate::components::is_choice_input(ty)).then_some((at, way));
                }
                if !(ty.container() || ty.structure_kind().is_some()) {
                    let reads = matches!(
                        ty.def().children.kind,
                        ChildrenKind::Math | ChildrenKind::Value | ChildrenKind::List
                    );
                    return reads.then_some((at, way));
                }
                an_item &= ty.structure_kind().is_some()
                    && (dast.children(at).iter())
                        .filter(|&&k| {
                            dast.kind(k) != NodeKind::Other
                                && !(dast.kind(k) == NodeKind::Text
                                    && dast.str(k).trim().is_empty())
                        })
                        .count()
                        == 1;
            }
        }
        way.push(at);
        at = *parents.get(&at)?;
    }
}
