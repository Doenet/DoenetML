//! What a host records of a submission: each response an answer submitted,
//! as the JavaScript core's `submitted` event gives them (`Answer.js`'s
//! `submitAnswer`). A host keeps these, so they are that core's exactly.

use crate::order::InOrder as _;
use serde_json::Value;

use super::elements::{Props, props};
use super::inputs::{choice_source, selected_index_places, shown_items};
use super::math::displayed_held_latex;
use super::read::{Reader, children_of_type, prop_cell};
use crate::components::ResponseKind;
use crate::dast::NodeId;
use crate::document::{CellIdx, Child, CompIdx, Document};
use crate::program::{SymKind, ValueType};

/// What a missing value shows as.
const BLANK: &str = "\u{ff3f}";

/// One response of a submission.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmittedResponse {
    /// Its value: a math's tree, a text, a number or a boolean; a list of
    /// them for a response that is a list.
    pub response: Value,
    /// Its value as text, a list's entries joined by commas.
    pub text: String,
    /// The type it is recorded as (`math`, `textList`, `point`, …).
    pub component_type: String,
    /// The name a field of the answer's responses reaches its input by
    /// (ANSWERS-1.2); none for a value it records or an input with none.
    pub source: Option<String>,
}

impl Document {
    /// The responses `answer` last submitted, for the event a host
    /// records: read just after the submission, while the choices chosen
    /// are those submitted.
    pub fn submission(&self, answer: CompIdx) -> Vec<SubmittedResponse> {
        let own_list = self.answer_submitted_list(answer);
        let own_cell = (self.component_type(answer).def().submit)
            .map(|submit| self.comp_cells(answer)[submit.submitted]);
        // The inputs that name it with `forAnswer`, then its own, each as
        // they stand in the document, then what it reads or names from
        // elsewhere, an input or a value, in the order it does.
        let mut recorded = self.answer_recorded(answer);
        recorded.order_by_key(|&(_, input)| match input {
            Some(input) if self.is_within(input, answer) => (1, input.index()),
            Some(input) if self.input_answer(input) == Some(answer) => (0, input.index()),
            _ => (2, 0),
        });
        recorded
            .into_iter()
            .flat_map(|(submitted, input)| {
                let own: &[CellIdx] = match own_cell == Some(submitted) {
                    true => &own_list,
                    false => &[],
                };
                let (response, text, component_type) = match input {
                    Some(input) => self.input_submission(input, submitted, own),
                    None => return self.recorded_submission(answer, submitted),
                };
                vec![SubmittedResponse {
                    response,
                    text,
                    component_type,
                    source: input.and_then(|input| {
                        self.marked_name(answer, submitted)
                            .or_else(|| self.input_path(answer, input))
                    }),
                }]
            })
            .collect()
    }

    /// The text a host records of the choice that choice input `input`
    /// shows at `place`, from 1, as [`submission`](Self::submission) gives
    /// it; none for no such place.
    pub fn choice_recorded_text(&self, input: CompIdx, place: f64) -> Option<String> {
        let maths = self.chooses_maths(input);
        let shown = shown_items(self, input, |cell| self.cells[cell.index()])?;
        self.choice_response(&shown, place, maths)
            .map(|(_, text)| text)
    }

    /// The text of the choice that choice input `input` shows at `place`,
    /// from 1, as it is shown (`x²`, where a submission records `x^2`);
    /// none for no such place.
    pub fn choice_shown_text(&self, input: CompIdx, place: f64) -> Option<String> {
        let shown = shown_items(self, input, |cell| self.cells[cell.index()])?;
        self.choice_response(&shown, place, false)
            .map(|(_, text)| text)
    }

    /// What planning told of the response of `answer` held in cell
    /// `submitted` (`recorded`): what it is recorded as, and after a space
    /// its name, if it has one.
    fn told(&self, answer: CompIdx, submitted: CellIdx) -> Option<(CompIdx, &str)> {
        let of = self.response_components(answer).into_iter().find(|&c| {
            self.component_type(c)
                .def()
                .submit
                .is_some_and(|s| self.comp_cells(c)[s.submitted] == submitted)
        })?;
        let told = self.text_of(self.cells[prop_cell(self, of, "recorded")?.index()])?;
        (!told.is_empty()).then_some((of, told))
    }

