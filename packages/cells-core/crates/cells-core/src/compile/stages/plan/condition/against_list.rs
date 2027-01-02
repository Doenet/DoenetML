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
//!   with `matchPartial`: part of the credit, never all of it), which is an
//!   info where another part of an `or`, or another award, can give full
//!   credit;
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

/// A comparison of one value with a list, or its ordering against it.
struct Against {
    /// Where the list is written.
    list: NodeId,
    count: Count,
    ordered: bool,
    /// Compared with `!=`.
    unequal: bool,
    /// The one value is a `<mathInput>`.
    input: bool,
}

impl Against {
    /// Whether it can hold in full, not in part.
    fn can_hold(&self) -> bool {
        self.unequal || matches!(self.count, Count::Exactly(1) | Count::MayBeOne)
    }
}

/// Where in a condition a comparison is: what part of the credit it can
/// earn means there.
#[derive(Clone, Copy)]
struct Within {
    /// Under a `not`.
    negated: bool,
    /// What else can give full credit: another part of an `or`, or another
    /// award.
    beside: bool,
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
        let within = Within {
            negated: false,
            beside: compare.beside_full,
        };
        let tree = Clause::parse(&spelled);
        self.say_in_clause((t, scope), &tree, &refs, compare.partial, within);
    }

    fn say_in_clause(
        &mut self,
        at: (TemplateId, ElemId),
        clause: &Clause,
        refs: &[NodeId],
        partial: bool,
        within: Within,
    ) {
        match clause {
            Clause::Or(parts) => {
                let full: Vec<bool> = (parts.iter())
                    .map(|c| partial && self.clause_can_hold(at, c, refs))
                    .collect();
                for (k, part) in parts.iter().enumerate() {
                    let other = (full.iter().enumerate()).any(|(j, &full)| full && j != k);
                    let beside = within.beside || other;
                    self.say_in_clause(at, part, refs, partial, Within { beside, ..within });
                }
            }
            Clause::And(parts) => {
                for part in parts {
                    self.say_in_clause(at, part, refs, partial, within);
                }
            }
            Clause::Not(part) => {
                let negated = true;
                self.say_in_clause(at, part, refs, partial, Within { negated, ..within });
            }
            Clause::Leaf(leaf) => {
                if let Some(found) = self.against(at, leaf, refs) {
                    self.say_against(&found, partial, within);
                }
            }
        }
    }

    /// Whether a condition's `clause` can hold in full, by the comparisons
    /// of one value with a list in it.
    fn clause_can_hold(
        &mut self,
        at: (TemplateId, ElemId),
        clause: &Clause,
        refs: &[NodeId],
    ) -> bool {
        match clause {
            Clause::Or(parts) => (parts.iter()).any(|c| self.clause_can_hold(at, c, refs)),
            Clause::And(parts) => (parts.iter()).all(|c| self.clause_can_hold(at, c, refs)),
            Clause::Not(_) => true,
            Clause::Leaf(leaf) => (self.against(at, leaf, refs)).is_none_or(|a| a.can_hold()),
        }
    }

    /// Whether condition `nodes`, another award's, can hold in full. What
    /// reading it alone reports is dropped: it is said where it is planned.
    pub(in crate::compile::stages::plan) fn condition_can_hold(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> bool {
        let (spelled, refs) = self.spelled(nodes);
        let (said, unnamed) = (self.ar.warnings.len(), self.ar.naming_nothing.clone());
        let planned = self.ar.refs.len();
        let holds = self.clause_can_hold((t, scope), &Clause::parse(&spelled), &refs);
        self.ar.truncate_refs(planned);
        self.ar.warnings.truncate(said);
        self.ar.naming_nothing = unnamed;
        holds
    }

    /// The comparison `leaf` is of one value with a list, if it is one.
    fn against(
        &mut self,
        (t, scope): (TemplateId, ElemId),
        leaf: &str,
        refs: &[NodeId],
    ) -> Option<Against> {
        let (l, r, ordered, unequal) = match split_equality(leaf) {
            Some((l, r, unequal)) => (l, r, false, unequal),
            None => {
                let (l, r) = split_order(leaf)?;
                (l, r, true, false)
            }
        };
        let lists = [
            self.list_side(t, scope, &l, refs),
            self.list_side(t, scope, &r, refs),
        ];
        let (list, count, other) = match lists {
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
            list,
            count,
            ordered,
            unequal,
            input,
        })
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
            return match self.written_count(t, scope, n) {
                // What a repeat in it makes is fixed where no input is read.
                Count::MayBeOne
                    if self.repeats_in(n) && !self.rd.reads_an_input(t, scope, &[n]) =>
                {
                    None
                }
                count => Some((n, count)),
            };
        }
        if d.kind(n) != NodeKind::Macro || self.chosen_texts(t, scope, n).is_some() {
            return None;
        }
        // A count not known here may still be fixed at load (a selection
        // of `numToSelect` items): said to change only where what it is
        // made of reads an input (#5720).
        match self.list_side_of(t, scope, n)? {
            // Nor a property's (`$ci.selectedIndices`, one or none of a
            // choice input of one choice): only a component's own items.
            Count::MayBeOne
                if !self.rd.reads_an_input(t, scope, &[n])
                    || self.plain_reference(t, scope, n).is_none() =>
            {
                None
            }
            count => Some((n, count)),
        }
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
            || self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::List);
        if !list && !self.names_a_sequence(t, p) {
            return None;
        }
        if let Some(k) = self.static_entries(t, p) {
            return Some(Count::Exactly(k));
        }
        // By what is written in it, where that is all it holds.
        let written = (self.rd.static_target(&self.ar, t, p)).map(|(rt, e)| {
            let row = self.rd.referent_row(rt, e);
            (rt, row.name_scope, row.node)
        });
        Some(match written {
            Some((rt, scope, node)) if node != NodeId::NONE => match self.rd.dast.str(node) {
                "sequence" => self.sequence_count(rt, scope, node),
                "list" if self.written_count(rt, scope, node) == Count::NeverOne => Count::NeverOne,
                _ => Count::MayBeOne,
            },
            _ => Count::MayBeOne,
        })
    }

    /// How many items award content `nodes`, a list, holds; several where
    /// what is written doesn't say.
    fn content_count(&mut self, t: TemplateId, scope: ElemId, nodes: &[NodeId]) -> Count {
        let d = self.rd.dast;
        let kept: Vec<NodeId> = (nodes.iter().copied())
            .filter(|&n| !self.rd.is_blank(n))
            .collect();
        let &[n] = &kept[..] else {
            return Count::NeverOne;
        };
        match d.kind(n) {
            NodeKind::Element if d.str(n) == "list" && self.items_told(t, scope, n) => {
                self.written_count(t, scope, n)
            }
            NodeKind::Element if d.str(n) == "sequence" => match self.sequence_count(t, scope, n) {
                Count::MayBeOne if !self.rd.reads_an_input(t, scope, &[n]) => Count::NeverOne,
                count => count,
            },
            NodeKind::Macro => match self.list_side(t, scope, "\u{0}0\u{0}", &[n]) {
                Some((_, count)) => count,
                None => Count::NeverOne,
            },
            _ => Count::NeverOne,
        }
    }

    /// Whether each item written in `<list>` `n` is one value or a list
    /// whose items [`Self::written_count`] counts.
    fn items_told(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> bool {
        let d = self.rd.dast;
        let copied = ["extend", "copy"]
            .iter()
            .any(|a| d.attr_peek(n, a).is_some());
        !copied
            && d.children(n).to_vec().into_iter().all(|c| match d.kind(c) {
                NodeKind::Element => match d.str(c) {
                    "math" | "number" | "integer" | "point" | "vector" | "sequence" => true,
                    "list" => self.items_told(t, scope, c),
                    _ => false,
                },
                NodeKind::Macro => {
                    self.list_side_of(t, scope, c).is_some()
                        || (self.rd)
                            .plan_value_ref(&mut self.ar, t, scope, c, "a condition")
                            .is_ok_and(|p| {
                                !self.rd.names_several_whole(&self.ar, t, p)
                                    && !self.rd.names_a_collect(&self.ar, t, p)
                            })
                }
                _ => true,
            })
    }

    /// Whether award content `nodes`, a list, can equal one value.
    pub(in crate::compile::stages::plan) fn content_can_hold(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> bool {
        matches!(
            self.content_count(t, scope, nodes),
            Count::Exactly(1) | Count::MayBeOne
        )
    }

    /// What is said at `at`, an award (or an answer) whose content `nodes`
    /// is a list compared with a plain input, where that isn't an error
    /// (ANSWERS-1.8). False where it is one, not said here.
    pub(in crate::compile::stages::plan) fn say_plain_input_against(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        at: NodeId,
        nodes: &[NodeId],
        partial: bool,
        beside: bool,
    ) -> bool {
        let found = Against {
            list: at,
            count: self.content_count(t, scope, nodes),
            ordered: false,
            unequal: false,
            input: true,
        };
        let several = !found.can_hold();
        if several && (!partial || found.count == Count::Exactly(0)) {
            return false;
        }
        let negated = false;
        self.say_against(&found, partial, Within { negated, beside });
        true
    }

    /// How many items `<sequence>` `n` gives: its `length`, where that is a
    /// number, or none while something else it reads is no value. One not
    /// known may be one.
    fn sequence_count(&self, t: TemplateId, scope: ElemId, n: NodeId) -> Count {
        let d = self.rd.dast;
        let length = (d.attr_peek(n, "length"))
            .and_then(|a| self.rd.attr_text(a))
            .and_then(|s| s.trim().parse::<usize>().ok());
        let changes = self.rd.reads_an_input(t, scope, &[n]);
        match length {
            Some(k) if !changes => Count::Exactly(k),
            Some(k) if k > 1 => Count::NeverOne,
            _ => Count::MayBeOne,
        }
    }

    /// Whether reference `p` names a `<sequence>` whole.
    fn names_a_sequence(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && (self.rd.static_target(&self.ar, t, p)).is_some_and(|(rt, e)| {
                let node = self.rd.referent_row(rt, e).node;
                node != NodeId::NONE && self.rd.dast.str(node) == "sequence"
            })
    }

    /// [`Self::count_written`] of `n`; one that is being counted already
    /// (what it holds names it, a cycle that is told elsewhere) may be one.
    fn written_count(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> Count {
        if self.lists_counted.contains(&n) {
            return Count::MayBeOne;
        }
        self.lists_counted.push(n);
        let count = self.count_written(t, scope, n);
        self.lists_counted.pop();
        count
    }

    /// Whether a repeat is written directly in `n`.
    fn repeats_in(&self, n: NodeId) -> bool {
        let d = self.rd.dast;
        d.children(n).iter().any(|&c| {
            d.kind(c) == NodeKind::Element && matches!(d.str(c), "repeat" | "repeatForSequence")
        })
    }

    /// How many items `<list>` `n`, written in a condition, holds: its
    /// words, and each list or sequence in it, by what is written.
    fn count_written(&mut self, t: TemplateId, scope: ElemId, n: NodeId) -> Count {
        let d = self.rd.dast;
        // One with a repeat holds what its iterations do: what is written in
        // the repeat names the iteration's value, and is read there alone.
        if self.repeats_in(n)
            && let Ok(p) = (self.rd).plan_value_ref(&mut self.ar, t, scope, n, "a condition")
            && let Some(k) = self.static_entries(t, p)
        {
            return Count::Exactly(k);
        }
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
                NodeKind::Element if matches!(d.str(c), "repeat" | "repeatForSequence") => {
                    changes = true;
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
        let Ok(Some((hops, e))) = self.rd.lookup_in_doc(t, scope, name, d.source_doc(n), n) else {
            return None;
        };
        let rt = self.rd.template_up(t, hops);
        if self.rd.is_list_input(&self.ar, rt, e) {
            return None;
        }
        let row = self.rd.referent_row(rt, e);
        match row.component_type {
            C::MathInput => Some(true),
            C::NumberInput | C::BooleanInput | C::Number | C::Integer | C::Boolean => Some(false),
            _ => None,
        }
    }

    /// The diagnostic at list `node` holding `count` items, compared with
    /// one value (or ordered against it): see the module's table.
    fn say_against(&mut self, found: &Against, partial: bool, within: Within) {
        let &Against {
            list: node,
            count,
            ordered,
            unequal,
            input,
        } = found;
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
            // About the credit it can earn: what it is under `not`, or with
            // `!=`, isn't a part of any.
            _ if partial && (unequal || within.negated) => return,
            _ if partial => (
                if within.beside {
                    Kind::Info
                } else {
                    Kind::Warning
                },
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
