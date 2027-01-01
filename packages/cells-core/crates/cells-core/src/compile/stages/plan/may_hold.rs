//! Whether conditions written in the DoenetML can hold all at once, by what
//! a reader can do: what an info at load on them needs (DIAGNOSTICS-2.9).
//!
//! It lists the values a reader can give each thing the conditions read, puts
//! each combination in them and asks [`constant_condition`]. So a `Sometimes`
//! is shown by values a reader can reach. What it can't tell (an input
//! that may be out of reach, a formula it doesn't read) is `Unknown`, never
//! a guess.

use super::condition::constant_condition;
use super::display::constant_math;
use super::rows::Rows;
use crate::compile::*;
use crate::dast::{Dast, StrId};
use crate::order::InOrder;

/// Whether conditions hold all at once ([`hold_together`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Together {
    /// Whatever a reader does.
    Always,
    /// At values a reader can reach, and not at others.
    Sometimes,
    /// Never, as far as the values tried show, or it can't be told.
    Unknown,
}

/// A condition: the nodes written, in the scope of an element of a template.
pub(super) type Written<'a> = (TemplateId, ElemId, &'a [NodeId]);

/// The most combinations of values tried.
const MAX_TRIED: usize = 1 << 14;
/// The most values a button's repeated changes are followed to.
const MAX_STEPS: usize = 64;

/// Whether `conditions` can hold all at once.
pub(super) fn hold_together(rd: &Rows<'_>, conditions: &[Written<'_>]) -> Together {
    let mut reading = Reading {
        rd,
        parents: parents(rd.dast),
        free: Vec::new(),
        settled: true,
    };
    let pieces = conditions
        .iter()
        .map(|&(t, scope, nodes)| reading.pieces(t, scope, nodes, 0))
        .collect::<Option<Vec<_>>>();
    let Some(pieces) = pieces else {
        return Together::Unknown;
    };
    reading.decide(&pieces)
}

/// A piece of a condition: its text, or the value of a [`Free`].
enum Piece {
    Text(String),
    Free(usize),
}