    /// The name of the component marked `isResponse` that the response of an
    /// input held in cell `submitted` is recorded under (`<math isResponse
    /// name="k" extend="$i"/>`); none where the input itself is named.
    fn marked_name(&self, answer: CompIdx, submitted: CellIdx) -> Option<String> {
        let (_, told) = self.told(answer, submitted)?;
        told.strip_prefix("input ").map(str::to_string)
    }

    /// The shortest path that names `input` from beside `answer`: `i`, or
    /// `b.i` where `i` alone names another (a copied answer's original's),
    /// or `r[2].i`; none where no path reaches it (one in a repeat with no
    /// name).
    fn input_path(&self, answer: CompIdx, input: CompIdx) -> Option<String> {
        let mut path = self.name(input)?.to_string();
        // A clone's from the document, where its original's name is taken.
        let written = self.components.dast_node[input.index()] != NodeId::NONE;
        let beside = self.parent(answer).filter(|_| written);
        let names_it = |path: &str| self.reaches(path, beside) == Some(input);
        let mut below = input;
        let mut at = self.parent(input);
        let mut found = names_it(&path).then(|| path.clone());
        while let Some(c) = at {
            // In a repeat, the iteration it is in, reached by name alone.
            let k = self.iteration_of(c, below);
            if k.is_some() && self.name(c).is_none() {
                return None;
            }
            if let Some(n) = self.name(c)
                && found.is_none()
            {
                let step = match k {
                    Some(k) => format!("{n}[{k}]"),
                    None => n.to_string(),
                };
                // From here to the input alone, else through each name
                // between.
                let own = path.rsplit('.').next().unwrap_or(&path);
                found = Some(format!("{step}.{own}")).filter(|path| names_it(path));
                path = format!("{step}.{path}");
                if found.is_none() {
                    found = names_it(&path).then(|| path.clone());
                }
            }
            below = c;
            at = self.parent(c);
        }
        found
    }

    /// The path of a value `answer` records under `name`, as its source
    /// names it: in a clone (`<section name="k" copy="$s"/>`), the clone's
    /// own where it has one, `k.n`.
    fn value_path(&self, answer: CompIdx, name: &str) -> String {
        if self.components.dast_node[answer.index()] == NodeId::NONE {
            let (head, rest) = name.split_at(name.find(['.', '[']).unwrap_or(name.len()));
            let own = std::iter::successors(self.parent(answer), |&c| self.parent(c))
                .filter_map(|c| self.name(c))
                .find_map(|n| self.reaches(&format!("{n}.{head}"), None))
                .and_then(|value| self.input_path(answer, value));
            if let Some(own) = own {
                return own + rest;
            }
        }
        name.to_string()
    }

    /// Whether `c` is somewhere inside `outer`.
    fn is_within(&self, c: CompIdx, outer: CompIdx) -> bool {
        std::iter::successors(self.parent(c), |&p| self.parent(p)).any(|p| p == outer)
    }

