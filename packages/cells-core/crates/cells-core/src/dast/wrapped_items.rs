//! The parts of an element that reach it through a wrapper: what a
//! `<group>`, a `<module>`, a `<repeat>` over written values, a
//! `<conditionalContent>` whose condition is written, a `<select>` of one
//! option or a reference to a group gives stands in its place
//! (PLACEMENT-1.2). An element looks among its children for its label, its
//! title, its cards. So a wrapper that is settled when the document loads
//! and holds such parts alone is written as them, before anything is
//! planned; any other stays, for its parent to read or refuse.

use super::choice_repeats::{Copier, Iteration, Unrolled};
use super::{AttrId, Dast, NodeId, NodeKind};
use crate::components::ComponentType;

/// What only ever is a part of the element it is in.
const PARTS: [&str; 35] = [
    "label",
    "title",
    "shortDescription",
    "description",
    "xLabel",
    "yLabel",
    "caption",
    "when",
    "award",
    "choice",
    "block",
    "anyOrder",
    "card",
    "pile",
    "match",
    "premise",
    "response",
    "considerAsResponses",
    "series",
    "rightHandSide",
    "bezierControls",
    "controlVectors",
    "ion",
    "atom",
    "page",
    "constrainTo",
    "constrainToGrid",
    "constrainToInterior",
    "constrainToGraph",
    "constrainToAngles",
    "attractTo",
    "attractToGrid",
    "attractToAngles",
    "column",
    "feedbackDefinition",
];

/// Parts that are text alone: a bare reference to one is one.
const TEXTS: [&str; 6] = [
    "label",
    "title",
    "shortDescription",
    "description",
    "xLabel",
    "yLabel",
];

/// The values one of which an element may look for.
const VALUES: [&str; 4] = ["math", "text", "number", "boolean"];

/// What else an element of `tag` looks for among its children. What reads
/// its content as it is written there (a `<text>`, a `<list>`, a `<math>`)
/// looks for nothing.
fn looks_for(tag: &str) -> &'static [&'static str] {
    match tag {
        "triggerSet" => &["updateValue", "callAction"],
        "answer" | "award" | "mathInput" | "textInput" => &VALUES,
        "function"
        | "derivative"
        | "extractMathOperator"
        | "substitute"
        | "solveEquations"
        | "subsetOfReals"
        | "slopeField"
        | "vectorField" => &["math", "number", "function"],
        "piecewiseFunction" | "regionBetweenCurves" => &["function"],
        "intersection" | "constrainTo" | "attractTo" => &[
            "line",
            "ray",
            "lineSegment",
            "circle",
            "polygon",
            "polyline",
            "curve",
            "function",
            "point",
        ],
        "select" => &["option"],
        "matrix" => &["row"],
        "row" => &["math", "number"],
        _ => &[],
    }
}

/// One child of an element whose wrapped parts are written in place.
pub(super) enum Part {
    Same(NodeId),
    /// A node written again, as a reference to it gives it.
    Again(NodeId),
    Repeat(Unrolled),
    /// A copy, its attribute and its source ([`Copier::copy_of`]).
    Copy(NodeId, NodeId),
    /// What extends the part a reference names, as the reference does.
    Linked(NodeId, NodeId),
    /// A wrapper of `tag`s, whose content may change: one `tag` around it
    /// ([`Dast::turned_out`]).
    Around(NodeId, &'static str),
}

impl Dast {
    /// Each element that holds wrapped parts, with the children it then has.
    pub(super) fn wrapped_items(&self) -> Vec<(NodeId, Vec<Part>)> {
        let mut named = None;
        let mut out = Vec::new();
        for n in self.elements() {
            if is_wrapper(self.str(n)) && self.str(n) != "select" {
                continue;
            }
            let mut kids = Vec::new();
            let mut found = false;
            for &k in self.children(n) {
                let from = kids.len();
                let more = looks_for(self.str(n));
                if self.parts_of(k, n, more, false, &mut named, &mut kids)
                    && self.stand_alone(&kids[from..])
                {
                    found = true;
                    continue;
                }
                kids.truncate(from);
                kids.push(match self.turned_out(k, n) {
                    Some(tag) => {
                        found = true;
                        Part::Around(k, tag)
                    }
                    None => Part::Same(k),
                });
            }
            if found {
                out.push((n, kids));
            }
        }
        out
    }

