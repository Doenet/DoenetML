//! Component specs: what an author sees, written as DoenetML, a
//! script of requests and what must hold after each, in public prop names.
//! A spec says nothing about slots, shared state or operators, so a refactor of
//! those is checked against it.
//!
//! ```ignore
//! spec! {
//!     slider;
//!
//!     case "a request snaps to the step" {
//!         doenet r#"<slider name="s" from="0" to="10" step="1"/>"#;
//!         request { "s.value" = 3.7 }
//!         expect { "s.value" = 4 }
//!     }
//! }
//! ```
//!
//! A component's spec sits beside its definition: `geometry/circle.spec.rs`
//! for `components/geometry/circle.rs`, included from there as a test-only
//! module (`#[path = "circle.spec.rs"] mod spec;`).
//!
//! `spec!` makes one `#[test]` named for the component, running every case
//! and reporting every failure. A case is its source, then any of:
//!
//! - `expect { "name.prop" = value, .. }`: values now, a number or a
//!   tuple for a prop of several cells (`"p.coords" = (1, 2)`), or an
//!   array for a list's cells (`"t.vertices" = [1, 2, 3, 5]`), or text:
//!   for a math cell the expression it holds as the engine prints it
//!   (`"s.expr" = "x + 2 x"`; `""` for no expression), for a text cell
//!   its text (`"t.value" = "hello"`).
//! - `request { "name.prop" = value, .. }`: one tick. Numbers are scalar
//!   requests; tuples are points dragged together; text is what a student
//!   types, interned into a text cell or parsed into a math cell.
//! - `dropped(n)`: the last tick dropped `n` requests. A tick not followed
//!   by `dropped` must drop none.
//! - `act("name", "action")`: one tick carrying out the component's action
//!   (a press is `"trigger"`, a submit `"submitAnswer"`, ADR 0040);
//!   `act("name", "action", [1, 3])` gives it arguments (a choice input's
//!   `updateSelectedIndices`, the places chosen).
//! - `act_text("name", "action", "text")`: an action whose one argument
//!   is a text, interned as a renderer interns one (a code editor's
//!   `updateImmediateValue`).
//! - `diagnostics["code", ..]`: every diagnostic's code, in order. A case
//!   without it must load without any, so a warning cannot appear unseen.
//!   The accessibility lint's are left out: they are about the document a
//!   case is written in, not the component.
//!
//! Every case is also checked, after the load and every tick, against the
//! reference evaluator and against a pruned load, on every live cell and on
//! what the view shows; the
//! pruned load's cost against the component's snapshot under
//! `src/components/snapshots/`; and, after the load, by the round trip of
//! every interactive cell, where no request may come out unstable.
//! `SPEC_UPDATE=1` rewrites a snapshot instead of comparing it.

use crate::testing::reference;
use crate::testing::test_utils::{load, load_unpruned};
use crate::{Document, PointRequest, Request};
use std::fmt::Write as _;
use std::path::Path;

/// A value a spec expects or requests: one number, one per cell of a
/// prop of several cells, or an expression's text.
#[derive(Debug, Clone)]
pub enum Value {
    /// One number.
    Num(f64),
    /// One number per cell, in order.
    Tuple(Vec<f64>),
    /// The text of the expression a math cell holds, empty for none; or
    /// the text a text cell holds.
    Expr(&'static str),
}

impl From<&'static str> for Value {
    fn from(text: &'static str) -> Self {
        Value::Expr(text)
    }
}

impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value::Num(v)
    }
}

impl From<i32> for Value {
    fn from(v: i32) -> Self {
        Value::Num(v.into())
    }
}

impl<A: Into<f64>, B: Into<f64>> From<(A, B)> for Value {
    fn from((a, b): (A, B)) -> Self {
        Value::Tuple(vec![a.into(), b.into()])
    }
}

impl<A: Into<f64>, B: Into<f64>, C: Into<f64>> From<(A, B, C)> for Value {
    fn from((a, b, c): (A, B, C)) -> Self {
        Value::Tuple(vec![a.into(), b.into(), c.into()])
    }
}

/// A list's cells, flattened: `[x1, y1, x2, y2, ...]`.
impl<A: Into<f64>, const N: usize> From<[A; N]> for Value {
    fn from(v: [A; N]) -> Self {
        Value::Tuple(v.into_iter().map(Into::into).collect())
    }
}

