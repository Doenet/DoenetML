//! The principle cases (Doenet/DoenetML, `docs/principles/cases/*.json`),
//! run on the cells core. The JavaScript core runs the same files
//! (`packages/doenetml-worker-javascript/src/test/principles/cases.test.ts`),
//! with the same rules:
//!
//! - a case passes when every check after the load and after each step holds;
//! - a case listed under `expectedFailures.cells` must fail: one that passes
//!   fails the run, so the list stays true.
//!
//! Every case runs, and the test reports every case's result before it
//! fails. A document that does not load, or a core that panics, fails its
//! case, not the runner.
//!
//! The format, and what `shows` is, are in `docs/principles/cases/README.md`.
//! This runner is the driver a case leaves to each core: it reads what the
//! document shows from the component table, its children and
//! [`Document::error_boxes`], and marks a diagnostic by the source span of
//! its DAST node, read from the parser's positions.

use std::collections::HashMap;
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use cells_core::components::Role;
use cells_core::dast::{Dast, NodeId, NodeKind};
use cells_core::testing::test_utils::repo_root;
use cells_core::{BoxPlace, Child, CompIdx, DiagnosticKind, Document, LoadOptions, Request};
use serde_json::Value;

/// `docs/principles/cases/`, from this crate.
fn cases_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../docs/principles/cases")
}

// ---- Loading, with the source span of every DAST node ----------------------

/// `source` parsed to DAST JSON with its positions.
fn dast_with_positions(source: &str) -> Result<String, String> {
    let mut child = Command::new("node")
        .arg(repo_root().join("scripts/parse-dast.mjs"))
        .arg("--positions")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("node must be on PATH to parse DoenetML: {e}"))?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "parse-dast.mjs failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

/// The source span `[start, end)` of each DAST node the core numbers, in
/// UTF-16 units as the parser gives them: the core's DAST and the JSON it
/// was read from, walked together.
fn spans(dast: &Dast, json: &Value) -> HashMap<NodeId, (usize, usize)> {
    fn span(j: &Value) -> Option<(usize, usize)> {
        let p = j.get("position")?;
        Some((
            p["start"]["offset"].as_u64()? as usize,
            p["end"]["offset"].as_u64()? as usize,
        ))
    }
    fn list(j: &Value) -> &[Value] {
        j.as_array().map(Vec::as_slice).unwrap_or(&[])
    }
    fn walk(dast: &Dast, n: NodeId, j: &Value, out: &mut HashMap<NodeId, (usize, usize)>) {
        if let Some(s) = span(j) {
            out.insert(n, s);
        }
        let pair = |nodes: &[NodeId], js: &[Value], out: &mut HashMap<_, _>| {
            for (&k, jk) in nodes.iter().zip(js) {
                walk(dast, k, jk, out);
            }
        };
        if j["type"] == "function" {
            // `$$f(a, b)`, read as `<evaluate function="$f" input="a, b"/>`
            // (`dast/json.rs`): the macro and the commas between arguments
            // are the function macro's own.
            let commas_and_args: Vec<Value> = list(&j["input"])
                .iter()
                .enumerate()
                .flat_map(|(i, arg)| {
                    let comma = (i > 0).then(|| j.clone());
                    comma.into_iter().chain(list(arg).iter().cloned())
                })
                .collect();
            for a in dast.attrs(n) {
                match dast.attr_name(a) {
                    "function" => {
                        for &k in dast.attr_children(a) {
                            walk(dast, k, j, out);
                        }
                    }
                    "input" => pair(dast.attr_children(a), &commas_and_args, out),
                    _ => {}
                }
            }
            return;
        }
        match dast.kind(n) {
            NodeKind::Element => {
                for a in dast.attrs(n) {
                    let attr = &j["attributes"][dast.attr_name(a)];
                    pair(dast.attr_children(a), list(&attr["children"]), out);
                }
                pair(dast.children(n), list(&j["children"]), out);
            }
            NodeKind::Macro => {
                for (part, jpart) in dast.macro_parts(n).zip(list(&j["path"])) {
                    for (index, jindex) in dast.part_indices(part).zip(list(&jpart["index"])) {
                        pair(index, list(&jindex["value"]), out);
                    }
                }
            }
            _ => {
                if n == Dast::ROOT {
                    pair(dast.children(n), list(&j["children"]), out);
                }
            }
        }
    }
    let mut out = HashMap::new();
    walk(dast, Dast::ROOT, json, &mut out);
    out
}

