//! The awards a composite in an `<answer>` holds are the answer's
//! (ANSWERS-1.3, #3709): written as its own, before anything is planned. A
//! repeat whose values are written gives one per value, as a choice input's
//! does. One in a case of a `<conditionalContent>` counts while that case is
//! shown, and one in an option of a `<select>` where that option is picked,
//! which the award's `_shownWhen` says: a condition planning reads.

use super::choice_repeats::{Copier, Iteration, Unrolled};
use super::{Dast, NodeId, NodeKind, StrId};

/// The attribute that says when an award written for one held in a case
/// or an option is there.
pub(crate) const SHOWN_WHEN: &str = "_shownWhen";

/// A child of an answer, or of a group in it, and the awards it gives.
pub(super) enum Child {
    Same(NodeId),
    Repeat(Unrolled),
    /// The awards of each case, by its condition; none for an `<else>`.
    Cases(NodeId, Vec<(Option<Vec<NodeId>>, Vec<NodeId>)>),
    /// The same where the cases hold more, an input or words: the awards,
    /// and what is left without them, by what holds it.
    Beside(NodeId, Vec<(Option<Vec<NodeId>>, Vec<NodeId>)>, Beside),
    /// The awards of each option.
    Select(NodeId, Vec<Held>),
}

/// An option of a select, and the awards or the choices it holds.
pub(super) type Held = (NodeId, Vec<NodeId>);

/// An element, and the children it keeps.
type Kept = (NodeId, Vec<NodeId>);

/// What is left of cases without their awards.
pub(super) struct Beside {
    kept: Vec<Kept>,
    /// The cases with no input, each with one of another that an award reads.
    twins: Vec<(NodeId, NodeId)>,
}

/// An answer, or a group in it, that is written again.
type Lifted = (NodeId, Vec<Child>);

impl Dast {
    pub(super) fn held_awards(&self) -> Vec<Lifted> {
        let mut out = Vec::new();
        for n in NodeId::below(self.len()) {
            if self.kind(n) == NodeKind::Element && self.str(n) == "answer" {
                self.held_in(n, true, &mut out);
            }
        }
        out
    }

    fn held_in(&self, n: NodeId, answer: bool, out: &mut Vec<Lifted>) {
        let mut found = false;
        let kids = (self.children(n).iter())
            .map(|&k| {
                if self.kind(k) != NodeKind::Element {
                    return Child::Same(k);
                }
                let held = match self.str(k) {
                    "group" => {
                        self.held_in(k, false, out);
                        None
                    }
                    "repeat" | "repeatForSequence" => {
                        self.unrolled(k, &["award"]).map(Child::Repeat)
                    }
                    "conditionalContent" => match self.cases_of(k, "award") {
                        Some(cases) => {
                            let cases = cases.into_iter().map(|c| (c.condition, c.choices));
                            Some(Child::Cases(k, cases.collect()))
                        }
                        None if answer => self.cases_beside(k),
                        None => None,
                    },
                    // Its picks are written beside the awards, which a group
                    // of awards has no place for.
                    "select" if answer => (self.options_of(k, "award"))
                        .and_then(|(count, o)| (count == 1).then_some(Child::Select(k, o))),
                    _ => None,
                };
                found |= held.is_some();
                held.unwrap_or(Child::Same(k))
            })
            .collect();
        if found {
            out.push((n, kids));
        }
    }

    /// The awards in the cases of `<conditionalContent>` `n` that hold more,
    /// when each reads, of what the cases name, only names every case has,
    /// by which the one shown is read.
    fn cases_beside(&self, n: NodeId) -> Option<Child> {
        let mut cases = Vec::new();
        let mut kept = Vec::new();
        for &k in self.children(n) {
            if self.is_layout(k) {
                continue;
            }
            if !self.is_tag(k, "case") || matches!(cases.last(), Some((None, _))) {
                return None;
            }
            let condition = self.attr(k, "condition");
            let condition = condition.map(|a| self.attr_children(a).to_vec());
            let mut awards = Vec::new();
            self.awards_beside(k, &mut awards, &mut kept)?;
            cases.push((condition, awards));
        }
        let held: Vec<(NodeId, Vec<NodeId>)> = (self.children(n).iter())
            .filter(|&&k| self.is_tag(k, "case"))
            .map(|&k| {
                let mut named = Vec::new();
                self.named_in(k, &mut named);
                (k, named)
            })
            .collect();
        let mut awards = cases.iter().flat_map(|(_, awards)| awards).peekable();
        awards.peek()?;
        let mut twins = Vec::new();
        for &a in awards {
            self.reads_shared(a, &held, &mut twins)?;
        }
        Some(Child::Beside(n, cases, Beside { kept, twins }))
    }