/// One step of a case, in order.
#[derive(Debug, Clone)]
pub enum Op {
    /// `expect`: each `"name.prop"` holds its value now.
    Expect(Vec<(&'static str, Value)>),
    /// `request`: one tick asking each `"name.prop"` for its value.
    Request(Vec<(&'static str, Value)>),
    /// `dropped(n)`: the last tick dropped this many requests.
    Dropped(usize),
    /// `act("name", "action", [args])`: one tick carrying out a
    /// component's action (ADR 0040) with its arguments: a press, a
    /// submit, a selection.
    Act(&'static str, &'static str, Vec<f64>),
    /// `act_text("name", "action", "text")`: an action whose one argument
    /// is the text's string id, interned first.
    ActText(&'static str, &'static str, &'static str),
    /// `diagnostics[..]`: every diagnostic's code, in order.
    Diagnostics(Vec<&'static str>),
}

/// One case of a component's spec: a source and the steps run on it.
#[derive(Debug, Clone)]
pub struct Case {
    /// What the case checks, for a report.
    pub name: &'static str,
    /// The DoenetML it loads.
    pub source: &'static str,
    /// Its steps, in order.
    pub ops: Vec<Op>,
}

/// One of `spec!`'s steps; `spec!` calls it for each.
#[macro_export]
macro_rules! spec_op {
    (expect { $($path:literal = $v:expr),* $(,)? }) => {
        $crate::testing::spec::Op::Expect(vec![
            $(($path, $crate::testing::spec::Value::from($v))),*
        ])
    };
    (request { $($path:literal = $v:expr),* $(,)? }) => {
        $crate::testing::spec::Op::Request(vec![
            $(($path, $crate::testing::spec::Value::from($v))),*
        ])
    };
    (dropped ($n:expr)) => {
        $crate::testing::spec::Op::Dropped($n)
    };
    (act ($name:literal, $action:literal)) => {
        $crate::testing::spec::Op::Act($name, $action, Vec::new())
    };
    (act ($name:literal, $action:literal, [$($arg:expr),* $(,)?])) => {
        $crate::testing::spec::Op::Act($name, $action, vec![$(f64::from($arg)),*])
    };
    (act_text ($name:literal, $action:literal, $text:literal)) => {
        $crate::testing::spec::Op::ActText($name, $action, $text)
    };
    (diagnostics [ $($code:literal),* $(,)? ]) => {
        $crate::testing::spec::Op::Diagnostics(vec![$($code),*])
    };
}

/// A component's spec: see the module documentation.
#[macro_export]
macro_rules! spec {
    (
        $component:ident;
        $(
            case $name:literal {
                doenet $source:literal;
                $($kw:ident $body:tt)*
            }
        )*
    ) => {
        #[test]
        fn $component() {
            $crate::testing::spec::run(
                stringify!($component),
                &[$(
                    $crate::testing::spec::Case {
                        name: $name,
                        source: $source,
                        ops: vec![$($crate::spec_op!($kw $body)),*],
                    }
                ),*],
            );
        }
    };
}

/// Run every case of `component`'s spec, then compare its cost snapshot;
/// panics with every failure.
pub fn run(component: &str, cases: &[Case]) {
    let mut failures = Vec::new();
    let mut costs = String::new();
    for case in cases {
        match run_case(case) {
            Ok(cost) => writeln!(costs, "{}: {cost}", case.name).unwrap(),
            Err(e) => {
                failures.push(format!("{component} / {}: {e}", case.name));
                writeln!(costs, "{}: (failed)", case.name).unwrap();
            }
        }
    }
    if failures.is_empty()
        && let Err(e) = check_snapshot(component, &costs)
    {
        failures.push(e);
    }
    assert!(
        failures.is_empty(),
        "{component}: {} failures in {} cases:\n\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n\n")
    );
}

/// Every interactive cell of `doc` round-trips: no request on it, asked at
/// the sweep's values, comes out unstable.
fn round_trip(doc: &Document) -> Result<(), String> {
    let unstable: Vec<String> = crate::testing::round_trip::sweep(doc)
        .into_iter()
        .filter(|o| o.class == crate::testing::round_trip::Class::Unstable)
        .map(|o| format!("{} asked {:?} got {:?}", o.row, o.asked, o.got))
        .collect();
    if unstable.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "requests that do not round-trip: {}",
            unstable.join("; ")
        ))
    }
}

fn run_case(case: &Case) -> Result<String, String> {
    // A spec reads any prop, as an author's reference may (ADR 0019): it
    // reads a document with every prop computed, and ticks a pruned one
    // beside it, which must agree on every live cell. The cost is the
    // pruned one's, what a student's browser holds.
    let mut doc = load_unpruned(case.source).map_err(|e| format!("does not load: {e}"))?;
    let mut pruned = load(case.source).map_err(|e| format!("does not load pruned: {e}"))?;
    let cost = format!(
        "cells {} · essential {} · constant {} · instrs {} · components {}",
        pruned.cells.len(),
        pruned.n_essential,
        pruned.n_const,
        pruned.program.len(),
        pruned.n_components()
    );
    if !case.ops.iter().any(|op| matches!(op, Op::Diagnostics(_))) {
        let found: Vec<_> = diagnostics(&doc)
            .map(|d| format!("{}: {}", d.code, d.message))
            .collect();
        if !found.is_empty() {
            return Err(format!(
                "loads with diagnostics (say `diagnostics[..]` if meant): {found:?}"
            ));
        }
    }
    check_reference(&doc, "after the load")?;
    check_reference(&pruned, "after the load, pruned")?;
    agree(&doc, &pruned, "after the load")?;
    round_trip(&doc)?;
    for (i, op) in case.ops.iter().enumerate() {
        let at = format!("step {}", i + 1);
        match op {
            Op::Expect(values) => {
                for (path, want) in values {
                    if let Value::Expr(text) = want {
                        let got = read_expr(&doc, path).map_err(|e| format!("{at}: {e}"))?;
                        if got != *text {
                            return Err(format!("{at}: {path} is {got:?}, expected {text:?}"));
                        }
                        continue;
                    }
                    let got = read(&doc, path).map_err(|e| format!("{at}: {e}"))?;
                    if !matches(&got, want) {
                        return Err(format!("{at}: {path} is {got:?}, expected {want:?}"));
                    }
                }
            }
            Op::Request(values) => {
                let tick = request(&mut doc, values).map_err(|e| format!("{at}: {e}"))?;
                if let Some(e) = &tick.rebuild_error {
                    return Err(format!("{at}: the rebuild failed: {e}"));
                }
                let pruned_tick =
                    request(&mut pruned, values).map_err(|e| format!("{at}, pruned: {e}"))?;
                if let Some(e) = &pruned_tick.rebuild_error {
                    return Err(format!("{at}: the pruned rebuild failed: {e}"));
                }
                if pruned_tick.dropped.len() != tick.dropped.len() {
                    return Err(format!(
                        "{at}: dropped {} requests pruned, {} unpruned",
                        pruned_tick.dropped.len(),
                        tick.dropped.len()
                    ));
                }
                check_reference(&pruned, &format!("{at}, pruned"))?;
                agree(&doc, &pruned, &at)?;
                // The next step may say how many requests the tick drops;
                // otherwise it must drop none.
                if let Some(Op::Dropped(n)) = case.ops.get(i + 1) {
                    if tick.dropped.len() != *n {
                        return Err(format!(
                            "{at}: dropped {} requests, expected {n}",
                            tick.dropped.len()
                        ));
                    }
                } else if !tick.dropped.is_empty() {
                    return Err(format!(
                        "{at}: dropped {} requests (say `dropped(n)` if meant)",
                        tick.dropped.len()
                    ));
                }
                check_reference(&doc, &at)?;
            }
            Op::Act(name, action, _) | Op::ActText(name, action, _) => {
                for (d, which) in [(&mut doc, ""), (&mut pruned, ", pruned")] {
                    let c = d
                        .resolve_path(name)
                        .ok_or_else(|| format!("{at}{which}: no component {name}"))?;
                    if d.action(c, action).is_none() {
                        return Err(format!("{at}: {name} has no action {action}"));
                    }
                    let args = match &case.ops[i] {
                        Op::ActText(_, _, text) => vec![d.typed_text(text)],
                        Op::Act(_, _, args) => args.clone(),
                        _ => unreachable!(),
                    };
                    let tick = d.act(c, action, &args);
                    if let Some(e) = &tick.rebuild_error {
                        return Err(format!("{at}{which}: the rebuild failed: {e}"));
                    }
                }
                check_reference(&pruned, &format!("{at}, pruned"))?;
                agree(&doc, &pruned, &at)?;
                check_reference(&doc, &at)?;
            }
            Op::Dropped(_) => {
                if !matches!(i.checked_sub(1).map(|j| &case.ops[j]), Some(Op::Request(_))) {
                    return Err(format!("{at}: `dropped` must follow a `request`"));
                }
            }
            Op::Diagnostics(want) => {
                let got: Vec<&str> = diagnostics(&doc).map(|d| d.code).collect();
                if got != *want {
                    return Err(format!("{at}: diagnostics {got:?}, expected {want:?}"));
                }
            }
        }
    }
    Ok(cost)
}

/// The diagnostics a spec speaks about: all but the accessibility lint's.
fn diagnostics(doc: &Document) -> impl Iterator<Item = &crate::Diagnostic> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind != crate::DiagnosticKind::Accessibility)
}