    /// Whether `parts`, what one wrapper gives, may stand in its place: of
    /// values, one alone, as a group of several is one item (LISTS-2.5).
    fn stand_alone(&self, parts: &[Part]) -> bool {
        match parts {
            [] => false,
            [_] => true,
            _ => parts.iter().all(|p| match p {
                Part::Same(k) | Part::Again(k) => !VALUES.contains(&self.str(*k)),
                _ => true,
            }),
        }
    }

    /// Adds the parts wrapper `k` in `n` gives to `out`, `again` where a
    /// reference gives them. Whether it is a settled one that holds parts
    /// alone.
    fn parts_of<'a>(
        &'a self,
        k: NodeId,
        n: NodeId,
        more: &[&str],
        again: bool,
        named: &mut Option<Vec<(&'a str, NodeId)>>,
        out: &mut Vec<Part>,
    ) -> bool {
        if self.kind(k) == NodeKind::Macro {
            if self.reads_references(n) {
                return false;
            }
            return self.named_by(k, n, named).is_some_and(|of| {
                if TEXTS.contains(&self.str(of)) {
                    let linked = self.str(of) != "title";
                    out.push(match linked {
                        true => Part::Linked(k, of),
                        false => Part::Again(of),
                    });
                    return self.takes(n, self.str(of)) && (linked || self.is_written_again(of));
                }
                matches!(self.str(of), "group" | "module")
                    && self.attrs(of).all(|a| self.is_attr(a, "name"))
                    && self.all_parts(of, n, more, true, named, out)
            });
        }
        if self.kind(k) != NodeKind::Element {
            return false;
        }
        let tag = self.str(k);
        if let Some(a) = ["copy", "extend"].iter().find_map(|a| self.attr_peek(k, a)) {
            let &[m] = self.attr_children(a) else {
                return false;
            };
            let Some(of) = self.named_by(m, n, named).filter(|&of| self.str(of) == tag) else {
                return false;
            };
            if matches!(tag, "group" | "module") {
                let plain = |n| self.attrs(n).all(|b| b == a || self.is_attr(b, "name"));
                return plain(k)
                    && plain(of)
                    && self.children(k).iter().all(|&c| self.is_layout(c))
                    && self.all_parts(of, n, more, true, named, out);
            }
            // As its parent has it, where planning does not copy it there.
            let here = PARTS.contains(&tag) && !self.is_copied_when_planned(tag);
            let cell = tag == "cell" && self.is_attr(a, "copy") && !self.is_table_row(n);
            if (here || cell)
                && self.is_written_again(of)
                && self.children(k).iter().all(|&c| self.is_layout(c))
            {
                out.push(Part::Copy(k, of));
                return true;
            }
            return false;
        }
        match tag {
            "group" | "module" => {
                self.is_only_its_children(k) && self.all_parts(k, n, more, again, named, out)
            }
            "conditionalContent" | "select" => self
                .settled_branch(k)
                .is_some_and(|k| self.all_parts(k, n, more, again, named, out)),
            "repeat" | "repeatForSequence" if !again && self.str(n) != "answer" => {
                // An award compares with a list of what a repeat of values
                // gives.
                let more = if self.str(n) == "award" { &[] } else { more };
                let items: Vec<&str> = PARTS.iter().chain(more).copied().collect();
                match self.unrolled(k, &items) {
                    Some(r) if !r.is_empty() => {
                        out.push(Part::Repeat(r));
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }

    /// Adds the children of wrapper `k`, all of them parts, to `out`.
    fn all_parts<'a>(
        &'a self,
        k: NodeId,
        n: NodeId,
        more: &[&str],
        again: bool,
        named: &mut Option<Vec<(&'a str, NodeId)>>,
        out: &mut Vec<Part>,
    ) -> bool {
        self.children(k).iter().all(|&c| {
            if self.is_layout(c) {
                return true;
            }
            let tag = self.str(c);
            let part = self.kind(c) == NodeKind::Element
                && (PARTS.contains(&tag) && self.takes(n, tag) || more.contains(&tag));
            match (part, again) {
                (true, false) => out.push(Part::Same(c)),
                (true, true) if self.is_written_again(c) => out.push(Part::Again(c)),
                (true, true) => return false,
                _ => return self.parts_of(c, n, more, again, named, out),
            }
            true
        })
    }

    /// The part that wrapper `k` in `n` holds in each of its branches, and
    /// nothing else, where which is shown may change or is drawn: a label a
    /// case holds is a label that holds the case's text.
    fn turned_out(&self, k: NodeId, n: NodeId) -> Option<&'static str> {
        let wrapper = self.kind(k) == NodeKind::Element
            && matches!(self.str(k), "conditionalContent" | "select")
            && self.attrs(k).all(|a| self.is_unread_name(a));
        let mut labels = Vec::new();
        if !wrapper || !self.holds_labels(k, &mut labels) {
            return None;
        }
        let tag = TEXTS.iter().find(|&&t| t == self.str(labels[0]))?;
        // A title is found in a case, and a short description in an option.
        let found = *tag == "title" || *tag == "shortDescription" && self.str(k) == "select";
        let same = labels.iter().all(|&l| self.str(l) == *tag);
        (!found && same && self.takes(n, tag)).then_some(*tag)
    }

    /// Whether each branch of wrapper `k` holds one [`TEXTS`] part with no
    /// attribute, or is empty; they are added to `out`.
    fn holds_labels(&self, k: NodeId, out: &mut Vec<NodeId>) -> bool {
        let mut held = (self.children(k).iter().copied()).filter(|&c| !self.is_layout(c));
        if matches!(self.str(k), "conditionalContent" | "select") {
            return held
                .all(|c| matches!(self.str(c), "case" | "option") && self.holds_labels(c, out))
                && !out.is_empty();
        }
        let Some(c) = held.next() else {
            return false;
        };
        held.next().is_none()
            && match self.str(c) {
                "group" => self.is_only_its_children(c) && self.holds_labels(c, out),
                tag if TEXTS.contains(&tag) => {
                    out.push(c);
                    self.attrs(c).all(|a| self.is_unread_name(a))
                }
                _ => false,
            }
    }

    /// Whether `n` may have a part `tag`: what lists or computes reads one
    /// as content, a blank.
    fn takes(&self, n: NodeId, tag: &str) -> bool {
        if !TEXTS.contains(&tag) {
            return true;
        }
        // One written in `n` itself is found before one in a wrapper.
        if tag == "title" && self.children(n).iter().any(|&k| self.is_tag(k, tag)) {
            return false;
        }
        if matches!(
            self.str(n),
            "graph"
                | "matching"
                | "cardSort"
                | "parsons"
                | "hint"
                | "solution"
                | "li"
                | "ol"
                | "ul"
                | "series"
                | "chart"
                | "legend"
                | "answer"
                | "triggerSet"
        ) {
            return true;
        }
        let Some(ty) = ComponentType::from_tag(self.str(n)) else {
            return false;
        };
        let has = |p: &str| ty.prop_index(p).is_some();
        (ty.is_graphical() || TEXTS.iter().any(|t| has(t))) && (ty.is_input() || !has("value"))
    }

    /// Whether `n` reads what a reference in it names as its content.
    fn reads_references(&self, n: NodeId) -> bool {
        matches!(
            self.str(n),
            "point" | "curve" | "vector" | "function" | "label" | "line" | "angle"
        )
    }

    fn is_attr(&self, a: AttrId, name: &str) -> bool {
        self.attr_name(a).eq_ignore_ascii_case(name)
    }

    /// Whether planning takes a copy of a `tag` where it is.
    fn is_copied_when_planned(&self, tag: &str) -> bool {
        !matches!(
            tag,
            "title"
                | "when"
                | "response"
                | "ion"
                | "atom"
                | "controlVectors"
                | "bezierControls"
                | "column"
        ) && !tag.starts_with("constrainTo")
            && !tag.starts_with("attractTo")
    }

    /// Whether `n` is a row of a `<tabular>`, which copies its cells.
    fn is_table_row(&self, n: NodeId) -> bool {
        (self.elements()).any(|t| self.str(t) == "tabular" && self.holds(t, n))
    }

    /// Whether `n` can be written again elsewhere: nothing in it has a name
    /// that is read, which would be each one's.
    fn is_written_again(&self, n: NodeId) -> bool {
        self.children(n).iter().all(|&k| {
            self.kind(k) != NodeKind::Element
                || (self.attrs(k)).all(|a| !self.is_attr(a, "name") || self.is_unread_name(a))
                    && self.is_written_again(k)
        })
    }

    /// The one element reference `m`, a name alone, names, when it does not
    /// hold `n` and is not made again in an iteration.
    fn named_by<'a>(
        &'a self,
        m: NodeId,
        n: NodeId,
        named: &mut Option<Vec<(&'a str, NodeId)>>,
    ) -> Option<NodeId> {
        let &[name] = (self.kind(m) == NodeKind::Macro).then(|| self.macro_path(m))? else {
            return None;
        };
        if self.macro_has_index(m) {
            return None;
        }
        let name = self.strings.get(name).trim();
        // Few documents name a part or a group: every other name is passed by.
        let named = named.get_or_insert_with(|| {
            let mut named = self.named_elements();
            named.retain(|&(_, n)| {
                let tag = self.str(n);
                matches!(tag, "group" | "module" | "cell" | "row") || PARTS.contains(&tag)
            });
            named
        });
        let &(_, of) = named.iter().find(|&&(x, _)| x == name)?;
        if self
            .elements()
            .filter(|&n| self.written_name(n) == Some(name))
            .count()
            != 1
        {
            return None;
        }
        let taken = self.elements().any(|r| {
            ["valueName", "indexName"]
                .iter()
                .any(|a| self.word(r, a) == Some(name))
                || is_wrapper(self.str(r))
                    && !matches!(self.str(r), "group")
                    && self.holds(r, of)
                    && r != of
        });
        (!taken && of != n && !self.holds(of, n)).then_some(of)
    }

    /// The content a `<conditionalContent>` with written conditions shows,
    /// or the one option of a `<select>`.
    fn settled_branch(&self, k: NodeId) -> Option<NodeId> {
        let held: Vec<NodeId> = (self.children(k).iter().copied())
            .filter(|&c| !self.is_layout(c))
            .collect();
        let unnamed = |n: NodeId, but: &str| {
            self.attrs(n).all(|a| {
                self.is_attr(a, but)
                    || self.attr_name(a) == "_madeBySugar"
                    || self.is_attr(a, "name") && self.is_unread_name(a)
            })
        };
        if self.str(k) == "select" {
            let [option] = held[..] else { return None };
            return (unnamed(k, "") && self.str(option) == "option" && unnamed(option, ""))
                .then_some(option);
        }
        let holds = |n: NodeId| match self.word(n, "condition")? {
            x if x.eq_ignore_ascii_case("true") => Some(true),
            x if x.eq_ignore_ascii_case("false") => Some(false),
            _ => None,
        };
        if !unnamed(k, "") {
            return None;
        }
        // The parser writes an `<else>` as a case of no condition.
        for c in held {
            if self.str(c) != "case" || !unnamed(c, "condition") {
                return None;
            }
            if self.attr_peek(c, "condition").is_none() || holds(c)? {
                return Some(c);
            }
        }
        None
    }
}

/// Whether a `tag` stands for what it gives, in its place.
fn is_wrapper(tag: &str) -> bool {
    matches!(
        tag,
        "group"
            | "module"
            | "repeat"
            | "repeatForSequence"
            | "conditionalContent"
            | "case"
            | "else"
            | "select"
            | "option"
    )
}

impl Copier<'_> {
    /// Writes the parts of each element that [`Dast::wrapped_items`] found.
    pub(super) fn wrapped_items(&mut self, found: &[(NodeId, Vec<Part>)]) {
        for (n, parts) in found {
            let mut kids = Vec::new();
            for part in parts {
                match part {
                    Part::Same(k) => kids.push(*k),
                    Part::Again(k) => kids.push(self.node(*k, &Iteration::NONE, false)),
                    Part::Repeat(r) => self.unrolled(r, &mut kids),
                    Part::Linked(k, of) => kids.push(self.linked(*k, *of)),
                    Part::Around(k, tag) => kids.push(self.around(*k, tag)),
                    Part::Copy(k, of) => kids.push(self.copy_of(*k, *of, &[])),
                }
            }
            self.b.set_children(*n, &kids);
        }
    }

    /// `<label extend="$l"/>` for reference `k` to label `of`.
    fn linked(&mut self, k: NodeId, of: NodeId) -> NodeId {
        let extend = self.b.intern("extend");
        let m = self.node(k, &Iteration::NONE, true);
        let tag = self.d.str_id(of);
        let written = self.b.element(tag, vec![(extend, vec![m])], &[]);
        self.wrote(written, k)
    }

    /// `<tag>` around wrapper `k`, what each `<tag>` in that holds in its
    /// place.
    fn around(&mut self, k: NodeId, tag: &str) -> NodeId {
        let d = self.d;
        let mut holders = vec![k];
        while let Some(h) = holders.pop() {
            let mut kids = Vec::new();
            for &c in d.children(h) {
                match d.is_tag(c, tag) {
                    true => kids.extend(d.children(c)),
                    false => {
                        kids.push(c);
                        holders.push(c);
                    }
                }
            }
            self.b.set_children(h, &kids);
        }
        let tag = self.b.intern(tag);
        let written = self.b.element(tag, Vec::new(), &[k]);
        self.wrote(written, k)
    }
}
