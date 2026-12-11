//! The erasure check of ADR 0105 §2, for one analysis: whether a math
//! lowers to operators (ADR 0005, ADR 0043). A document is loaded twice,
//! as the core loads it and with `lower_math` off, where every math the
//! engine can hold stays symbolic. Lowering is an optimization, so the two
//! must agree on everything a student or author sees:
//!
//! - the diagnostics;
//! - the shown state: every rendered prop of every rendered component, and
//!   every score, by tree path, with the document's text;
//! - which props a renderer may request;
//! - what each request does: every interactive number cell (an x/y pair
//!   as a point group, as the round trip asks, [`round_trip::targets`]) is
//!   asked for each of the round trip's values on a fresh copy of each
//!   load, and the shown state after it, whether it was dropped and
//!   whether it rebuilt must agree.
//!
//! Values are compared as shown: a number and a math cell holding that
//! number agree, and numbers agree to nine significant digits.
//!
//! [`round_trip::targets`]: super::round_trip::targets

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::round_trip::{POINTS, SCALARS, targets};
use crate::document::table::Child;
use crate::{CellIdx, CompIdx, Document, LoadOptions, PointRequest, Request, ValueType};

/// One way the two loads disagree.
#[derive(Debug, Clone, PartialEq)]
pub enum Divergence {
    /// One load failed and the other did not, or both failed differently.
    Load {
        /// The lowered load's error, if it failed.
        lowered: Option<String>,
        /// The symbolic load's error, if it failed.
        symbolic: Option<String>,
    },
    /// The diagnostics differ: those only one load reports.
    Diagnostics {
        /// Reported only when lowered.
        lowered: Vec<String>,
        /// Reported only when symbolic.
        symbolic: Vec<String>,
    },
    /// The shown state differs after loading.
    Shown(Line),
    /// A prop a renderer may request in one load and not the other.
    Requestable {
        /// `path type prop`.
        target: String,
        /// Whether the lowered load takes requests on it.
        lowered: bool,
    },
    /// A request did something different.
    Request {
        /// `path type prop`.
        target: String,
        /// The values asked.
        asked: Vec<f64>,
        /// What differs: the first shown line, or the tick's flags.
        what: RequestDiff,
    },
}

/// The first line of the shown state where the two loads differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The lowered load's line (empty when it has none there).
    pub lowered: String,
    /// The symbolic load's line.
    pub symbolic: String,
}

/// How a request's outcomes differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestDiff {
    /// One dropped it and the other did not: (lowered, symbolic).
    Dropped(bool, bool),
    /// One rebuilt the document and the other did not.
    Rebuilt(bool, bool),
    /// The shown state after it.
    Shown(Line),
}

impl Divergence {
    /// A short name for the kind, for counting.
    pub fn kind(&self) -> &'static str {
        match self {
            Divergence::Load { .. } => "load",
            Divergence::Diagnostics { .. } => "diagnostics",
            Divergence::Shown(_) => "shown at load",
            Divergence::Requestable { .. } => "requestable",
            Divergence::Request {
                what: RequestDiff::Dropped(..),
                ..
            } => "request dropped",
            Divergence::Request {
                what: RequestDiff::Rebuilt(..),
                ..
            } => "request rebuilt",
            Divergence::Request {
                what: RequestDiff::Shown(_),
                ..
            } => "request shown",
        }
    }
}

impl std::fmt::Display for Divergence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Divergence::Load { lowered, symbolic } => {
                write!(f, "load: lowered {lowered:?}, symbolic {symbolic:?}")
            }
            Divergence::Diagnostics { lowered, symbolic } => {
                write!(
                    f,
                    "diagnostics: only lowered {lowered:?}, only symbolic {symbolic:?}"
                )
            }
            Divergence::Shown(line) => write!(f, "shown at load:\n{line}"),
            Divergence::Requestable { target, lowered } => write!(
                f,
                "requestable only {}: {target}",
                if *lowered { "lowered" } else { "symbolic" }
            ),
            Divergence::Request {
                target,
                asked,
                what,
            } => {
                write!(f, "request {target} = {asked:?}: ")?;
                match what {
                    RequestDiff::Dropped(l, s) => {
                        write!(f, "dropped lowered {l}, symbolic {s}")
                    }
                    RequestDiff::Rebuilt(l, s) => {
                        write!(f, "rebuilt lowered {l}, symbolic {s}")
                    }
                    RequestDiff::Shown(line) => write!(f, "shown after:\n{line}"),
                }
            }
        }
    }
}

impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "  lowered:  {}\n  symbolic: {}",
            self.lowered, self.symbolic
        )
    }
}

/// Load the DAST `json` both ways and every way they disagree; an empty
/// list when lowering is erasable for this document.
pub fn compare(json: &[u8]) -> Vec<Divergence> {
    compare_with(json, true)
}

/// [`compare`], with the requests left out when `requests` is off: only
/// the loads, the diagnostics and the shown state.
pub fn compare_with(json: &[u8], requests: bool) -> Vec<Divergence> {
    let load = |lower_math| {
        Document::load(
            json,
            LoadOptions {
                lower_math,
                ..Default::default()
            },
        )
        .map(|(d, _)| d)
        .map_err(|e| e.to_string())
    };
    let (lowered, symbolic) = match (load(true), load(false)) {
        (Ok(l), Ok(s)) => (l, s),
        (Err(l), Err(s)) if l == s => return vec![],
        (l, s) => {
            return vec![Divergence::Load {
                lowered: l.err(),
                symbolic: s.err(),
            }];
        }
    };
    let mut out = Vec::new();
    let diag = |d: &Document| -> Vec<String> {
        d.diagnostics()
            .iter()
            .map(|d| format!("{} {}", d.code, d.message))
            .collect()
    };
    let (dl, ds) = (diag(&lowered), diag(&symbolic));
    let only = |a: &[String], b: &[String]| -> Vec<String> {
        a.iter().filter(|x| !b.contains(x)).cloned().collect()
    };
    let (ol, os) = (only(&dl, &ds), only(&ds, &dl));
    if !ol.is_empty() || !os.is_empty() {
        out.push(Divergence::Diagnostics {
            lowered: ol,
            symbolic: os,
        });
    }
    if let Some(line) = first_difference(&shown(&lowered), &shown(&symbolic)) {
        out.push(Divergence::Shown(line));
    }
    if requests {
        compare_requests(&lowered, &symbolic, &mut out);
    }
    out
}

/// Each request target of `doc` by `path type prop`, with its cells.
fn named_targets(doc: &Document) -> BTreeMap<String, Vec<CellIdx>> {
    let paths: BTreeMap<CompIdx, String> = tree(doc).into_iter().map(|(p, c)| (c, p)).collect();
    targets(doc)
        .into_iter()
        .filter_map(|(c, row, cells)| Some((format!("{} {row}", paths.get(&c)?), cells)))
        .collect()
}

fn compare_requests(lowered: &Document, symbolic: &Document, out: &mut Vec<Divergence>) {
    let (tl, ts) = (named_targets(lowered), named_targets(symbolic));
    for (target, _) in tl.iter().filter(|(t, _)| !ts.contains_key(*t)) {
        out.push(Divergence::Requestable {
            target: target.clone(),
            lowered: true,
        });
    }
    for (target, _) in ts.iter().filter(|(t, _)| !tl.contains_key(*t)) {
        out.push(Divergence::Requestable {
            target: target.clone(),
            lowered: false,
        });
    }
    for (target, cl) in &tl {
        let Some(cs) = ts.get(target) else { continue };
        if cl.len() != cs.len() {
            continue;
        }
        let wants: Vec<Vec<f64>> = match cl.len() {
            2 => POINTS.iter().map(|p| p.to_vec()).collect(),
            _ => SCALARS.iter().map(|&v| vec![v]).collect(),
        };
        for asked in wants {
            let (l, s) = (ask(lowered, cl, &asked), ask(symbolic, cs, &asked));
            let what = if l.1 != s.1 {
                Some(RequestDiff::Rebuilt(l.1, s.1))
            } else if l.0 != s.0 {
                Some(RequestDiff::Dropped(l.0, s.0))
            } else {
                first_difference(&l.2, &s.2).map(RequestDiff::Shown)
            };
            if let Some(what) = what {
                out.push(Divergence::Request {
                    target: target.clone(),
                    asked,
                    what,
                });
            }
        }
    }
}

