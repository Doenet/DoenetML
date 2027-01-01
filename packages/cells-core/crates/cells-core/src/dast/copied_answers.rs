//! `<answer copy="$a" symbolicEquality/>`: a `copy` is its source's DoenetML
//! written again where it is, with what the copy writes over it (COPIES-1.1,
//! COPIES-1.9). One that writes an attribute deciding how it grades is written
//! so, before anything is planned; so is one that writes `<choice>`s of its
//! own, which come after its source's (COPIES-1.10, #5386), and one where
//! either writes what it compares with no award around it
//! (`<answer>2</answer>`), which is an award of its own beside the other's.
//! One that writes other content stays a copy, which planning makes of its source's children and its own
//! (ADR 0056), and takes the attributes of its source it doesn't write.

use super::choice_repeats::{Copier, Iteration};
use super::{AttrId, CopyKind, Dast, NodeId, NodeKind, StrId};
use crate::components::{ComponentType, Machinery};

/// The tags whose iterations or cases hold names of their own.
const SCOPES: [&str; 5] = [
    "repeat",
    "repeatForSequence",
    "conditionalContent",
    "select",
    "case",
];

/// A copy of an answer to write again.
pub(super) struct CopiedAnswer {
    copy: NodeId,
    /// The attributes it takes from its source, and those it writes but the
    /// one that names the source, where it is written again.
    attrs: Vec<AttrId>,
    /// The source's children, where it is written again: those the copy
    /// writes come after them.
    children: Option<Vec<NodeId>>,
    /// The source and the copy, those whose content is written in an award.
    in_awards: Vec<NodeId>,
}

impl Dast {
    /// The first attribute answer `el` writes that decides what it records
    /// or how it grades, not how it looks.
    pub(crate) fn grading_attr(&self, el: NodeId) -> Option<&str> {
        let presentation =
            ComponentType::from_tag(self.str(el)).map_or(&[][..], |ty| ty.def().presentation);
        self.attrs(el).map(|a| self.attr_name(a)).find(|&n| {
            !(n == "name"
                || super::is_extend_attr(n)
                || presentation.contains(&n)
                // Appearance settings planned as props
                // (answer.show-correctness, answer.submit-label).
                || matches!(n, "showCorrectness" | "colorCorrectness" | "submitLabel")
                // Whether it is shown, which grades nothing
                // (REFERENCES-1.9, #4590).
                || n.eq_ignore_ascii_case("hide"))
        })
    }

    pub(crate) fn has_copied_answers(&self) -> bool {
        !self.copied_answers().is_empty()
    }

    pub(super) fn copied_answers(&self) -> Vec<CopiedAnswer> {
        let copies: Vec<NodeId> = (self.elements())
            .filter(|&n| self.is_answer_copied_apart(n) && self.extend_attr_count(n) == 1)
            .collect();
        if copies.is_empty() {
            return Vec::new();
        }
        let named = self.named_elements();
        (copies.into_iter())
            .filter_map(|copy| self.copied_answer(copy, &named))
            .collect()
    }

    /// Whether `n` is an `<answer>` copy (`copy`, `copyWithState`) that
    /// writes content of its own, or an attribute deciding how it grades.
    pub(crate) fn is_answer_copied_apart(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Element
            && self.is_answer(n)
            && self.copy_kind(n).is_some_and(|k| k.unlinked())
            && (self.grading_attr(n).is_some() || self.has_content(n))
    }

    /// Whether answer copy `copy` takes its source's attribute `name`, where
    /// it doesn't write it: not its name or what it is made from, nor its
    /// `type` where the copy writes an input, whose type is its own.
    pub(crate) fn is_setting_copied(&self, copy: NodeId, name: &str) -> bool {
        !(name.eq_ignore_ascii_case("name")
            || super::is_extend_attr(name)
            || name.eq_ignore_ascii_case("type") && self.holds_input(copy))
    }

    fn is_answer(&self, n: NodeId) -> bool {
        ComponentType::from_tag(self.str(n))
            .is_some_and(|ty| ty.def().machinery == Some(Machinery::Answer))
    }

