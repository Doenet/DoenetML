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
use crate::components::parts::{PARTS, READ_NO_PICK, TEXTS, VALUES, Wrapper};
use crate::components::parts::{has_part, is_copied_when_planned, looks_for};
use crate::components::parts::{not_found, reads_references};
use crate::error::Error;

/// The most references followed into one another.
const WITHIN: usize = 8;

/// What the references of a document name.
#[derive(Default)]
struct Named<'a> {
    /// The parts, groups and cells with a name, once one is asked for.
    all: Option<Vec<(&'a str, NodeId)>>,
    /// The groups being read, each named in the one before it.
    within: Vec<NodeId>,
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
        let mut named = Named::default();
        let mut out = Vec::new();
        for n in self.elements() {
            if self.wrapper(n).is_some_and(|w| w != Wrapper::Select) {
                continue;
            }
            // Its children, once one of them is found: few elements hold one.
            let mut kids: Option<Vec<Part>> = None;
            let mut given = Vec::new();
            let more = looks_for(self.str(n));
            for (i, &k) in self.children(n).iter().enumerate() {
                given.clear();
                let in_place = self.parts_of(k, n, more, false, &mut named, &mut given)
                    && (self.str(n) == "slider" || self.stand_alone(&given));
                if !in_place {
                    given.clear();
                    if let Some(tag) = self.turned_out(k, n, &mut named) {
                        given.push(Part::Around(k, tag));
                    } else if let Some(of) = self.named_case(k, n, &mut named) {
                        given.push(Part::Again(of));
                    }
                }
                // (A slider's empty group is found, and gives nothing.)
                if !in_place && given.is_empty() {
                    if let Some(kids) = &mut kids {
                        kids.push(Part::Same(k));
                    }
                    continue;
                }
                kids.get_or_insert_with(|| {
                    let before = self.children(n)[..i].iter();
                    before.map(|&k| Part::Same(k)).collect()
                })
                .append(&mut given);
            }
            if let Some(kids) = kids {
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
        named: &mut Named<'a>,
        out: &mut Vec<Part>,
    ) -> bool {
        if self.kind(k) == NodeKind::Macro {
            return self.named_by(k, n, named).is_some_and(|of| {
                // The one part a reference to it isn't read as.
                if self.str(of) == "rightHandSide" {
                    out.push(Part::Again(of));
                    return self.is_written_again(of);
                }
                if TEXTS.contains(&self.str(of)) {
                    let linked = self.str(of) != "title";
                    out.push(match linked {
                        true => Part::Linked(k, of),
                        false => Part::Again(of),
                    });
                    return self.takes(n, self.str(of))
                        && !reads_references(self.str(n))
                        && (linked || self.is_written_again(of));
                }
                // A value by reference is the one it names, which a reader may
                // change, and not another like it, as in a copy.
                let more: &[&str] = match more.contains(&"row") {
                    true => &["row"],
                    false => &[],
                };
                matches!(self.wrapper(of), Some(Wrapper::Group | Wrapper::Module))
                    && self.attrs(of).all(|a| self.is_attr(a, "name"))
                    && self.named_parts(of, n, more, named, out)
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
                    && self.named_parts(of, n, more, named, out);
            }
            // As its parent has it, where planning does not copy it there.
            // An extend of a direction shares what a button changes of it.
            let shared = self.is_attr(a, "extend") && tag.ends_with("ontrolVectors");
            let here = PARTS.contains(&tag) && !is_copied_when_planned(tag) && !shared;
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
            "repeat" | "repeatForSequence" if !again => {
                // An award, or its condition, compares with a list of what a
                // repeat of values gives; an answer's awards in one are
                // written out after.
                let items: Vec<&str> = match self.str(n) {
                    "answer" => TEXTS.to_vec(),
                    "award" | "when" => PARTS.to_vec(),
                    _ => PARTS.iter().chain(more).copied().collect(),
                };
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

    /// [`Self::all_parts`] of `of`, which a reference names: none of one that
    /// names itself, however far down.
    fn named_parts<'a>(
        &'a self,
        of: NodeId,
        n: NodeId,
        more: &[&str],
        named: &mut Named<'a>,
        out: &mut Vec<Part>,
    ) -> bool {
        if named.within.contains(&of) || named.within.len() == WITHIN {
            return false;
        }
        named.within.push(of);
        let all = self.all_parts(of, n, more, true, named, out);
        named.within.pop();
        all
    }

    /// Adds the children of wrapper `k`, all of them parts, to `out`.
    fn all_parts<'a>(
        &'a self,
        k: NodeId,
        n: NodeId,
        more: &[&str],
        again: bool,
        named: &mut Named<'a>,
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

    /// The `<conditionalContent>` reference `k` in `n` names, all that it may
    /// show parts of `n`: it is read as one written there.
    fn named_case<'a>(&'a self, k: NodeId, n: NodeId, named: &mut Named<'a>) -> Option<NodeId> {
        let of = self.named_by(k, n, named)?;
        let mut held = false;
        let mut all = vec![of];
        while let Some(h) = all.pop() {
            for &c in self.children(h).iter().filter(|&&c| !self.is_layout(c)) {
                let tag = self.str(c);
                if self.kind(c) != NodeKind::Element {
                    return None;
                }
                match tag {
                    "case" => all.push(c),
                    "group" if self.is_only_its_children(c) => all.push(c),
                    _ if PARTS.contains(&tag) && self.takes(n, tag) => held = true,
                    _ => return None,
                }
            }
        }
        (held
            && self.wrapper(of) == Some(Wrapper::Conditional)
            && self.attrs(of).all(|a| self.is_attr(a, "name"))
            && self.is_written_again(of))
        .then_some(of)
    }

    /// The part that wrapper `k` in `n` holds in each of its branches, and
    /// nothing else, where which is shown may change or is drawn: a label a
    /// case holds is a label that holds the case's text.
    fn turned_out<'a>(
        &'a self,
        k: NodeId,
        n: NodeId,
        named: &mut Named<'a>,
    ) -> Option<&'static str> {
        // `<label>$s</label>` for `$s`, a select of labels, which picks once.
        if self.kind(k) == NodeKind::Macro {
            let of = self.named_by(k, n, named)?;
            let mut labels = Vec::new();
            if self.wrapper(of) != Some(Wrapper::Select)
                || reads_references(self.str(n))
                || !self.holds_labels(of, &mut labels)
            {
                return None;
            }
            let tag = TEXTS.iter().find(|&&t| t == self.str(labels[0]))?;
            let same = labels.iter().all(|&l| self.str(l) == *tag);
            return (*tag != "title" && same && self.takes(n, tag)).then_some(*tag);
        }
        let wrapper = self.kind(k) == NodeKind::Element
            && match self.wrapper(k) {
                Some(Wrapper::Conditional | Wrapper::Select) => {
                    self.attrs(k).all(|a| self.is_unread_name(a))
                }
                // One a number changes: its label, as often as it is made.
                Some(Wrapper::Repeat) => self
                    .attrs(k)
                    .all(|a| !self.is_attr(a, "name") || self.is_unread_name(a)),
                _ => false,
            };
        let mut labels = Vec::new();
        if !wrapper || !self.holds_labels(k, &mut labels) {
            return None;
        }
        let tag = TEXTS.iter().find(|&&t| t == self.str(labels[0]))?;
        // A title is found in a case, and a short description in an option,
        // but in an input that reads none of a pick ([`Self::left_out`]).
        let found = *tag == "title"
            || *tag == "shortDescription"
                && self.wrapper(k) == Some(Wrapper::Select)
                && !READ_NO_PICK.contains(&self.str(n));
        let same = labels.iter().all(|&l| self.str(l) == *tag);
        (!found && same && self.takes(n, tag)).then_some(*tag)
    }

    /// Whether each branch of wrapper `k` holds one [`TEXTS`] part with no
    /// attribute, or is empty; they are added to `out`.
    fn holds_labels(&self, k: NodeId, out: &mut Vec<NodeId>) -> bool {
        let mut held = (self.children(k).iter().copied()).filter(|&c| !self.is_layout(c));
        if self.wrapper(k).is_some_and(Wrapper::chooses) {
            return held
                .all(|c| self.wrapper(c) == Some(Wrapper::Branch) && self.holds_labels(c, out))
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

    /// The wrapper `n` is, if it is one.
    fn wrapper(&self, n: NodeId) -> Option<Wrapper> {
        Wrapper::of(self.str(n))
    }

    /// Whether `n` may have a part `tag`.
    fn takes(&self, n: NodeId, tag: &str) -> bool {
        // One written in `n` itself is found before one in a wrapper.
        has_part(self.str(n), tag)
            && (tag != "title" || !self.children(n).iter().any(|&k| self.is_tag(k, tag)))
    }

    /// What element `n` leaves out of what is written in it, a part in a
    /// wrapper that stays one as what it holds may change; and whether it
    /// shows all but that.
    pub(crate) fn left_out(&self, n: NodeId) -> Option<(Error, bool)> {
        let tag = self.str(n);
        let (parts, wrappers) = not_found(tag)?;
        let hides = |k: NodeId| self.wrapper(k).is_some_and(|w| wrappers.contains(&w));
        // A text is one around its wrapper ([`Self::turned_out`]).
        let texts = TEXTS.contains(&parts[0]);
        (self.children(n).iter()).find_map(|&k| {
            let (out, part, wrapper) = if texts {
                let wrapper = self.children(k).iter().find(|&&c| hides(c))?;
                (
                    parts.iter().any(|p| self.is_tag(k, p)),
                    self.str(k),
                    *wrapper,
                )
            } else {
                let mut held = Vec::new();
                self.shown_in(k, &mut held);
                let part = held.into_iter().find(|h| parts.contains(h))?;
                (hides(k), part, k)
            };
            out.then(|| {
                let what = match texts {
                    true => format!("a <{}> in the <{part}> of a <{tag}>", self.str(wrapper)),
                    false => format!("a <{part}> in a <{}> in a <{tag}>", self.str(wrapper)),
                };
                (Error::Unsupported(what), texts)
            })
        })
    }

    fn is_attr(&self, a: AttrId, name: &str) -> bool {
        self.attr_name(a).eq_ignore_ascii_case(name)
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
    fn named_by<'a>(&'a self, m: NodeId, n: NodeId, named: &mut Named<'a>) -> Option<NodeId> {
        let &[name] = (self.kind(m) == NodeKind::Macro).then(|| self.macro_path(m))? else {
            return None;
        };
        if self.macro_has_index(m) {
            return None;
        }
        let name = self.strings.get(name).trim();
        // Few documents name a part or a group: every other name is passed by.
        let named = named.all.get_or_insert_with(|| {
            let mut named = self.named_elements();
            named.retain(|&(_, n)| {
                let tag = self.str(n);
                matches!(
                    tag,
                    "group" | "module" | "cell" | "row" | "conditionalContent" | "select"
                ) || PARTS.contains(&tag)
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
                || self.wrapper(r).is_some_and(|w| w != Wrapper::Group)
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
        if self.wrapper(k) == Some(Wrapper::Select) {
            let [option] = held[..] else { return None };
            return (unnamed(k, "")
                && self.wrapper(option) == Some(Wrapper::Branch)
                && unnamed(option, ""))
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
            if self.wrapper(c) != Some(Wrapper::Branch) || !unnamed(c, "condition") {
                return None;
            }
            if self.attr_peek(c, "condition").is_none() || holds(c)? {
                return Some(c);
            }
        }
        None
    }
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