/// Something a reader changes: a component and which of its values.
struct Free {
    of: (TemplateId, ElemId, &'static str),
    takes: Takes,
}

enum Takes {
    /// These, as a condition writes them; `all` if it has no other.
    Only { values: Vec<String>, all: bool },
    /// Any number.
    Number,
    /// About any number from `lo` to `hi`, though not one exactly, save
    /// the one it `starts` at.
    Dragged { starts: f64, lo: f64, hi: f64 },
}

struct Reading<'r, 'a> {
    rd: &'r Rows<'a>,
    /// The element each node is content of.
    parents: Vec<NodeId>,
    free: Vec<Free>,
    /// Whether what is read as a constant is one whatever a reader does.
    settled: bool,
}

/// The element each node of `d` is content of; none for one in an attribute.
fn parents(d: &Dast) -> Vec<NodeId> {
    let mut of = vec![NodeId::NONE; d.len()];
    for n in NodeId::below(d.len()) {
        if d.kind(n) == NodeKind::Element {
            for &c in d.children(n) {
                of[c.index()] = n;
            }
        }
    }
    of
}

impl Reading<'_, '_> {
    /// What `nodes` write, each reference as what it gives; None where one
    /// gives something not told here.
    fn pieces(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        depth: u32,
    ) -> Option<Vec<Piece>> {
        let d = self.rd.dast;
        let mut out = Vec::new();
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => out.push(Piece::Text(d.str(n).to_string())),
                NodeKind::Macro if depth < 16 && !d.macro_has_index(n) => {
                    // A value in parentheses, so that what is around it
                    // reads it whole.
                    out.push(Piece::Text(" (".into()));
                    self.reference(t, scope, n, depth, &mut out)?;
                    out.push(Piece::Text(") ".into()));
                }
                NodeKind::Other => {}
                _ => return None,
            }
        }
        Some(out)
    }

    fn reference(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        depth: u32,
        out: &mut Vec<Piece>,
    ) -> Option<()> {
        let rd = self.rd;
        let d = rd.dast;
        let (name, prop) = match *d.macro_path(m) {
            [name] => (name, "value"),
            [name, prop] => (name, d.strings.get(prop).trim()),
            _ => return None,
        };
        let (hops, e) = rd.lookup_in_doc(t, scope, name, 0, m).ok().flatten()?;
        let t = rd.template_up(t, hops);
        let el = rd.referent_row(t, e);
        let node = el.node;
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element || el.extend.is_some() {
            return None;
        }
        let (prop, takes) = match (d.str(node), prop) {
            ("booleanInput", "value") => {
                self.reachable(node, &["prefill", "asToggleButton"])?;
                let values = vec!["true".into(), "false".into()];
                ("value", Takes::Only { values, all: true })
            }
            ("numberInput" | "mathInput", "value") => {
                self.reachable(node, &["prefill", "size", "width"])?;
                ("value", Takes::Number)
            }
            ("slider", "value") => {
                let settings = ["from", "to", "step", "initialValue", "width"];
                self.reachable(node, &settings)?;
                let written = |name: &str| {
                    d.attr_peek(node, name)
                        .map(|a| rd.attr_text(a).unwrap_or_else(|| "$".into()))
                };
                let values =
                    crate::components::inputs::slider::values_taken(el.component_type, written)?;
                let values = values.iter().map(f64::to_string).collect();
                ("value", Takes::Only { values, all: true })
            }
            ("answer", "creditAchieved") => {
                self.reachable(node, &["type"])?;
                if !self.takes_what_is_written(node) {
                    return None;
                }
                // Partial credit isn't told of.
                let values = vec!["0".into(), "1".into()];
                ("creditAchieved", Takes::Only { values, all: false })
            }
            ("point", "x") => ("x", self.dragged(node, 0)?),
            ("point", "y") => ("y", self.dragged(node, 1)?),
            (tag @ ("boolean" | "number"), "value") => {
                if d.attrs(node).any(|a| d.attr_name(a) != "name") {
                    return None;
                }
                let changes = self.changes(node, name);
                if changes.is_empty() {
                    self.settled &= self.only_read(name);
                    let children = d.children(node).to_vec();
                    out.extend(self.pieces(t, el.name_scope, &children, depth + 1)?);
                    return Some(());
                }
                (
                    "value",
                    self.changed(node, name, tag == "boolean", &changes)?,
                )
            }
            _ => return None,
        };
        let of = (t, e, prop);
        let at = self.free.iter().position(|f| f.of == of);
        out.push(Piece::Free(at.unwrap_or_else(|| {
            self.free.push(Free { of, takes });
            self.free.len() - 1
        })));
        Some(())
    }

    /// Something where a reader can use the component at `node`: it writes
    /// no attribute but a name and those `known` here to leave it so, and
    /// nor is anything around it such that it may be hidden or fixed.
    fn reachable(&self, node: NodeId, known: &[&str]) -> Option<()> {
        let d = self.rd.dast;
        let plain = |n: NodeId, known: &[&str]| {
            d.attrs(n)
                .all(|a| d.attr_name(a) == "name" || known.contains(&d.attr_name(a)))
        };
        if !plain(node, known) {
            return None;
        }
        let mut at = self.parents[node.index()];
        while at != NodeId::NONE {
            let usual = match d.str(at) {
                "document" => {
                    return d
                        .attrs(at)
                        .all(|a| {
                            !["hide", "fixed", "disabled", "fixLocation"]
                                .iter()
                                .any(|h| d.attr_name(a).eq_ignore_ascii_case(h))
                        })
                        .then_some(());
                }
                "p" | "div" | "span" | "answer" | "ol" | "ul" | "li" | "sideBySide"
                | "blockQuote" => plain(at, &[]),
                "division" => plain(at, &["type"]),
                "graph" => plain(at, &["size", "width", "xmin", "xmax", "ymin", "ymax"]),
                _ => false,
            };
            if !usual {
                return None;
            }
            at = self.parents[at.index()];
        }
        None
    }

    /// Whether answer `node` is one a reader can get right: it holds what is
    /// right as text, or an `<award>` or a `<math>` that does.
    fn takes_what_is_written(&self, node: NodeId) -> bool {
        let d = self.rd.dast;
        let says = |n: NodeId| d.kind(n) == NodeKind::Text && !d.str(n).trim().is_empty();
        let only_text = |n: NodeId| {
            let c = d.children(n);
            d.attrs(n).len() == 0
                && c.iter().any(|&c| says(c))
                && c.iter()
                    .all(|&c| d.kind(c) != NodeKind::Element && d.kind(c) != NodeKind::Macro)
        };
        let mut right = false;
        for &c in d.children(node) {
            match d.kind(c) {
                NodeKind::Text => right |= says(c),
                NodeKind::Element if matches!(d.str(c), "award" | "math") && only_text(c) => {
                    right = true;
                }
                NodeKind::Element if matches!(d.str(c), "label" | "shortDescription") => {}
                NodeKind::Other => {}
                _ => return false,
            }
        }
        right
    }

    /// The coordinate `k` of point `node`, where a reader drags it freely
    /// within its graph: it is written as two numbers, and is the only point
    /// the conditions read, as another may hold it.
    fn dragged(&self, node: NodeId, k: usize) -> Option<Takes> {
        let d = self.rd.dast;
        self.reachable(node, &["labelIsName"])?;
        let graph = self.parents[node.index()];
        if d.str(graph) != "graph" {
            return None;
        }
        let another = |f: &Free| {
            matches!(f.of.2, "x" | "y") && self.rd.referent_row(f.of.0, f.of.1).node != node
        };
        // Anything else in its graph may hold it, or move it.
        let alone = |&c: &NodeId| {
            d.kind(c) != NodeKind::Element || matches!(d.str(c), "point" | "_dynamicChildren")
        };
        if self.free.iter().any(another) || !d.children(graph).iter().all(alone) {
            return None;
        }
        let mut text = String::new();
        for &c in d.children(node) {
            match d.kind(c) {
                NodeKind::Text => text.push_str(d.str(c)),
                NodeKind::Other => {}
                NodeKind::Element if d.str(c) == "label" => {}
                _ => return None,
            }
        }
        let (x, y) = text
            .trim()
            .strip_prefix('(')?
            .strip_suffix(')')?
            .split_once(',')?;
        let starts = [constant_math(x)?, constant_math(y)?][k];
        let bound = |name: &str, default: f64| match d.attr_peek(graph, name) {
            Some(a) => constant_math(&self.rd.attr_text(a)?),
            None => Some(default),
        };
        let [lo, hi] = [["xmin", "xmax"], ["ymin", "ymax"]][k];
        Some(Takes::Dragged {
            starts,
            lo: bound(lo, -10.0)?,
            hi: bound(hi, 10.0)?,
        })
    }

    /// The `<updateValue>`s that may write what is named `name`, `node`.
    fn changes(&self, node: NodeId, name: StrId) -> Vec<NodeId> {
        let d = self.rd.dast;
        NodeId::below(d.len())
            .filter(|&n| {
                n != node
                    && d.kind(n) == NodeKind::Element
                    && d.str(n) == "updateValue"
                    && d.attr_peek(n, "target").is_some_and(|a| {
                        (d.attr_children(a).iter()).any(|&k| {
                            d.kind(k) == NodeKind::Macro && d.macro_path(k).first() == Some(&name)
                        })
                    })
            })
            .collect()
    }

    /// The values `node`, a `<boolean>` or a `<number>` named `name` that
    /// writes a constant, has as a reader clicks the `<updateValue>`s
    /// `by`, in any order: one may read the value it writes (`not $b`).
    fn changed(&self, node: NodeId, name: StrId, truth: bool, by: &[NodeId]) -> Option<Takes> {
        let d = self.rd.dast;
        // Another of the same name may be the one they write.
        let named = NodeId::below(d.len())
            .filter(|&n| {
                d.kind(n) == NodeKind::Element
                    && d.attr_peek(n, "name")
                        .and_then(|a| self.rd.attr_text(a))
                        .is_some_and(|t| t.trim() == d.strings.get(name).trim())
            })
            .count();
        if named != 1 {
            return None;
        }
        let value = |nodes: &[NodeId], now: &str| -> Option<String> {
            let mut text = String::new();
            for &n in nodes {
                match d.kind(n) {
                    NodeKind::Text => text.push_str(d.str(n)),
                    NodeKind::Macro if d.macro_path(n) == [name] && !d.macro_has_index(n) => {
                        text.push_str(&format!(" ({now}) "));
                    }
                    NodeKind::Other => {}
                    _ => return None,
                }
            }
            if truth {
                let v = constant_condition(&text).filter(|v| !v.mixed)?;
                Some(v.holds.to_string())
            } else {
                constant_math(&text)
                    .filter(|v| v.is_finite())
                    .map(|v| v.to_string())
            }
        };
        let plain = (d.children(node).iter()).all(|&c| d.kind(c) != NodeKind::Macro);
        let mut values = vec![value(d.children(node), "").filter(|_| plain)?];
        let mut all = self.only_read(name);
        let mut k = 0;
        while k < values.len() {
            for &n in by {
                let new = d.attr_peek(n, "newValue").filter(|_| {
                    self.reachable(n, &["target", "newValue", "type"]).is_some()
                        && self.names_whole(n, name)
                });
                match new.and_then(|a| value(d.attr_children(a), &values[k])) {
                    Some(v) if values.contains(&v) => {}
                    Some(v) if values.len() < MAX_STEPS => values.push(v),
                    _ => all = false,
                }
            }
            k += 1;
        }
        Some(Takes::Only { values, all })
    }

    /// Whether the `target` of `<updateValue>` `n` is `$name` alone.
    fn names_whole(&self, n: NodeId, name: StrId) -> bool {
        let d = self.rd.dast;
        d.attr_peek(n, "target").is_some_and(|a| {
            matches!(d.attr_children(a), &[k] if d.kind(k) == NodeKind::Macro
                && !d.macro_has_index(k)
                && d.macro_path(k) == [name])
        })
    }

    /// Whether each reference to `name` only reads it, or is an
    /// `<updateValue>`'s: none is somewhere a reader could write it through
    /// (a point's coordinate, a `bindValueTo`, an extend).
    fn only_read(&self, name: StrId) -> bool {
        let d = self.rd.dast;
        let names =
            |n: NodeId| d.kind(n) == NodeKind::Macro && d.macro_path(n).first() == Some(&name);
        let all = NodeId::below(d.len()).filter(|&n| names(n)).count();
        let mut read = 0;
        for n in NodeId::below(d.len()).filter(|&n| d.kind(n) == NodeKind::Element) {
            if matches!(
                d.str(n),
                "p" | "span" | "div" | "li" | "premise" | "response" | "choice" | "boolean"
            ) {
                read += d.children(n).iter().filter(|&&c| names(c)).count();
            }
            for a in d.attrs(n) {
                if matches!(d.attr_name(a), "hide" | "condition")
                    || d.str(n) == "updateValue" && matches!(d.attr_name(a), "target" | "newValue")
                {
                    read += d.attr_children(a).iter().filter(|&&c| names(c)).count();
                }
            }
        }
        read == all
    }

    /// Whether `conditions` hold together, over the values of each
    /// [`Free`].
    fn decide(&self, conditions: &[Vec<Piece>]) -> Together {
        let marks = numbers_in(conditions);
        let mut all = self.settled;
        let values: Vec<Vec<String>> = (self.free.iter())
            .map(|f| {
                let (values, only) = match &f.takes {
                    Takes::Only { values, all } => (values.clone(), *all),
                    Takes::Number => (around(&marks).iter().map(f64::to_string).collect(), false),
                    &Takes::Dragged { starts, lo, hi } => {
                        let mut marks = marks.clone();
                        marks.extend([lo, hi]);
                        let mut at = around(&marks);
                        at.retain(|v| lo < *v && *v < hi && !marks.contains(v));
                        at.push(starts);
                        (at.iter().map(f64::to_string).collect(), false)
                    }
                };
                all &= only;
                values
            })
            .collect();
        let count = values.iter().try_fold(1usize, |n, v| {
            n.checked_mul(v.len()).filter(|&n| n <= MAX_TRIED)
        });
        let Some(count) = count else {
            return Together::Unknown;
        };
        let (mut some, mut every) = (false, true);
        for k in 0..count {
            let mut left = k;
            let now: Vec<&str> = (values.iter())
                .map(|v| {
                    let one = &v[left % v.len()];
                    left /= v.len();
                    one.as_str()
                })
                .collect();
            let mut hold = true;
            for pieces in conditions {
                let text: String = (pieces.iter())
                    .map(|p| match p {
                        Piece::Text(t) => t.as_str(),
                        Piece::Free(f) => now[*f],
                    })
                    .collect();
                // Written with no value, it is true.
                let Some(v) = (match text.trim() {
                    "" => Some(true),
                    text => constant_condition(text)
                        .filter(|v| !v.mixed)
                        .map(|v| v.holds),
                }) else {
                    return Together::Unknown;
                };
                hold &= v;
            }
            some |= hold;
            every &= hold;
        }
        match (some, every) {
            (true, true) if all => Together::Always,
            (true, false) => Together::Sometimes,
            _ => Together::Unknown,
        }
    }
}

/// The numbers the text of `conditions` writes, in order.
fn numbers_in(conditions: &[Vec<Piece>]) -> Vec<f64> {
    let mut out = vec![0.0];
    for piece in conditions.iter().flatten() {
        if let Piece::Text(text) = piece {
            for word in text.split(|c: char| !c.is_ascii_digit() && c != '.') {
                if let Ok(v) = word.parse::<f64>() {
                    out.extend([v, -v]);
                }
            }
        }
    }
    out
}

/// Numbers that a comparison with any of `marks` tells apart: each, one
/// between each two next to each other, and one past each end.
fn around(marks: &[f64]) -> Vec<f64> {
    let mut at = marks.to_vec();
    at.order_by(f64::total_cmp);
    at.dedup();
    let (first, last) = (at[0], at[at.len() - 1]);
    let mut out = vec![first - 1.0];
    for w in at.windows(2) {
        out.extend([w[0], f64::midpoint(w[0], w[1])]);
    }
    out.extend([last, last + 1.0]);
    out
}
