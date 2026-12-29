//! The awards a composite in an `<answer>` holds are the answer's
//! (ANSWERS-1.3, #3709): written as its own, before anything is planned. A
//! repeat whose values are written gives one per value, as a choice input's
//! does. One in a case of a `<conditionalContent>` counts while that case is
//! shown, and one in an option of a `<select>` where that option is picked,
//! which the award's `_shownWhen` says: a condition planning reads.

use super::choice_repeats::{Copier, Iteration, Unrolled};
use super::{Dast, NodeId, NodeKind};

/// The attribute that says when an award written for one held in a case
/// or an option is there.
pub(crate) const SHOWN_WHEN: &str = "_shownWhen";

/// A child of an answer, or of a group in it, and the awards it gives.
pub(super) enum Child {
    Same(NodeId),
    Repeat(Unrolled),
    /// The awards of each case, by its condition; none for an `<else>`.
    Cases(NodeId, Vec<(Option<Vec<NodeId>>, Vec<NodeId>)>),
    /// The awards of each option.
    Select(NodeId, Vec<(NodeId, Vec<NodeId>)>),
}

/// An answer, or a group in it, that is written again.
type Lifted = (NodeId, Vec<Child>);

impl Dast {
    /// Whether some composite in an answer holds awards to write as its own.
    pub(crate) fn has_held_awards(&self) -> bool {
        !self.held_awards().is_empty()
    }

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
                    "repeat" | "repeatForSequence" => self.unrolled(k, "award").map(Child::Repeat),
                    "conditionalContent" => self.cases_of(k, "award").map(|cases| {
                        let cases = cases.into_iter().map(|c| (c.condition, c.choices));
                        Child::Cases(k, cases.collect())
                    }),
                    // Its picks are written beside the awards, which a group
                    // of awards has no place for.
                    "select" if answer => self.options_of_awards(k).map(|o| Child::Select(k, o)),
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

    /// The options of select `n`, each with its awards, when it takes one,
    /// no name could read it, and it holds nothing else.
    fn options_of_awards(&self, n: NodeId) -> Option<Vec<(NodeId, Vec<NodeId>)>> {
        for a in self.attrs(n) {
            let written = self.literal(self.attr_children(a))?;
            if !self.attr_name(a).eq_ignore_ascii_case("numToSelect") || written.trim() != "1" {
                return None;
            }
        }
        let mut options = Vec::new();
        for &o in self.children(n) {
            if self.is_layout(o) {
                continue;
            }
            let plain = |a| {
                let is = |x: &str| self.attr_name(a).eq_ignore_ascii_case(x);
                is("selectForVariants") || is("selectWeight")
            };
            if !self.is_tag(o, "option") || !self.attrs(o).all(plain) {
                return None;
            }
            let mut awards = Vec::new();
            self.only_held(o, "award", &mut awards)?;
            options.push((o, awards));
        }
        (options.iter().any(|(_, awards)| !awards.is_empty())).then_some(options)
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
                Child::Cases(of, cases) => {
                    let of = *of;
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
    fn pick(&mut self, of: NodeId, name: &str, options: &[(NodeId, Vec<NodeId>)]) -> NodeId {
        let number = self.b.intern("number");
        let options: Vec<NodeId> = (options.iter().enumerate())
            .map(|(i, &(o, _))| {
                let place = self.text(&(i + 1).to_string(), o);
                let place = self.b.element(number, Vec::new(), &[place]);
                let place = self.wrote(place, o);
                self.shell(o, &[place])
            })
            .collect();
        let select = self.shell(of, &options);
        let (named, name) = (self.b.intern("name"), self.text(name, of));
        let picked = self.b.element(number, vec![(named, vec![name])], &[select]);
        let picked = self.wrote(picked, of);
        let setup = self.b.intern("setup");
        let setup = self.b.element(setup, Vec::new(), &[picked]);
        self.wrote(setup, of)
    }

    /// Element `n` again, with its attributes and children `kids`.
    fn shell(&mut self, n: NodeId, kids: &[NodeId]) -> NodeId {
        let d = self.d;
        let attrs = (d.attrs(n))
            .map(|a| {
                let written = (d.attr_children(a).iter())
                    .map(|&k| self.node(k, &Iteration::NONE, true))
                    .collect();
                (d.attr_name_id(a), written)
            })
            .collect();
        let written = self.b.element(d.str_id(n), attrs, kids);
        self.wrote(written, n)
    }
}
