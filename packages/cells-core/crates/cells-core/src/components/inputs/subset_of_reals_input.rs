//! `<subsetOfRealsInput>`: a number line on which a student marks a
//! subset of the reals, point by point and interval by interval
//! (`SubsetOfRealsInput.js`).

use crate::order::InOrder as _;
use math_expressions::Expr;

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::Result;
use crate::program::{Post, SymKind};
use crate::sym::SubsetPart;
use crate::sym::subset::{Subset, list_of_numbers, numbers_of};
use crate::tick::Request;

component! {
    /// `<subsetOfRealsInput prefill="(0, 1]" variable="t"/>`: its
    /// `subsetValue` is the subset of the reals `subsetEntered` names, in
    /// `variable` (`x`), merged into intervals and points as a
    /// `<subsetOfReals>` writes one; `subsetEntered` is an essential math
    /// cell holding `prefill` read as text (or LaTeX with
    /// `format="latex"`; the empty set when blank or unreadable), unless
    /// `bindValueTo` binds it to another subset. A write to `subsetValue`
    /// (a `<mathInput bindValueTo="$s.subsetValue">`) writes the subset.
    /// Its actions are the number line's, as the current core's: a point
    /// added, deleted, moved or toggled in or out, an interval between two
    /// shown points toggled, the line cleared or made `R` (ADR 0118: an
    /// action writes the subset as an expression). A point index and an
    /// interval index count from 0 along the shown line, its points and
    /// the intervals between them, as the current core's renderer sends
    /// them; `additionalPoints` are the points shown that are no end of
    /// the subset, rounded to `dx`. `xMin`, `xMax` (-10, 10) bound where a
    /// point goes; `width`, `height` and `xLabel` are presentation.
    tags: ["subsetOfRealsInput"],
    flags: [copyable, worked, reads_no_text],
    reads_as: SubsetOfReals,
    text: Math(subsetValue, subsetValue),
    default_prop: subsetValue,
    props {
        subsetValue: by_planner { rendered, read_by_action },
        // The subset as entered (or as bound), which the actions write.
        subsetEntered: by_planner { interactive },
        variable: by_planner { read_by_action },
        // The variable `subsetEntered` is written in: an extend with a
        // `variable` of its own holds its source's set (#5760).
        enteredVariable: by_planner { private },
        points: by_planner { rendered },
        pointsClosed: by_planner { rendered },
        intervals: by_planner { rendered },
        isolatedPoints: by_planner { rendered },
        // The points the line shows that are no end of the subset, a list.
        additionalPoints: by_planner { written_by_action, rendered, read_by_action },
        xMin: by_planner { rendered, read_by_action },
        xMax: by_planner { rendered, read_by_action },
        dx: by_planner { rendered, read_by_action },
        // Attributes read back as the current core shows them (ADR 0124).
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        labelIsName: echo("false"),
        format: echo_choice(&["text", "latex"]),
        // Its size and the label at the line's end, as written (#5742).
        width: echo("800px"),
        height: echo("300px"),
        xLabel: echo(""),
    }
    presentation { width, height, xLabel }
    attributes {
        prefill: Content,
        format: Text,
        variable: Content,
        bindValueTo: Ref,
        xMin: Scalar,
        xMax: Scalar,
        dx: Scalar,
    }
    actions {
        addPoint: add_point,
        deletePoint: delete_point,
        movePoint: move_point,
        togglePoint: toggle_point,
        toggleInterval: toggle_interval,
        clear: clear,
        setToR: set_to_r,
        recordVisibilityChange: crate::components::geometry::point::nothing,
    }
    // What is entered over a prefill that names a value, and whether
    // something was (#3010).
    params { WRITTEN, ENTERED }
    children: None,
    planner: Plan(plan),
}

