//! A value as the viewer is sent it where math notation refers to it: its
//! LaTeX, rounded and written by its number-display settings (ADR 0071),
//! as the bridge writes it (`contracts.ts`: `valueLatex`, `mathLatex`,
//! `mdLatex`); and numbers written as JavaScript writes them, which is
//! what the bridge sent.

use crate::document::{CellIdx, CompIdx, Document};
use crate::program::ValueType;
use crate::sym::Display;

use super::inputs::{selected_places, shown_items};
use super::kinds::{TRANSPARENT, is, shows_items};
use super::read::{BLANK, Reader, children_of_type, hidden_by_hide, is_tag, prop_cell, string};
use crate::document::Child;

/// The types math notation shows by the LaTeX their own element draws
/// outside a graph.
const DRAWN_AS_LATEX: [&str; 11] = [
    "vector",
    "line",
    "bestFitLine",
    "equilibriumLine",
    "angle",
    "matrix",
    "atom",
    "ion",
    "ionicCompound",
    "electronConfiguration",
    "odeSystem",
];

/// The key a prop's infinite number is sent under: JSON has no
/// `Infinity`, so the view sends `{"$nonFinite": "-Infinity"}`, and the
/// core API's document reads it back as the number when it parses the
/// flat DAST (`parseView`, `doenetml-worker/src/cells/viewJson.ts`).
pub(crate) const NON_FINITE: &str = "$nonFinite";

/// A number as a prop sends it: as itself, or, infinite, tagged
/// (`NON_FINITE`). NaN is `null`, as JSON writes it.
pub(crate) fn num(v: f64) -> serde_json::Value {
    if v.is_infinite() {
        let text = if v > 0.0 { "Infinity" } else { "-Infinity" };
        return serde_json::json!({ NON_FINITE: text });
    }
    serde_json::json!(v)
}

/// A number as JavaScript's `String` writes it: the shortest digits that
/// read back as it, positional from 1e-6 up to 1e21, else with an
/// exponent (`1e+21`, `1.5e-7`).
pub(crate) fn js_number(v: f64) -> String {
    if v.is_nan() {
        return "NaN".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let sign = if v < 0.0 { "-" } else { "" };
    // Rust's `{:e}` gives the shortest round-trip digits: `d.ddde±x`.
    let sci = format!("{:e}", v.abs());
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let k = digits.len() as i64;
    let n = exp.parse::<i64>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        let (int, frac) = digits.split_at(n as usize);
        format!("{int}.{frac}")
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let (first, rest) = digits.split_at(1);
        let e = n - 1;
        let e_sign = if e >= 0 { "+" } else { "-" };
        if rest.is_empty() {
            format!("{first}e{e_sign}{}", e.abs())
        } else {
            format!("{first}.{rest}e{e_sign}{}", e.abs())
        }
    };
    format!("{sign}{body}")
}

pub(crate) use crate::sym::MATH_BLANK_LATEX;

/// A number as LaTeX where it is not math: `\infty`, `NaN` (as the current
/// core writes a number that is no number), or
/// as JavaScript writes it (the bridge's `numberLatex`).
pub(crate) fn number_latex(v: f64) -> String {
    if v.is_nan() {
        "NaN".into()
    } else if v == f64::INFINITY {
        "\\infty".into()
    } else if v == f64::NEG_INFINITY {
        "-\\infty".into()
    } else {
        js_number(v)
    }
}

/// The types whose value is a number, written by their number-display
/// settings (the bridge's `NUMBER_TYPES`).
const NUMBER_TYPES: &[&str] = &[
    "number",
    "clampNumber",
    "evaluate",
    "numberInput",
    "slider",
    "abs",
    "sign",
    "floor",
    "ceil",
    "round",
    "setSmallToZero",
    "wrapNumberPeriodic",
    "sum",
    "product",
    "mean",
    "median",
    "variance",
    "standardDeviation",
    "count",
    "min",
    "max",
    "mod",
    "gcd",
    "lcm",
    "extractMath",
    "integer",
    "argMin",
    "argMax",
    "indexOf",
    "searchSorted",
    "substitute",
    "convertSetToList",
];

