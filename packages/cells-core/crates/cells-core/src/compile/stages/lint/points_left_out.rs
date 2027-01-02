//! A `<bestFitLine>` whose `data` names, alone or through a `<collect>`, a
//! point written with a coordinate that is a symbol or a blank, which
//! nothing else may write: it is left out of the fit, with a warning at
//! `data` (bestFitLine.not-points, #5463). Of points written in `data` the
//! line's own plan tells (`best_fit_line.rs`).

use super::{Names, named_whole};
use crate::dast::{Dast, NodeId, NodeKind};
use crate::diagnostics::{Diagnostic, texts};
use crate::fx::HashSet;

/// The attributes of a `<point>` whose content alone says where it is.
const PLAIN: &[&str] = &["name", "styleNumber", "labelIsName", "hide"];

/// What keeps or moves no point in it: each of its points is one point.
const HOLDS: &[&str] = &["graph", "group", "setup", "section", "div", "p"];

struct Points<'a> {
    d: &'a Dast,
    names: &'a Names,
    shown: &'a HashSet<NodeId>,
}

impl Points<'_> {
    fn tag(&self, n: NodeId) -> Option<&str> {
        (self.d.kind(n) == NodeKind::Element && !self.shown.contains(&n)).then(|| self.d.str(n))
    }

    /// Whether `n` is a `<point>` whose content has a coordinate that is no
    /// number, as written: `(a,b)`, `(,1)`.
    fn is_no_place(&self, n: NodeId) -> bool {
        let d = self.d;
        let &[text] = d.children(n) else { return false };
        if self.tag(n) != Some("point")
            || d.kind(text) != NodeKind::Text
            || d.attrs(n).any(|a| !PLAIN.contains(&d.attr_name(a)))
        {
            return false;
        }
        let inner = (d.str(text).trim().strip_prefix('(')).and_then(|t| t.strip_suffix(')'));
        // Commas inside a coordinate's own brackets part no coordinates.
        let Some(inner) = inner.filter(|t| !t.contains(['(', '[', '{', '|'])) else {
            return false;
        };
        let coordinates: Vec<&str> = inner.split(',').map(str::trim).collect();
        coordinates.len() >= 2
            && (coordinates.iter().take(2)).any(|c| crate::compile::constant_math(c).is_none())
    }

    /// Whether a reference other than one that shows or fits it names `n`.
    fn read_elsewhere(&self, n: NodeId) -> bool {
        let d = self.d;
        let Some(name) = d.attr_peek(n, "name").map(|a| super::attr_text(d, a)) else {
            return false;
        };
        let reads = |m: NodeId| {
            d.kind(m) == NodeKind::Macro
                && (d.macro_path(m).iter()).any(|&part| d.strings.get(part) == name.trim())
        };
        NodeId::below(d.len())
            .filter(|&e| d.kind(e) == NodeKind::Element)
            .any(|e| {
                !matches!(d.str(e), "p" | "text") && d.children(e).iter().any(|&m| reads(m))
                    || d.attrs(e).any(|a| {
                        !(d.str(e) == "bestFitLine" && d.attr_name(a) == "data")
                            && d.attr_children(a).iter().any(|&m| reads(m))
                    })
            })
    }

    /// The points `n`, a `<point>` or a `<collect>` of them, gives.
    fn given(&self, n: NodeId) -> Vec<NodeId> {
        let d = self.d;
        match self.tag(n) {
            Some("point") => vec![n],
            Some("collect")
                if (d.attrs(n))
                    .all(|a| ["name", "componentType", "from"].contains(&d.attr_name(a)))
                    && super::is_written(d, n, "componentType", "point")
                    && !self.read_elsewhere(n) =>
            {
                let from = d.attr_peek(n, "from").map(|a| d.attr_children(a));
                let Some(&[m]) = from else { return Vec::new() };
                let mut todo: Vec<NodeId> = named_whole(d, self.names, m).into_iter().collect();
                let mut points = Vec::new();
                while let Some(n) = todo.pop() {
                    match self.tag(n) {
                        Some("point") => points.push(n),
                        Some(t) if HOLDS.contains(&t) && d.attr_peek(n, "hide").is_none() => {
                            todo.extend(d.children(n));
                        }
                        _ => {}
                    }
                }
                points
            }
            _ => Vec::new(),
        }
    }
}

pub(super) fn points_left_out(d: &Dast, shown: &HashSet<NodeId>, names: &Names) -> Vec<Diagnostic> {
    let points = Points { d, names, shown };
    let mut out = Vec::new();
    for n in NodeId::below(d.len()) {
        let Some(data) = (points.tag(n) == Some("bestFitLine"))
            .then(|| d.attr_peek(n, "data"))
            .flatten()
        else {
            continue;
        };
        let data = d.attr_children(data);
        // Beside points written there, whose own warning it may be.
        let written = |&m: &NodeId| d.kind(m) == NodeKind::Text && !d.str(m).trim().is_empty();
        if data.iter().any(written) {
            continue;
        }
        let left_out = (data.iter())
            .filter(|&&m| d.kind(m) == NodeKind::Macro)
            .filter_map(|&m| named_whole(d, names, m))
            .flat_map(|n| points.given(n))
            .any(|p| points.is_no_place(p) && !points.read_elsewhere(p));
        if left_out {
            out.push(Diagnostic {
                attribute: Some("data".to_string()),
                args: texts(vec![("attribute", "data".to_string())]),
                ..Diagnostic::warning(
                    "cells-data-point-left-out",
                    Some(n),
                    "a point in `data` with a coordinate that is not a number is left out of the fit"
                        .to_string(),
                )
            });
        }
    }
    out
}
