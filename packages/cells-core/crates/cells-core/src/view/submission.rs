//! What a host records of a submission: each response an answer submitted,
//! as the JavaScript core's `submitted` event gives them (`Answer.js`'s
//! `submitAnswer`). A host keeps these, so they are that core's exactly.

use serde_json::Value;

use super::inputs::{choice_source, selected_index_places, shown_items};
use super::read::{children_of_type, prop_cell};
use crate::components::ResponseKind;
use crate::dast::NodeId;
use crate::document::{CellIdx, Child, CompIdx, Document};
use crate::program::ValueType;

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
        let sources = self.answer_response_sources(answer);
        let own_list = self.answer_submitted_list(answer);
        // The inputs that name it with `forAnswer`, then its own, each as
        // they stand in the document, then the values it records.
        let mut recorded: Vec<_> = self
            .answer_recorded(answer)
            .into_iter()
            .zip(sources)
            .enumerate()
            .collect();
        recorded.sort_by_key(|&(_, ((_, input), _))| match input {
            Some(input) => (u8::from(self.is_within(input, answer)), input.index()),
            None => (2, 0),
        });
        recorded
            .into_iter()
            .map(|(k, ((submitted, input), source))| {
                let own: &[CellIdx] = if k == 0 { &own_list } else { &[] };
                let (response, text, component_type) = match input {
                    Some(input) => self.input_submission(input, submitted, own),
                    None => self.value_submission(submitted),
                };
                SubmittedResponse {
                    response,
                    text,
                    component_type,
                    source,
                }
            })
            .collect()
    }

    /// The text a host records of the choice that choice input `input`
    /// shows at `place`, from 1, as [`submission`](Self::submission) gives
    /// it; none for no such place.
    pub fn choice_recorded_text(&self, input: CompIdx, place: f64) -> Option<String> {
        let maths = self.chooses_maths(input);
        self.choice_response(input, place, maths)
            .map(|(_, text)| text)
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
                let places: Vec<f64> = if !list.is_empty() {
                    list.iter().map(|c| self.cells[c.index()]).collect()
                } else if !several && self.value_types[submitted.index()] == ValueType::Number {
                    vec![self.cells[submitted.index()]]
                } else {
                    selected_index_places(self, input)
                };
                let chosen: Vec<(Value, String)> = places
                    .into_iter()
                    .filter_map(|place| self.choice_response(input, place, maths))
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
                let written = std::iter::successors(Some(input), |&c| self.components.referent(c))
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
            _ => (
                serde_json::Number::from_f64(v).map_or(Value::Null, Value::Number),
                crate::program::texts::js_number_text(v),
                "number".into(),
            ),
        }
    }

    /// Whether each choice of choice input `input` holds one math alone: it
    /// records maths then (TYPES-1.1), as an answer's `<choice>`s do too.
    fn chooses_maths(&self, input: CompIdx) -> bool {
        let choices = children_of_type(self, choice_source(self, input), "choice");
        !choices.is_empty() && choices.iter().all(|&c| self.choice_math(c).is_some())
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

    /// A math cell's tree and its text, the blank where it holds none.
    fn math_response(&self, cell: CellIdx) -> (Value, String) {
        match serde_json::from_str(&self.math_ast(cell)) {
            Ok(value) => (value, self.math_text(cell)),
            Err(_) => (BLANK.into(), BLANK.into()),
        }
    }

    /// The value of the choice `input` shows at `place` (from 1), and its
    /// text: a math where `maths`; none for no place of one.
    fn choice_response(&self, input: CompIdx, place: f64, maths: bool) -> Option<(Value, String)> {
        let shown = shown_items(self, input, |cell| self.cells[cell.index()])?;
        let at = (place.fract() == 0.0 && place >= 1.0).then(|| place as usize - 1)?;
        let choice = *shown.get(at)?;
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

/// The entries of a list's tree (`["list", 1, 2]`); none for no list.
fn entries(value: &Value) -> Option<Vec<Value>> {
    match value {
        Value::Array(items) if items.first().is_some_and(|head| head == "list") => {
            Some(items[1..].to_vec())
        }
        _ => None,
    }
}