fn agree(full: &Document, pruned: &Document, at: &str) -> Result<(), String> {
    crate::testing::live_cells_agree(full, pruned)
        .map_err(|e| format!("{at}: pruning changed a live cell: {e}"))?;
    crate::testing::views_agree(full, pruned).map_err(|e| format!("{at}: {e}"))
}

fn check_reference(doc: &Document, at: &str) -> Result<(), String> {
    match reference::check(doc) {
        None => Ok(()),
        Some(e) => Err(format!(
            "{at}: the schedule disagrees with the reference: {e:?}"
        )),
    }
}

/// The cells behind `name.prop`; the last dot splits the path, so a name
/// may itself be a path (`t.vertex1` is not one, `g.p.x` names `g.p`).
pub(crate) fn cells(doc: &Document, path: &str) -> Result<Vec<crate::CellIdx>, String> {
    let (name, prop) = path
        .rsplit_once('.')
        .ok_or_else(|| format!("{path}: not name.prop"))?;
    let comp = doc
        .resolve_path(name)
        .ok_or_else(|| format!("{path}: no component {name}"))?;
    doc.prop_cells(comp, prop)
        .ok_or_else(|| format!("{path}: {name} has no prop {prop}"))
}

fn read(doc: &Document, path: &str) -> Result<Value, String> {
    let cs = cells(doc, path)?;
    let vs: Vec<f64> = cs.iter().map(|&c| doc.cells[c.index()]).collect();
    Ok(match vs.as_slice() {
        [v] => Value::Num(*v),
        _ => Value::Tuple(vs),
    })
}