/// A loaded case: the document, and the source span of each DAST node.
struct Loaded {
    doc: Document,
    spans: HashMap<NodeId, (usize, usize)>,
    json: String,
    options: LoadOptions,
}

fn load(source: &str, variant: Option<u32>) -> Result<Loaded, String> {
    let json = dast_with_positions(source)?;
    let value: Value = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let dast = cells_core::dast::load(json.as_bytes()).map_err(|e| e.to_string())?;
    let spans = spans(&dast, &value);
    let options = LoadOptions {
        variant: variant.map(f64::from),
        ..Default::default()
    };
    let (doc, _) = Document::load(json.as_bytes(), options).map_err(|e| e.to_string())?;
    Ok(Loaded {
        doc,
        spans,
        json,
        options,
    })
}

// ---- What the document shows -------------------------------------------------

/// Components whose children show in their place, as text or components.
/// Any other component shows as one piece of text, followed by the boxes
/// of the errors inside it (README, "shows").
const CONTAINERS: &[&str] = &[
    "document",
    "p",
    "div",
    "span",
    "section",
    "subsection",
    "subsubsection",
    "aside",
    "module",
    // Composites: what they make shows in their place.
    "conditionalContent",
    "case",
    "else",
    "repeat",
    "repeatForSequence",
    "group",
    "select",
    "selectFromSequence",
    "sampleRandomNumbers",
    "collect",
];

/// Components a reader works with rather than reads.
const OPAQUE: &[&str] = &["graph", "answer"];

const BLANK: &str = "＿";

fn marker(code: &str) -> String {
    format!("⟦{}⟧", code.strip_prefix("doenet-").unwrap_or(code))
}

struct Shows<'a> {
    doc: &'a Document,
    /// Per component: shown now.
    shown: Vec<bool>,
    /// Boxes by the component they go before, in place of, or after.
    before: HashMap<CompIdx, Vec<String>>,
    instead: HashMap<CompIdx, Vec<String>>,
    after: HashMap<CompIdx, Vec<String>>,
}

impl<'a> Shows<'a> {
    fn new(doc: &'a Document) -> Self {
        let n = doc.n_components();
        let placed = doc.rendered_components();
        let value_of = |c: CompIdx, prop: &str| {
            doc.prop_cells(c, prop)
                .and_then(|v| v.first().map(|&cell| doc.cells[cell.index()]))
        };
        let shown = CompIdx::below(n)
            .map(|c| {
                let mut at = Some(c);
                while let Some(k) = at {
                    let hidden = value_of(k, "hide").is_some_and(|h| h != 0.0 && !h.is_nan());
                    let inactive = doc.component_type(k).plays(Role::Case)
                        && value_of(k, "active").is_some_and(|a| a != 1.0);
                    if !placed[k.index()]
                        || hidden
                        || inactive
                        || doc.component_type(k).tag() == "setup"
                    {
                        return false;
                    }
                    at = doc.parent(k);
                }
                true
            })
            .collect();
        let mut shows = Shows {
            doc,
            shown,
            before: HashMap::new(),
            instead: HashMap::new(),
            after: HashMap::new(),
        };
        for b in doc.error_boxes() {
            let m = marker(doc.diagnostics()[b.diagnostic].code);
            let at = match b.place {
                BoxPlace::Before => &mut shows.before,
                BoxPlace::Instead => &mut shows.instead,
                BoxPlace::After => &mut shows.after,
            };
            at.entry(b.at).or_default().push(m);
        }
        shows
    }

