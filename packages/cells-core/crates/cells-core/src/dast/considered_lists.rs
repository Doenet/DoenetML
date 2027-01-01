//! What a `<considerAsResponses>` holds that is a list but no list tag: a
//! `<collect>`, a `<select>` of several or a repeat of values, or points an object is placed by
//! (`$ls.endpoints`). Each is one response holding the list
//! (answer.consider-as-responses, #3412), read as a `<list>` of it written
//! there would be, which is what [`super::Dast::with_shown_items`] writes.

use super::{Dast, NodeId, NodeKind};
use crate::components::ComponentType;

impl Dast {
    /// Each child of a `<considerAsResponses>` that is such a list, with its
    /// parent and the `type` of the `<list>` that reads it, none where the
    /// list is told from what it holds.
    pub(super) fn considered_lists(&self) -> Vec<(NodeId, NodeId, Option<&'static str>)> {
        let mut considered = self
            .elements()
            .filter(|&n| self.str(n) == "considerAsResponses")
            .peekable();
        if considered.peek().is_none() {
            return Vec::new();
        }
        let named = self.named_elements();
        considered
            .flat_map(|n| self.children(n).iter().map(move |&k| (n, k)))
            .filter(|&(n, k)| !self.is_own_repeat(n, k, &named))
            .filter_map(|(n, k)| Some((n, k, self.considered_list(k, &named)?)))
            .collect()
    }

    /// Whether `k`, a child of the `<considerAsResponses>` `n`, names a
    /// repeat of the same answer that holds inputs: each of them is a
    /// response of its own (ANSWERS-1.2).
    fn is_own_repeat(&self, n: NodeId, k: NodeId, named: &[(&str, NodeId)]) -> bool {
        self.kind(k) == NodeKind::Macro
            && self.one_named(k, named).is_some_and(|x| {
                let holds_input = self.children(x).iter().any(|&c| {
                    self.kind(c) == NodeKind::Element
                        && ComponentType::from_tag(self.str(c)).is_some_and(ComponentType::is_input)
                });
                holds_input
                    && self.elements().any(|a| {
                        self.str(a) == "answer"
                            && self.children(a).contains(&n)
                            && self.children(a).contains(&x)
                    })
            })
    }

    /// The `type` of the list that `k`, a child of a
    /// `<considerAsResponses>`, is read as; None where it is read as it is.
    fn considered_list(&self, k: NodeId, named: &[(&str, NodeId)]) -> Option<Option<&'static str>> {
        match self.kind(k) {
            NodeKind::Element if self.str(k) == "collect" => self.gathered(k).map(Some),
            NodeKind::Macro if !self.is_function_macro(k) => {
                if let Some(x) = self.one_named(k, named) {
                    return self.gathered(x).map(Some);
                }
                let &[of, prop] = self.macro_path(k) else {
                    return None;
                };
                if self.macro_has_index(k) {
                    return None;
                }
                let of = self.strings.get(of).trim();
                let mut those = named.iter().filter(|(x, _)| *x == of);
                let (Some(&(_, x)), None) = (those.next(), those.next()) else {
                    return None;
                };
                match (self.str(x), self.strings.get(prop).trim()) {
                    ("line", "points") | ("lineSegment", "endpoints") => Some(None),
                    ("regularPolygon", "vertices") => Some(Some("math")),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The type of the values `<collect>`, `<select>`, `<sort>`,
    /// `<shuffle>` or repeat `x` gives, one each: a
    /// `<list>` of that type reads them. None for anything else, and for a
    /// repeat whose template holds several components.
    fn gathered(&self, x: NodeId) -> Option<&'static str> {
        match self.str(x) {
            // Of the type it gathers.
            "collect" => {
                let tag = self.attr_children(self.attr_peek(x, "componentType")?);
                let &[tag] = tag else {
                    return None;
                };
                item_type(ComponentType::from_tag(self.str(tag).trim())?.tag())
            }
            // One that may pick several: its options' type.
            "select" => {
                self.attr_peek(x, "numToSelect")?;
                let mut types = (self.children(x).iter())
                    .filter(|&&k| self.kind(k) == NodeKind::Element)
                    .map(|&k| self.one_held(k));
                let first = types.next()??;
                types.all(|ty| ty == Some(first)).then_some(first)
            }
            "repeat" | "repeatForSequence" => self.one_held(x),
            // Of its `type`, else its items': maths, where they are text.
            "sort" | "shuffle" => {
                if self.attr_peek(x, "type").is_some() {
                    return item_type(self.word(x, "type")?);
                }
                let mut types = (self.children(x).iter())
                    .filter(|&&k| !self.is_space(k))
                    .map(|&k| match self.kind(k) {
                        NodeKind::Text => Some("math"),
                        NodeKind::Element => item_type(self.str(k)),
                        _ => None,
                    });
                let first = types.next()??;
                types.all(|ty| ty == Some(first)).then_some(first)
            }
            _ => None,
        }
    }

    /// The type of the one value that `x`, a repeat or an `<option>`, holds.
    fn one_held(&self, x: NodeId) -> Option<&'static str> {
        let mut held = self.children(x).iter().filter(|&&k| {
            !self.is_space(k) && self.kind(k) != NodeKind::Other && self.str(k) != "_repeatSetup"
        });
        let (Some(&one), None) = (held.next(), held.next()) else {
            return None;
        };
        (self.kind(one) == NodeKind::Element)
            .then(|| item_type(self.str(one)))
            .flatten()
    }
}

/// The `type` of a list of `tag`s read as values.
fn item_type(tag: &str) -> Option<&'static str> {
    Some(match tag {
        "math" | "number" | "integer" | "point" | "vector" | "mathInput" => "math",
        "text" | "textInput" => "text",
        "boolean" | "booleanInput" => "boolean",
        _ => return None,
    })
}
