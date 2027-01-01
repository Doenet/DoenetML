//! A setting read as written, given by a reference to what never changes.
//! Some attributes are read as their text wherever they are read
//! (`createVectors`, `height`), so that a reference in one is refused. One
//! whole reference to a `<boolean>`, a `<number>` or a `<text>` that holds a
//! constant, which no reader and no action can change, is written as what it
//! holds, and every reader has it (ATTRIBUTES-1.2). Any other reference
//! stays as it is written.

use std::collections::HashSet;

use super::{AttrId, Dast, NodeId, NodeKind, same_attr};
use crate::compile::api::ValueKind;
use crate::components::derived::drawn_as_written;
use crate::components::{AttrKind, ComponentType, VariantDecl};

/// The attributes a reference may not give, whatever it names: those of
/// TYPES-2.5, and the others ATTRIBUTES-1.2 lists as written literally.
const WRITTEN_LITERALLY: &[&str] = &[
    "componentType",
    "columnTypes",
    "sortByProp",
    "selectMultiple",
    "list",
    "format",
    "splitSymbols",
    "functionSymbols",
    "parseScientificNotation",
    "unionFromU",
    "additionalFunctionNames",
    "removedFunctionNames",
    "resetFunctionNames",
    "inline",
    "shuffleOrder",
    // Names, not values.
    "name",
    "valueName",
    "indexName",
    "prop",
];

/// The tags whose `type` is a word of their own, not the type of what they
/// hold (TYPES-2.5): a kind of chart, a distribution, a part of a math.
const OWN_TYPE: &[&str] = &[
    "chart",
    "extractMath",
    "sampleMultivariateRandomNumber",
    "sampleRandomNumbers",
    "selectRandomNumbers",
];

/// Settings a planner reads as their text with no [`AttrKind`] that says so,
/// and the kind of value each takes: on every tag, or on those named.
const BY_HAND: &[(&str, ValueKind, &[&str])] = &[
    ("handGraded", ValueKind::Boolean, &[]),
    ("disableAfterCorrect", ValueKind::Boolean, &[]),
    ("colorInputsSeparately", ValueKind::Boolean, &[]),
    ("postponeRendering", ValueKind::Boolean, &[]),
    ("variantDeterminesSeed", ValueKind::Boolean, &[]),
    (
        "decorative",
        ValueKind::Boolean,
        &["graph", "image", "chart"],
    ),
    ("identicalAxisScales", ValueKind::Boolean, &[]),
    ("shuffle", ValueKind::Boolean, &["parsons"]),
    (
        "numSignErrorsMatched",
        ValueKind::Number,
        &["answer", "when"],
    ),
    (
        "numPeriodicSetMatchesRequired",
        ValueKind::Number,
        &["answer", "when"],
    ),
    ("creditByAttempt", ValueKind::Number, &[]),
    ("defaultEntry", ValueKind::Number, &["matrixInput"]),
    ("boundaryValues", ValueKind::Number, &[]),
    ("rotationHandleVertices", ValueKind::Number, &[]),
    ("minWidth", ValueKind::Number, &["mathInput"]),
    ("numRows", ValueKind::Number, &["matrix"]),
    ("numColumns", ValueKind::Number, &["matrix"]),
    (
        "width",
        ValueKind::Number,
        &["slider", "spreadsheet", "codeEditor"],
    ),
    (
        "height",
        ValueKind::Number,
        &["slider", "spreadsheet", "codeEditor"],
    ),
    (
        "from",
        ValueKind::Number,
        &["selectRandomNumbers", "sampleRandomNumbers"],
    ),
    ("code", ValueKind::Text, &["feedbackDefinition"]),
    ("text", ValueKind::Text, &["feedbackDefinition"]),
    ("renderer", ValueKind::Text, &["graph"]),
    ("type", ValueKind::Text, &["chart"]),
];

/// The kind of value `attr` of a `<tag>` takes, where [`BY_HAND`] has it.
fn by_hand(tag: &str, attr: &str) -> Option<ValueKind> {
    (BY_HAND.iter())
        .find(|(a, _, tags)| same_attr(a, attr) && (tags.is_empty() || tags.contains(&tag)))
        .map(|&(_, kind, _)| kind)
}

/// What a fixed value is written as.
enum Fixed {
    Truth(bool),
    Number(String),
    Text(String),
}

