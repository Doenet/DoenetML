//! One value compared with, or ordered against, a list (LISTS-1.7,
//! VALUES-1.4, #3311). A list of one item equals that item, and with
//! `matchPartial` one right item of several earns part of the credit, so
//! what is said at load, at the list, follows from what the list holds by
//! what is written:
//!
//! - one item: nothing, it works;
//! - written with no items: an error, they are never equal, nor ordered;
//! - several, or a number that can change and is never one: an error
//!   (ordered, or compared without `matchPartial`), or a warning (compared
//!   with `matchPartial`: part of the credit, never all of it; an info
//!   where an award beside it, or a part `or` joins to it, can give full
//!   credit, and nothing under `not` or with `!=`);
//! - a number that can change, and may be one: an info (DIAGNOSTICS-2.9).
//!
//! Only the diagnostics are this module's: the comparison's value is the
//! engine's, as before.

use super::*;
use crate::diagnostics::{Diagnostic, Kind};

/// How many items a list holds, as the load knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Count {
    Exactly(usize),
    /// A number that can change, and is never one.
    NeverOne,
    /// A number that can change, and may be one.
    MayBeOne,
}

/// A comparison of one value with a list, one leaf of a condition.
struct Against {
    /// The list, where it is written.
    node: NodeId,
    count: Count,
    ordered: bool,
    /// Written with `!=`.
    unequal: bool,
    /// Whether the one value is a `<mathInput>`.
    input: bool,
}

impl Against {
    /// Whether it can hold as written.
    fn can_hold(&self) -> bool {
        self.unequal || matches!(self.count, Count::Exactly(1) | Count::MayBeOne)
    }
}

/// A leaf of a condition with what is around it.
struct Leaf<'c> {
    text: &'c str,
    /// Under a `not`.
    negated: bool,
    /// The parts `or` joins to it, or to what holds it.
    beside: Vec<&'c Clause>,
}

/// The leaf comparisons of `c`, each with what is around it.
fn leaves<'c>(c: &'c Clause, negated: bool, beside: &[&'c Clause], out: &mut Vec<Leaf<'c>>) {
    match c {
        Clause::Or(cs) => {
            for (i, c) in cs.iter().enumerate() {
                let others = (cs.iter().enumerate())
                    .filter(|&(j, _)| j != i)
                    .map(|(_, o)| o);
                let beside: Vec<&Clause> = beside.iter().copied().chain(others).collect();
                leaves(c, negated, &beside, out);
            }
        }
        Clause::And(cs) => cs.iter().for_each(|c| leaves(c, negated, beside, out)),
        Clause::Not(c) => leaves(c, true, beside, out),
        Clause::Leaf(text) => out.push(Leaf {
            text,
            negated,
            beside: beside.to_vec(),
        }),
    }
}

/// `s` split at its one ordering (`<`, `<=`, `>`, `>=`) outside brackets,
/// with no other comparison: its two sides.
fn split_order(s: &str) -> Option<(String, String)> {
    let chars: Vec<char> = s.chars().collect();
    let mut depth = 0i32;
    let mut found = None;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '<' | '>' if depth == 0 => {
                if found.is_some() {
                    return None;
                }
                let width = if chars.get(i + 1) == Some(&'=') { 2 } else { 1 };
                found = Some((i, i + width));
                i += width - 1;
            }
            '=' | '!' if depth == 0 => return None,
            _ => {}
        }
        i += 1;
    }
    let (at, after) = found?;
    let lhs: String = chars[..at].iter().collect();
    let rhs: String = chars[after..].iter().collect();
    (!lhs.trim().is_empty() && !rhs.trim().is_empty())
        .then(|| (lhs.trim().to_string(), rhs.trim().to_string()))
}

/// The placeholder `s` is alone, if it is.
fn lone(s: &str) -> Option<usize> {
    s.trim()
        .strip_prefix('\u{0}')
        .and_then(|r| r.strip_suffix('\u{0}'))
        .and_then(|k| k.parse().ok())
}

