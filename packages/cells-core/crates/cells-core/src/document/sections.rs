//! Answers and sections as a reader sees them: submitting an answer, its
//! responses and inputs, and a section's number and automatic title.

use super::*;
use crate::components::{AggOp, Collection, ResponseKind};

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

    /// An answer's responses as (live cell, submitted cell): its own pair,
    /// then one per `response` child its awards reference, each once.
    pub fn answer_responses(&self, answer: CompIdx) -> Vec<(CellIdx, CellIdx)> {
        // What a submit copies of `c`: its response, and where it goes.
        let pair = |c: CompIdx| {
            let submit = self.component_type(c).def().submit?;
            let cells = self.comp_cells(c);
            Some((cells[submit.response], cells[submit.submitted]))
        };
        let mut out: Vec<(CellIdx, CellIdx)> = pair(answer).into_iter().collect();
        for r in self.response_components(answer) {
            if let Some(pair) = pair(r)
                && !out.contains(&pair)
            {
                out.push(pair);
            }
        }
        out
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
    /// when its response is one value. Its response is then the first
    /// that [`answer_recorded`](Self::answer_recorded) gives.
    pub fn answer_submitted_list(&self, answer: CompIdx) -> Vec<CellIdx> {
        self.list_response(answer)
            .map(|(_, submitted)| submitted)
            .unwrap_or_default()
    }

    /// An answer's `response` components, in order: its own children,
    /// and those in the iterations of a `<repeat>` in it (ANSWERS-1.2).
    fn response_components(&self, answer: CompIdx) -> Vec<CompIdx> {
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

    /// The answer whose credit input `input` shows: the first, in
    /// document order, of those that read it (its own answer, or one its
    /// `forAnswer` names, ADR 0094); none when no answer reads it.
    pub fn input_answer(&self, input: CompIdx) -> Option<CompIdx> {
        let by_input = self.built.input_answers.get_or_init(|| {
            let mut by_input = vec![None; self.n_components()];
            let mut todo = vec![self.root];
            while let Some(c) = todo.pop() {
                let ty = self.component_type(c);
                if ty.def().submit.is_some() && ty.scored().is_some() {
                    for i in self.answer_inputs(c) {
                        by_input[i.index()].get_or_insert(c);
                    }
                }
                let mut kids: Vec<CompIdx> = self
                    .children(c)
                    .filter_map(|ch| match ch {
                        Child::Component(k) => Some(k),
                        Child::Text(_) => None,
                    })
                    .collect();
                kids.reverse();
                todo.extend(kids);
            }
            by_input
        });
        by_input.get(input.index()).copied().flatten()
    }

    /// The cell holding input `input`'s own credit under `answer`: the
    /// `creditAchieved` of the answer's response reading it, which holds
    /// one when the answer colors its inputs separately
    /// (`colorInputsSeparately`, ADR 0077) and an award of it reads the
    /// input and gives anything; NaN otherwise, and the input then shows
    /// the answer's credit. None when no response of the answer reads
    /// the input.
    pub fn answer_input_credit(&self, answer: CompIdx, input: CompIdx) -> Option<CellIdx> {
        self.component_type(input).response()?;
        self.response_components(answer).into_iter().find_map(|r| {
            let ty = self.component_type(r);
            let cells = self.comp_cells(r);
            self.is_response_cell(input, cells[ty.def().submit?.response])
                .then(|| ty.prop_index("creditAchieved").map(|k| cells[k]))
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
    fn is_response_cell(&self, c: CompIdx, cell: CellIdx) -> bool {
        let ty = self.component_type(c);
        let cells = self.comp_cells(c);
        let Some(r) = ty.response() else {
            return false;
        };
        // A choice input beside other inputs, or written elsewhere with
        // `forAnswer`, is read as the text of the choice chosen (#4604),
        // and one an award names by its `selectedValue` as that, which is
        // the same cell only where the load keeps both. A cell the load
        // doesn't keep is no answer's reading.
        let texts = || {
            matches!(r, ResponseKind::Index(_))
                && self.is_live(cell)
                && ["responseValue", "responseValues", "selectedValue"]
                    .iter()
                    .filter_map(|n| ty.prop_index(n))
                    .any(|k| cells[k] == cell)
        };
        cells[r.prop()] == cell || texts()
    }

    /// What an answer records at submit, one entry per response: its
    /// submitted cell and the input it reads, none for a value it
    /// records (ADR 0098). Its own response is left out when it reads no
    /// input (a blank `response=`).
    pub fn answer_recorded(&self, answer: CompIdx) -> Vec<(CellIdx, Option<CompIdx>)> {
        let reads = |c: CompIdx, cell: CellIdx| self.is_response_cell(c, cell);
        let own = self.component_type(answer).def().submit.is_some();
        let responses = self.answer_responses(answer);
        // A boolean answer's own response is its input's, which a `<when>`
        // naming that input has a `response` for too: recorded once.
        let first = responses.first().filter(|_| own).map(|&(live, _)| live);
        responses
            .into_iter()
            .enumerate()
            .filter(|&(k, (live, _))| k == 0 || Some(live) != first)
            .filter_map(|(k, (response, submitted))| {
                let found: Vec<CompIdx> = (CompIdx::below(self.components.len()))
                    .filter(|&c| reads(c, response))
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
                (input.is_some() || !(own && k == 0)).then_some((submitted, input))
            })
            .collect()
    }

    /// The input response `k` of answer `answer`, an extend built in cells
    /// of its own (in an iteration), reads: the one its referent's reads,
    /// as the answer shows it where it does.
    fn referents_input(&self, answer: CompIdx, k: usize) -> Option<CompIdx> {
        let source = self.components.referent(answer)?;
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
            Child::Component(c) if self.components.referent(c) == Some(input) => Some(c),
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
                let k = self
                    .structure
                    .repeats
                    .iter()
                    .find(|r| r.comp == c)
                    .and_then(|r| {
                        r.iter_scopes
                            .iter()
                            .position(|&s| s == self.components.scope[below.index()])
                    });
                path.push(match k {
                    Some(k) => format!("{n}[{}]", k + 1),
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