    /// Whether answer `n` writes more than a label or a description.
    fn has_content(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&k| match self.kind(k) {
            NodeKind::Element => {
                !matches!(self.str(k), "label" | "shortDescription" | "description")
            }
            NodeKind::Macro => true,
            NodeKind::Text => !self.str(k).trim().is_empty(),
            NodeKind::Other => false,
        })
    }

    /// Whether what answer `n` holds, but a label or a description, is
    /// `<choice>`s, one or more.
    fn holds_choices_alone(&self, n: NodeId) -> bool {
        let mut held = (self.children(n).iter().copied()).filter(|&k| !self.is_space(k));
        self.has_content(n)
            && held.all(|k| {
                self.kind(k) == NodeKind::Element
                    && matches!(
                        self.str(k),
                        "choice" | "label" | "shortDescription" | "description"
                    )
            })
    }

    /// Whether `n`, a copy of an answer, names one whose content is in no
    /// award, as far as its name says.
    pub(crate) fn copies_a_content_shortcut(&self, n: NodeId) -> bool {
        let Some(a) = self.attr_peek(n, "extend") else {
            return false;
        };
        let &[m] = self.attr_children(a) else {
            return false;
        };
        if self.kind(m) != NodeKind::Macro {
            return false;
        }
        let Some(&name) = self.macro_path(m).last() else {
            return false;
        };
        let name = self.strings.get(name).trim();
        (self.named_elements().iter())
            .any(|&(x, at)| x == name && self.is_answer(at) && self.is_content_shortcut(at))
    }

    fn copied_answer(&self, copy: NodeId, named: &[(&str, NodeId)]) -> Option<CopiedAnswer> {
        // Its source, and what that is made from in turn, to the one that
        // writes the content.
        let mut sources = vec![copy];
        let mut alone = true;
        loop {
            let at = *sources.last().expect("the copy");
            if sources.len() > 1 && self.copy_kind(at).is_none() {
                break;
            }
            let (next, by_name) = self.answer_named(at, named)?;
            alone &= by_name;
            if sources.contains(&next) {
                return None;
            }
            sources.push(next);
        }
        let mut attrs: Vec<AttrId> = Vec::new();
        for &n in &sources[1..] {
            for a in self.attrs(n) {
                let name = self.attr_name(a);
                let taken = |&b: &AttrId| self.attr_name(b).eq_ignore_ascii_case(name);
                if self.is_setting_copied(copy, name)
                    && !self.attrs(copy).any(|b| taken(&b))
                    && !attrs.iter().any(taken)
                {
                    attrs.push(a);
                }
            }
        }
        // Written again only where that is the same: content of one source
        // that holds no names, which `$c.i` would name, and whose references
        // name one thing in both places, not the source itself. Another
        // stays a copy, with its source's attributes.
        let source = *sources.last().expect("a source");
        let same = |&k: &NodeId| self.reads_the_same(k, source, copy, named);
        let mut given = attrs.iter().flat_map(|&a| self.attr_children(a));
        if !alone && !given.all(same) {
            return None;
        }
        let in_awards: Vec<NodeId> = match self.has_content(copy) {
            true => ([source, copy].into_iter())
                .filter(|&n| self.is_content_shortcut(n))
                .collect(),
            false => Vec::new(),
        };
        let again = alone
            && self.copy_kind(copy) == Some(CopyKind::Copy)
            && ((self.children(copy).iter()).all(|&k| self.is_space(k))
                || self.holds_choices_alone(copy) && self.holds_choices_alone(source)
                || !in_awards.is_empty())
            && !sources[1..sources.len() - 1]
                .iter()
                .any(|&n| self.has_content(n))
            && !self.holds_a_name(source)
            && (self.children(source).iter())
                .chain(attrs.iter().flat_map(|&a| self.attr_children(a)))
                .all(same);
        if again {
            return Some(CopiedAnswer {
                copy,
                attrs: (self.attrs(copy))
                    .filter(|&a| !super::is_extend_attr(self.attr_name(a)))
                    .chain(attrs)
                    .collect(),
                // A label the copy writes is in place of its source's.
                children: Some(
                    (self.children(source).iter().copied())
                        .filter(|&k| {
                            self.kind(k) != NodeKind::Element
                                || !matches!(
                                    self.str(k),
                                    "label" | "shortDescription" | "description"
                                )
                                || !(self.children(copy).iter()).any(|&own| {
                                    self.kind(own) == NodeKind::Element
                                        && self.str(own) == self.str(k)
                                })
                        })
                        .collect(),
                ),
                in_awards,
            });
        }
        (!attrs.is_empty()).then_some(CopiedAnswer {
            copy,
            attrs,
            children: None,
            in_awards: Vec::new(),
        })
    }

    /// The answer element `n` is made from, where its name says which, and
    /// whether it is named from there by that name alone, not through an
    /// iteration or a container (`$r[2].a`).
    fn answer_named(&self, n: NodeId, named: &[(&str, NodeId)]) -> Option<(NodeId, bool)> {
        let &[m] = self.attr_children(self.attr_peek(n, "extend")?) else {
            return None;
        };
        if self.kind(m) != NodeKind::Macro {
            return None;
        }
        let path = self.macro_path(m);
        let name = self.strings.get(*path.last()?).trim();
        let (at, alone) = match !self.macro_has_index(m) {
            true if path.len() == 1 => (self.named_from(name, n, named)?, true),
            // Through what it is written in (`$section.a`).
            true if let Some(at) = self.named_from(name, n, named)
                && path[..path.len() - 1].iter().all(|&p| {
                    self.named_from(self.strings.get(p).trim(), n, named)
                        .is_some_and(|x| self.holds(x, at))
                }) =>
            {
                (at, true)
            }
            _ => {
                let mut found = named.iter().filter(|&&(x, _)| x == name);
                let (Some(&(_, at)), None) = (found.next(), found.next()) else {
                    return None;
                };
                (at, false)
            }
        };
        self.is_answer(at).then_some((at, alone))
    }

    /// The one element named `name`, where element `from` can name it: in no
    /// iteration or case that `from` is not in.
    fn named_from(&self, name: &str, from: NodeId, named: &[(&str, NodeId)]) -> Option<NodeId> {
        let mut found = named.iter().filter(|&&(x, _)| x == name);
        let (Some(&(_, n)), None) = (found.next(), found.next()) else {
            return None;
        };
        (self.scopes_of(n).iter().all(|&s| self.holds(s, from))).then_some(n)
    }

    /// The elements around `n` whose iterations or cases hold names.
    fn scopes_of(&self, n: NodeId) -> Vec<NodeId> {
        (self.elements())
            .filter(|&s| SCOPES.contains(&self.str(s)) && s != n && self.holds(s, n))
            .collect()
    }

    fn holds_a_name(&self, n: NodeId) -> bool {
        (self.children(n).iter()).any(|&k| self.written_name(k).is_some() || self.holds_a_name(k))
    }

    /// Whether each reference in `n`, in answer `source`, names the same in
    /// `copy`, and not that answer.
    fn reads_the_same(
        &self,
        n: NodeId,
        source: NodeId,
        copy: NodeId,
        named: &[(&str, NodeId)],
    ) -> bool {
        let same = |k: NodeId| self.reads_the_same(k, source, copy, named);
        match self.kind(n) {
            NodeKind::Macro => {
                let names = self.macro_path(n).first().is_some_and(|&name| {
                    let name = self.strings.get(name).trim();
                    match self.named_from(name, copy, named) {
                        Some(at) => at != source,
                        // An iteration's `valueName`, in that iteration.
                        None => {
                            !named.iter().any(|&(x, _)| x == name)
                                && self.scopes_of(source) == self.scopes_of(copy)
                        }
                    }
                });
                names
                    && (self.macro_parts(n).flat_map(|p| self.part_indices(p)))
                        .all(|i| i.iter().all(|&k| same(k)))
            }
            NodeKind::Element => (self.children(n).iter())
                .chain(self.attrs(n).flat_map(|a| self.attr_children(a)))
                .all(|&k| same(k)),
            NodeKind::Text | NodeKind::Other => true,
        }
    }
}