/// Whether attribute `attr` of a `<tag>` is read as its text alone.
fn is_read_as_text(tag: &str, attr: &str) -> bool {
    !(WRITTEN_LITERALLY.iter()).any(|w| same_attr(w, attr))
        && (!same_attr("type", attr) || OWN_TYPE.contains(&tag))
        && (by_hand(tag, attr).is_some()
            || ComponentType::from_tag(tag).is_some_and(|ty| {
                (ty.def().attributes.iter()).any(|a| same_attr(a.name, attr) && of_text(a.kind))
                    || drawn_as_written(ty, attr)
            }))
}

/// Whether an attribute of kind `kind` is read as its text alone.
fn of_text(kind: AttrKind) -> bool {
    matches!(
        kind,
        AttrKind::Bool { .. }
            | AttrKind::On
            | AttrKind::LiteralFlag
            | AttrKind::Number { .. }
            | AttrKind::Literal { .. }
            | AttrKind::Text
            | AttrKind::Choice(_)
    )
}

impl Dast {
    /// Writes each setting read as written that is one reference to what
    /// never changes as what that holds. Run once, at load.
    pub(super) fn settle_fixed_settings(&mut self) {
        let mut found = Vec::new();
        for n in NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element) {
            for a in self.attrs(n) {
                if let &[m] = self.attr_children(a)
                    && self.kind(m) == NodeKind::Macro
                    && self.macro_path(m).len() == 1
                    && !self.macro_has_index(m)
                    && is_read_as_text(self.str(n), self.attr_name(a))
                {
                    found.push((n, a, m));
                }
            }
        }
        if found.is_empty() {
            return;
        }
        let names = crate::compile::Names::default();
        let parents = self.parents();
        let changed = self.elements_changed();
        let settled: Vec<(AttrId, NodeId, String)> = (found.into_iter())
            .filter_map(|(n, a, m)| {
                let to = names.only(self, self.strings.get(self.macro_path(m)[0]))?;
                if changed.contains(&to) || !self.seen_from(&parents, to, n) {
                    return None;
                }
                let says = self.fixed_value(to)?;
                let written = written_for(self.str(n), self.attr_name(a), says)?;
                Some((a, m, written))
            })
            .collect();
        if settled.is_empty() {
            return;
        }
        let mut w = super::DastWriter::resume(std::mem::take(self));
        let mut made = Vec::with_capacity(settled.len());
        for (a, m, value) in settled {
            let was = w.intern(&format!(
                "${}",
                w.dast.macro_written(m).trim_start_matches('$')
            ));
            let value = w.intern(&value);
            let text = w.leaf(NodeKind::Text, value);
            let d = &mut w.dast;
            d.attr_c_start[a.index()] = d.children.len() as u32;
            d.attr_c_count[a.index()] = 1;
            d.children.push(text);
            made.push((text, was));
        }
        *self = w.dast;
        self.rare_mut().settled.extend(made);
    }

    /// Each element's parent.
    fn parents(&self) -> Vec<NodeId> {
        let mut parents = vec![NodeId::NONE; self.len()];
        for n in NodeId::below(self.len()) {
            for &k in self.children(n) {
                parents[k.index()] = n;
            }
        }
        parents
    }

    /// Whether `to` is one component of the document that `from` may name:
    /// each element `to` is in also holds `from`, or only lays out what it
    /// holds, never repeating it, choosing it or giving it another value.
    fn seen_from(&self, parents: &[NodeId], to: NodeId, from: NodeId) -> bool {
        let up = |n: NodeId| {
            std::iter::successors(Some(parents[n.index()]), |&p| {
                (p != NodeId::NONE).then(|| parents[p.index()])
            })
            .take_while(|&p| p != NodeId::NONE)
        };
        let holds: HashSet<NodeId> = up(from).collect();
        self.source_doc(to) == self.source_doc(from)
            && up(to).all(|p| {
                holds.contains(&p)
                    || self.copy_kind(p).is_none()
                        && (matches!(
                            self.str(p),
                            "setup" | "p" | "div" | "span" | "document" | "group"
                        ) || ComponentType::from_tag(self.str(p))
                            .is_some_and(|ty| ty.creates_variants() == Some(VariantDecl::Section)))
            })
    }

    /// The constant element `n` holds, where it is a value of text alone with
    /// no setting of its own.
    fn fixed_value(&self, n: NodeId) -> Option<Fixed> {
        let plain = |a: AttrId| {
            let name = self.attr_name(a);
            super::is_bookkeeping(name) || ["name", "hide"].iter().any(|k| same_attr(k, name))
        };
        if !self.attrs(n).all(plain) {
            return None;
        }
        let mut text = String::new();
        for &k in self.children(n) {
            match self.kind(k) {
                NodeKind::Text => text.push_str(self.str(k)),
                NodeKind::Other => {}
                NodeKind::Element | NodeKind::Macro => return None,
            }
        }
        let said = text.trim();
        match self.str(n) {
            "boolean" if said.is_empty() => Some(Fixed::Truth(false)),
            "boolean" => {
                let says = crate::compile::constant_condition(said)?;
                (!says.mixed).then_some(Fixed::Truth(says.holds))
            }
            tag @ ("number" | "integer") => {
                let v = crate::compile::constant_math(said).filter(|v| v.is_finite())?;
                Some(Fixed::Number(match tag {
                    "integer" => crate::program::js_round(v).to_string(),
                    _ => v.to_string(),
                }))
            }
            "text" => Some(Fixed::Text(text)),
            _ => None,
        }
    }

    /// The elements whose value a reader or an action may change: each one
    /// that takes an entry or a drag or that writes to a target, and what
    /// those name, whatever it is in them.
    fn elements_changed(&self) -> HashSet<NodeId> {
        let mut named: std::collections::HashMap<&str, Vec<NodeId>> = Default::default();
        let mut stack = Vec::new();
        for n in NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element) {
            if let Some(name) = self.attr_peek(n, "name") {
                for &c in self.attr_children(name) {
                    named.entry(self.str(c).trim()).or_default().push(n);
                }
            }
            // A drag of a value in a graph moves it, and leaves what it holds.
            let value = matches!(self.str(n), "boolean" | "number" | "integer" | "text");
            let takes = !value
                && ComponentType::from_tag(self.str(n)).is_some_and(|ty| {
                    ty.is_input()
                        || ty.is_graphical()
                        || !ty.container() && ty.prop_defs().iter().any(|d| d.interactive)
                });
            if takes || self.attr_peek(n, "target").is_some() {
                stack.push(n);
            }
        }
        let mut changed: HashSet<NodeId> = stack.iter().copied().collect();
        while let Some(n) = stack.pop() {
            let mut inside = self.children(n).to_vec();
            for a in self.attrs(n) {
                if !is_read_as_text(self.str(n), self.attr_name(a)) {
                    inside.extend(self.attr_children(a));
                }
            }
            while let Some(k) = inside.pop() {
                match self.kind(k) {
                    NodeKind::Element => {
                        if changed.insert(k) {
                            stack.push(k);
                        }
                    }
                    NodeKind::Macro => {
                        for &part in self.macro_path(k) {
                            for &e in named.get(self.strings.get(part)).into_iter().flatten() {
                                if changed.insert(e) {
                                    stack.push(e);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        changed
    }
}

/// What attribute `attr` of a `<tag>` is written as for the value `says`;
/// None where it takes no such value, so that the reference is refused as
/// any other (VALUES-1.4).
fn written_for(tag: &str, attr: &str, says: Fixed) -> Option<String> {
    use ValueKind as K;
    let ty = ComponentType::from_tag(tag)?;
    let kind = (ty.def().attributes.iter())
        .find(|a| same_attr(a.name, attr))
        .map(|a| a.kind);
    let prop = (ty.prop_defs().iter()).find(|d| same_attr(d.attr_name(), attr));
    let wants = by_hand(tag, attr).or_else(|| {
        ty.prop_type(prop.map_or(attr, |d| d.name))
            .and_then(|t| t.value_kind())
    });
    let words = matches!(kind, Some(AttrKind::On));
    let boolean = words
        || matches!(kind, Some(AttrKind::Bool { .. } | AttrKind::LiteralFlag))
        || wants == Some(K::Boolean);
    let number = matches!(
        kind,
        Some(AttrKind::Number { .. } | AttrKind::Literal { .. })
    ) || matches!(wants, Some(K::Number | K::Math));
    match says {
        Fixed::Truth(b) => boolean.then(|| b.to_string()),
        Fixed::Number(v) => number.then_some(v),
        // A text that says `true` or `false` is no word of any.
        Fixed::Text(t) => {
            let said = t.trim();
            let truth = said.eq_ignore_ascii_case("true") || said.eq_ignore_ascii_case("false");
            (!number && !truth && (!boolean || words)).then_some(t)
        }
    }
}
