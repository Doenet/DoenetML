//! A `<matching>` as the prototype's renderer draws it (#3349), the
//! props the current core's `Matching` sends: its premises and its
//! responses as its own children, in the order shown, and each named by
//! its slot, its place shown, from 1. The order written, which pairs a
//! premise with its response (a `<match>` holds them together), is not
//! told: a slot's child, text and matches are those of the item shown
//! there.

use crate::order::InOrder as _;
use serde_json::Value;

use crate::document::{Child, CompIdx, Document};

use super::elements::Props;
use super::inputs::presentation;
use super::read::{Reader, flag, hidden_by_hide, is_tag, prop_cell};

/// The premises and the responses of matching `c`, each in the order
/// written: its own and its `<match>`es', as its planner reaches them; a
/// card sort's cards, through its `<pile>`s, are its premises.
fn written(doc: &Document, c: CompIdx) -> (Vec<CompIdx>, Vec<CompIdx>) {
    fn walk(doc: &Document, c: CompIdx, premises: &mut Vec<CompIdx>, responses: &mut Vec<CompIdx>) {
        for child in doc.children(c) {
            let Child::Component(k) = child else {
                continue;
            };
            if is_tag(doc, k, "premise") || is_tag(doc, k, "card") {
                premises.push(k);
            } else if is_tag(doc, k, "matchResponse") {
                responses.push(k);
            } else if is_tag(doc, k, "match") || is_tag(doc, k, "pile") {
                walk(doc, k, premises, responses);
            }
        }
    }
    let (mut premises, mut responses) = (Vec::new(), Vec::new());
    walk(doc, c, &mut premises, &mut responses);
    (premises, responses)
}

/// The values of `c`'s named sequence `name`, or none.
pub(crate) fn sequence(r: &mut Reader<'_>, c: CompIdx, name: &str) -> Vec<f64> {
    let doc = r.doc;
    let ty = doc.component_type(c);
    let Some(i) = ty.shape().sequences().iter().position(|s| *s == name) else {
        return Vec::new();
    };
    let cells = doc.comp_cells(c);
    let at: Vec<_> = ty
        .sequence_slots(cells.len(), i)
        .filter_map(|pi| cells.get(pi).copied())
        .collect();
    at.into_iter().map(|cell| r.cell(cell)).collect()
}

/// A place written, from 1, of `n` items, as an index.
fn place(x: f64, n: usize) -> Option<usize> {
    (x.fract() == 0.0 && x >= 1.0 && x <= n as f64).then(|| x as usize - 1)
}

/// The places written of the items in the order shown, from 1: `order`
/// when it names each of `n` items once, the order written otherwise.
fn shown_order(order: &[f64], n: usize) -> Vec<usize> {
    let mut seen = vec![false; n];
    let picked: Option<Vec<usize>> = order
        .iter()
        .map(|&x| {
            let k = place(x, n)?;
            (!std::mem::replace(&mut seen[k], true)).then_some(k)
        })
        .collect();
    match picked {
        Some(p) if p.len() == n => p,
        _ => (0..n).collect(),
    }
}

/// The responses' order shown: the `responseOrder` list's entries.
fn response_order(r: &mut Reader<'_>, c: CompIdx, m: usize) -> Vec<f64> {
    let Some(cell) = prop_cell(r.doc, c, "responseOrder") else {
        return Vec::new();
    };
    // A card sort's is none, which nothing keeps.
    if r.kept(cell).is_none_or(f64::is_nan) && m == 0 {
        return Vec::new();
    }
    match serde_json::from_str::<Value>(&r.doc.math_ast(cell)) {
        Ok(Value::Array(a)) if a.first().and_then(Value::as_str) == Some("list") => {
            a[1..].iter().filter_map(Value::as_f64).collect()
        }
        Ok(Value::Number(x)) => x.as_f64().into_iter().collect(),
        _ => Vec::new(),
    }
}

/// What matching `c` shows, as the renderer is sent it.
pub(crate) struct Shown {
    /// Its premises in the order shown, then its responses.
    pub(crate) premises: Vec<CompIdx>,
    pub(crate) responses: Vec<CompIdx>,
    /// For each premise shown, its place written.
    premise_written: Vec<usize>,
    /// For each response written, its slot.
    response_slot_of: Vec<usize>,
}

pub(crate) fn shown(r: &mut Reader<'_>, c: CompIdx) -> Shown {
    let (premises, responses) = written(r.doc, c);
    let (n, m) = (premises.len(), responses.len());
    let p_order = shown_order(&sequence(r, c, "premiseOrder"), n);
    let r_order = shown_order(&response_order(r, c, m), m);
    let mut response_slot_of = vec![0; m];
    for (slot, &k) in r_order.iter().enumerate() {
        response_slot_of[k] = slot + 1;
    }
    Shown {
        premises: p_order.iter().map(|&k| premises[k]).collect(),
        responses: r_order.iter().map(|&k| responses[k]).collect(),
        premise_written: p_order,
        response_slot_of,
    }
}