/// `subsetEntered` aliases what `bindValueTo` names, else holds the
/// `prefill`; the parts read it in `variable`.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let at = Props::PORTS;
    let (variable, variable_name) =
        crate::components::values::subset_of_reals::plan_variable(ctx, attrs.variable.as_ref());
    let mut wiring = ElemWiring::of(ComponentType::SubsetOfRealsInput);
    // An end that is no number is an error at it, and is read as not
    // written (DIAGNOSTICS-2.8, #5234).
    use crate::components::geometry::{Takes, refuse_untaken};
    let mut attrs = attrs;
    for (name, given) in [("xMin", &mut attrs.xMin), ("xMax", &mut attrs.xMax)] {
        if refuse_untaken(ctx, name, Takes::Number) {
            *given = None;
        }
    }
    check_ends(ctx, attrs.xMin.as_ref(), attrs.xMax.as_ref())?;
    let entered: Wire = match attrs.bindValueTo {
        // The expression the reference stands for (a subset's, a math
        // input's), one math leaf, so an action writes it there.
        Some(p) => {
            let bound = Source::reference(p);
            match ctx.operand_expr(&bound) {
                Some(id) => Source::Flow(Flow::MathHandle(id, Post::None)).into(),
                None => bound.into(),
            }
        }
        // A prefill that reads a value: it, until the reader enters a
        // subset, then that (INTERACTION-1.1, #3010).
        None if attrs.prefill.as_ref().is_some_and(|v| v.references > 0) => {
            let v = attrs.prefill.as_ref().expect("just seen");
            let named = match &v.value {
                ChildValue::Reference(p) => ctx.operand_expr(&Source::reference(*p)),
                _ => None,
            };
            let followed = match named {
                Some(id) => Source::Flow(Flow::MathHandle(id, Post::None)),
                None => {
                    let math = ctx.math_text(&v.nodes)?;
                    let id = ctx.sym_math(&v.nodes, &math)?;
                    Source::sym_expr(id, Post::None)
                }
            };
            let entered = wiring.hidden_wire(Wire::given(GivenId::Param(param::ENTERED), 0.0));
            // Read, and never written: what is entered is the input's own.
            let followed = wiring.hidden(followed);
            let followed = wiring.hidden(Source::computed(OpSpec::Shown, vec![followed]));
            let own = wiring.hidden_wire(Wire::given_math(GivenId::Param(param::WRITTEN), None));
            Source::vector(crate::program::VecOp::Follow, vec![entered, followed, own]).into()
        }
        None => {
            let text = match attrs.prefill.as_ref().map(|v| &v.value) {
                Some(ChildValue::Text { text, .. }) => text.clone(),
                _ => String::new(),
            };
            let latex = attrs
                .format
                .is_some_and(|f| f.trim().eq_ignore_ascii_case("latex"));
            // Build-time only, so a throwaway engine parses it.
            let mut engine = crate::sym::Engine::new();
            let parsed = if text.trim().is_empty() {
                None
            } else if latex {
                // An inequality is the set it names (#5742).
                engine
                    .parse_latex_tree(text.trim())
                    .or_else(|_| {
                        engine.latex_subset(text.trim(), variable_name.as_deref().unwrap_or("x"))
                    })
                    .ok()
            } else {
                engine.parse_given(text.trim()).ok()
            };
            // One that is no set is an error at it, and is read as not
            // written (DIAGNOSTICS-2.8, #5234).
            // Only one written on it, not one an extend reads from its
            // source, which is read in the source's variable (#5760), and
            // not in a variable a value that can change decides.
            let own = ctx.written_attr_nodes("prefill").is_some();
            let refused = own
                && parsed.as_ref().is_some_and(|tree| {
                    let h = engine.import(tree);
                    variable_name
                        .as_ref()
                        .is_some_and(|var| !engine.names_subset(h, var))
                });
            let parsed = parsed.filter(|_| !refused);
            if own && parsed.is_none() && !text.trim().is_empty() {
                let message = format!(
                    "`prefill` can't be `{}`, so it is ignored. It takes a subset of the real numbers.",
                    text.trim()
                );
                let args = [
                    ("attribute", "prefill".to_string()),
                    ("value", text.trim().to_string()),
                    ("wanted", "subsetOfReals".to_string()),
                ];
                ctx.error_at_attribute("prefill", "cells-bad-attribute-value", &message, &args);
            }
            let tree = match parsed {
                Some(tree) => tree,
                None => engine
                    .parse_given("emptyset")
                    .map_err(crate::error::Error::Internal)?,
            };
            Source::Leaf(Leaf::given_math(Some(tree))).into()
        }
    };
    // One with no prefill of its own starts at its source's, written in the
    // source's variable.
    let source = (ctx.written_attr_nodes("prefill").is_none())
        .then(|| ctx.extended_value())
        .flatten()
        .filter(|(.., ty)| *ty == ComponentType::SubsetOfRealsInput)
        .and_then(|(p, _, ty)| ctx.with_private_prop(p, ty, "enteredVariable"));
    let entered_variable = match source {
        Some(p) => Wire::from(Source::reference(p)),
        None => Wire::own(at.variable),
    };
    let part = |part: SubsetPart| -> Wire {
        Source::computed(
            OpSpec::Sym(SymKind::Subset {
                part,
                inequalities: false,
            }),
            vec![at.subsetEntered, at.enteredVariable],
        )
        .into()
    };
    wiring.set_planned(Planned {
        subsetValue: part(SubsetPart::Value),
        subsetEntered: entered,
        variable: variable.into(),
        enteredVariable: entered_variable,
        points: part(SubsetPart::Points),
        pointsClosed: part(SubsetPart::PointsClosed),
        intervals: part(SubsetPart::Intervals),
        isolatedPoints: part(SubsetPart::IsolatedPoints),
        additionalPoints: Source::Leaf(Leaf::GivenMath(None)).into(),
        xMin: Wire::attr(attr::xMin, attrs.xMin)
            .unwrap_or_else(|| Wire::given_by(attr::xMin, -10.0)),
        xMax: Wire::attr(attr::xMax, attrs.xMax)
            .unwrap_or_else(|| Wire::given_by(attr::xMax, 10.0)),
        dx: Wire::attr(attr::dx, attrs.dx).unwrap_or_else(|| Wire::given_by(attr::dx, 0.5)),
    });
    Ok(wiring)
}