/// The text of the `<latex>` `c` that holds text alone, or nothing, where a
/// change may have been made to it: None for any other component, and where
/// the load keeps no value of it, which is then as written (#5506).
pub(crate) fn changed_latex(r: &mut Reader<'_>, c: CompIdx) -> Option<String> {
    let doc = r.doc;
    if doc.component_type(c).tag() != "latex" {
        return None;
    }
    let mut written = doc.children(c);
    if !matches!(
        (written.next(), written.next()),
        (Some(Child::Text(_)) | None, None)
    ) {
        return None;
    }
    r.kept_prop(c, "value")?;
    Some(r.text(c, "value").trim().to_string())
}

impl Reader<'_> {
    /// The number-display settings of `c` (ADR 0071, ADR 0107), the cells
    /// the core read for them recorded.
    pub(crate) fn display(&mut self, c: CompIdx) -> Display {
        let (d, reads) = self.doc.display_settings(c);
        for cell in reads {
            self.follow(cell);
        }
        d
    }

    /// LaTeX of a math component's value, as the bridge's `mathLatex`: the
    /// expression its math cell holds, else its number, rounded and
    /// written by its number-display settings.
    pub(crate) fn math_latex(&mut self, c: CompIdx) -> String {
        let display = self.display(c);
        let missing = self.missing(c, "value");
        let value = self.num(c, "value");
        // The exact number a reader typed, beside its number (ADR 0141),
        // where the math shows no formula of its own (`2 * 25`, #3471).
        // Nor where it shows a formula as its expression: a math input
        // bound to `$x+1`, which shows `4 + 1` once typing writes `x`
        // (INTERACTION-1.3, #4951), and what reads it.
        let formula = prop_cell(self.doc, c, "written").is_some_and(|w| !self.cell(w).is_nan())
            || prop_cell(self.doc, c, "expr").is_some_and(|e| self.doc.holds_formula(e));
        if !formula
            && let Some(cell) = prop_cell(self.doc, c, "value")
            && let Some(&h) = self.doc.sym.exact.get(&cell)
        {
            return self.doc.math.engine.display_latex(h.typed(), &display);
        }
        let expr = prop_cell(self.doc, c, "expr");
        if let Some(cell) = expr
            && !self.cell(cell).is_nan()
        {
            return self.doc.display_latex(cell, &display);
        }
        // A numeric math input's value with no number is NaN, as its
        // copies show it (CORE-REQUESTS row 163); a math that is blank
        // otherwise (an empty cell's math) is blank.
        // A symbolic number (a coordinate that is no number, #3441) is its
        // math, not a blank.
        // One lowered to a number (its `expr` no math cell) is `NaN` where
        // what it computes has no value, a blank only where that is missing
        // (VALUES-2.3).
        let blank_nan = value.is_nan() && crate::program::symbolic_handle(value).is_none();
        let holds_math =
            expr.is_some_and(|e| self.doc.value_types.get(e.index()) == Some(&ValueType::Math));
        if missing || (blank_nan && holds_math && !self.numeric_input_value(c)) {
            return BLANK.into();
        }
        // A math lowered to numbers shows its text as written (#3471).
        if let Some(cell) = prop_cell(self.doc, c, "written")
            && !self.cell(cell).is_nan()
        {
            return self.doc.display_latex(cell, &display);
        }
        self.number_shown_latex(value, &display)
    }

    /// Whether `c`'s `value` is a numeric input's: an input with an
    /// `expr` that is no math cell, bound to a number
    /// (`<mathInput><number/></mathInput>`); an unbound input's blank is
    /// a blank.
    fn numeric_input_value(&mut self, c: CompIdx) -> bool {
        let Some(value) = prop_cell(self.doc, c, "value") else {
            return false;
        };
        (0..self.doc.n_components() as u32)
            .map(CompIdx::new)
            .filter(|&k| k != c && self.doc.component_type(k).def().flags.worked)
            .any(|k| {
                prop_cell(self.doc, k, "value") == Some(value)
                    && prop_cell(self.doc, k, "expr").is_some_and(|e| {
                        self.doc.value_types.get(e.index()) != Some(&ValueType::Math)
                    })
            })
    }

    /// [`Document::shown_value`] of `cell`, the read recorded.
    pub(crate) fn shown_value(&mut self, cell: CellIdx) -> f64 {
        self.cell(cell);
        self.doc.shown_value(cell)
    }

    /// LaTeX of the number `v` as `display` writes it; a symbolic number
    /// (a point's coordinate `a`, #3441) as its math.
    pub(crate) fn number_shown_latex(&self, v: f64, display: &Display) -> String {
        if let Some(h) = crate::program::symbolic_handle(v) {
            self.doc
                .math
                .engine
                .display_latex(crate::sym::Handle::new(h), display)
        } else if v.is_finite() {
            display.number_latex(v)
        } else {
            number_latex(v)
        }
    }

    /// LaTeX of what a cell holds: text in `\text{}`, an expression, or a
    /// number (the bridge's `heldLatex`).
    pub(crate) fn held_latex(&mut self, cell: CellIdx) -> String {
        let v = self.shown_value(cell);
        match self.doc.value_types.get(cell.index()) {
            Some(ValueType::Text) => {
                if self.missing_cell(cell) {
                    BLANK.into()
                } else {
                    let s = if v.is_nan() {
                        String::new()
                    } else {
                        string(self.doc, v)
                    };
                    format!("\\text{{{s}}}")
                }
            }
            Some(ValueType::Math) => {
                if v.is_nan() {
                    BLANK.into()
                } else {
                    self.doc.math_latex(cell)
                }
            }
            // A number that is missing is a blank (VALUES-2.3), a type mix
            // in a list's entry among them (VALUES-1.4).
            _ if self.missing_cell(cell) => BLANK.into(),
            _ if v.is_finite() => number_latex(v),
            _ => self.number_shown_latex(v, &Display::default()),
        }
    }

    /// LaTeX of component `c`'s value, where math notation refers to it
    /// (the bridge's `valueLatex`).
    pub(crate) fn value_latex(&mut self, c: CompIdx) -> String {
        let doc = self.doc;
        let tag = doc.component_type(c).tag();
        if matches!(
            tag,
            "math" | "coords" | "mathInput" | "interval" | "subsetOfReals"
        ) {
            return self.math_latex(c);
        }
        if NUMBER_TYPES.contains(&tag) {
            let display = self.display(c);
            if let Some(cell) = prop_cell(doc, c, "expr")
                && !self.cell(cell).is_nan()
            {
                return doc.display_latex(cell, &display);
            }
            if self.missing(c, "value") {
                return BLANK.into();
            }
            let value = self.num(c, "value");
            if crate::program::symbolic_handle(value).is_some()
                && doc.number_shown_math(c, value).is_none()
            {
                // A number computed from a blank is one (VALUES-2.3).
                return if crate::program::is_blank_number(value) {
                    BLANK.into()
                } else {
                    number_latex(f64::NAN)
                };
            }
            let shown =
                prop_cell(doc, c, "value").map_or(value, |cell| doc.shown_value_of(c, cell));
            if doc.number_shown_math(c, shown).is_some() {
                return self.number_shown_latex(shown, &display);
            }
            return self.number_shown_latex(value, &display);
        }
        // A list's entry (`<m>$l + 1</m>` shows its items): what it holds,
        // a math, a number or a text.
        if matches!(tag, "mathValue" | "tuple")
            && let Some(cell) = prop_cell(doc, c, "value")
        {
            if doc.value_types.get(cell.index()) == Some(&ValueType::Text)
                && !self.missing_cell(cell)
            {
                return self.text(c, "value");
            }
            // Rounded by its display settings, as it is drawn on its own: a
            // segment's length, a math where referenced (CORE-REQUESTS row
            // 117), shows 2.83 in an `<m>` too.
            return super::math::displayed_held_latex(self, c, cell);
        }
        if matches!(tag, "function" | "piecewiseFunction" | "derivative") {
            let drawn = prop_cell(doc, c, "drawn").or_else(|| prop_cell(doc, c, "expr"));
            let Some(cell) = drawn else {
                return BLANK.into();
            };
            if self.cell(cell).is_nan() {
                return BLANK.into();
            }
            // A solution of an `<odeSystem>` has no formula: it shows as
            // the current core's numerical function, `0` (row 159).
            if doc.is_ode_solution(cell) {
                return "0".into();
            }
            let display = self.display(c);
            return doc.display_latex(cell, &display);
        }
        // A point goes in as its coordinates, a tuple, as it is drawn on
        // its own (`<m>$P</m>`, `<m>$P.coords</m>`, CORE-REQUESTS row 205),
        // an endpoint's and an equilibrium point's too.
        if matches!(tag, "point" | "endpoint" | "equilibriumPoint") {
            return super::graph::point_latex(self, c);
        }
        // So do a vector (its displacement), a line (its equation), an
        // angle, a matrix and a chemical symbol: the LaTeX each is drawn
        // by outside a graph, wherever it stands.
        if DRAWN_AS_LATEX.contains(&tag)
            && let Some(props) =
                super::elements::contract(doc.component_type(c)).and_then(|contract| contract.props)
        {
            let in_graph = std::mem::replace(&mut self.in_graph, false);
            let mut drawn = props(self, c);
            self.in_graph = in_graph;
            return match drawn.remove("latex") {
                Some(serde_json::Value::String(latex)) => latex,
                _ => String::new(),
            };
        }
        // A text goes into the LaTeX raw, as if its characters were
        // written there, nothing escaped (VALUES-2.7, #4048).
        if matches!(tag, "pluralize" | "intComma" | "text" | "textInput") {
            return self.text(c, "value");
        }
        // A boolean goes in as its value, `true` or `false`, and so does a
        // boolean input (#4030).
        if matches!(tag, "boolean" | "booleanInput") && prop_cell(doc, c, "value").is_some() {
            if self.missing(c, "value") {
                return BLANK.into();
            }
            return if self.bool(c, "value") {
                "true"
            } else {
                "false"
            }
            .into();
        }
        // An answer written in math notation adds nothing to it, as in
        // the current core, which has no LaTeX for one: not its inputs'
        // blanks (#3960).
        if tag == "answer" {
            return String::new();
        }
        // A display's rows, without a hidden one's.
        if is_display_math(doc, c) && holds_rows(doc, c) {
            let rows = md_rows(self, c);
            let rows: Vec<String> = rows
                .into_iter()
                .map(|row| self.children_latex(row, " "))
                .collect();
            return rows.join(" ");
        }
        let is_list = match doc.attr_through(c, "asList") {
            Some(a) => !a.trim().eq_ignore_ascii_case("false"),
            None => shows_items(doc.component_type(c)),
        };
        self.children_latex(c, if is_list { ", " } else { " " })
    }

    /// The LaTeX of `c`'s children, each trimmed, the empty left out,
    /// joined by `separator` (the bridge's `childrenLatex`). Joined by a
    /// space, as an `<m>`'s are, the text written around each value is
    /// kept as written (`\text{$t}` is `\text{two words}`, VALUES-2.7),
    /// two values side by side a space apart.
    pub(crate) fn children_latex(&mut self, c: CompIdx, separator: &str) -> String {
        let doc = self.doc;
        // A `<latex>` written to since holds its text, not the one it is
        // written with (#5506).
        if let Some(text) = changed_latex(self, c) {
            return text;
        }
        if separator == " " {
            return self.pieces_latex(doc.children(c));
        }
        // A capped list's rows past its live length are none of its items
        // (ADR 0041 decision 2, ADR 0129): `<m>$l</m>`, `<m>$ci</m>`.
        let live = doc
            .component_type(c)
            .live_len()
            .and_then(|pi| doc.comp_cells(c).get(pi).copied())
            .map_or(usize::MAX, |cell| self.cell(cell).max(0.0) as usize);
        let children = super::tree::components_in_order(self, c, doc.children(c).collect());
        // An iteration or a pick is one item, whatever it holds
        // (LISTS-1.1), as in text.
        let by_scope = is(doc.component_type(c), super::kinds::PER_SCOPE);
        let chunk = (by_scope.then(|| super::tree::iteration_chunks(doc, &children)))
            .flatten()
            .unwrap_or(1);
        let pieces: Vec<String> = (children.chunks(chunk).take(live))
            .map(|item| self.pieces_latex(item.iter().copied()))
            .filter(|p| !p.is_empty())
            .collect();
        pieces.join(separator)
    }

    /// The LaTeX of `children` in a row: a text as written, a space between
    /// two values side by side.
    fn pieces_latex<'c>(&mut self, children: impl IntoIterator<Item = Child<'c>>) -> String {
        let mut out = String::new();
        let mut after_value = false;
        for child in children {
            match child {
                Child::Text(t) => {
                    out.push_str(t);
                    after_value = false;
                }
                Child::Component(k) => {
                    let latex = self.child_latex(k);
                    let latex = latex.trim();
                    if latex.is_empty() {
                        continue;
                    }
                    if after_value {
                        out.push(' ');
                    }
                    out.push_str(latex);
                    after_value = true;
                }
            }
        }
        out.trim().to_string()
    }

    /// An `<m>`'s LaTeX with a slot, `\doenetInputSlot{id}`, where each
    /// input written in it is (`embedded_input`), `id` the input's element,
    /// and those ids in order, as the current core's `latexTemplate` and
    /// `embeddedInputComponentIndices` say where its renderer draws them;
    /// none when it holds no input to draw.
    pub(crate) fn children_template(&mut self, c: CompIdx) -> Option<(String, Vec<u32>)> {
        let doc = self.doc;
        let mut out = String::new();
        let mut ids = Vec::new();
        let mut after_value = false;
        for child in doc.children(c) {
            match child {
                Child::Text(t) => {
                    out.push_str(t);
                    after_value = false;
                }
                Child::Component(k) => {
                    let slot = if embedded_input(doc, k)
                        && !hidden_by_hide(self, k)
                        && !block_of_choices(self, k)
                    {
                        self.id_of(k)
                    } else {
                        None
                    };
                    let latex = match slot {
                        Some(id) => {
                            ids.push(id);
                            format!("\\doenetInputSlot{{{id}}}")
                        }
                        None => self.child_latex(k).trim().to_string(),
                    };
                    if latex.is_empty() {
                        continue;
                    }
                    if after_value {
                        out.push(' ');
                    }
                    out.push_str(&latex);
                    after_value = true;
                }
            }
        }
        (!ids.is_empty()).then(|| (out.trim().to_string(), ids))
    }

    /// LaTeX of `k`, a component written inside math notation: its value,
    /// except that an input written there and left empty is a blank to
    /// write on (`MATH_BLANK_LATEX`), as the current core's math notation
    /// writes one, so the expression keeps the term the author wrote. A
    /// reference to an input (`$mi`) shows its value, blank or not.
    fn child_latex(&mut self, k: CompIdx) -> String {
        let doc = self.doc;
        // A case not chosen shows nothing (CHOICES-1.3), nor does a
        // `<setup>`.
        if is_tag(doc, k, "case") && self.num(k, "active") != 1.0
            || is(doc.component_type(k), super::kinds::OMITTED)
        {
            return String::new();
        }
        // A choice input written there is its selected choices, as the
        // current core writes one (`embeddedChildContent`), or a blank
        // when none is (CORE-REQUESTS row 162): not its choices.
        if doc.component_type(k).tag() == "choiceInput" && embedded_input(doc, k) {
            if block_of_choices(self, k) {
                return String::new();
            }
            let choices = children_of_type(doc, k, "choice");
            let shown = shown_items(doc, k, |cell| self.cell(cell)).unwrap_or(choices);
            let chosen: Vec<String> = selected_places(self, k, shown.len())
                .into_iter()
                .filter_map(|place| shown.get((place as usize).checked_sub(1)?).copied())
                .map(|choice| self.children_latex(choice, " ").trim().to_string())
                .filter(|latex| !latex.is_empty())
                .collect();
            return if chosen.is_empty() {
                MATH_BLANK_LATEX.into()
            } else {
                chosen.join(", ")
            };
        }
        let latex = self.value_latex(k);
        if embedded_input(doc, k) && (latex.trim().is_empty() || latex == BLANK) {
            return MATH_BLANK_LATEX.into();
        }
        latex
    }

    /// An `<md>`'s LaTeX with a slot where each input written in its rows
    /// is (`children_template` row by row, tagged as `md_latex` tags them),
    /// and those inputs' ids in order, as the current core's
    /// `latexTemplate` and `embeddedInputComponentIndices` for a display;
    /// none when no row holds an input to draw. One with no rows (an
    /// `<me>`) is its children's.
    pub(crate) fn md_template(&mut self, c: CompIdx) -> Option<(String, Vec<u32>)> {
        let rows = md_rows(self, c);
        if rows.is_empty() {
            return if holds_rows(self.doc, c) {
                None
            } else {
                self.children_template(c)
            };
        }
        let mut ids = Vec::new();
        let parts: Vec<String> = rows
            .into_iter()
            .map(|row| {
                let tag = if self.num(row, "numbered") == 1.0 {
                    format!("\\tag{{{}}}", self.text(row, "equationTag"))
                } else {
                    "\\notag ".into()
                };
                let body = match self.children_template(row) {
                    Some((template, row_ids)) => {
                        ids.extend(row_ids);
                        template
                    }
                    None => self.children_latex(row, " "),
                };
                format!("{tag}{body}")
            })
            .collect();
        (!ids.is_empty()).then(|| (parts.join("\\\\"), ids))
    }

    /// LaTeX of an `<m>`, `<md>` and the like: its rows, each tagged or
    /// not, or its children (the bridge's `mdLatex`).
    pub(crate) fn md_latex(&mut self, c: CompIdx) -> String {
        let rows = md_rows(self, c);
        if rows.is_empty() {
            // One whose rows are all hidden shows nothing: not its
            // children, which are those rows.
            return if holds_rows(self.doc, c) {
                String::new()
            } else {
                self.children_latex(c, " ")
            };
        }
        let parts: Vec<String> = rows
            .into_iter()
            .map(|row| {
                let tag = if self.num(row, "numbered") == 1.0 {
                    format!("\\tag{{{}}}", self.text(row, "equationTag"))
                } else {
                    "\\notag ".into()
                };
                format!("{tag}{}", self.children_latex(row, " "))
            })
            .collect();
        parts.join("\\\\")
    }
}