impl Copier<'_> {
    /// Adds `held`, what an answer holds, to `kids`, its content written in
    /// an award.
    fn content_as_award(&mut self, held: Vec<NodeId>, kids: &mut Vec<NodeId>) {
        let aside = |k: &NodeId| {
            let d = &self.b.dast;
            d.kind(*k) == NodeKind::Other
                || d.kind(*k) == NodeKind::Element
                    && matches!(
                        d.str(*k),
                        "label" | "shortDescription" | "description" | "setup"
                    )
        };
        let (asides, content): (Vec<NodeId>, Vec<NodeId>) = held.into_iter().partition(aside);
        kids.extend(asides);
        let Some(&first) = content.first() else {
            return;
        };
        let tag = self.b.intern("award");
        let made = self.b.element(tag, Vec::new(), &content);
        kids.push(self.wrote(made, first));
    }

    /// Writes each copy of an answer with what it takes from its source.
    pub(super) fn copied_answers(&mut self, copies: &[CopiedAnswer]) {
        for c in copies {
            let d = self.d;
            let own = (d.attrs(c.copy)).filter(|_| c.children.is_none());
            let attrs: Vec<(StrId, Vec<NodeId>)> = own
                .chain(c.attrs.iter().copied())
                .collect::<Vec<_>>()
                .into_iter()
                .map(|a| {
                    let kids = (d.attr_children(a).iter())
                        .map(|&k| match d.attrs(c.copy).any(|b| b == a) {
                            true => k,
                            false => self.node(k, &Iteration::NONE, true),
                        })
                        .collect();
                    (d.attr_name_id(a), kids)
                })
                .collect();
            self.b.set_attrs(c.copy, attrs);
            if let Some(children) = &c.children {
                let copied: Vec<NodeId> = (children.iter())
                    .map(|&k| self.node(k, &Iteration::NONE, false))
                    .collect();
                let own = d.children(c.copy).to_vec();
                let mut kids = Vec::new();
                for (part, held) in [(None, copied), (Some(c.copy), own)] {
                    let in_award = (c.in_awards.iter()).any(|&n| (n == c.copy) == part.is_some());
                    match in_award {
                        true => self.content_as_award(held, &mut kids),
                        false => kids.extend(held),
                    }
                }
                self.b.set_children(c.copy, &kids);
            }
        }
    }
}