    /// Adds the awards among `n`'s children, those of a group there too, to
    /// `out`, and what is left of each to `kept`; None for one deeper, or
    /// with a name that is read.
    fn awards_beside(&self, n: NodeId, out: &mut Vec<NodeId>, kept: &mut Vec<Kept>) -> Option<()> {
        let mut rest = Vec::new();
        for &k in self.children(n) {
            if self.is_tag(k, "award") {
                if (self.attr_peek(k, "name")).is_some_and(|a| !self.is_unread_name(a)) {
                    return None;
                }
                out.push(k);
                continue;
            }
            rest.push(k);
            if self.is_tag(k, "group") {
                self.awards_beside(k, out, kept)?;
            } else if self.kind(k) == NodeKind::Element && self.str(k) != "answer" {
                let mut within = Vec::new();
                self.shown_in(k, &mut within);
                if within.contains(&"award") {
                    return None;
                }
            }
        }
        if rest.len() < self.children(n).len() {
            kept.push((n, rest));
        }
        Some(())
    }

    /// Adds the components in `n` with a name.
    fn named_in(&self, n: NodeId, out: &mut Vec<NodeId>) {
        for &k in self.children(n) {
            if self.kind(k) == NodeKind::Element {
                out.extend(self.written_name(k).map(|_| k));
                self.named_in(k, out);
            }
        }
    }

    /// None where a reference in `n` starts with a name one of the cases
    /// `held` has and another lacks, unless it names an input and each that
    /// lacks it holds none: those are added to `twins`, with that input.
    fn reads_shared(
        &self,
        n: NodeId,
        held: &[(NodeId, Vec<NodeId>)],
        twins: &mut Vec<(NodeId, NodeId)>,
    ) -> Option<()> {
        if self.kind(n) == NodeKind::Macro {
            let head = self.strings.get(self.macro_path(n)[0]).trim();
            let of = |named: &[NodeId]| {
                (named.iter().copied())
                    .find(|&x| (self.written_name(x)).is_some_and(|x| x.eq_ignore_ascii_case(head)))
            };
            if let Some(one) = held.iter().find_map(|(_, named)| of(named)) {
                for (case, _) in held.iter().filter(|(_, named)| of(named).is_none()) {
                    if !self.str(one).ends_with("Input") || self.holds_input(*case) {
                        return None;
                    }
                    let told = |&(c, x): &(NodeId, NodeId)| {
                        c == *case && self.written_name(x) == self.written_name(one)
                    };
                    if !twins.iter().any(told) {
                        twins.push((*case, one));
                    }
                }
            }
        }
        for &k in self.children(n) {
            self.reads_shared(k, held, twins)?;
        }
        if self.kind(n) == NodeKind::Element {
            for &k in self.attrs(n).flat_map(|a| self.attr_children(a)) {
                self.reads_shared(k, held, twins)?;
            }
        }
        Some(())
    }

    /// How many options select `n` takes, and its options, each with its
    /// `<tag>`s, when no name that is read names it, and it holds nothing
    /// else.
    pub(super) fn options_of(&self, n: NodeId, tag: &str) -> Option<(usize, Vec<Held>)> {
        let mut count = 1;
        for a in self.attrs(n) {
            if self.is_unread_name(a) {
                continue;
            }
            let written = self.literal(self.attr_children(a))?;
            match self.attr_name(a).to_ascii_lowercase().as_str() {
                "numtoselect" => count = written.trim().parse().ok().filter(|&c| c > 0)?,
                "withreplacement" => {}
                _ => return None,
            }
        }
        let mut options = Vec::new();
        for &o in self.children(n) {
            if self.is_layout(o) {
                continue;
            }
            let plain = |a| {
                let is = |x: &str| self.attr_name(a).eq_ignore_ascii_case(x);
                is("selectForVariants") || is("selectWeight") || self.is_unread_name(a)
            };
            if !self.is_tag(o, "option") || !self.attrs(o).all(plain) {
                return None;
            }
            let mut items = Vec::new();
            self.only_held(o, tag, &mut items)?;
            options.push((o, items));
        }
        (options.iter().any(|(_, items)| !items.is_empty())).then_some((count, options))
    }

    /// Whether select `n` of [`Self::options_of`] takes more than one.
    pub(super) fn takes_several(&self, n: NodeId) -> bool {
        self.word(n, "numToSelect").is_some_and(|c| c != "1")
    }

    /// Whether child `k` of an answer is a composite with an award in it,
    /// one not written as the answer's.
    pub(crate) fn unread_award_in(&self, k: NodeId) -> bool {
        let mut within = Vec::new();
        if self.kind(k) == NodeKind::Element
            && matches!(
                self.str(k),
                "repeat" | "repeatForSequence" | "conditionalContent" | "select"
            )
        {
            self.shown_in(k, &mut within);
        }
        within.contains(&"award")
    }
}