    /// What an answer submitted of `input`, whose submitted copy is cell
    /// `submitted`, or cells `list` of the places a choice input that
    /// selects several chose.
    fn input_submission(
        &self,
        input: CompIdx,
        submitted: CellIdx,
        list: &[CellIdx],
    ) -> (Value, String, String) {
        let ty = self.component_type(input);
        match ty.response() {
            Some(ResponseKind::Index(_)) => {
                let maths = self.chooses_maths(input);
                let kind = if maths { "math" } else { "text" };
                let several = !list.is_empty()
                    || prop_cell(self, input, "selectMultiple")
                        .is_some_and(|cell| self.cells[cell.index()] == 1.0);
                // Of choices that come and go, an answer records the
                // choices themselves, not their places (#4447); of one, the
                // place chosen now is the one submitted.
                let come_and_go = prop_cell(self, input, "liveRanks")
                    .is_some_and(|cell| !self.cells[cell.index()].is_nan());
                let places: Vec<f64> = if !list.is_empty() {
                    list.iter().map(|c| self.cells[c.index()]).collect()
                } else if !several
                    && !come_and_go
                    && self.value_types[submitted.index()] == ValueType::Number
                {
                    vec![self.cells[submitted.index()]]
                } else {
                    selected_index_places(self, input)
                };
                let by_choice = come_and_go && !list.is_empty();
                let from = if by_choice {
                    children_of_type(self, choice_source(self, input), "choice")
                } else {
                    shown_items(self, input, |cell| self.cells[cell.index()]).unwrap_or_default()
                };
                let chosen: Vec<(Value, String)> = places
                    .into_iter()
                    .filter_map(|place| self.choice_response(&from, place, maths))
                    .collect();
                if !several {
                    let (value, text) = chosen
                        .into_iter()
                        .next()
                        .unwrap_or_else(|| (BLANK.into(), BLANK.into()));
                    return (value, text, kind.into());
                }
                // Choices written in the answer itself are recorded as of
                // the type of one, as that core does.
                let written = std::iter::successors(Some(input), |&c| self.referent(c))
                    .any(|c| self.components.dast_node[c.index()] != NodeId::NONE);
                let (values, texts): (Vec<Value>, Vec<String>) = chosen.into_iter().unzip();
                let kind = if written {
                    format!("{kind}List")
                } else {
                    kind.into()
                };
                (Value::Array(values), texts.join(", "), kind)
            }
            Some(ResponseKind::Math(_)) if self.takes_list(input) => {
                let (value, text) = self.math_response(submitted);
                match entries(&value) {
                    Some(items) => (Value::Array(items), text, "mathList".into()),
                    None if self.cells[submitted.index()].is_nan() => {
                        (Value::Array(Vec::new()), String::new(), "mathList".into())
                    }
                    None => (Value::Array(vec![value]), text, "mathList".into()),
                }
            }
            Some(ResponseKind::Math(_)) => {
                let (value, text) = self.math_response(submitted);
                let kind = if ty.tag() == "matrixInput" {
                    "matrix"
                } else {
                    "math"
                };
                (value, text, kind.into())
            }
            Some(ResponseKind::Boolean(_)) => {
                let on = self.cells[submitted.index()] == 1.0;
                (on.into(), on.to_string(), "boolean".into())
            }
            _ => self.value_submission(submitted),
        }
    }

    /// What `answer` submitted of a value of the document, in cell
    /// `submitted`, as the type its response says it is (`recorded`).
    fn recorded_submission(&self, answer: CompIdx, submitted: CellIdx) -> Vec<SubmittedResponse> {
        let (mut response, mut text, mut component_type) = self.value_submission(submitted);
        let mut source = None;
        if let Some((of, told)) = self.told(answer, submitted) {
            let (kind, name) = told.split_once(' ').unwrap_or((told, ""));
            // A list of texts whose count only the run knows, held by none.
            if kind == "untold" {
                return Vec::new();
            }
            // One of a live count: its entries, none past its end.
            if kind == "live" {
                let listed = self.recorded_entries(of, true).unwrap_or_default();
                let (items, texts): (Vec<Value>, Vec<String>) = listed.into_iter().unzip();
                return vec![SubmittedResponse {
                    response: Value::Array(items),
                    text: texts.join(", "),
                    component_type: name.into(),
                    source: None,
                }];
            }
            component_type = kind.into();
            // The entries of a property, a response each.
            if kind == "each" {
                let texts = self.math_item_texts(submitted);
                let (items, texts) = match (entries(&response), texts) {
                    (Some(items), Some(texts)) => (items, texts),
                    _ => (vec![response], vec![text]),
                };
                return (items.into_iter().zip(texts))
                    .map(|(entry, text)| SubmittedResponse {
                        text,
                        response: as_vector(entry),
                        component_type: name.into(),
                        source: None,
                    })
                    .collect();
            }
            source = (!name.is_empty()).then(|| self.value_path(answer, name));
            let listed = self.recorded_entries(of, false);
            match kind {
                _ if listed.is_some() => {
                    let (items, texts): (Vec<Value>, Vec<String>) =
                        listed.into_iter().flatten().unzip();
                    (response, text) = (Value::Array(items), texts.join(", "));
                }
                "boolean" => {
                    let on = self.cells[submitted.index()] == 1.0;
                    (response, text) = (on.into(), on.to_string());
                }
                _ if kind.ends_with("List") => {
                    let kept = std::mem::take(&mut response);
                    response = Value::Array(match entries(&kept) {
                        Some(items) => items.into_iter().map(as_vector).collect(),
                        None if self.cells[submitted.index()].is_nan() => Vec::new(),
                        None => vec![as_vector(kept)],
                    });
                    if response.as_array().is_some_and(Vec::is_empty) {
                        text = String::new();
                    }
                }
                "point" | "vector" | "coords" => response = as_vector(response),
                _ => {}
            }
        }
        vec![SubmittedResponse {
            response,
            text,
            component_type,
            source,
        }]
    }