/// The children matching `c` is sent: its premises as shown, then its
/// responses as shown (`Tree::in_order`).
pub(crate) fn shown_children<'d>(r: &mut Reader<'d>, c: CompIdx) -> Vec<Child<'d>> {
    let s = shown(r, c);
    s.premises
        .into_iter()
        .chain(s.responses)
        .filter(|&k| !item_hidden(r, c, k))
        .map(Child::Component)
        .collect()
}

/// Whether item `k` of `c` is hidden, by its own `hide` or that of a
/// `<pile>` it is in.
fn item_hidden(r: &mut Reader<'_>, c: CompIdx, k: CompIdx) -> bool {
    let doc = r.doc;
    std::iter::successors(Some(k), |&x| doc.parent(x).filter(|&p| p != c))
        .any(|x| hidden_by_hide(r, x))
}

pub(crate) fn matching_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let mut out = Props::new();
    presentation(r, c, &mut out);
    let s = shown(r, c);
    // A hidden item is not sent (`Tree::child_body`), so the children sent
    // count only those shown; a hidden one's slot is not active and names
    // no child.
    let mut next = 0i64;
    let mut slots = |items: &[CompIdx], r: &mut Reader<'_>| -> (Vec<i64>, Vec<usize>) {
        let mut indices = Vec::with_capacity(items.len());
        let mut active = Vec::new();
        for (slot, &k) in items.iter().enumerate() {
            if item_hidden(r, c, k) {
                indices.push(-1);
            } else {
                indices.push(next);
                next += 1;
                active.push(slot + 1);
            }
        }
        (indices, active)
    };
    let (premise_indices, active_premises) = slots(&s.premises, r);
    let (response_indices, active_responses) = slots(&s.responses, r);
    // Each item's text with its white space collapsed to single spaces and
    // trimmed, as the current core's `clean`.
    let text = |r: &mut Reader<'_>, items: &[CompIdx]| -> Vec<String> {
        items.iter().map(|&k| item_text(r.doc, k)).collect()
    };
    let premise_texts = text(r, &s.premises);
    let response_texts = text(r, &s.responses);
    // Each premise's matches, a mask of the responses by place written
    // (bit `k` for response `k + 1`), as response slots.
    let masks = sequence(r, c, "matchState");
    let open_sort = is_tag(r.doc, c, "cardSort");
    let matched: Vec<Vec<usize>> = if open_sort {
        // A card sort's card is matched to its pile, by number, when it
        // is shown and in one.
        s.premise_written
            .iter()
            .zip(&premise_indices)
            .map(|(&p, &index)| {
                let pile = masks.get(p).copied().unwrap_or(0.0);
                if index >= 0 && pile.fract() == 0.0 && pile >= 1.0 {
                    vec![pile as usize]
                } else {
                    Vec::new()
                }
            })
            .collect()
    } else {
        s.premise_written
            .iter()
            .map(|&p| {
                let mask = masks.get(p).copied().unwrap_or(0.0);
                let mask = if mask.is_finite() && mask >= 0.0 {
                    mask as u64
                } else {
                    0
                };
                let mut slots: Vec<usize> = s
                    .response_slot_of
                    .iter()
                    .enumerate()
                    .filter(|&(k, _)| k < 64 && mask & (1 << k) != 0)
                    .map(|(_, &slot)| slot)
                    .collect();
                slots.order();
                slots
            })
            .collect()
    };
    if open_sort {
        // The student's piles, in pile-number order, each with the slots
        // of its cards in the order shown.
        let mut piles: Vec<(usize, Vec<usize>)> = Vec::new();
        for (slot, list) in matched.iter().enumerate() {
            for &pile in list {
                match piles.iter_mut().find(|(p, _)| *p == pile) {
                    Some((_, slots)) => slots.push(slot + 1),
                    None => piles.push((pile, vec![slot + 1])),
                }
            }
        }
        piles.order_by_key(|(p, _)| *p);
        let piles: Vec<Value> = piles
            .into_iter()
            .map(|(pile, slots)| serde_json::json!({ "pile": pile, "cardSlots": slots }))
            .collect();
        out.insert("openSort".into(), true.into());
        out.insert("piles".into(), piles.into());
        let hint = if r.bool(c, "showNumPiles") {
            r.num(c, "numKeyPiles").into()
        } else {
            Value::Null
        };
        out.insert("numPilesHint".into(), hint);
    }

    let num = |r: &mut Reader<'_>, name: &str| -> f64 {
        if prop_cell(r.doc, c, name).is_none() {
            f64::NAN
        } else {
            r.num(c, name)
        }
    };
    let credit = num(r, "credit");
    let left = num(r, "numAttemptsLeft");
    out.insert("numPremises".into(), s.premises.len().into());
    out.insert("numResponses".into(), s.responses.len().into());
    out.insert("premiseSlotChildIndices".into(), premise_indices.into());
    out.insert("responseSlotChildIndices".into(), response_indices.into());
    out.insert("activePremiseSlots".into(), active_premises.into());
    out.insert("activeResponseSlots".into(), active_responses.into());
    out.insert("premiseSlotTexts".into(), premise_texts.into());
    out.insert("responseSlotTexts".into(), response_texts.into());
    out.insert("matchedResponseSlots".into(), matched.into());
    let multiple = !open_sort && r.bool(c, "allowMultipleMatches");
    out.insert("allowMultipleMatches".into(), multiple.into());
    out.insert("premisesLabel".into(), r.text(c, "premisesLabel").into());
    out.insert("responsesLabel".into(), r.text(c, "responsesLabel").into());
    out.insert("justSubmitted".into(), r.bool(c, "justSubmitted").into());
    // The places shown of the premises to check again just after a
    // submission (`showItemFeedback`, #3349), as the core computes them: a
    // list of places, from 1.
    let feedback: Vec<usize> = match prop_cell(r.doc, c, "itemFeedback") {
        Some(cell) => {
            r.cell(cell);
            r.doc
                .math_text(cell)
                .split(|ch: char| !ch.is_ascii_digit())
                .filter_map(|n| n.parse().ok())
                .collect()
        }
        None => Vec::new(),
    };
    out.insert("numItemFeedback".into(), feedback.len().into());
    out.insert("itemFeedback".into(), feedback.into());
    out.insert(
        "creditAchieved".into(),
        (if credit.is_nan() { 0.0 } else { credit }).into(),
    );
    out.insert("numAttemptsLeft".into(), left.into());
    // Colored only where correctness is shown and colored
    // (answer.color-correctness).
    let show = r.bool(c, "showCorrectness");
    let color = show && r.bool(c, "colorCorrectness");
    out.insert("showCorrectness".into(), show.into());
    out.insert("colorCorrectness".into(), color.into());
    out.insert("fixed".into(), false.into());
    out.insert("hidden".into(), false.into());
    // Its `<description>` is sent as `descriptionElementId`
    // (`presentation`), not among its children.
    out.insert("descriptionChildInd".into(), (-1).into());
    check_work(r, c, &mut out);
    out
}