/// Whether `c` is a math-display type whose LaTeX is its rows' (`<m>`).
pub(crate) fn is_display_math(doc: &Document, c: CompIdx) -> bool {
    ["m", "me", "md", "men", "mdn"]
        .iter()
        .any(|t| is_tag(doc, c, t))
}

/// An input written inside math notation, not a reference to one (`$mi`):
/// the current core draws a math input, text input or choice input there
/// over a slot of the expression (`embeddedInputComponentIndices`). One in
/// a copied or extended container is as its original was written.
pub(crate) fn embedded_input(doc: &Document, k: CompIdx) -> bool {
    matches!(
        doc.component_type(k).tag(),
        "mathInput" | "textInput" | "choiceInput"
    ) && std::iter::successors(Some(k), |&at| doc.referent(at))
        .take(64)
        .find_map(|at| doc.written_tag(at))
        // One the core made (an answer's) was not written as a reference.
        .is_none_or(|tag| !tag.is_empty())
}

/// Whether `k` is a choice input that is no drop-down list, which math
/// notation has no room for: nothing of it is drawn there (m.inputs).
pub(crate) fn block_of_choices(r: &mut Reader<'_>, k: CompIdx) -> bool {
    r.doc.component_type(k).tag() == "choiceInput" && !r.bool(k, "inline")
}