    /// What an answer submitted of a value it records (ADR 0098).
    fn value_submission(&self, submitted: CellIdx) -> (Value, String, String) {
        let v = self.cells[submitted.index()];
        match self.value_types[submitted.index()] {
            ValueType::Text => {
                let text = self.text_of(v).unwrap_or_default().to_string();
                (text.clone().into(), text, "text".into())
            }
            ValueType::Math => {
                let (value, text) = self.math_response(submitted);
                (value, text, "math".into())
            }
            _ => {
                let text = crate::program::texts::js_number_text(v);
                let value = match serde_json::Number::from_f64(v) {
                    Some(n) => Value::Number(n),
                    // As that core writes one JSON has no form for.
                    None => special_number(&text),
                };
                (value, text, "number".into())
            }
        }
    }

    /// Whether each choice of choice input `input` holds one math alone: it
    /// records maths then (TYPES-1.1), as an answer's `<choice>`s do too.
    fn chooses_maths(&self, input: CompIdx) -> bool {
        let choices = children_of_type(self, choice_source(self, input), "choice");
        // An error's box in place of what a choice holds is no math.
        let boxes = self.error_boxes();
        let in_error = |choice: CompIdx| {
            boxes.iter().any(|b| {
                b.place == crate::document::BoxPlace::Instead && self.parent(b.at) == Some(choice)
            })
        };
        !choices.is_empty()
            && choices
                .iter()
                .all(|&c| self.choice_math(c).is_some() && !in_error(c))
    }

    /// The math a `<choice>` holds alone, as a number is too; none for one
    /// with anything beside it, the space around it included.
    fn choice_math(&self, choice: CompIdx) -> Option<CellIdx> {
        let mut children = self.children(choice);
        let (Some(Child::Component(_)), None) = (children.next(), children.next()) else {
            return None;
        };
        prop_cell(self, choice, "recordedMath")
            .filter(|cell| self.value_types[cell.index()] == ValueType::Math)
    }

    /// The entries response `c` submitted of a list of texts or booleans it
    /// holds one cell each of; none for any other response. Where it is
    /// `live`, those after the last that holds a value are past its end.
    fn recorded_entries(&self, c: CompIdx, live: bool) -> Option<Vec<(Value, String)>> {
        let (_, submitted) = self.list_response(c)?;
        let ty = self.component_type(c);
        let flags = ty.shape().sequence_position("submittedFlags")?;
        let cells = self.comp_cells(c);
        let flags: Vec<CellIdx> = ty
            .sequence_slots(cells.len(), flags)
            .map(|pi| cells[pi])
            .collect();
        let held = |&(k, cell): &(usize, &CellIdx)| {
            !self.cells[cell.index()].is_nan()
                || flags
                    .get(k)
                    .is_some_and(|c| !self.cells[c.index()].is_nan())
        };
        let count = match live {
            true => submitted
                .iter()
                .enumerate()
                .filter(held)
                .last()
                .map_or(0, |(k, _)| k + 1),
            false => submitted.len(),
        };
        Some(
            submitted[..count]
                .iter()
                .enumerate()
                .map(|(k, &cell)| {
                    let v = self.cells[cell.index()];
                    if self.value_types[cell.index()] == ValueType::Text && !v.is_nan() {
                        let text = self.text_of(v).unwrap_or_default().to_string();
                        return (text.clone().into(), text);
                    }
                    let on = flags
                        .get(k)
                        .is_some_and(|cell| self.cells[cell.index()] == 1.0);
                    (on.into(), on.to_string())
                })
                .collect(),
        )
    }

    /// A math cell's tree and its text, the blank where it holds none.
    fn math_response(&self, cell: CellIdx) -> (Value, String) {
        match serde_json::from_str(&self.math_ast(cell)) {
            Ok(value) => (with_special_numbers(value), self.math_text(cell)),
            Err(_) => (BLANK.into(), BLANK.into()),
        }
    }

    /// The value of the choice at `place` (from 1) of `choices`, and its
    /// text: a math where `maths`; none for no place of one.
    fn choice_response(
        &self,
        choices: &[CompIdx],
        place: f64,
        maths: bool,
    ) -> Option<(Value, String)> {
        let at = (place.fract() == 0.0 && place >= 1.0).then(|| place as usize - 1)?;
        let choice = *choices.get(at)?;
        if maths {
            let math = self.choice_math(choice)?;
            return Some(self.math_response(math));
        }
        let text = prop_cell(self, choice, "text")
            .and_then(|cell| self.text_of(self.cells[cell.index()]))
            .map_or_else(|| self.rendered_text(choice), str::to_string);
        Some((text.clone().into(), text))
    }
}