/// A matching's own Check Work button, as the current core's `Matching`
/// sends it: shown unless the document submits by itself (`autoSubmit`)
/// or a container above it has a section-wide check work (ADR 0097,
/// `under_check_work`); its labels and size as written.
fn check_work(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let doc = r.doc;
    let shown = !doc.auto_submit() && !super::rest::under_check_work(r, c);
    out.insert("showCheckWork".into(), shown.into());
    for (name, id, english) in [
        ("submitLabel", "answer-submit-label", "Check Work"),
        (
            "submitLabelNoCorrectness",
            "answer-submit-label-no-correctness",
            "Submit Response",
        ),
    ] {
        out.insert(
            name.into(),
            doc.attr_through(c, name)
                .unwrap_or_else(|| r.word(id, english))
                .into(),
        );
    }
    for name in ["forceFullCheckWorkButton", "forceSmallCheckWorkButton"] {
        out.insert(name.into(), flag(doc, c, name).into());
    }
}

/// [`slot_text`], its white space collapsed to single spaces and trimmed.
pub(super) fn item_text(doc: &crate::document::Document, k: CompIdx) -> String {
    slot_text(doc, k)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// An item's text as its slot names it: its text, an `<m>` among its
/// children read as the math it writes (`x² + 2 x + 1`, not its LaTeX), as
/// the current core's `<m>` text is (#4266, CORE-REQUESTS row 133).
fn slot_text(doc: &crate::document::Document, k: CompIdx) -> String {
    use crate::document::Child;
    let notation = |j: CompIdx| match doc.component_type(j).tag() {
        "m" | "me" => Some(false),
        "md" => Some(true),
        _ => None,
    };
    let children: Vec<Child<'_>> = doc.children(k).collect();
    if !children
        .iter()
        .any(|ch| matches!(ch, Child::Component(j) if notation(*j).is_some()))
    {
        return doc.rendered_text(k);
    }
    let mut out = String::new();
    for ch in children {
        match ch {
            Child::Text(t) => out.push_str(t),
            Child::Component(j) => match notation(j) {
                Some(rows) => out.push_str(
                    &crate::sym::Engine::new().notation_text(&doc.rendered_text(j), rows),
                ),
                None => out.push_str(&doc.rendered_text(j)),
            },
        }
    }
    out
}
