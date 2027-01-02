//! Answers and sections as a reader sees them: submitting an answer, its
//! responses and inputs, and a section's number and automatic title.

use super::*;
use crate::components::{AggOp, Collection, ResponseKind, Scored};
use crate::program::{Op, SymKind};

/// A submission as a host records it ([`Document::take_submitters`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Submitted {
    /// What was submitted, or pressed.
    pub comp: CompIdx,
    /// Which of its submissions it was, from 1.
    pub number: f64,
    /// How many attempts it left an answer; NaN where its own submissions
    /// take none, as under a section-wide check work.
    pub left: f64,
}

/// Answers and sections, as a reader sees them: submitting an answer, its
/// responses and inputs, a section's number and title.
impl Document {
    /// Submit an answer, an action: its type's action `submitAnswer`, one
    /// tick copying each live response into its `submitted` cell and
    /// counting the submission. Those cells are not interactive: no
    /// renderer sets them.
    pub fn submit(&mut self, answer: CompIdx) -> TickOutcome {
        self.act(answer, "submitAnswer", &[])
    }

    /// What a submission takes of response cell `live`: its value, but
    /// nothing of a math wholly blank (`＿`, an input emptied in its
    /// editor), which is no entry, as one never typed in (ANSWERS-1.9,
    /// #3781).
    pub(crate) fn submitted_value(&self, live: CellIdx) -> f64 {
        let v = self.cells[live.index()];
        let math = self.value_types[live.index()] == crate::program::ValueType::Math;
        if math
            && !v.is_nan()
            && self
                .math
                .engine
                .is_wholly_blank(crate::sym::Handle::from_value(v))
        {
            return crate::program::MISSING;
        }
        v
    }

    /// An answer's responses as (live cell, submitted cell), each once: one
    /// per `response` child its awards reference, in order, and its own
    /// pair, before them where it is none of theirs.
    pub fn answer_responses(&self, answer: CompIdx) -> Vec<(CellIdx, CellIdx)> {
        let mut out: Vec<(CellIdx, CellIdx)> = Vec::new();
        for r in self.response_components(answer) {
            if let Some(pair) = self.submit_pair(r)
                && !out.contains(&pair)
            {
                out.push(pair);
            }
        }
        if let Some(own) = self.submit_pair(answer)
            && !out.contains(&own)
        {
            out.insert(0, own);
        }
        out
    }

    /// What a submit copies of `c`: its response, and where it goes.
    fn submit_pair(&self, c: CompIdx) -> Option<(CellIdx, CellIdx)> {
        let submit = self.component_type(c).def().submit?;
        let cells = self.comp_cells(c);
        Some((cells[submit.response], cells[submit.submitted]))
    }

    /// The entries of `c`'s list response, as (live cells, submitted
    /// cells), entry by entry, when its type declares one (an answer's
    /// `responseIndices` and `submittedIndices`, ADR 0077, amended): as
    /// many as its element has, none for one whose response is one value.
    pub(crate) fn list_response(&self, c: CompIdx) -> Option<(Vec<CellIdx>, Vec<CellIdx>)> {
        let ty = self.component_type(c);
        let (live, submitted) = ty.def().submit?.lists?;
        let cells = self.comp_cells(c);
        let entries = |name: &str| -> Option<Vec<CellIdx>> {
            let i = ty.shape().sequence_position(name)?;
            Some(
                ty.sequence_slots(cells.len(), i)
                    .map(|pi| cells[pi])
                    .collect(),
            )
        };
        let (live, submitted) = (entries(live)?, entries(submitted)?);
        (!live.is_empty()).then_some((live, submitted))
    }

    /// The submitted entries of an answer's own list response, the places
    /// a `<choiceInput selectMultiple>` chose as submitted, in the order
    /// chosen, the missing value past its length (ADR 0077, amended); none
    /// when its response is one value. Its response is then its own among
    /// those that [`answer_recorded`](Self::answer_recorded) gives.
    pub fn answer_submitted_list(&self, answer: CompIdx) -> Vec<CellIdx> {
        self.list_response(answer)
            .map(|(_, submitted)| submitted)
            .unwrap_or_default()
    }