/// What each response shows in the text `k` of an answer's whole record of
/// several (`$a.currentResponses`): its renderer and that one's props, in
/// the order the text joins them. None for any other component, and for a
/// record showing nothing.
pub(super) fn record_entries(r: &mut Reader<'_>, k: CompIdx) -> Option<Vec<(&'static str, Props)>> {
    let doc = r.doc;
    let name = doc.components.prop_of.get(&k)?;
    if !matches!(&**name, "currentResponses" | "submittedResponses")
        || doc.component_type(k).tag() != "text"
        || doc.components.dast_node[k.index()] != NodeId::NONE
        || r.text(k, "value").is_empty()
    {
        return None;
    }
    let made_by = |cell: CellIdx| {
        let instr = doc.program.producer_of(cell)?;
        doc.program
            .sym_kind(&doc.program.instrs[instr.index()].op)
            .zip(Some(doc.program.needs(cell).inputs().collect::<Vec<_>>()))
    };
    // What was submitted is chosen once something is.
    let value = prop_cell(doc, k, "value")?;
    let joined = match made_by(value) {
        Some(_) => value,
        None => doc.program.needs(value).inputs().last()?,
    };
    let Some((
        SymKind::Join {
            booleans: false, ..
        },
        entries,
    )) = made_by(joined)
    else {
        return None;
    };
    let answer = *doc.components.settings_from.get(&k)?;
    let held: Vec<CellIdx> = (doc.answer_responses(answer).into_iter())
        .flat_map(|(live, submitted)| [live, submitted])
        .collect();
    let mut out = Vec::new();
    for entry in entries {
        // A math is joined as its text to some digits, a boolean as its word.
        let of = match made_by(entry) {
            _ if held.contains(&entry) => entry,
            Some((SymKind::MathText { number, .. }, inputs)) => inputs[usize::from(number)],
            Some((SymKind::Join { booleans: true, .. }, inputs)) if inputs.len() == 1 => inputs[0],
            _ => entry,
        };
        out.push(match doc.value_types[of.index()] {
            ValueType::Text => {
                let shown = if r.missing_cell(of) {
                    BLANK.into()
                } else {
                    doc.text_of(r.cell(of)).unwrap_or_default().to_string()
                };
                ("text", props([("value", shown.into())]))
            }
            ValueType::Number if matches!(made_by(entry), Some((SymKind::Join { .. }, _))) => {
                let shown = match r.cell(of) {
                    v if crate::program::is_missing(v) => BLANK.into(),
                    v => (v == 1.0).into(),
                };
                ("boolean", props([("value", shown)]))
            }
            _ => {
                let latex = displayed_held_latex(r, k, of);
                let inline = ("renderMode", "inline".into());
                ("math", props([("latex", latex.into()), inline]))
            }
        });
    }
    Some(out)
}

/// A point's tree as that core holds one: a vector, not a tuple.
fn as_vector(mut value: Value) -> Value {
    if let Value::Array(items) = &mut value
        && items.first().is_some_and(|head| head == "tuple")
    {
        items[0] = "vector".into();
    }
    value
}

/// A number JSON has no form for, `NaN` or `Infinity`, as that core writes
/// it.
fn special_number(text: &str) -> Value {
    serde_json::json!({ "objectType": "special-numeric", "stringValue": text })
}

/// `tree` with each number JSON has no form for as that core writes it.
fn with_special_numbers(tree: Value) -> Value {
    match tree {
        Value::Array(items) => items.into_iter().map(with_special_numbers).collect(),
        Value::Object(o) => match o.get("$").and_then(Value::as_str) {
            Some("Inf") => special_number("Infinity"),
            Some("-Inf") => special_number("-Infinity"),
            Some("NaN") => special_number("NaN"),
            _ => Value::Object(o),
        },
        other => other,
    }
}

/// The entries of a list's tree (`["list", 1, 2]`); none for no list.
fn entries(value: &Value) -> Option<Vec<Value>> {
    match value {
        Value::Array(items) if items.first().is_some_and(|head| head == "list") => {
            Some(items[1..].to_vec())
        }
        _ => None,
    }
}