/// Ask `want` of `cells` on a copy of `base`: whether the tick dropped a
/// request, whether it rebuilt, and the shown state after.
fn ask(base: &Document, cells: &[CellIdx], want: &[f64]) -> (bool, bool, Vec<String>) {
    let mut doc = base.clone();
    let tick = match *cells {
        [x, y] => doc.request_points(&[PointRequest {
            cells: [x, y],
            values: [want[0], want[1]],
        }]),
        _ => doc.request(&[Request {
            cell: cells[0],
            value: want[0],
        }]),
    };
    (!tick.dropped.is_empty(), tick.rebuilt, shown(&doc))
}

fn first_difference(a: &[String], b: &[String]) -> Option<Line> {
    let n = a.len().max(b.len());
    (0..n).find_map(|i| {
        let (x, y) = (
            a.get(i).cloned().unwrap_or_default(),
            b.get(i).cloned().unwrap_or_default(),
        );
        (x != y).then_some(Line {
            lowered: x,
            symbolic: y,
        })
    })
}

/// Every component by tree path, in document order: a named component by
/// its name, else by its tag, numbered among its siblings of that label.
pub fn tree(doc: &Document) -> Vec<(String, CompIdx)> {
    fn walk(doc: &Document, c: CompIdx, path: String, out: &mut Vec<(String, CompIdx)>) {
        out.push((path.clone(), c));
        let mut seen: BTreeMap<String, u32> = BTreeMap::new();
        for ch in doc.children(c) {
            if let Child::Component(k) = ch {
                let label = doc
                    .name(k)
                    .map(str::to_string)
                    .unwrap_or_else(|| doc.component_type(k).tag().to_string());
                let n = seen.entry(label.clone()).or_insert(0);
                *n += 1;
                walk(doc, k, format!("{path}/{label}[{n}]"), out);
            }
        }
    }
    let mut out = Vec::new();
    walk(doc, doc.root, String::new(), &mut out);
    out
}

/// What a student sees, one line per rendered component: its rendered
/// props and scores as shown, and its text children; then the document's
/// text.
pub fn shown(doc: &Document) -> Vec<String> {
    let rendered = doc.rendered_components();
    let mut out = Vec::new();
    for (path, c) in tree(doc) {
        let ty = doc.component_type(c);
        let cells = doc.comp_cells(c);
        let mut line = format!("{path} <{}>", ty.tag());
        let mut any = false;
        for (pi, &cell) in cells.iter().enumerate() {
            let is_rendered = rendered[c.index()] && ty.is_rendered_prop(cells.len(), pi);
            if !is_rendered && !ty.is_score_prop(pi) {
                continue;
            }
            any = true;
            let name = doc
                .components
                .shape(c)
                .prop_name(cells.len(), pi)
                .map(|s| s.to_string())
                .unwrap_or_else(|| pi.to_string());
            let _ = write!(line, " {name}={}", show_cell(doc, cell));
        }
        if rendered[c.index()] {
            for ch in doc.children(c) {
                if let Child::Text(t) = ch {
                    any = true;
                    let _ = write!(line, " {t:?}");
                }
            }
        }
        if any {
            out.push(line);
        }
    }
    out.push(format!("text {:?}", doc.rendered_text(doc.root)));
    out
}

/// A cell as shown: a math cell's text, a text's string, a number; a number
/// either way to nine significant digits.
fn show_cell(doc: &Document, cell: CellIdx) -> String {
    let s = match doc.value_types.get(cell.index()) {
        Some(ValueType::Math) => doc.math_text(cell),
        Some(ValueType::Text) => return format!("{:?}", doc.text_value(cell)),
        _ => {
            let v = doc.cells[cell.index()];
            if crate::program::is_missing(v) {
                crate::document::table::BLANK.to_string()
            } else {
                return number(v);
            }
        }
    };
    match s.replace('−', "-").trim().parse::<f64>() {
        Ok(v) => number(v),
        Err(_) => s,
    }
}

fn number(v: f64) -> String {
    if !v.is_finite() {
        return format!("{v}");
    }
    let r: f64 = format!("{v:.8e}").parse().unwrap_or(v);
    // -0 shows as 0.
    format!("{}", r + 0.0)
}
