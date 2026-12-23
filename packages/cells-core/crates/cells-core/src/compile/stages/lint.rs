//! Lint: the diagnostics that are facts about the DAST alone, found by
//! one walk over its elements before anything is compiled. Today the
//! accessibility rules, by what each type needs ([`Needs`]): a `<graph>`
//! needs a `<shortDescription>` child or `decorative`; an input needs one,
//! or a `<label>` child, a `label` attribute or `labelIsName` with a name
//! (a child that is blank counts for nothing, ADR 0096); and a
//! side-by-side's sizes in absolute units, read as relative (ADR 0089);
//! and what the parser's error nodes say (ADR 0096).
//! Lint reads attributes with [`Dast::attr_peek`], which records no read.

use std::collections::BTreeMap;

use crate::components::{ComponentType, Needs};
use crate::dast::{Dast, NodeId, NodeKind};
use crate::diagnostics::Diagnostic;

/// The lint's diagnostics for `dast`, in node order.
pub fn lint(dast: &Dast) -> Vec<Diagnostic> {
    // What the parser marked as an error, a warning or an info (ADR 0096),
    // but in another document's source (a `<codeEditor>`'s, ADR 0118),
    // which is that document's to check: the current core reports none
    // there, and draws the editor (CORE-REQUESTS row 84).
    let in_source = source_content_nodes(dast);
    let parsed = dast
        .parse_errors()
        .iter()
        .filter(|e| !in_source.contains(&e.node))
        .map(Diagnostic::parse);
    let shown = shown_as_source(dast);
    let labeled = labeled_for(dast);
    let mut list: Vec<Diagnostic> = NodeId::below(dast.len())
        .filter(|&n| dast.kind(n) == NodeKind::Element && !shown.contains(&n))
        .filter_map(|n| ComponentType::from_tag(dast.str(n)).map(|t| (n, t)))
        .flat_map(|(n, t)| {
            accessibility(dast, n, t, &labeled).into_iter().chain(
                crate::components::containers::layout::absolute_sizes(dast, n, t),
            )
        })
        .collect();
    list.extend(parsed);
    crate::diagnostics::sort(&mut list);
    list
}

/// The elements inside one whose children are source it shows as text
/// (`shows_source`, a `<displayDoenetML>`), which are never made, so no
/// rule about made components reads them.
fn shown_as_source(d: &Dast) -> std::collections::HashSet<NodeId> {
    fn mark(d: &Dast, n: NodeId, set: &mut std::collections::HashSet<NodeId>) {
        for &c in d.children(n) {
            if d.kind(c) == NodeKind::Element && set.insert(c) {
                mark(d, c, set);
            }
        }
    }
    let mut set = std::collections::HashSet::new();
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element
            && ComponentType::from_tag(d.str(n)).is_some_and(|t| t.def().flags.shows_source)
        {
            mark(d, n, &mut set);
        }
    }
    set
}

/// Every node inside an element whose content is another document's
/// source (`source_content`, a `<codeEditor>`'s, ADR 0118).
pub(crate) fn source_content_nodes(d: &Dast) -> std::collections::HashSet<NodeId> {
    fn mark(d: &Dast, n: NodeId, set: &mut std::collections::HashSet<NodeId>) {
        for &c in d.children(n) {
            if set.insert(c) && d.kind(c) == NodeKind::Element {
                mark(d, c, set);
            }
        }
    }
    let mut set = std::collections::HashSet::new();
    if d.parse_errors().is_empty() {
        return set;
    }
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element
            && !set.contains(&n)
            && ComponentType::from_tag(d.str(n)).is_some_and(|t| t.def().flags.source_content)
        {
            mark(d, n, &mut set);
        }
    }
    set
}