/// What is said of the line's ends, as of a graph's bounds
/// (subsetOfRealsInput.properties, graph.crossed-bounds): reversed, an info
/// at the input, the line drawn from the larger to the smaller; equal, an
/// error at it, a box in its place; and where a reader sets one, an info.
fn check_ends(ctx: &mut PlanCtx<'_, '_>, lo: Option<&Source>, hi: Option<&Source>) -> Result<()> {
    let read = [lo, hi].into_iter().flatten();
    let read: Vec<Option<String>> = read.map(|s| ctx.input_read_by(s)).collect();
    if read.iter().any(Option::is_some) {
        ctx.info_at_attribute(
            None,
            "cells-graph-bounds-may-cross",
            "A reader can set this input's `xMin` or `xMax`: while `xMin` is greater than `xMax`, its line is drawn reversed, and while they are equal, the line can't be drawn.",
            &[("axes", "line".to_string())],
        );
        return Ok(());
    }
    let end = |end: Option<&Source>, unwritten: f64| end.map_or(Some(unwritten), Source::literal);
    let (Some(lo), Some(hi)) = (end(lo, -10.0), end(hi, 10.0)) else {
        return Ok(());
    };
    if lo == hi {
        return Err(crate::Error::GraphBoundsEqual("line"));
    }
    if lo > hi {
        ctx.info_at_attribute(
            None,
            "cells-graph-bounds-cross",
            "This input's `xMin` is greater than its `xMax`, so its line is drawn reversed.",
            &[
                ("axes", "line".to_string()),
                ("bounds", "reversed".to_string()),
            ],
        );
    }
    Ok(())
}

/// A point the line shows: its value, whether it is in the subset, and
/// its place among the additional points when it is one.
#[derive(Debug, Clone, Copy)]
struct Shown {
    value: f64,
    in_subset: bool,
    additional: Option<usize>,
}

/// An interval the line shows, between two shown points (or an end of
/// the line): its ends and whether it is in the subset.
#[derive(Debug, Clone, Copy)]
struct Between {
    left: f64,
    right: f64,
    in_subset: bool,
}

