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
//!   with `matchPartial`: part of the credit, never all of it);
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

/// The leaf comparisons of `c`.
fn leaves<'c>(c: &'c Clause, out: &mut Vec<&'c str>) {
    match c {
        Clause::Or(cs) | Clause::And(cs) => cs.iter().for_each(|c| leaves(c, out)),
        Clause::Not(c) => leaves(c, out),
        Clause::Leaf(s) => out.push(s),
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
        leaves(&tree, &mut found);
        for leaf in found {
            let (l, r, ordered) = match split_equality(leaf) {
                Some((l, r, _)) => (l, r, false),
                None => match split_order(leaf) {
                    Some((l, r)) => (l, r, true),
                    None => continue,
                },
            };
            let lists = [
                self.list_side(t, scope, &l, &refs),
                self.list_side(t, scope, &r, &refs),
            ];
            let (node, count, other) = match lists {
                [Some((n, c)), None] => (n, c, r),
                [None, Some((n, c))] => (n, c, l),
                _ => continue,
            };
            // The other side is surely one value: a written number, or a
            // reference to an input of one value or a number or boolean.
            let one = match lone(&other) {
                Some(k) => self.one_value_named(t, scope, refs[k]),
                None if !other.contains('\u{0}') && other.trim().parse::<f64>().is_ok() => {
                    Some(false)
                }
                None => None,
            };
            let Some(input) = one else {
                continue;
            };
            // With `matchPartial`, whether it is a warning or an info turns
            // on the other awards (LISTS-1.7's table): not said here yet.
            if compare.partial && !ordered {
                continue;
            }
            self.say_against(node, count, ordered, compare.partial, input);
        }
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
        // of `numToSelect` items): not said to change (#5720).
        match self.list_side_of(t, scope, n)? {
            Count::MayBeOne => None,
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
    fn say_against(
        &mut self,
        node: NodeId,
        count: Count,
        ordered: bool,
        partial: bool,
        input: bool,
    ) {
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
                Kind::Warning,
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