    /// The marker of an `_error` component: its error's code, found by the
    /// DAST node it was made for. A copy's has none: it is found by the
    /// same place in the copy's referent.
    fn refused(&self, c: CompIdx) -> String {
        let doc = self.doc;
        let node = self.origin(c).map(|k| doc.components.dast_node[k.index()]);
        doc.diagnostics()
            .iter()
            .find(|d| d.kind == DiagnosticKind::Error && d.node.is_some() && d.node == node)
            .map_or_else(|| marker("?"), |d| marker(d.code))
    }

    /// The component `c` was made from, `c` itself unless it is in a copy.
    fn origin(&self, c: CompIdx) -> Option<CompIdx> {
        if self.doc.components.dast_node[c.index()] != NodeId::NONE {
            return Some(c);
        }
        let parent = self.doc.parent(c)?;
        let referent = self
            .doc
            .components
            .referent(parent)
            .or_else(|| self.origin(parent).filter(|&p| p != parent))?;
        let i = self.components(parent).iter().position(|&k| k == c)?;
        let k = *self.components(referent).get(i)?;
        self.origin(k)
    }

    fn components(&self, c: CompIdx) -> Vec<CompIdx> {
        self.doc
            .children(c)
            .filter_map(|ch| match ch {
                Child::Component(k) => Some(k),
                Child::Text(_) => None,
            })
            .collect()
    }

    /// The boxes inside `c`, in order.
    fn errors_inside(&self, c: CompIdx, out: &mut String) {
        for k in self.components(c) {
            for m in self.before.get(&k).into_iter().flatten() {
                out.push_str(m);
            }
            for m in self.instead.get(&k).into_iter().flatten() {
                out.push_str(m);
            }
            if self.doc.component_type(k).plays(Role::Refused) && self.shown[k.index()] {
                out.push_str(&self.refused(k));
            } else {
                self.errors_inside(k, out);
            }
            for m in self.after.get(&k).into_iter().flatten() {
                out.push_str(m);
            }
        }
    }

    fn render(&self, c: CompIdx, out: &mut String) {
        for m in self.before.get(&c).into_iter().flatten() {
            out.push_str(m);
        }
        if let Some(ms) = self.instead.get(&c) {
            for m in ms {
                out.push_str(m);
            }
        } else if self.shown[c.index()] {
            self.render_shown(c, out);
        }
        for m in self.after.get(&c).into_iter().flatten() {
            out.push_str(m);
        }
    }

    fn render_shown(&self, c: CompIdx, out: &mut String) {
        let ty = self.doc.component_type(c);
        let tag = ty.tag();
        if ty.plays(Role::Refused) {
            out.push_str(&self.refused(c));
        } else if CONTAINERS.contains(&tag) {
            for ch in self.doc.children(c) {
                match ch {
                    Child::Text(s) => out.push_str(s),
                    Child::Component(k) => self.render(k, out),
                }
            }
        } else {
            if OPAQUE.contains(&tag) {
                out.push_str(&format!("[{tag}]"));
            } else if tag.ends_with("Input") {
                let v = self.doc.rendered_text(c);
                out.push_str(&format!("[{}]", if v == BLANK { "" } else { &v }));
            } else {
                out.push_str(&self.doc.rendered_text(c));
            }
            self.errors_inside(c, out);
        }
    }
}

fn shows(doc: &Document) -> String {
    let mut out = String::new();
    Shows::new(doc).render(doc.root, &mut out);
    out
}

// ---- The cases, and checking them ---------------------------------------------

struct Actual {
    code: String,
    level: &'static str,
    marks: String,
    message: String,
}

fn diagnostics(loaded: &Loaded, source: &str) -> Vec<Actual> {
    let utf16: Vec<u16> = source.encode_utf16().collect();
    loaded
        .doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind != DiagnosticKind::Accessibility && !d.code.starts_with("doenet-a"))
        .map(|d| Actual {
            code: d.code.to_string(),
            level: match d.kind {
                DiagnosticKind::Error => "error",
                DiagnosticKind::Warning => "warning",
                DiagnosticKind::Info => "info",
                DiagnosticKind::Accessibility => "accessibility",
            },
            marks: d
                .node
                .and_then(|n| loaded.spans.get(&n))
                .and_then(|&(s, e)| utf16.get(s..e))
                .map(String::from_utf16_lossy)
                .unwrap_or_default(),
            message: d.message.clone(),
        })
        .collect()
}

