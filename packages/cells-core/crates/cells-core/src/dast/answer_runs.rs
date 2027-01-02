//! Content written in an answer beside its awards, the shortcut for an
//! award of its own (answer.content-award, #3666): one run of it, up to the
//! next award, input or `<considerAsResponses>`. What is written after that
//! run is compared with nothing.

use super::choice_repeats::Copier;
use super::{Dast, NodeId, NodeKind};
use crate::components::ComponentType;

/// An answer whose content isn't one run with no award beside it.
pub(crate) struct AnswerRuns {
    /// The answer.
    pub(crate) answer: NodeId,
    /// Its first run of content, and whether awards are beside it, so that
    /// it is written as one.
    run: Vec<NodeId>,
    beside_awards: bool,
    /// The content after that run.
    pub(crate) after: Vec<NodeId>,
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
}

impl Dast {
    /// The answers whose content is written again, each with its runs.
    pub(crate) fn answer_runs(&self) -> Vec<AnswerRuns> {
        NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Element && self.str(n) == "answer")
            .filter_map(|n| self.runs_of(n))
            .collect()
    }

    /// The runs of answer `n`; None where it is read as it is written.
    fn runs_of(&self, n: NodeId) -> Option<AnswerRuns> {
        let video = (self.attr_peek(n, "type"))
            .and_then(|a| match self.attr_children(a) {
                &[k] if self.kind(k) == NodeKind::Text => Some(self.str(k)),
                _ => None,
            })
            .is_some_and(|ty| ty.trim().eq_ignore_ascii_case("videoWatched"));
        let (mut run, mut after) = (Vec::new(), Vec::new());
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
        (!after.is_empty() || beside_awards && !run.is_empty()).then_some(AnswerRuns {
            answer: n,
            run,
            beside_awards,
            after,
        })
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
                        // Content around an input (`<case><p><mathInput/>`)
                        // is where a reader enters, compared with nothing.
                        (false, false) if !self.holds_input(k) => Part::Content,
                        _ => return None,
                    }
                }
                tag if tag.ends_with("Input") => Part::Input,
                tag => {
                    let ty = ComponentType::from_tag(tag)?;
                    crate::components::PropType::Is(ty).value_kind()?;
                    Part::Content
                }
            },
        })
    }

    /// Whether an input is written somewhere in `n`, not in an answer there.
    fn holds_input(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&k| {
            self.kind(k) == NodeKind::Element
                && self.str(k) != "answer"
                && (self.str(k).ends_with("Input") || self.holds_input(k))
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
        let award = runs.run.first().filter(|_| runs.beside_awards).map(|&of| {
            let tag = self.b.intern("award");
            let written = self.b.element(tag, Vec::new(), &runs.run);
            (of, self.wrote(written, of))
        });
        let kids: Vec<NodeId> = (d.children(runs.answer).iter())
            .filter(|k| !runs.after.contains(k))
            .filter_map(|&k| match award {
                Some((of, award)) if k == of => Some(award),
                Some(_) if runs.run.contains(&k) => None,
                _ => Some(k),
            })
            .collect();
        self.b.set_children(runs.answer, &kids);
    }
}
