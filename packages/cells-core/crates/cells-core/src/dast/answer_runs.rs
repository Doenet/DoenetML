//! Content written in an answer beside its awards, the shortcut for an
//! award of its own (answer.content-award, #3666): one run of it, up to the
//! next award, input or `<considerAsResponses>`. What is written after that
//! run is compared with nothing.

use super::choice_repeats::Copier;
use super::{Dast, NodeId, NodeKind};
use crate::components::ComponentType;
use crate::components::types::TypeKind;
use crate::fx::HashMap;

/// An answer whose content isn't one run with no award beside it.
pub(crate) struct AnswerRuns {
    /// The answer.
    pub(crate) answer: NodeId,
    /// Its first run of content, and whether it is written as an award:
    /// awards are beside it, or it is a `<when>`.
    run: Vec<NodeId>,
    as_award: bool,
    /// The content after that run.
    pub(crate) after: Vec<NodeId>,
    /// What is no part of an answer, and is left out of it.
    pub(crate) stray: Vec<NodeId>,
}

/// What a child of an answer is to its content.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    /// Its label, a comment: written anywhere.
    Aside,
    /// Spaces alone.
    Space,
    Content,
    Award,
    /// An input, or a `<considerAsResponses>`.
    Input,
    /// What is no part of an answer, having no value to compare: a figure, a
    /// slider, a paragraph with no input.
    Stray,
}