/// What an action reads of the line: the subset's points and open
/// intervals, the additional points (ascending), and `dx`, `xMin`,
/// `xMax`.
struct Line {
    points: Vec<(f64, bool)>,
    intervals: Vec<(f64, f64)>,
    additional: Vec<f64>,
    dx: f64,
    x_min: f64,
    x_max: f64,
}

impl Line {
    fn read(view: &ActionView<'_>) -> Line {
        let at = Props::AT;
        let x = Expr::sym("x");
        let var = view.math(at.variable).unwrap_or(&x);
        let subset = view
            .math(at.subsetValue)
            .map_or(Subset::Invalid, |e| Subset::of_expr(e, var));
        let (points, intervals) = subset.line();
        let mut additional = view
            .math(at.additionalPoints)
            .map_or_else(Vec::new, numbers_of);
        additional.order_by(f64::total_cmp);
        Line {
            points,
            intervals,
            additional,
            dx: view.value(at.dx),
            x_min: view.value(at.xMin),
            x_max: view.value(at.xMax),
        }
    }

    /// `x` rounded to a multiple of `dx`, halves up, as `Math.round`.
    fn round(&self, x: f64) -> f64 {
        (x / self.dx + 0.5).floor() * self.dx
    }

    /// `x` held between `xMin` and `xMax`, whichever is greater, then
    /// rounded.
    fn place(&self, x: f64) -> f64 {
        let (lo, hi) = (self.x_min.min(self.x_max), self.x_min.max(self.x_max));
        self.round(lo.max(hi.min(x)))
    }

    /// The points and intervals shown (`pointsDisplayed`,
    /// `intervalsDisplayed`).
    fn shown(&self) -> (Vec<Shown>, Vec<Between>) {
        let mut points = Vec::new();
        let mut between = Vec::new();
        let mut interval_ind = 0;
        let mut add_ind = 0;
        let next_add = |i: usize| self.additional.get(i).copied().unwrap_or(f64::INFINITY);
        let mut last_end = f64::NEG_INFINITY;
        let subset_points = self
            .points
            .iter()
            .copied()
            .chain(std::iter::once((f64::INFINITY, false)));
        for (value, in_point) in subset_points {
            let in_subset = self
                .intervals
                .get(interval_ind)
                .is_some_and(|iv| iv.0 < value);
            while next_add(add_ind) < value {
                let a = next_add(add_ind);
                if a != last_end {
                    points.push(Shown {
                        value: a,
                        in_subset,
                        additional: Some(add_ind),
                    });
                    between.push(Between {
                        left: last_end,
                        right: a,
                        in_subset,
                    });
                    last_end = a;
                }
                add_ind += 1;
            }
            points.push(Shown {
                value,
                in_subset: in_point,
                additional: None,
            });
            between.push(Between {
                left: last_end,
                right: value,
                in_subset,
            });
            last_end = value;
            if in_subset {
                interval_ind += 1;
            }
        }
        points.pop();
        (points, between)
    }

    /// Where among the subset's points `x` is.
    fn point_at(&self, x: f64) -> Option<usize> {
        self.points.iter().position(|p| p.0 == x)
    }

    /// The subset's interval ending at `x`.
    fn ending_at(&self, x: f64) -> Option<usize> {
        self.intervals.iter().position(|iv| iv.1 == x)
    }

    /// The subset's interval starting at `x`.
    fn starting_at(&self, x: f64) -> Option<usize> {
        self.intervals.iter().position(|iv| iv.0 == x)
    }

    /// The requests that write the subset of its intervals and points,
    /// rounded to `dx`, and, when `additional` changed, its additional
    /// points (`createUpdateInstructions`).
    fn write(&self, view: &ActionView<'_>, additional_changed: bool) -> Vec<Request> {
        let at = Props::AT;
        let intervals: Vec<(f64, f64)> = self
            .intervals
            .iter()
            .map(|&(lo, hi)| (self.round(lo), self.round(hi)))
            .collect();
        let points: Vec<(f64, bool)> = self
            .points
            .iter()
            .map(|&(x, inside)| (self.round(x), inside))
            .collect();
        let subset = Subset::of_line(&intervals, &points);
        view.request_math(at.subsetEntered, subset.expr(&Expr::sym("x"), false));
        if additional_changed {
            let adds: Vec<f64> = self.additional.iter().map(|&x| self.round(x)).collect();
            self.write_additional(view, adds);
        }
        Vec::new()
    }

