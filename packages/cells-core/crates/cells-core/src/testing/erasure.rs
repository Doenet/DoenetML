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
    /// Whether every value agrees and only how one is written differs
    /// (`5` against `3 * 1 + 2`).
    pub form_only: bool,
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
            Divergence::Shown(l) if l.form_only => "shown at load: form",
            Divergence::Shown(_) => "shown at load: value",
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
                what: RequestDiff::Shown(l),
                ..
            } if l.form_only => "request shown: form",
            Divergence::Request {
                what: RequestDiff::Shown(_),
                ..
            } => "request shown: value",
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
            Divergence::Shown(line) => write!(f, "{}:\n{line}", self.kind()),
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
                    RequestDiff::Shown(line) => write!(
                        f,
                        "shown after ({}):\n{line}",
                        if line.form_only { "form" } else { "value" }
                    ),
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
    let (at_l, at_s) = (Shown::of(&lowered), Shown::of(&symbolic));
    if let Some(line) = difference(&at_l, &at_s, &Masked::default()) {
        out.push(Divergence::Shown(line));
    }
    if requests {
        // What differs at load would differ after every request: a request
        // diverges when it makes something else differ.
        let masked = Masked::of(&at_l, &at_s);
        compare_requests(&lowered, &symbolic, &masked, &mut out);
    }
    out
}

/// Each request target of `doc` by `path type prop`, with its cells.
fn named_targets(doc: &Document) -> BTreeMap<String, Vec<CellIdx>> {
    let paths: BTreeMap<CompIdx, String> = tree(doc).into_iter().map(|(p, c)| (c, p)).collect();
    targets(doc)
        .into_iter()
        // An expression is requested by typing, which `typed` asks as a
        // student does, not as a number.
        .filter(|(_, row, _)| {
            row.rsplit(' ')
                .next()
                .is_none_or(|prop| expr_value(prop).is_none())
        })
        // A constant cell may be shared with an interactive prop (one
        // cell per constant), so it is marked interactive for every prop
        // that holds it; no request changes it.
        .filter(|(_, _, cells)| !cells.iter().all(|&c| doc.is_const(c)))
        .filter_map(|(c, row, cells)| Some((format!("{} {row}", paths.get(&c)?), cells)))
        .collect()
}

fn compare_requests(
    lowered: &Document,
    symbolic: &Document,
    masked: &Masked,
    out: &mut Vec<Divergence>,
) {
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
                difference(&l.2, &s.2, masked).map(RequestDiff::Shown)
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
    // Typing into each math input, as the bridge sends it.
    let inputs = |doc: &Document| -> BTreeMap<String, CompIdx> {
        tree(doc)
            .into_iter()
            .filter(|&(_, c)| doc.component_type(c).tag() == "mathInput")
            .collect()
    };
    let (il, is) = (inputs(lowered), inputs(symbolic));
    for (path, &cl) in &il {
        let Some(&cs) = is.get(path) else { continue };
        for &v in &SCALARS {
            let (l, s) = (typed(lowered, cl, v), typed(symbolic, cs, v));
            let what = match (&l, &s) {
                (None, None) => None,
                (Some(l), Some(s)) if l.1 != s.1 => Some(RequestDiff::Rebuilt(l.1, s.1)),
                (Some(l), Some(s)) if l.0 != s.0 => Some(RequestDiff::Dropped(l.0, s.0)),
                (Some(l), Some(s)) => difference(&l.2, &s.2, masked).map(RequestDiff::Shown),
                // One cannot be typed into: as dropped.
                (l, s) => Some(RequestDiff::Dropped(l.is_none(), s.is_none())),
            };
            if let Some(what) = what {
                out.push(Divergence::Request {
                    target: format!("{path} mathInput typed"),
                    asked: vec![v],
                    what,
                });
            }
        }
    }
}

/// Type the number `v` into math input `c` on a copy of `base`, as the
/// bridge does (`mathInput.updateValue` in
/// `packages/doenetml-worker/src/cells/actions.ts`): the number on its
/// value when its expression is no math cell or is constant, else the
/// parsed expression on its expression. None when it has no such props
/// or the text does not parse.
fn typed(base: &Document, c: CompIdx, v: f64) -> Option<(bool, bool, Shown)> {
    let mut doc = base.clone();
    let expr = doc.prop_cells(c, "expr")?.first().copied()?;
    let request =
        if doc.value_types.get(expr.index()) != Some(&ValueType::Math) || doc.is_const(expr) {
            Request {
                cell: doc.prop_cells(c, "value")?.first().copied()?,
                value: v,
            }
        } else {
            Request {
                cell: expr,
                value: doc.parse_math_for(c, &format!("{v}")).ok()?,
            }
        };
    let tick = doc.request(&[request]);
    Some((!tick.dropped.is_empty(), tick.rebuilt, Shown::of(&doc)))
}