    /// An answer's `response` components, in order: its own children,
    /// and those in the iterations of a `<repeat>` in it (ANSWERS-1.2).
    pub(crate) fn response_components(&self, answer: CompIdx) -> Vec<CompIdx> {
        let kids = |c: CompIdx| {
            let mut kids: Vec<CompIdx> = self
                .children(c)
                .filter_map(|ch| match ch {
                    Child::Component(k) => Some(k),
                    Child::Text(_) => None,
                })
                .collect();
            kids.reverse();
            kids
        };
        let mut out = Vec::new();
        let mut todo = kids(answer);
        while let Some(r) = todo.pop() {
            if self.component_type(r).plays(Role::Response) {
                out.push(r);
                continue;
            }
            todo.extend(kids(r));
        }
        out
    }

    /// The answer whose credit input `input` shows
    /// (answer.color-correctness): the nearest it is written in, else the
    /// one its `forAnswer` names (answer.for-answer). None for an input
    /// written elsewhere that an answer only reads (`<when>$mi = 3</when>`),
    /// which is no input of the answer (ANSWERS-1.2).
    pub fn input_answer(&self, input: CompIdx) -> Option<CompIdx> {
        let by_input = self.built.input_answers.get_or_init(|| {
            let mut by_input = vec![None; self.n_components()];
            let mut answers = Vec::new();
            let mut todo = vec![(self.root, None)];
            while let Some((c, mut within)) = todo.pop() {
                let ty = self.component_type(c);
                if ty.def().submit.is_some() && ty.scored().is_some() {
                    answers.push(c);
                    within = Some(c);
                } else if ty.is_input() {
                    by_input[c.index()] = within;
                }
                todo.extend(self.children(c).filter_map(|ch| match ch {
                    Child::Component(k) => Some((k, within)),
                    Child::Text(_) => None,
                }));
            }
            if !self.loaded.for_answers.is_empty() {
                for a in answers {
                    for i in self.answer_inputs(a) {
                        if by_input[i.index()].is_none() && self.is_for_answer(i, a) {
                            by_input[i.index()] = Some(a);
                        }
                    }
                }
            }
            by_input
        });
        by_input.get(input.index()).copied().flatten()
    }

    /// Whether `input` is written with a `forAnswer` naming `answer`; a
    /// copy of either is as what it copies (ADR 0056).
    fn is_for_answer(&self, input: CompIdx, answer: CompIdx) -> bool {
        let node = |c: CompIdx| {
            std::iter::successors(Some(c), |&c| self.referent(c))
                .map(|c| self.components.dast_node[c.index()])
                .find(|&n| n != NodeId::NONE)
        };
        node(input)
            .zip(node(answer))
            .is_some_and(|pair| self.loaded.for_answers.contains(&pair))
    }

    /// The cell holding input `input`'s own credit under `answer`: the
    /// `creditAchieved` of the answer's response reading it, which holds
    /// one when the answer colors its inputs separately
    /// (`colorInputsSeparately`, ADR 0077) and an award of it reads the
    /// input and gives anything; NaN otherwise, and the input then shows
    /// the answer's credit. None when no response of the answer reads
    /// the input. Of a fraction input, its numerator's.
    pub fn answer_input_credit(&self, answer: CompIdx, input: CompIdx) -> Option<CellIdx> {
        self.response_credit(answer, input, "creditAchieved")
    }

    /// As [`Self::answer_input_credit`], a fraction input's denominator's
    /// (#5821).
    pub(crate) fn answer_denominator_credit(
        &self,
        answer: CompIdx,
        input: CompIdx,
    ) -> Option<CellIdx> {
        self.response_credit(answer, input, "denominatorCredit")
    }

    /// The cell of prop `name` of the response of `answer` that reads
    /// `input`.
    fn response_credit(&self, answer: CompIdx, input: CompIdx, name: &str) -> Option<CellIdx> {
        self.component_type(input).response()?;
        self.response_components(answer).into_iter().find_map(|r| {
            let ty = self.component_type(r);
            let cells = self.comp_cells(r);
            self.is_response_cell(input, cells[ty.def().submit?.response])
                .then(|| ty.prop_index(name).map(|k| cells[k]))
                .flatten()
        })
    }