    /// The request that writes the additional points, sorted.
    fn write_additional(&self, view: &ActionView<'_>, mut adds: Vec<f64>) -> Vec<Request> {
        adds.order_by(f64::total_cmp);
        view.request_math(Props::AT.additionalPoints, list_of_numbers(&adds));
        Vec::new()
    }
}

/// Removes entry `i`, when there is one.
fn remove_at<T>(v: &mut Vec<T>, i: Option<usize>) {
    if let Some(i) = i
        && i < v.len()
    {
        v.remove(i);
    }
}

/// An index argument: a whole number from 0.
fn index(args: &[f64], k: usize) -> Option<usize> {
    let x = *args.get(k)?;
    (x.is_finite() && x >= 0.0 && x.fract() == 0.0).then_some(x as usize)
}

/// `addPoint(value)`: a point at `value` rounded, in the subset unless
/// inside one of its intervals, where it is an additional point.
fn add_point(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let Some(&value) = args.first().filter(|v| v.is_finite()) else {
        return Vec::new();
    };
    let mut line = Line::read(view);
    let x = line.place(value);
    if line.additional.contains(&x) || line.point_at(x).is_some() {
        return Vec::new();
    }
    if line.intervals.iter().any(|iv| iv.0 < x && iv.1 > x) {
        let mut adds = line.additional.clone();
        adds.push(x);
        return line.write_additional(view, adds);
    }
    line.points.push((x, true));
    line.write(view, false)
}

/// `deletePoint(pointInd)`: the shown point removed, the intervals beside
/// it joined or shortened.
fn delete_point(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let mut line = Line::read(view);
    let (shown, _) = line.shown();
    let Some(i) = index(args, 0).filter(|&i| i < shown.len()) else {
        return Vec::new();
    };
    let point = shown[i];
    if point.additional.is_some() {
        let mut adds = line.additional.clone();
        remove_at(&mut adds, point.additional);
        return line.write_additional(view, adds);
    }
    let mut changed = false;
    let at = line.point_at(point.value);
    let left = line.ending_at(point.value);
    let right = line.starting_at(point.value);
    match (left, right) {
        (Some(l), Some(r)) => {
            line.intervals[l].1 = line.intervals[r].1;
            line.intervals.remove(r);
            remove_at(&mut line.points, at);
        }
        (Some(l), None) => {
            let left_point = i.checked_sub(1).map(|k| shown[k]);
            if let Some(lp) = left_point.filter(|p| p.additional.is_some()) {
                line.intervals[l].1 = lp.value;
                remove_at(&mut line.additional, lp.additional);
                changed = true;
                if let Some(at) = at {
                    line.points[at] = (lp.value, lp.in_subset);
                }
            } else {
                line.intervals.remove(l);
                remove_at(&mut line.points, at);
                if let Some(lp) = left_point.filter(|p| !p.in_subset)
                    && line.ending_at(lp.value).is_none()
                {
                    line.additional.push(lp.value);
                    changed = true;
                }
            }
        }
        (None, Some(r)) => {
            let right_point = shown.get(i + 1).copied();
            if let Some(rp) = right_point.filter(|p| p.additional.is_some()) {
                line.intervals[r].0 = rp.value;
                remove_at(&mut line.additional, rp.additional);
                changed = true;
                if let Some(at) = at {
                    line.points[at] = (rp.value, rp.in_subset);
                }
            } else {
                line.intervals.remove(r);
                remove_at(&mut line.points, at);
                if let Some(rp) = right_point.filter(|p| !p.in_subset)
                    && line.starting_at(rp.value).is_none()
                {
                    line.additional.push(rp.value);
                    changed = true;
                }
            }
        }
        (None, None) => remove_at(&mut line.points, at),
    }
    line.write(view, changed)
}