/// The names a `<label for="$name">` written apart from its input names:
/// that input is labeled (#2927), as the current core counts it.
fn labeled_for(d: &Dast) -> std::collections::HashSet<String> {
    // A label placed in a graph is drawn there, at its anchor or its
    // point, and names no input (DIAGNOSTICS-1.3).
    let mut in_graph = std::collections::HashSet::new();
    let mut stack: Vec<NodeId> = NodeId::below(d.len())
        .filter(|&n| d.kind(n) == NodeKind::Element && d.str(n) == "graph")
        .collect();
    while let Some(n) = stack.pop() {
        for &c in d.children(n) {
            if d.kind(c) == NodeKind::Element && in_graph.insert(c) {
                stack.push(c);
            }
        }
    }
    NodeId::below(d.len())
        .filter(|&n| d.kind(n) == NodeKind::Element && d.str(n) == "label")
        .filter(|n| !in_graph.contains(n))
        .filter_map(|n| d.attr_peek(n, "for"))
        // The last name of its reference (`$t`, `$sec.t`: `t`), as the
        // input's `name` is written.
        .filter_map(|a| {
            let r = d
                .attr_children(a)
                .iter()
                .copied()
                .find(|&n| d.kind(n) == NodeKind::Macro)?;
            d.macro_path(r)
                .last()
                .map(|&s| d.strings.get(s).to_string())
        })
        .collect()
}

fn accessibility(
    d: &Dast,
    el: NodeId,
    component_type: ComponentType,
    labeled: &std::collections::HashSet<String>,
) -> Option<Diagnostic> {
    // A child of the tag that is not blank: the last one, which is the one
    // the current core reads, with something other than whitespace in it.
    let has_child = |tag: &str| {
        d.children(el)
            .iter()
            .rev()
            .find(|&&n| d.kind(n) == NodeKind::Element && d.str(n) == tag)
            .is_some_and(|&n| !blank(d, n))
    };
    let described = has_child("shortDescription");
    // `labelIsName` labels it with a name the author wrote (the
    // normalizer's own start with `_`), unless it is written false.
    let named = || {
        d.attr_peek(el, "labelIsName")
            .is_some_and(|a| !attr_text(d, a).trim().eq_ignore_ascii_case("false"))
            && d.attr_peek(el, "name").is_some_and(|a| {
                let name = attr_text(d, a);
                !name.trim().is_empty() && !name.trim().starts_with('_')
            })
    };
    let (code, message) = match component_type.def().needs {
        Some(Needs::Description) if !described && d.attr_peek(el, "decorative").is_none() => (
            "doenet-a0001",
            "For accessibility, `<{tag}>` must either have a short description or be specified as decorative.",
        ),
        Some(Needs::ShortDescription) if !described => (
            "doenet-a0002",
            "For accessibility, `<{tag}>` must have a short description.",
        ),
        Some(Needs::Label)
            if !described
                && !has_child("label")
                && d.attr_peek(el, "label").is_none_or(|a| {
                    attr_text(d, a).trim().is_empty()
                        && d.attr_children(a)
                            .iter()
                            .all(|&n| d.kind(n) == NodeKind::Text)
                })
                && !named()
                && !d
                    .attr_peek(el, "name")
                    .is_some_and(|a| labeled.contains(attr_text(d, a).trim())) =>
        {
            (
                "doenet-a0003",
                "For accessibility, `<{tag}>` must have a short description or a label.",
            )
        }
        _ => return None,
    };
    let tag = component_type.tag();
    let mut args = BTreeMap::new();
    args.insert("component", tag.to_string());
    Some(Diagnostic::accessibility(
        1,
        code,
        el,
        message.replace("{tag}", tag),
        args,
    ))
}

/// Whether element `n` holds nothing but whitespace: no text other than
/// whitespace, no reference, and every element in it blank in turn (the
/// `<m>   </m>` of a `<label>`). A reference is not blank, whatever it
/// names; the current core reads the text it makes when it runs.
fn blank(d: &Dast, n: NodeId) -> bool {
    d.children(n).iter().all(|&c| match d.kind(c) {
        NodeKind::Text => d.str(c).trim().is_empty(),
        NodeKind::Element => blank(d, c),
        NodeKind::Macro => false,
        NodeKind::Other => true,
    })
}

/// The literal text of attribute `a`: its text children, joined.
fn attr_text(d: &Dast, a: crate::dast::AttrId) -> String {
    d.attr_children(a)
        .iter()
        .filter(|&&n| d.kind(n) == NodeKind::Text)
        .map(|&n| d.str(n))
        .collect()
}