impl Planning<'_> {
    /// The diagnostics of each comparison in condition `nodes` (of scope
    /// `scope` of template `t`) of one value with a list, at the list.
    pub(super) fn say_one_value_against_a_list(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        compare: Compare,
    ) {
        let (spelled, refs) = self.spelled(nodes);
        if refs.is_empty() {
            return;
        }
        let tree = Clause::parse(&spelled);
        let mut found = Vec::new();
        leaves(&tree, false, &[], &mut found);
        for leaf in found {
            let Some(against) = self.against_a_list(t, scope, leaf.text, &refs) else {
                continue;
            };
            // Part of the credit: what is said is of the credit the award
            // can earn, beside what else can earn it.
            let part = compare.partial
                && !against.ordered
                && matches!(against.count, Count::Exactly(2..) | Count::NeverOne);
            if part && (leaf.negated || against.unequal) {
                continue;
            }
            let more = part
                && ((leaf.beside.iter()).any(|c| self.can_hold(t, scope, c, &refs))
                    || self.another_award_gives_all(t, scope, nodes));
            self.say_against(&against, compare.partial, more);
        }
    }

    /// The comparison `leaf` is, where it is one value with a list.
    fn against_a_list(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        leaf: &str,
        refs: &[NodeId],
    ) -> Option<Against> {
        let (l, r, ordered, unequal) = match split_equality(leaf) {
            Some((l, r, unequal)) => (l, r, false, unequal),
            None => split_order(leaf).map(|(l, r)| (l, r, true, false))?,
        };
        let lists = [
            self.list_side(t, scope, &l, refs),
            self.list_side(t, scope, &r, refs),
        ];
        let (node, count, other) = match lists {
            [Some((n, c)), None] => (n, c, r),
            [None, Some((n, c))] => (n, c, l),
            _ => return None,
        };
        // The other side is surely one value: a written number, or a
        // reference to an input of one value or a number or boolean.
        let input = match lone(&other) {
            Some(k) => self.one_value_named(t, scope, refs[k])?,
            None if !other.contains('\u{0}') && other.trim().parse::<f64>().is_ok() => false,
            None => return None,
        };
        Some(Against {
            node,
            count,
            ordered,
            unequal,
            input,
        })
    }

    /// Whether condition `c` can hold whole, by the lists compared with
    /// one value in it.
    fn can_hold(&mut self, t: TemplateId, scope: ElemId, c: &Clause, refs: &[NodeId]) -> bool {
        match c {
            Clause::Or(cs) => cs.iter().any(|c| self.can_hold(t, scope, c, refs)),
            Clause::And(cs) => cs.iter().all(|c| self.can_hold(t, scope, c, refs)),
            Clause::Not(_) => true,
            Clause::Leaf(leaf) => {
                (self.against_a_list(t, scope, leaf, refs)).is_none_or(|against| against.can_hold())
            }
        }
    }

    /// Whether an award of the answer condition `nodes` is in, other than
    /// its own, can give full credit: its `credit` isn't written below 1,
    /// and its condition can hold whole.
    fn another_award_gives_all(&mut self, t: TemplateId, scope: ElemId, nodes: &[NodeId]) -> bool {
        let d = self.rd.dast;
        let Some(&first) = nodes.first() else {
            return false;
        };
        let holder = |n: NodeId| {
            NodeId::below(d.len())
                .find(|&p| d.kind(p) == NodeKind::Element && d.children(p).contains(&n))
        };
        let (mut at, mut own) = (first, None);
        let answer = loop {
            let Some(p) = holder(at) else {
                return false;
            };
            match d.str(p) {
                "award" => own = own.or(Some(p)),
                "answer" => break p,
                _ => {}
            }
            at = p;
        };
        let mut todo = vec![answer];
        while let Some(n) = todo.pop() {
            for &c in d.children(n) {
                if d.kind(c) != NodeKind::Element || d.str(c) == "answer" {
                    continue;
                }
                if d.str(c) != "award" {
                    todo.push(c);
                } else if Some(c) != own && self.gives_all(t, scope, c) {
                    return true;
                }
            }
        }
        false
    }

    /// Whether `award` can give full credit, by what is written.
    fn gives_all(&mut self, t: TemplateId, scope: ElemId, award: NodeId) -> bool {
        let d = self.rd.dast;
        let credit = (d.attr_peek(award, "credit"))
            .and_then(|a| self.rd.attr_text(a))
            .and_then(|s| s.trim().parse::<f64>().ok());
        if credit.is_some_and(|credit| credit < 1.0) {
            return false;
        }
        let when = (d.children(award).iter().copied())
            .find(|&c| d.kind(c) == NodeKind::Element && d.str(c) == "when");
        let Some(when) = when else {
            return true;
        };
        let (spelled, refs) = self.spelled(d.children(when));
        self.can_hold(t, scope, &Clause::parse(&spelled), &refs)
    }

    /// The list side `s` of a comparison is, alone: the node it is written
    /// at and how many items it holds. None where it is no list.
    fn list_side(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        s: &str,
        refs: &[NodeId],
    ) -> Option<(NodeId, Count)> {
        let n = refs[lone(s)?];
        let d = self.rd.dast;
        if d.kind(n) == NodeKind::Element {
            if d.str(n) != "list" {
                return None;
            }
            return Some((n, self.written_count(t, scope, n)));
        }
        if d.kind(n) != NodeKind::Macro || self.chosen_texts(t, scope, n).is_some() {
            return None;
        }
        // A count not known here may still be fixed at load (a selection
        // of `numToSelect` items): not said to change (#5720), but where
        // what a reader enters decides it.
        match self.list_side_of(t, scope, n)? {
            Count::MayBeOne if !self.length_from_a_reader(t, scope, n) => None,
            count => Some((n, count)),
        }
    }

    /// Whether reference `n` names a `<sequence>` whose `length` reads what
    /// a reader enters.
    fn length_from_a_reader(&self, t: TemplateId, scope: ElemId, n: NodeId) -> bool {
        let d = self.rd.dast;
        self.plain_reference(t, scope, n)
            .filter(|&(_, named)| d.kind(named) == NodeKind::Element && d.str(named) == "sequence")
            .and_then(|(_, named)| d.attr_peek(named, "length"))
            .is_some_and(|a| self.rd.reads_an_input(t, scope, d.attr_children(a)))
    }

    /// How many items the list reference `n` names holds; None where it
    /// names no list.
    fn list_side_of(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> Option<Count> {
        if self.one_value_named(t, scope, n).is_some() {
            return None;
        }
        let p = (self.rd)
            .plan_value_ref(&mut self.ar, t, scope, n, "a condition")
            .ok()?;
        let list = self.rd.names_a_list(&self.ar, t, p)
            || self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::List)
            // A sequence whose count isn't written has no type here.
            || self.length_from_a_reader(t, scope, n);
        if !list {
            return None;
        }
        Some(match self.static_entries(t, p) {
            Some(k) => Count::Exactly(k),
            None => Count::MayBeOne,
        })
    }

    /// How many items `<list>` `n`, written in a condition, holds: its
    /// words, and each list or sequence in it, by what is written.
    fn written_count(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> Count {
        let d = self.rd.dast;
        let mut least = 0usize;
        let mut changes = false;
        for &c in d.children(n).to_vec().iter() {
            match d.kind(c) {
                NodeKind::Text => {
                    let mut depth = 0i32;
                    let mut in_word = false;
                    for ch in d.str(c).chars() {
                        match ch {
                            '(' | '[' | '{' => {
                                depth += 1;
                                if !in_word {
                                    least += 1;
                                    in_word = true;
                                }
                            }
                            ')' | ']' | '}' => depth -= 1,
                            ',' if depth == 0 => in_word = false,
                            c if c.is_whitespace() && depth == 0 => in_word = false,
                            _ if !in_word => {
                                least += 1;
                                in_word = true;
                            }
                            _ => {}
                        }
                    }
                }
                NodeKind::Element if d.str(c) == "sequence" => {
                    let length = (d.attr_peek(c, "length"))
                        .and_then(|a| self.rd.attr_text(a))
                        .and_then(|s| s.trim().parse::<usize>().ok());
                    match length {
                        Some(k) => least += k,
                        None => changes = true,
                    }
                }
                NodeKind::Element => match self.written_count(t, scope, c) {
                    Count::Exactly(k) if d.str(c) == "list" => least += k,
                    Count::Exactly(_) | Count::NeverOne => least += 1,
                    Count::MayBeOne => changes = true,
                },
                // A reference is one item, unless it names a list.
                NodeKind::Macro => match self.list_side_of(t, scope, c) {
                    Some(Count::Exactly(k)) => least += k,
                    Some(_) => changes = true,
                    None => least += 1,
                },
                _ => {}
            }
        }
        match (changes, least) {
            (false, k) => Count::Exactly(k),
            (true, k) if k >= 2 => Count::NeverOne,
            (true, _) => Count::MayBeOne,
        }
    }

    /// Whether reference `n` names, whole, a component that is surely one
    /// value: an input of one value, a number, an integer or a boolean.
    /// Some(true) for a `<mathInput>`, which `<mathInput list>` would make
    /// a list; None for anything else.
    fn one_value_named(&self, t: TemplateId, scope: ElemId, n: NodeId) -> Option<bool> {
        use crate::components::ComponentType as C;
        let d = self.rd.dast;
        if d.kind(n) != NodeKind::Macro {
            return None;
        }
        let &[name] = d.macro_path(n) else {
            return None;
        };
        let Ok(Some((hops, e))) = self.rd.lookup(t, scope, name) else {
            return None;
        };
        let row = self.rd.referent_row(self.rd.template_up(t, hops), e);
        if d.attr_peek(row.node, "list").is_some() {
            return None;
        }
        match row.component_type {
            C::MathInput => Some(true),
            C::NumberInput | C::BooleanInput | C::Number | C::Integer | C::Boolean => Some(false),
            _ => None,
        }
    }

    /// The diagnostic at list `node` holding `count` items, compared with
    /// one value (or ordered against it): see the module's table.
    /// With `more`, something beside it can give full credit.
    fn say_against(&mut self, against: &Against, partial: bool, more: bool) {
        let &Against {
            node,
            count,
            ordered,
            input,
            ..
        } = against;
        let d = self.rd.dast;
        let what = match d.kind(node) {
            NodeKind::Element => format!("<{}>", d.str(node)),
            _ => format!("${}", d.macro_display(node)),
        };
        let suggest = match input {
            true => " To compare a list entered, write `<mathInput list>`.",
            false => "",
        };
        let (kind, code, message) = match count {
            Count::Exactly(1) => return,
            Count::MayBeOne => (
                Kind::Info,
                "cells-list-may-be-one",
                format!(
                    "`{what}` holds a number of values that can change: one value is {} it only while it holds one.",
                    if ordered {
                        "ordered against"
                    } else {
                        "equal to"
                    }
                ),
            ),
            Count::Exactly(0) => (
                Kind::Error,
                "cells-list-never-equal",
                format!(
                    "`{what}` is written with no items, so one value is never {} it.",
                    if ordered {
                        "ordered against"
                    } else {
                        "equal to"
                    }
                ),
            ),
            _ if ordered => (
                Kind::Error,
                "cells-list-never-equal",
                format!("`{what}` holds several values: one value can't be ordered against it."),
            ),
            _ if partial => (
                if more { Kind::Info } else { Kind::Warning },
                "cells-list-part-of-the-credit",
                format!(
                    "`{what}` holds several values, compared with one: with `matchPartial` it can earn part of the credit, never all of it.{suggest}"
                ),
            ),
            _ => (
                Kind::Error,
                "cells-list-never-equal",
                format!(
                    "`{what}` holds several values, and one value is never equal to it.{suggest}"
                ),
            ),
        };
        let mut d = Diagnostic::warning(code, Some(node), message);
        d.kind = kind;
        let compare = if ordered { "ordered" } else { "equal" };
        let held = if count == Count::Exactly(0) {
            "none"
        } else {
            "several"
        };
        d.args = crate::diagnostics::texts(vec![
            ("list", what),
            ("compare", compare.to_string()),
            ("held", held.to_string()),
            ("suggestInput", input.to_string()),
        ]);
        self.ar.report(d);
    }
}