/// `movePoint(pointInd, value)`: the shown point moved to `value`
/// rounded, kept `dx` from its neighbors, and the ends at it with it.
fn move_point(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let mut line = Line::read(view);
    let (shown, _) = line.shown();
    let (Some(i), Some(&value)) = (
        index(args, 0).filter(|&i| i < shown.len()),
        args.get(1).filter(|v| v.is_finite()),
    ) else {
        return Vec::new();
    };
    let mut x = line.place(value);
    if let Some(lp) = i.checked_sub(1).map(|k| shown[k]) {
        x = x.max(lp.value + line.dx);
    }
    if let Some(rp) = shown.get(i + 1) {
        x = x.min(rp.value - line.dx);
    }
    let point = shown[i];
    if let Some(k) = point.additional {
        let mut adds = line.additional.clone();
        if k < adds.len() {
            adds[k] = x;
        }
        return line.write_additional(view, adds);
    }
    let at = line.point_at(point.value);
    let left = line.ending_at(point.value);
    let right = line.starting_at(point.value);
    if let Some(at) = at {
        line.points[at].0 = x;
    }
    if let Some(l) = left {
        line.intervals[l].1 = x;
    }
    if let Some(r) = right {
        line.intervals[r].0 = x;
    }
    line.write(view, false)
}

/// `togglePoint(pointInd)`: the shown point taken into the subset or out
/// of it; a point that then ends nothing is shown as an additional point.
fn toggle_point(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let mut line = Line::read(view);
    let (shown, _) = line.shown();
    let Some(i) = index(args, 0).filter(|&i| i < shown.len()) else {
        return Vec::new();
    };
    let point = shown[i];
    let mut changed = false;
    if point.additional.is_some() {
        remove_at(&mut line.additional, point.additional);
        changed = true;
        if point.in_subset {
            if let Some(k) = line
                .intervals
                .iter()
                .position(|iv| iv.0 < point.value && iv.1 > point.value)
            {
                let (lo, hi) = line.intervals[k];
                line.intervals
                    .splice(k..=k, [(lo, point.value), (point.value, hi)]);
            }
        } else {
            line.points.push((point.value, true));
        }
    } else {
        let at = line.point_at(point.value);
        let left = line.ending_at(point.value);
        let right = line.starting_at(point.value);
        match (left, right) {
            (Some(l), Some(r)) => {
                line.intervals[l].1 = line.intervals[r].1;
                line.intervals.remove(r);
                remove_at(&mut line.points, at);
                line.additional.push(point.value);
                changed = true;
            }
            (Some(_), None) | (None, Some(_)) => {
                if let Some(at) = at {
                    line.points[at] = (point.value, !point.in_subset);
                }
            }
            (None, None) => {
                remove_at(&mut line.points, at);
                line.additional.push(point.value);
                changed = true;
            }
        }
    }
    line.write(view, changed)
}