impl Copier<'_> {
    /// Writes the awards that composites in `n` hold as its own.
    pub(super) fn lift_awards(&mut self, (n, kids): &Lifted, picks: &mut usize) {
        let mut written = Vec::new();
        for kid in kids {
            match kid {
                Child::Same(k) => written.push(*k),
                Child::Repeat(r) => self.unrolled(r, &mut written),
                Child::Cases(of, cases) | Child::Beside(of, cases, _) => {
                    let of = *of;
                    if let Child::Beside(_, _, beside) = kid {
                        written.push(of);
                        for (k, rest) in &beside.kept {
                            self.b.set_children(*k, rest);
                        }
                        for &(case, input) in &beside.twins {
                            let name = self.d.written_name(input).unwrap_or_default();
                            let name = self.b.intern(name);
                            self.add_twin(case, input, name);
                        }
                    }
                    // Shown while its condition holds and none before does.
                    for i in 0..cases.len() {
                        for &a in &cases[i].1 {
                            let mut when = Vec::new();
                            for (j, (condition, _)) in cases[..=i].iter().enumerate() {
                                let Some(condition) = condition else { continue };
                                when.push(self.text(
                                    match (j == 0, j == i) {
                                        (true, true) => "(",
                                        (false, true) => " and (",
                                        (true, false) => "not (",
                                        (false, false) => " and not (",
                                    },
                                    of,
                                ));
                                for &k in condition {
                                    when.push(self.node(k, &Iteration::NONE, true));
                                }
                                when.push(self.text(")", of));
                            }
                            written.push(self.award_while(a, when));
                        }
                    }
                }
                Child::Select(of, options) => {
                    let of = *of;
                    *picks += 1;
                    let name = format!("_awardPick{picks}");
                    written.push(self.pick(of, &name, options));
                    for (i, (_, awards)) in options.iter().enumerate() {
                        for &a in awards {
                            let pick = self.b.intern(&name);
                            let pick = self.b.macro_(vec![(pick, Vec::new())]);
                            let pick = self.wrote(pick, of);
                            let is = self.text(&format!(" = {}", i + 1), of);
                            written.push(self.award_while(a, vec![pick, is]));
                        }
                    }
                }
            }
        }
        self.b.set_children(*n, &written);
    }

    /// Award `a` again, there while condition `when` holds.
    fn award_while(&mut self, a: NodeId, when: Vec<NodeId>) -> NodeId {
        let when = (!when.is_empty()).then(|| (self.b.intern(SHOWN_WHEN), when));
        self.node_with(a, &Iteration::NONE, false, when)
    }

    /// `<setup><number name="…">` of the place of the option select `of`
    /// picks: the select, with each option its place.
    pub(super) fn pick(&mut self, of: NodeId, name: &str, options: &[Held]) -> NodeId {
        let number = self.b.intern("number");
        let options: Vec<NodeId> = (options.iter().enumerate())
            .map(|(i, &(o, _))| {
                let place = self.text(&(i + 1).to_string(), o);
                let place = self.b.element(number, Vec::new(), &[place]);
                let place = self.wrote(place, o);
                self.shell(o, &[place])
            })
            .collect();
        let named = self.b.intern("name");
        let name = self.text(name, of);
        // A select of several is the list of them.
        let picked = if self.d.takes_several(of) {
            self.shell_with(of, &options, Some((named, vec![name])))
        } else {
            let select = self.shell(of, &options);
            let picked = (self.b).element(number, vec![(named, vec![name])], &[select]);
            self.wrote(picked, of)
        };
        let setup = self.b.intern("setup");
        let setup = self.b.element(setup, Vec::new(), &[picked]);
        self.wrote(setup, of)
    }

    /// Element `n` again, with its attributes and children `kids`.
    fn shell(&mut self, n: NodeId, kids: &[NodeId]) -> NodeId {
        self.shell_with(n, kids, None)
    }

    /// [`Self::shell`], with `name` for its own.
    fn shell_with(
        &mut self,
        n: NodeId,
        kids: &[NodeId],
        name: Option<(StrId, Vec<NodeId>)>,
    ) -> NodeId {
        let d = self.d;
        let attrs = (d.attrs(n))
            .filter(|&a| name.is_none() || !d.attr_name(a).eq_ignore_ascii_case("name"))
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| {
                let written = (d.attr_children(a).iter())
                    .map(|&k| self.node(k, &Iteration::NONE, true))
                    .collect();
                (d.attr_name_id(a), written)
            })
            .chain(name)
            .collect();
        let written = self.b.element(d.str_id(n), attrs, kids);
        self.wrote(written, n)
    }
}
