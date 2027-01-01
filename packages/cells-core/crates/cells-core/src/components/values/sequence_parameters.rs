//! What a `<sequence>` or `<repeatForSequence>` writes as its parameters
//! that is no value of theirs, as the DoenetML alone shows
//! (`sequence.invalid`, DIAGNOSTICS-2.8, #3798): taken out of what the
//! element writes as the document loads, so every stage makes the sequence
//! as if it weren't written.

use super::typed_sequence::{SeqKind, letters_to_number};
use crate::compile::Names;
use crate::dast::{Dast, NodeId, NodeKind, Rejected};

/// The types a sequence's `type` names, for an author.
pub(crate) const TYPES: &str = "number, letters, math";

/// Takes the parameters no sequence reads out of each sequence of `d`, for
/// the lint to report ([`Dast::rejected`], [`Dast::emptied`]). Run once, at
/// load.
pub(crate) fn take_out_invalid(d: &mut Dast) {
    let names = Names::default();
    for n in NodeId::below(d.len()) {
        if d.kind(n) != NodeKind::Element {
            continue;
        }
        if d.str(n) == "selectFromSequence" {
            length_overspecified(d, n);
            continue;
        }
        if !matches!(d.str(n), "sequence" | "repeatForSequence") {
            continue;
        }
        // None for one made from another, whose type is its source's.
        let mut kind = (d.copy_kind(n).is_none()).then_some(SeqKind::Number);
        for name in ["type", "from", "to", "step", "length"] {
            let Some(a) = d.attr_peek(n, name) else {
                continue;
            };
            let children = d.attr_children(a);
            if d.attr_is_blank(a) {
                d.take_out(n, a, Rejected::Blank);
                continue;
            }
            if !children.iter().all(|&k| d.kind(k) == NodeKind::Text) {
                // One reference to a `<number>` left empty, a blank.
                let mut refs = children.iter().filter(|&&k| d.kind(k) == NodeKind::Macro);
                if name != "type"
                    && children.len() == 1
                    && let Some(&m) = refs.next()
                    && let &[to] = d.macro_path(m)
                    && !d.macro_has_index(m)
                    && names_an_empty_number(d, &names, d.strings.get(to))
                {
                    d.take_out(n, a, Rejected::Blank);
                }
                continue;
            }
            let text: String = children.iter().map(|&k| d.str(k)).collect();
            let text = text.trim();
            let number = || {
                text.parse::<f64>()
                    .ok()
                    .or_else(|| crate::compile::constant_math(text))
                    .filter(|v| !v.is_nan())
            };
            let why = match (name, kind) {
                ("type", _) => match text.to_ascii_lowercase().as_str() {
                    "number" | "letters" | "math" => {
                        kind = Some(SeqKind::of(Some(text)));
                        None
                    }
                    _ => Some(Rejected::Type),
                },
                ("length", _) => match number() {
                    None => Some(Rejected::Number),
                    Some(v) if v == f64::INFINITY => Some(Rejected::Number),
                    Some(v) => (crate::program::js_round(v) < 0.0).then_some(Rejected::Negative),
                },
                (_, None | Some(SeqKind::Math)) => None,
                ("from" | "to", Some(SeqKind::Letters)) => letters_to_number(text)
                    .is_none()
                    .then_some(Rejected::Letters),
                _ => number().is_none().then_some(Rejected::Number),
            };
            if let Some(why) = why {
                d.take_out(n, a, why);
            }
        }
        length_overspecified(d, n);
    }
}

/// With all four written on `n`, `from`, `to` and `step` decide, and
/// `length` is ignored (#3802).
fn length_overspecified(d: &mut Dast, n: NodeId) {
    if ["from", "to", "step"]
        .iter()
        .all(|name| d.attr_peek(n, name).is_some())
        && let Some(a) = d.attr_peek(n, "length")
    {
        d.take_out(n, a, Rejected::Overspecified);
    }
}

/// Whether the one element named `name` is a `<number>` with nothing in it.
fn names_an_empty_number(d: &Dast, names: &Names, name: &str) -> bool {
    names.only(d, name).is_some_and(|n| {
        d.str(n) == "number"
            && d.copy_kind(n).is_none()
            && d.children(n)
                .iter()
                .all(|&k| d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty())
    })
}