/// `toggleInterval(intervalInd)`: the shown interval taken into the
/// subset or out of it, its ends with it.
fn toggle_interval(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let mut line = Line::read(view);
    let (shown, between) = line.shown();
    let Some(i) = index(args, 0).filter(|&i| i < between.len()) else {
        return Vec::new();
    };
    let interval = between[i];
    let left_point = i.checked_sub(1).and_then(|k| shown.get(k).copied());
    let right_point = shown.get(i).copied();
    let mut changed = false;
    // A point beside a removed interval that is out of the subset and
    // ends nothing else is shown as an additional point.
    let free_left = |line: &mut Line, changed: &mut bool| {
        if let Some(lp) = left_point.filter(|p| !p.in_subset)
            && line.ending_at(lp.value).is_none()
        {
            let at = line.point_at(lp.value);
            remove_at(&mut line.points, at);
            line.additional.push(lp.value);
            *changed = true;
        }
    };
    let free_right = |line: &mut Line, changed: &mut bool| {
        if let Some(rp) = right_point.filter(|p| !p.in_subset)
            && line.starting_at(rp.value).is_none()
        {
            let at = line.point_at(rp.value);
            remove_at(&mut line.points, at);
            line.additional.push(rp.value);
            *changed = true;
        }
    };
    if interval.in_subset {
        let Some(k) = line
            .intervals
            .iter()
            .position(|iv| iv.0 <= interval.left && iv.1 >= interval.right)
        else {
            return Vec::new();
        };
        let (lo, hi) = line.intervals[k];
        let mut drop_adds = Vec::new();
        match (interval.left == lo, interval.right == hi) {
            (true, true) => {
                line.intervals.remove(k);
                free_left(&mut line, &mut changed);
                free_right(&mut line, &mut changed);
            }
            (true, false) => {
                line.intervals[k] = (interval.right, hi);
                free_left(&mut line, &mut changed);
                if let Some(rp) = right_point {
                    line.points.push((rp.value, true));
                    drop_adds.push(rp.additional);
                }
            }
            (false, true) => {
                line.intervals[k] = (lo, interval.left);
                free_right(&mut line, &mut changed);
                if let Some(lp) = left_point {
                    line.points.push((lp.value, true));
                    drop_adds.push(lp.additional);
                }
            }
            (false, false) => {
                line.intervals
                    .splice(k..=k, [(lo, interval.left), (interval.right, hi)]);
                for p in [left_point, right_point].into_iter().flatten() {
                    line.points.push((p.value, true));
                }
                drop_adds.push(right_point.and_then(|p| p.additional));
                drop_adds.push(left_point.and_then(|p| p.additional));
            }
        }
        // Removed from the last, so the earlier places stand.
        let mut drop: Vec<usize> = drop_adds.into_iter().flatten().collect();
        drop.order();
        changed |= !drop.is_empty();
        for k in drop.into_iter().rev() {
            remove_at(&mut line.additional, Some(k));
        }
    } else {
        let left = line.ending_at(interval.left);
        let right = line.starting_at(interval.right);
        let mut drop = Vec::new();
        let left_in = left_point.is_some_and(|p| p.in_subset);
        let right_in = right_point.is_some_and(|p| p.in_subset);
        match (left, right) {
            (None, None) => {
                line.intervals.push((interval.left, interval.right));
                drop.push(right_point.and_then(|p| p.additional));
                drop.push(left_point.and_then(|p| p.additional));
            }
            (None, Some(r)) => {
                if right_in {
                    line.intervals[r].0 = interval.left;
                    line.additional.push(interval.right);
                    changed = true;
                } else {
                    line.intervals.push((interval.left, interval.right));
                }
                drop.push(left_point.and_then(|p| p.additional));
            }
            (Some(l), None) => {
                if left_in {
                    line.intervals[l].1 = interval.right;
                    line.additional.push(interval.left);
                    changed = true;
                } else {
                    line.intervals.push((interval.left, interval.right));
                }
                drop.push(right_point.and_then(|p| p.additional));
            }
            (Some(l), Some(r)) => match (left_in, right_in) {
                (true, true) => {
                    let joined = (line.intervals[l].0, line.intervals[r].1);
                    line.intervals[l] = joined;
                    line.intervals.remove(r);
                    line.additional.push(interval.left);
                    line.additional.push(interval.right);
                    changed = true;
                }
                (true, false) => {
                    line.intervals[l].1 = interval.right;
                    line.additional.push(interval.left);
                    changed = true;
                }
                (false, true) => {
                    line.intervals[r].0 = interval.left;
                    line.additional.push(interval.right);
                    changed = true;
                }
                (false, false) => line.intervals.push((interval.left, interval.right)),
            },
        }
        // A point added is added last, so the places of those removed
        // stand; removed from the last.
        let mut drop: Vec<usize> = drop.into_iter().flatten().collect();
        drop.order();
        changed |= !drop.is_empty();
        for k in drop.into_iter().rev() {
            remove_at(&mut line.additional, Some(k));
        }
    }
    line.write(view, changed)
}

/// `clear`: the empty set, and no additional point.
fn clear(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let mut line = Line::read(view);
    line.points.clear();
    line.intervals.clear();
    line.additional.clear();
    line.write(view, true)
}

/// `setToR`: the whole line, and no additional point.
fn set_to_r(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let mut line = Line::read(view);
    line.points.clear();
    line.intervals = vec![(f64::NEG_INFINITY, f64::INFINITY)];
    line.additional.clear();
    line.write(view, true)
}

#[cfg(all(test, feature = "testing"))]
#[path = "subset_of_reals_input.spec.rs"]
mod spec;