impl Dast {
    /// The answers whose content is written again, each with its runs.
    pub(crate) fn answer_runs(&self) -> Vec<AnswerRuns> {
        let added_to = self.answers_added_to();
        NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Element && self.str(n) == "answer")
            .filter_map(|n| self.runs_of(n, added_to.contains(&n)))
            .collect()
    }

    /// Those of the answers a copy adds to, and of what it adds.
    pub(super) fn runs_added_to(&self) -> Vec<AnswerRuns> {
        (self.answers_added_to().into_iter())
            .filter_map(|n| self.runs_of(n, true))
            .collect()
    }

    /// The `<conditionalContent>`s and `<select>`s of `<when>`s alone that
    /// are all an answer compares, or all of an award of its with no
    /// attribute: each `<when>` is the condition of an award of its own
    /// (answer.when-condition). Each with the answer and the child of it
    /// that is, or holds, the choice.
    pub(crate) fn cases_of_conditions(&self) -> Vec<(NodeId, NodeId, NodeId)> {
        let mut found = Vec::new();
        let sole = |n: NodeId| {
            let mut kids = (self.children(n).iter().copied()).filter(|&k| {
                self.kind(k) != NodeKind::Other
                    && !(self.kind(k) == NodeKind::Text && self.str(k).trim().is_empty())
            });
            kids.next().filter(|_| kids.next().is_none())
        };
        for answer in NodeId::below(self.len()) {
            if self.kind(answer) != NodeKind::Element || self.str(answer) != "answer" {
                continue;
            }
            let content: Vec<NodeId> = (self.children(answer).iter().copied())
                .filter(|&k| self.part_of_answer(k) == Some(Part::Content))
                .collect();
            let awards = (self.children(answer).iter().copied()).filter(|&k| {
                self.kind(k) == NodeKind::Element
                    && self.str(k) == "award"
                    && self.attrs(k).next().is_none()
            });
            let held = awards.filter_map(|a| Some((a, sole(a)?)));
            let alone = (content.len() == 1).then(|| (content[0], content[0]));
            found.extend(
                (held.chain(alone))
                    .filter(|&(_, choice)| self.cases_are_conditions(choice))
                    .map(|(kid, choice)| (answer, kid, choice)),
            );
        }
        found
    }

    /// The runs of answer `n`; None where it is read as it is written. One
    /// `added_to` has awards beside it in a copy.
    fn runs_of(&self, n: NodeId, added_to: bool) -> Option<AnswerRuns> {
        let video = (self.attr_peek(n, "type"))
            .and_then(|a| match self.attr_children(a) {
                &[k] if self.kind(k) == NodeKind::Text => Some(self.str(k)),
                _ => None,
            })
            .is_some_and(|ty| ty.trim().eq_ignore_ascii_case("videoWatched"));
        let (mut run, mut after, mut stray) = (Vec::new(), Vec::new(), Vec::new());
        // Spaces since the run's last piece, which end it or are in it.
        let mut spaces = Vec::new();
        // Spaces after an award or an input begin the run, as the current
        // core reads them: content past the next one is after it.
        // One of a video is given its award (`answerSugar`), so none of its
        // content is one.
        let (mut held, mut begun, mut ended) = (false, video, video);
        let mut beside_awards = false;
        for &k in self.children(n) {
            match self.part_of_answer(k)? {
                Part::Aside => {}
                Part::Stray => stray.push(k),
                Part::Space => {
                    begun |= held;
                    spaces.push(k);
                }
                Part::Content if ended => after.push(k),
                Part::Content => {
                    if !run.is_empty() {
                        run.append(&mut spaces);
                    }
                    spaces.clear();
                    begun = true;
                    run.push(k);
                }
                part => {
                    held = true;
                    ended = begun;
                    beside_awards |= part == Part::Award;
                }
            }
        }
        // A condition that is all of it is its award's
        // (answer.when-condition): written as the award, whose responses
        // are what it reads (ANSWERS-2.1).
        // So is content a case's input is compared with (ANSWERS-1.3).
        let as_award = beside_awards
            || added_to
            || matches!(run[..], [k] if self.shows_condition(k))
            || !run.is_empty() && self.input_in_cases(n).is_some();
        (!(after.is_empty() && stray.is_empty()) || as_award && !run.is_empty()).then_some(
            AnswerRuns {
                answer: n,
                run,
                as_award,
                after,
                stray,
            },
        )
    }

    /// What child `k` of an answer is; None for one that is not told here,
    /// whose answer is read as it is written.
    fn part_of_answer(&self, k: NodeId) -> Option<Part> {
        Some(match self.kind(k) {
            NodeKind::Text if self.str(k).trim().is_empty() => Part::Space,
            NodeKind::Text | NodeKind::Macro => Part::Content,
            NodeKind::Other => Part::Aside,
            NodeKind::Element => match self.str(k) {
                "label" | "shortDescription" | "description" | "setup" => Part::Aside,
                "award" => Part::Award,
                "considerAsResponses" => Part::Input,
                "when" | "m" | "me" => Part::Content,
                "group" | "repeat" | "repeatForSequence" | "conditionalContent" | "select" => {
                    let mut within = Vec::new();
                    self.shown_in(k, &mut within);
                    let held = |tag: &dyn Fn(&str) -> bool| within.iter().any(|t| tag(t));
                    match (held(&|t| t == "award"), held(&|t| t.ends_with("Input"))) {
                        (true, false) => Part::Award,
                        (false, false) if !self.holds_input(k) => Part::Content,
                        // One holding an input, in content or not
                        // (`<case><p><mathInput/>`), is where a reader
                        // enters, compared with nothing.
                        (false, _) => Part::Input,
                        _ => return None,
                    }
                }
                tag if tag.ends_with("Input") => Part::Input,
                "feedback" | "solution" | "hint" | "title" | "answer" | "video" | "chart"
                | "codeEditor" => Part::Stray,
                tag => {
                    let ty = ComponentType::from_tag(tag)?;
                    // Each is read by itself.
                    if ty.records_on_submit()
                        || matches!(
                            tag,
                            "choice" | "men" | "collect" | "module" | "case" | "else"
                        )
                        || tag.starts_with('_')
                    {
                        return None;
                    }
                    let drawn =
                        ty.is_block() || ty.typing().map(|t| t.kind) == Some(TypeKind::Object);
                    // A value: an atom or an ion is its math. What a reader
                    // moves or types into is none of the answer's inputs.
                    if !ty.is_input()
                        && (crate::components::PropType::Is(ty).value_kind().is_some()
                            || ty.def().flags.math_in_math
                            || ty.shows_equation()
                            || crate::components::values::list::is_list(ty)
                            || ty.lists_entries() && !drawn
                            || ty.is_function())
                    {
                        Part::Content
                    } else if !ty.is_input() && ty.default_prop().is_some() {
                        return None;
                    } else if self.holds_input(k) {
                        // Around an input, as a paragraph, unless it holds
                        // an award too.
                        let mut within = Vec::new();
                        self.shown_in(k, &mut within);
                        if within.contains(&"award") {
                            return None;
                        }
                        Part::Input
                    } else {
                        Part::Stray
                    }
                }
            },
        })
    }

    /// Whether child `k` of an answer is no part of one.
    pub(super) fn is_stray_in_answer(&self, k: NodeId) -> bool {
        self.part_of_answer(k) == Some(Part::Stray)
    }

    /// Whether something written in answer `n` is left out of it.
    pub(crate) fn leaves_out_of(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&k| {
            let of = self.original(k);
            self.kind(k) == NodeKind::Element
                && self.str(k) == "setup"
                && (self.kind(of) != NodeKind::Element || self.str(of) != "setup")
        })
    }

    /// Whether child `k`, all an answer compares, is a condition: a
    /// `<when>`, a group showing one alone, or a reference to such a group.
    fn shows_condition(&self, k: NodeId) -> bool {
        let group_of_one = |n: NodeId| {
            let mut within = Vec::new();
            self.shown_in(n, &mut within);
            self.str(n) == "group" && within == ["when"]
        };
        match self.kind(k) {
            NodeKind::Element => self.str(k) == "when" || group_of_one(k),
            NodeKind::Macro if !self.macro_has_index(k) => {
                let &[name] = self.macro_path(k) else {
                    return false;
                };
                let name = self.strings.get(name).trim();
                // The one component of that name, wherever it is.
                let mut named = NodeId::below(self.len()).filter(|&n| {
                    self.kind(n) == NodeKind::Element
                        && (self.attr_peek(n, "name")).is_some_and(|a| {
                            match self.attr_children(a) {
                                &[t] => {
                                    self.kind(t) == NodeKind::Text && self.str(t).trim() == name
                                }
                                _ => false,
                            }
                        })
                });
                let one = named.next().filter(|_| named.next().is_none());
                one.is_some_and(group_of_one)
            }
            _ => false,
        }
    }

    /// Whether answer `n`, or an award in it, holds a choice of `<text>`s and
    /// nothing else: what it compares with is a text whichever is shown
    /// (ANSWERS-1.3).
    pub(crate) fn cases_are_texts(&self, n: NodeId) -> bool {
        if (self.children(n).iter()).any(|&k| self.is_tag(k, "award") && self.cases_are_texts(k)) {
            return true;
        }
        let mut held = (self.children(n).iter().copied()).filter(|&k| !self.is_space(k));
        held.next().is_some_and(|k| self.cases_are(k, "text")) && held.next().is_none()
    }

    /// Whether `k` is a `<conditionalContent>` or a `<select>` that shows
    /// `<when>`s alone.
    fn cases_are_conditions(&self, k: NodeId) -> bool {
        self.cases_are(k, "when")
    }

    fn cases_are(&self, k: NodeId, tag: &str) -> bool {
        let mut within = Vec::new();
        if self.kind(k) != NodeKind::Element
            || !matches!(self.str(k), "conditionalContent" | "select")
        {
            return false;
        }
        self.shown_in(k, &mut within);
        !within.is_empty() && within.iter().all(|&t| t == tag)
    }

    /// Whether an input is written somewhere in `n`, not in an answer there.
    pub(crate) fn holds_input(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&k| {
            self.kind(k) == NodeKind::Element
                && self.str(k) != "answer"
                && (self.str(k).ends_with("Input") || self.holds_input(k))
        })
    }

    /// Whether a case of a conditional or an option of a select in element
    /// `n` holds an input.
    pub(crate) fn a_case_holds_input(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&k| {
            self.kind(k) == NodeKind::Element
                && match self.str(k) {
                    "answer" => false,
                    "conditionalContent" | "select" => self.holds_input(k),
                    _ => self.a_case_holds_input(k),
                }
        })
    }

    /// The tags of what composite `n` shows, through the composites in it.
    pub(super) fn shown_in<'d>(&'d self, n: NodeId, out: &mut Vec<&'d str>) {
        for &k in self.children(n) {
            if self.kind(k) != NodeKind::Element {
                continue;
            }
            match self.str(k) {
                "group" | "repeat" | "repeatForSequence" | "conditionalContent" | "select"
                | "case" | "else" | "option" => self.shown_in(k, out),
                tag => out.push(tag),
            }
        }
    }
}