fn code_matches(want: &str, got: &str) -> bool {
    match want.strip_suffix('*') {
        Some(prefix) => got.starts_with(prefix),
        None => want == got,
    }
}

/// Whether `got` is what `want` says the document shows: whitespace and
/// commas aside, and a marker ending in `*` standing for any code it
/// starts.
fn shows_matches(want: &str, got: &str) -> bool {
    let strip = |s: &str| -> Vec<char> {
        s.chars()
            .filter(|c| !c.is_whitespace() && *c != ',')
            .collect()
    };
    fn matches(w: &[char], g: &[char]) -> bool {
        match w {
            [] => g.is_empty(),
            ['*', '⟧', rest @ ..] => (0..=g.len()).any(|k| {
                g[..k].iter().all(|&c| c != '⟧')
                    && g.get(k) == Some(&'⟧')
                    && matches(rest, &g[k + 1..])
            }),
            [c, rest @ ..] => g.first() == Some(c) && matches(rest, &g[1..]),
        }
    }
    matches(&strip(want), &strip(got))
}

/// What fails of `expect` now, one sentence each.
fn check(loaded: &Loaded, source: &str, expect: &Value, when: &str) -> Vec<String> {
    let mut failures = Vec::new();
    if let Some(want) = expect.get("shows").and_then(Value::as_str) {
        let got = shows(&loaded.doc);
        if !shows_matches(want, &got) {
            failures.push(format!("{when}: shows {got:?}, expected {want:?}"));
        }
    }
    let mut unmatched = diagnostics(loaded, source);
    let empty = Vec::new();
    for want in expect
        .get("diagnostics")
        .and_then(Value::as_array)
        .unwrap_or(&empty)
    {
        let field = |k: &str| want.get(k).and_then(Value::as_str);
        let (code, level, marks) = (
            field("code").unwrap_or(""),
            field("level").unwrap_or(""),
            field("marks").unwrap_or(""),
        );
        let message = field("message");
        let found = unmatched.iter().position(|got| {
            code_matches(code, &got.code)
                && got.level == level
                && got.marks == marks
                && message.is_none_or(|m| got.message.contains(m))
        });
        match found {
            Some(i) => {
                unmatched.remove(i);
            }
            None => failures.push(format!(
                "{when}: no {level} {code} at {marks:?}{}",
                message.map_or(String::new(), |m| format!(" saying {m:?}"))
            )),
        }
    }
    for got in unmatched {
        failures.push(format!(
            "{when}: unexpected {} {} at {:?}: {}",
            got.level, got.code, got.marks, got.message
        ));
    }
    failures
}

/// One step: a tick, or a reload.
fn step(loaded: &mut Loaded, step: &Value) -> Result<(), String> {
    let name = step.get("name").and_then(Value::as_str).unwrap_or("");
    let doc = &mut loaded.doc;
    let cell = |doc: &Document, prop: &str| {
        let c = doc
            .resolve_path(name)
            .ok_or_else(|| format!("no component {name}"))?;
        match doc.prop_cells(c, prop).as_deref() {
            Some(&[cell]) => Ok(cell),
            _ => Err(format!("{name} has no one-cell prop {prop}")),
        }
    };
    match step["do"].as_str() {
        Some("typeMath") => {
            let text = step["value"].as_str().unwrap_or("");
            let cell = cell(doc, "expr")?;
            let value = doc.parse_math(text)?;
            let tick = doc.request(&[Request { cell, value }]);
            if let Some(e) = tick.rebuild_error {
                return Err(format!("the rebuild failed: {e}"));
            }
        }
        Some("setBoolean") => {
            let value = if step["value"].as_bool() == Some(true) {
                1.0
            } else {
                0.0
            };
            let cell = cell(doc, "value")?;
            let tick = doc.request(&[Request { cell, value }]);
            if let Some(e) = tick.rebuild_error {
                return Err(format!("the rebuild failed: {e}"));
            }
        }
        Some("reload") => {
            let saved = doc.save_state();
            let (mut again, _) = Document::load(loaded.json.as_bytes(), loaded.options)
                .map_err(|e| format!("does not load again: {e}"))?;
            again
                .restore_state(&saved)
                .map_err(|e| format!("does not restore: {e}"))?;
            loaded.doc = again;
        }
        other => return Err(format!("unknown step {other:?}")),
    }
    Ok(())
}