/// The text of the expression the one cell of `path` holds, empty for
/// none; or, for a text cell, its text.
fn read_expr(doc: &Document, path: &str) -> Result<String, String> {
    match cells(doc, path)?.as_slice() {
        [cell] => Ok(match doc.value_types[cell.index()] {
            crate::ValueType::Text => doc.text_value(*cell),
            _ => doc.math_text(*cell),
        }),
        cs => Err(format!("{path}: {} cells, not one expression", cs.len())),
    }
}

/// Equal within roundoff; a NaN matches a NaN of its kind, so a spec
/// tells the missing value from the NaN of a computation (ADR 0046).
fn close(a: f64, b: f64) -> bool {
    use crate::program::is_missing;
    (a.is_nan() && b.is_nan() && is_missing(a) == is_missing(b))
        || a == b
        || (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

fn matches(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Num(a), Value::Num(b)) => close(*a, *b),
        (Value::Tuple(a), Value::Tuple(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| close(*x, *y))
        }
        _ => false,
    }
}

fn request(
    doc: &mut Document,
    values: &[(&'static str, Value)],
) -> Result<crate::TickOutcome, String> {
    let mut scalars = Vec::new();
    let mut points = Vec::new();
    for (path, value) in values {
        let cs = cells(doc, path)?;
        match (value, cs.as_slice()) {
            (Value::Num(v), [c]) => scalars.push(Request {
                cell: *c,
                value: *v,
            }),
            (Value::Expr(text), [c]) => {
                let value = match doc.value_types[c.index()] {
                    crate::ValueType::Text => doc.typed_text(text),
                    crate::ValueType::Math => doc
                        .parse_math(text)
                        .map_err(|e| format!("{path}: cannot parse {text:?}: {e}"))?,
                    crate::ValueType::Number => {
                        return Err(format!("{path}: a number cell, cannot request {text:?}"));
                    }
                };
                scalars.push(Request { cell: *c, value });
            }
            (Value::Tuple(v), [x, y]) if v.len() == 2 => points.push(PointRequest {
                cells: [*x, *y],
                values: [v[0], v[1]],
            }),
            _ => {
                return Err(format!(
                    "{path}: {} cells, cannot request {value:?}",
                    cs.len()
                ));
            }
        }
    }
    let groups: Vec<Vec<PointRequest>> = if points.is_empty() {
        vec![]
    } else {
        vec![points]
    };
    Ok(doc.request_with_groups(&scalars, &groups))
}

fn check_snapshot(component: &str, costs: &str) -> Result<(), String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/components/snapshots")
        .join(format!("{component}.cost"));
    if std::env::var_os("SPEC_UPDATE").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, costs).unwrap();
        return Ok(());
    }
    let Ok(old) = std::fs::read_to_string(&path) else {
        return Err(format!(
            "{component} has no cost snapshot ({}): run with SPEC_UPDATE=1 to write one, \
             and commit it with the change.",
            path.display()
        ));
    };
    if old == costs {
        return Ok(());
    }
    let mut diff = String::new();
    let (old_lines, new_lines): (Vec<_>, Vec<_>) = (old.lines().collect(), costs.lines().collect());
    for l in &old_lines {
        if !new_lines.contains(l) {
            writeln!(diff, "  - {l}").unwrap();
        }
    }
    for l in &new_lines {
        if !old_lines.contains(l) {
            writeln!(diff, "  + {l}").unwrap();
        }
    }
    Err(format!(
        "{component}: the cost snapshot changed ({}):\n{diff}\
         If the change is intended, rerun with SPEC_UPDATE=1 and commit the new snapshot with the change.",
        path.display()
    ))
}