    /// The inputs an answer's responses read, one per response: the input
    /// named by `response=`, its input child (explicit or implicit), or
    /// the inputs its awards reference. A response that reads no input
    /// (a blank `response=`, a value it records, ADR 0098) is left out.
    pub fn answer_inputs(&self, answer: CompIdx) -> Vec<CompIdx> {
        self.answer_recorded(answer)
            .into_iter()
            .filter_map(|(_, input)| input)
            .collect()
    }

    /// Whether `cell` is what an answer reads of input `c`: its response
    /// prop's cell (of a choice input that selects several, the place
    /// chosen first, the first entry of the list the answer reads, ADR
    /// 0077, amended).
    /// Read through what [`Self::reads_through`] gives.
    fn is_response_cell(&self, c: CompIdx, cell: CellIdx) -> bool {
        self.reads_through(cell)
            .any(|cell| self.is_own_response_cell(c, cell))
    }

    /// `cell`, and the cells it is the value of as it stands: what a copy
    /// reads (the input a copied answer's `<when>` names), and what a list
    /// input holds, the empty list where it holds nothing.
    fn reads_through(&self, cell: CellIdx) -> impl Iterator<Item = CellIdx> + '_ {
        std::iter::successors(Some(cell), |&cell| {
            let op = self.program.instrs[self.program.producer_of(cell)?.index()].op;
            let whole = matches!(op, Op::Copy(_))
                || matches!(
                    self.program.sym_kind(&op),
                    Some(SymKind::EmptyIfMissing { .. })
                );
            whole
                .then(|| self.program.needs(cell).inputs().next())
                .flatten()
        })
    }

    /// [`Self::is_response_cell`] of `cell` itself.
    fn is_own_response_cell(&self, c: CompIdx, cell: CellIdx) -> bool {
        let ty = self.component_type(c);
        let cells = self.comp_cells(c);
        let Some(r) = ty.response() else {
            return false;
        };
        // A choice input beside other inputs, or written elsewhere with
        // `forAnswer`, is read as the text of the choice chosen (#4604),
        // and one an award names by its `selectedValue` as that, which is
        // the same cell only where the load keeps both. One whose choices
        // come and go is read as the choice chosen (#4447). A cell the load
        // doesn't keep is no answer's reading.
        let texts = || {
            matches!(r, ResponseKind::Index(_))
                && self.is_live(cell)
                && [
                    "responseValue",
                    "responseValues",
                    "selectedValue",
                    "selectedChoice",
                ]
                .iter()
                .filter_map(|n| ty.prop_index(n))
                .any(|k| cells[k] == cell)
        };
        cells[r.prop()] == cell || texts()
    }

    /// What an answer records at submit, one entry per response: its
    /// submitted cell and the input it reads, none for a value it
    /// records (ADR 0098). Its own response is left out when it reads no
    /// input (a blank `response=`). In the order the awards read them, an
    /// input of its own that none reads after those.
    pub fn answer_recorded(&self, answer: CompIdx) -> Vec<(CellIdx, Option<CompIdx>)> {
        let own = self.submit_pair(answer);
        let responses = self.answer_responses(answer);
        // Its own response is one of its `response` children's, a value it
        // records, or one of no input.
        let recorded_value =
            (self.response_components(answer).into_iter()).any(|r| self.submit_pair(r) == own);
        // A boolean answer's own response is its input's, which a `<when>`
        // naming that input has a `response` for too: recorded once. In a
        // copied answer that one is a copy of the input. The answer's own,
        // first here, stands in its place, after the `kept` before it.
        // So is a choice answer's, which reads the place chosen where the
        // `response` beside a `<parsons>` reads its text.
        // One of no input stands for none: its constant `NaN` is the same
        // cell as that of a `<number>` of `0/0`.
        let own_input = own.map(|(live, _)| live).filter(|&live| {
            let read: Vec<CellIdx> = self.reads_through(live).collect();
            CompIdx::below(self.components.len())
                .any(|c| read.iter().any(|&cell| self.is_own_response_cell(c, cell)))
        });
        let mut before = None;
        let mut kept = 0;
        let mut own_choice = None;
        let mut recorded: Vec<(CellIdx, Option<CompIdx>)> = responses
            .into_iter()
            .enumerate()
            .filter_map(|(k, (response, submitted))| {
                let read: Vec<CellIdx> = self.reads_through(response).collect();
                let is_own = own == Some((response, submitted));
                if !is_own && own_input.is_some_and(|live| read.contains(&live)) {
                    before.get_or_insert(kept);
                    return None;
                }
                let found: Vec<CompIdx> = (CompIdx::below(self.components.len()))
                    .filter(|&c| read.iter().any(|&cell| self.is_own_response_cell(c, cell)))
                    .collect();
                // The input itself over its copies: the answer's own child,
                // else the one made from an element.
                let input = found
                    .iter()
                    .copied()
                    .find(|&c| self.parent(c) == Some(answer))
                    .or_else(|| {
                        found
                            .iter()
                            .copied()
                            .find(|&c| self.components.dast_node[c.index()] != NodeId::NONE)
                    })
                    .or_else(|| found.first().copied())
                    .or_else(|| self.referents_input(answer, k));
                let choice = input.filter(|&c| {
                    let response = self.component_type(c).response();
                    matches!(response, Some(ResponseKind::Index(_)))
                });
                if is_own {
                    own_choice = choice;
                } else if choice.is_some() && choice == own_choice {
                    before.get_or_insert(kept);
                    return None;
                }
                let entry =
                    (input.is_some() || !is_own || recorded_value).then_some((submitted, input));
                kept += usize::from(entry.is_some());
                entry
            })
            .collect();
        if let Some(place) = before
            && own.is_some_and(|(_, own)| recorded.first().is_some_and(|&(s, _)| s == own))
        {
            recorded[..place].rotate_left(1);
        }
        recorded
    }

    /// What a press, a check work or `autoSubmit` submitted since this was
    /// last asked, in turn: answers and components scored as one block, and
    /// before its answers the container whose check work was pressed. Of an
    /// answer and its extends, which are one answer (REFERENCES-1.9), only
    /// those that were submitted.
    pub fn take_submitters(&mut self) -> Vec<Submitted> {
        let told = std::mem::take(self.submitters.get_mut());
        told.into_iter()
            .filter_map(|(key, number, left)| {
                let comp = self.find_key(key)?;
                Some(Submitted { comp, number, left })
            })
            .collect()
    }

    /// The document's scored item that answer `answer`, or a component
    /// scored as one block, counts in as the document stands, with its
    /// number, from 1: itself, or the outermost container around it that
    /// aggregates its scores, which counts as one. None for one that is no
    /// part of the score (in a `<setup>` or a `<solution>`, or in a case
    /// not taken). The items are those the document's credit averages, but
    /// for a container with nothing in it to score, which is no item, as in
    /// the current core.
    pub fn scored_item(&self, answer: CompIdx) -> Option<(usize, CompIdx)> {
        let mut number = 0;
        self.scored_item_in(self.root, answer, &mut number)
    }

    /// [`Self::scored_item`] among the items under `c`, `number` of which
    /// come before them.
    fn scored_item_in(
        &self,
        c: CompIdx,
        answer: CompIdx,
        number: &mut usize,
    ) -> Option<(usize, CompIdx)> {
        for k in self.component_children(c) {
            let ty = self.component_type(k);
            let on = |prop: usize| {
                let v = self.cells[self.comp_cells(k)[prop].index()];
                v != 0.0 && !v.is_nan()
            };
            if self.components.unscored.contains(&k) || !ty.gate_prop().is_none_or(on) {
                continue;
            }
            match ty.scored() {
                Some(Scored::Skip) => continue,
                Some(Scored::Item { .. }) => *number += 1,
                // An answer that could not be built.
                None if ty.plays(Role::Refused) => *number += 1,
                Some(Scored::Aggregates { when, .. }) if on(when) => {
                    let mut inside = 0;
                    let holds = self.scored_item_in(k, answer, &mut inside).is_some();
                    if holds || inside > 0 {
                        *number += 1;
                    }
                    if holds {
                        return Some((*number, k));
                    }
                    continue;
                }
                _ => {
                    let found = self.scored_item_in(k, answer, number);
                    if found.is_some() {
                        return found;
                    }
                    continue;
                }
            }
            if k == answer {
                return Some((*number, k));
            }
        }
        None
    }

    /// The cell that counts the submissions of `scored`, which an extend
    /// shares with what it extends.
    fn submissions_cell(&self, scored: CompIdx) -> Option<CellIdx> {
        let pi = self.component_type(scored).prop_index("numSubmissions")?;
        self.reads_through(self.comp_cells(scored)[pi]).last()
    }

    /// What of `fired`, the actions one act carried out, submitted
    /// something that counts its submissions with `answer`'s.
    pub(super) fn submitted_with<'a>(
        &'a self,
        answer: CompIdx,
        fired: &'a [(CompIdx, crate::components::Event)],
    ) -> impl Iterator<Item = CompIdx> + 'a {
        let count = self.submissions_cell(answer);
        fired.iter().map(|&(c, _)| c).filter(move |&c| {
            self.action(c, "submitAnswer").is_some() && self.submissions_cell(c) == count
        })
    }

    /// `requests` of an act that carried out `fired`, where each write of
    /// the count that an answer and its extends share is of the last of
    /// them: of several writes of one cell the first is kept
    /// (INTERACTION-2.4).
    pub(super) fn counted_together(
        &self,
        mut requests: Vec<Request>,
        fired: &[(CompIdx, crate::components::Event)],
    ) -> Vec<Request> {
        for &(c, _) in fired {
            if self.action(c, "submitAnswer").is_none() {
                continue;
            }
            let cells: Vec<CellIdx> = self
                .submitted_with(c, fired)
                .filter_map(|c| Some(*self.prop_cells(c, "numSubmissions")?.first()?))
                .collect();
            if cells.len() < 2 {
                continue;
            }
            let of = |r: &Request| cells.contains(&r.cell);
            let last = (requests.iter().filter(|r| of(r))).fold(0.0, |n, r| r.value.max(n));
            for r in requests.iter_mut().filter(|r| of(r)) {
                r.value = last;
            }
        }
        requests
    }

    /// The attempts `answer` has left where its own submissions take them;
    /// None under a section-wide check work, whose presses do, and for
    /// anything but an answer.
    pub(super) fn own_attempts_left(&self, answer: CompIdx) -> Option<f64> {
        let value = |prop| Some(self.cells[self.prop_cells(answer, prop)?.first()?.index()]);
        (value("delegateCheckWorkToAncestor")? != 1.0).then_some(value("numAttemptsLeft")?)
    }

    /// The input response `k` of answer `answer`, an extend built in cells
    /// of its own (in an iteration), reads: the one its referent's reads,
    /// as the answer shows it where it does.
    fn referents_input(&self, answer: CompIdx, k: usize) -> Option<CompIdx> {
        let source = self.referent(answer)?;
        if source == answer || self.component_type(source) != self.component_type(answer) {
            return None;
        }
        // Position by position, where the referent records every response.
        let recorded = self.answer_recorded(source);
        if recorded.len() != self.answer_responses(source).len() {
            return None;
        }
        let input = recorded.get(k)?.1?;
        let own = self.children(answer).find_map(|c| match c {
            Child::Component(c) if self.referent(c) == Some(input) => Some(c),
            _ => None,
        });
        Some(own.unwrap_or(input))
    }

    /// The name of each input [`answer_inputs`](Self::answer_inputs)
    /// gives, in its order, as a field of the answer's responses reaches
    /// it (ANSWERS-1.2): the names from the answer down to the
    /// input (`sec1.m`), or its own name for one outside the answer (a
    /// `forAnswer` input); `None` for an input with no name, which no
    /// field reaches.
    pub fn answer_response_names(&self, answer: CompIdx) -> Vec<Option<String>> {
        self.answer_inputs(answer)
            .into_iter()
            .map(|input| self.response_name(answer, input))
            .collect()
    }

    /// The source of each response [`answer_recorded`](Self::answer_recorded)
    /// gives, in its order: the name a field of the answer's responses
    /// reaches its input by, as [`answer_response_names`](Self::answer_response_names)
    /// gives it; `None` for a value it records, or an input with no name.
    /// A submitted event's `responseSources`.
    pub fn answer_response_sources(&self, answer: CompIdx) -> Vec<Option<String>> {
        self.answer_recorded(answer)
            .into_iter()
            .map(|(_, input)| input.and_then(|input| self.response_name(answer, input)))
            .collect()
    }

    /// Which iteration of `c`, a repeat, its child `below` is in, from 1;
    /// none for any other `c`.
    pub(crate) fn iteration_of(&self, c: CompIdx, below: CompIdx) -> Option<usize> {
        let r = self.structure.repeats.iter().find(|r| r.comp == c)?;
        let scope = self.components.scope[below.index()];
        r.iter_scopes
            .iter()
            .position(|&s| s == scope)
            .map(|k| k + 1)
    }

    /// The name of `input` as a field of `answer`'s responses reaches it
    /// (ANSWERS-1.2); `None` for an input with no name.
    fn response_name(&self, answer: CompIdx, input: CompIdx) -> Option<String> {
        let own = self.name(input)?.to_string();
        let mut path = vec![own];
        let mut below = input;
        let mut at = self.parent(input);
        while let Some(c) = at {
            if c == answer {
                path.reverse();
                return Some(path.join("."));
            }
            if let Some(n) = self.name(c) {
                // A repeat: the iteration the input is in, `r[2]`.
                path.push(match self.iteration_of(c, below) {
                    Some(k) => format!("{n}[{k}]"),
                    None => n.to_string(),
                });
            }
            below = c;
            at = self.parent(c);
        }
        // Outside the answer: its own name.
        Some(path.swap_remove(0))
    }

    /// A section's full number, such as "2.1": its own `number` cell,
    /// after its nearest section ancestor's full number when it includes
    /// its parent's and is no list item (ADR 0054). None for other
    /// components.
    pub fn section_number(&self, c: CompIdx) -> Option<String> {
        let ty = self.component_type(c);
        let numbered = ty.def().numbered?;
        let number = ty.aggregate_prop(AggOp::Count, Collection::SectionsThrough)?;
        let cells = self.comp_cells(c);
        let own = self.cells[cells[number].index()].to_string();
        if self.cells[cells[numbered.include_parent].index()] == 0.0 || self.is_list_item(c) {
            return Some(own);
        }
        let mut p = self.parent(c);
        while let Some(x) = p {
            if self.component_type(x).def().numbered.is_some() {
                return Some(format!("{}.{own}", self.section_number(x)?));
            }
            p = self.parent(x);
        }
        Some(own)
    }

    /// Whether numbered component `c` is an item of its parent's list
    /// (ADR 0054): always (a `<part>`), or its parent, the nearest
    /// ancestor the list items do not pass through (no structure, no
    /// `<page>`), makes its sectioning children its list's items (a
    /// `<problems>`).
    pub fn is_list_item(&self, c: CompIdx) -> bool {
        let flag = |c: CompIdx, prop: fn(&crate::components::Numbered) -> Option<usize>| {
            let Some(n) = self.component_type(c).def().numbered else {
                return false;
            };
            prop(&n).is_some_and(|p| self.cells[self.comp_cells(c)[p].index()] != 0.0)
        };
        if flag(c, |n| n.list_item) {
            return true;
        }
        let mut p = self.parent(c);
        while let Some(x) = p {
            if !self.component_type(x).passes_list_items() {
                return flag(x, |n| n.as_list);
            }
            p = self.parent(x);
        }
        false
    }

    /// A section's automatic title, such as "Section 2.1" or "Problem 3".
    pub fn section_title(&self, c: CompIdx) -> Option<String> {
        let number = self.section_number(c)?;
        let numbered = self.component_type(c).def().numbered?;
        let label = self.cells[self.comp_cells(c)[numbered.label].index()] as usize;
        Some(format!("{} {number}", (numbered.title)(label)))
    }
}