impl Copier<'_> {
    /// Writes the children of an answer with its run of content an award,
    /// where awards are beside it, and without the content after it.
    pub(super) fn answer_of_runs(&mut self, runs: &AnswerRuns) {
        let d = self.d;
        let award = runs.run.first().filter(|_| runs.as_award).map(|&of| {
            let tag = self.b.intern("award");
            let written = self.b.element(tag, Vec::new(), &runs.run);
            (of, self.wrote(written, of))
        });
        // What is left out is named from elsewhere all the same, as what a
        // `<setup>` holds is.
        let mut stray = HashMap::default();
        for &k in &runs.stray {
            let tag = self.b.intern("setup");
            let written = self.b.element(tag, Vec::new(), &[k]);
            stray.insert(k, self.wrote(written, k));
        }
        let kids: Vec<NodeId> = (d.children(runs.answer).iter())
            .filter(|k| !runs.after.contains(k))
            .map(|k| stray.get(k).unwrap_or(k))
            .filter_map(|&k| match award {
                Some((of, award)) if k == of => Some(award),
                Some(_) if runs.run.contains(&k) => None,
                _ => Some(k),
            })
            .collect();
        self.b.set_children(runs.answer, &kids);
    }

    /// Writes the awards of `choice`'s conditions in it, and it in the
    /// answer where the award that holds it is ([`Dast::cases_of_conditions`]).
    pub(super) fn conditions_in_cases(
        &mut self,
        &(answer, kid, choice): &(NodeId, NodeId, NodeId),
    ) {
        self.awards_of_whens(choice);
        if kid != choice {
            let kids: Vec<NodeId> = (self.b.dast.children(answer).iter())
                .map(|&k| if k == kid { choice } else { k })
                .collect();
            self.b.set_children(answer, &kids);
        }
    }

    /// Writes each `<when>` composite `n` shows as an award holding it.
    fn awards_of_whens(&mut self, n: NodeId) {
        let d = self.d;
        let kids: Vec<NodeId> = (d.children(n).iter())
            .map(|&k| {
                if d.kind(k) != NodeKind::Element {
                    return k;
                }
                if d.str(k) != "when" {
                    self.awards_of_whens(k);
                    return k;
                }
                let tag = self.b.intern("award");
                let written = self.b.element(tag, Vec::new(), &[k]);
                self.wrote(written, k)
            })
            .collect();
        self.b.set_children(n, &kids);
    }
}