/// Every failure of case `c`; none when it passes.
fn run_case(c: &Value) -> Vec<String> {
    let source = c["doenetML"].as_str().unwrap_or("");
    let variants: Vec<Option<u32>> = match c.get("variants").and_then(Value::as_array) {
        Some(vs) => vs.iter().map(|v| v.as_u64().map(|v| v as u32)).collect(),
        None => vec![None],
    };
    let empty = Vec::new();
    let mut failures = Vec::new();
    for variant in variants {
        let v = variant.map_or(String::new(), |v| format!(" (variant {v})"));
        let mut loaded = match load(source, variant) {
            Ok(l) => l,
            Err(e) => {
                failures.push(format!("does not load{v}: {e}"));
                continue;
            }
        };
        failures.extend(check(
            &loaded,
            source,
            &c["expect"],
            &format!("after the load{v}"),
        ));
        for (i, s) in c
            .get("steps")
            .and_then(Value::as_array)
            .unwrap_or(&empty)
            .iter()
            .enumerate()
        {
            let when = format!(
                "after step {} ({}){v}",
                i + 1,
                s["do"].as_str().unwrap_or("?")
            );
            if let Err(e) = step(&mut loaded, s) {
                failures.push(format!("{when}: {e}"));
                break;
            }
            failures.extend(check(&loaded, source, &s["expect"], &when));
        }
    }
    failures
}

#[test]
fn principle_cases() {
    let mut files: Vec<PathBuf> = std::fs::read_dir(cases_dir())
        .expect("docs/principles/cases")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let mut report = String::new();
    let mut wrong = Vec::new();
    let (mut passed, mut expected_failures) = (0, 0);
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let json: Value = serde_json::from_str(&text).unwrap();
        let file = file.file_name().unwrap().to_string_lossy().to_string();
        for c in json["cases"].as_array().unwrap() {
            let ids = match &c["principle"] {
                Value::Array(ids) => ids
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", "),
                id => id.as_str().unwrap_or("?").to_string(),
            };
            let name = format!("{file} {ids}: {}", c["name"].as_str().unwrap_or("?"));
            let failures = catch_unwind(AssertUnwindSafe(|| run_case(c))).unwrap_or_else(|e| {
                let why = e
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                vec![format!("the core panicked: {why}")]
            });
            let expected = c["expectedFailures"].get("cells");
            let result = match (failures.is_empty(), expected) {
                (true, None) => {
                    passed += 1;
                    "pass".to_string()
                }
                (false, Some(why)) => {
                    expected_failures += 1;
                    format!("expected fail ({})", why["ref"].as_str().unwrap_or("?"))
                }
                (true, Some(why)) => {
                    wrong.push(format!(
                        "{name}: passes, but is listed as an expected failure ({}): remove it from expectedFailures.cells",
                        why["ref"].as_str().unwrap_or("?")
                    ));
                    "UNEXPECTED PASS".to_string()
                }
                (false, None) => {
                    wrong.push(format!("{name}:\n    {}", failures.join("\n    ")));
                    "FAIL".to_string()
                }
            };
            report.push_str(&format!("{result:>24}  {name}\n"));
            for f in &failures {
                report.push_str(&format!("{:>24}    {f}\n", ""));
            }
        }
    }
    println!(
        "{report}\n{passed} pass, {expected_failures} expected failures, {} wrong",
        wrong.len()
    );
    assert!(
        wrong.is_empty(),
        "{} principle cases are wrong on the cells core:\n\n{}",
        wrong.len(),
        wrong.join("\n\n")
    );
}