/// Ask `want` of `cells` on a copy of `base`: whether the tick dropped a
/// request, whether it rebuilt, and the shown state after.
fn ask(base: &Document, cells: &[CellIdx], want: &[f64]) -> (bool, bool, Shown) {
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
    (!tick.dropped.is_empty(), tick.rebuilt, Shown::of(&doc))
}

/// The shown state twice: by value, every number as the number it is,
/// and by form, a value shown through its expression as written.
pub struct Shown {
    /// Each value as a number.
    pub values: Vec<String>,
    /// Each value as the renderer writes it.
    pub forms: Vec<String>,
}

impl Shown {
    /// The shown state of `doc`.
    pub fn of(doc: &Document) -> Shown {
        Shown {
            values: shown(doc, false),
            forms: shown(doc, true),
        }
    }
}

/// The first line where `a` and `b` differ: by value, or else by form.
fn difference(a: &Shown, b: &Shown, masked: &Masked) -> Option<Line> {
    first_difference(&a.values, &b.values, false, masked)
        .or_else(|| first_difference(&a.forms, &b.forms, true, masked))
}

/// The lines, by their component's path (or `text`), that differ at load.
#[derive(Default)]
struct Masked(std::collections::HashSet<String>);

impl Masked {
    fn of(a: &Shown, b: &Shown) -> Masked {
        let mut keys = std::collections::HashSet::new();
        for (x, y) in [(&a.values, &b.values), (&a.forms, &b.forms)] {
            for i in 0..x.len().max(y.len()) {
                let (l, r) = (x.get(i), y.get(i));
                if l != r {
                    keys.extend(l.map(|l| key(l)));
                    keys.extend(r.map(|r| key(r)));
                }
            }
        }
        Masked(keys)
    }
}

/// A shown line's component path, or `text` for the document's text.
fn key(line: &str) -> String {
    line.split(' ').next().unwrap_or_default().to_string()
}

fn first_difference(a: &[String], b: &[String], form_only: bool, masked: &Masked) -> Option<Line> {
    let n = a.len().max(b.len());
    (0..n).find_map(|i| {
        let (x, y) = (
            a.get(i).cloned().unwrap_or_default(),
            b.get(i).cloned().unwrap_or_default(),
        );
        if masked.0.contains(&key(&x)) || masked.0.contains(&key(&y)) {
            return None;
        }
        (x != y).then_some(Line {
            form_only,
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
/// props and scores, and its text children; then the document's text.
/// With `forms`, a value shown through its expression is written as the
/// renderer writes it, the expression when its cell holds one; without,
/// as its number.
pub fn shown(doc: &Document, forms: bool) -> Vec<String> {
    let rendered = doc.rendered_components();
    let mut out = Vec::new();
    for (path, c) in tree(doc) {
        let ty = doc.component_type(c);
        let cells = doc.comp_cells(c);
        let mut line = format!("{path} <{}>", ty.tag());
        let mut any = false;
        let names: Vec<String> = (0..cells.len())
            .map(|pi| {
                doc.components
                    .shape(c)
                    .prop_name(cells.len(), pi)
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| pi.to_string())
            })
            .collect();
        for (pi, &cell) in cells.iter().enumerate() {
            let is_rendered = rendered[c.index()] && ty.is_rendered_prop(cells.len(), pi);
            if !is_rendered && !ty.is_score_prop(pi) {
                continue;
            }
            // A value shown through its expression is written once, as
            // the renderer shows it (`mathLatex`, `exprOrNumberLatex`):
            // the expression when its cell holds one, else the number.
            if expr_value(&names[pi]).is_some_and(|v| names.contains(&v)) {
                continue;
            }
            any = true;
            let shown = match names
                .iter()
                .position(|n| expr_value(n).as_ref() == Some(&names[pi]))
            {
                Some(ei)
                    if forms
                        && doc.value_types.get(cells[ei].index()) == Some(&ValueType::Math)
                        && !doc.cells[cells[ei].index()].is_nan() =>
                {
                    show_cell(doc, cells[ei])
                }
                _ => show_cell(doc, cell),
            };
            let _ = write!(line, " {}={shown}", names[pi]);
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
    // The document's text writes each value as the renderer does.
    if forms {
        out.push(format!("text {:?}", doc.rendered_text(doc.root)));
    }
    out
}

/// The value prop an expression prop is shown in place of: `expr` for
/// `value`, `radiansExpr` for `radians`.
fn expr_value(name: &str) -> Option<String> {
    if name == "expr" {
        return Some("value".into());
    }
    name.strip_suffix("Expr")
        .filter(|v| !v.is_empty())
        .map(str::to_string)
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