/// Whether `k` stands as its children (a repeat, a group) and shows them:
/// it isn't hidden, nor a case not chosen.
pub(crate) fn stands_as_shown(r: &mut Reader<'_>, k: CompIdx) -> bool {
    let ty = r.doc.component_type(k);
    is(ty, TRANSPARENT)
        && !(ty.tag() == "case" && r.num(k, "active") != 1.0)
        && !hidden_by_hide(r, k)
}

/// An `<md>`'s rows as shown: its `<mrow>`s, and those of what stands as
/// its children (a repeat's, the case shown of a conditional), in order, as
/// the current core's rows are (#156), without a hidden one's.
pub(crate) fn md_rows(r: &mut Reader<'_>, c: CompIdx) -> Vec<CompIdx> {
    fn under(r: &mut Reader<'_>, c: CompIdx, out: &mut Vec<CompIdx>) {
        let doc = r.doc;
        for child in doc.children(c) {
            let Child::Component(k) = child else {
                continue;
            };
            if doc.component_type(k).tag() == "mrow" {
                if !hidden_by_hide(r, k) {
                    out.push(k);
                }
            } else if stands_as_shown(r, k) {
                under(r, k, out);
            }
        }
    }
    let mut rows = Vec::new();
    under(r, c, &mut rows);
    rows
}

/// Whether an `<md>` holds rows, shown or hidden: written in it, or in what
/// stands as its children ([`md_rows`]).
pub(crate) fn holds_rows(doc: &Document, c: CompIdx) -> bool {
    doc.children(c).any(|child| match child {
        Child::Text(_) => false,
        Child::Component(k) => {
            let ty = doc.component_type(k);
            ty.tag() == "mrow" || (is(ty, TRANSPARENT) && holds_rows(doc, k))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        for (v, s) in [
            (1.0, "1"),
            (-2.5, "-2.5"),
            (0.1 + 0.2, "0.30000000000000004"),
            (1e21, "1e+21"),
            (123_456_789_012_345_680_000.0, "123456789012345680000"),
            (1e-6, "0.000001"),
            (1.5e-7, "1.5e-7"),
            (-0.0, "0"),
            (f64::NAN, "NaN"),
        ] {
            assert_eq!(js_number(v), s, "{v}");
        }
    }
}
