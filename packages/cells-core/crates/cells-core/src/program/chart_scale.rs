//! The scale a `<chart>` is drawn on, as the current core's drawing
//! chooses it (`utils/src/prefigure/chart/scale.ts` and `histogram.ts`):
//! the ticks an axis lands on and the cut points a histogram divides its
//! data at, which a chart reports back (`binEdges`, `binCounts`, #2960;
//! the spec is silent on them, #5881).
//! Each function follows its namesake there, rounding for rounding.

/// How many labeled intervals an axis aims to be divided into.
use crate::order::InOrder as _;

const TARGET_TICK_INTERVALS: f64 = 5.0;

/// The most bins an author may ask for by number (`MAX_REQUESTED_BINS`).
pub(crate) const MAX_REQUESTED_BINS: f64 = 1000.0;

/// `value` to twelve significant digits, as `Number(value.toPrecision(12))`
/// rounds away a multiplication's dust; not finite as it is.
pub(crate) fn snap(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    format!("{value:.11e}").parse().unwrap_or(value)
}

/// `value` as [`snap`] rounds it, or, where that doesn't reach a tenth of
/// `beside`, how far its neighbors are, to two digits below `beside`
/// (`snapNumber(value, beside)`); beside nothing, as it is.
fn snap_beside(value: f64, beside: f64) -> f64 {
    if !value.is_finite() || beside == 0.0 {
        return value;
    }
    if !beside.is_finite() {
        return snap(value);
    }
    let apart = decimal_exponent(value) - decimal_exponent(beside);
    if apart <= 10 {
        return snap(value);
    }
    let after_the_first = (apart + 2).min(16) as usize;
    format!("{value:.after_the_first$e}")
        .parse()
        .unwrap_or(value)
}

/// The power of ten of `value`'s first digit, read off its text as the
/// current core reads it.
fn decimal_exponent(value: f64) -> i32 {
    let text = format!("{value:e}");
    text.split('e')
        .nth(1)
        .and_then(|e| e.parse().ok())
        .unwrap_or(0)
}

/// A step off the 1, 2, 5 ladder dividing `span` into about `intervals`,
/// at least `min_step` (`niceTickStep`).
pub(crate) fn nice_tick_step(span: f64, min_step: f64, intervals: f64) -> f64 {
    if span.is_nan() || span <= 0.0 {
        return min_step.max(1.0);
    }
    if !span.is_finite() {
        return min_step.max(snap(f64::MAX / intervals));
    }
    let rough = span / intervals;
    let exponent = decimal_exponent(rough);
    let magnitude: f64 = format!("1e{exponent}").parse().unwrap_or(0.0);
    if !(rough > 0.0 && magnitude > 0.0) {
        let v = min_step.max(rough);
        return if v == 0.0 { f64::from_bits(1) } else { v };
    }
    let normalized = rough / magnitude;
    let step = if normalized <= 1.0 {
        1.0
    } else if normalized <= 2.0 {
        2.0
    } else if normalized <= 5.0 {
        5.0
    } else {
        10.0
    };
    min_step.max(snap(step * magnitude))
}

/// The first multiple of `step` at or beyond `value` in `direction`
/// (`tickAtOrBeyond`).
pub(crate) fn tick_at_or_beyond(value: f64, step: f64, up: bool) -> f64 {
    let ratio = snap_beside(value / step, 1.0);
    let index = if up { ratio.ceil() } else { ratio.floor() };
    snap_beside(index * step, step)
}

/// The first multiple of `step` strictly beyond `value` (`nextTickBeyond`).
fn next_tick_beyond(value: f64, step: f64, up: bool) -> f64 {
    let rounded = tick_at_or_beyond(value, step, up);
    let direction = if up { 1.0 } else { -1.0 };
    let beyond = if rounded == snap_beside(value, step) {
        snap_beside(rounded + direction * step, step)
    } else {
        rounded
    };
    if beyond.is_finite() { beyond } else { value }
}

/// An axis wide enough for `low` to `high`, ending on ticks, holding
/// `baseline` where one is given (`autoAxisBounds`).
pub(crate) fn auto_axis_bounds(
    low: f64,
    high: f64,
    min_step: f64,
    baseline: Option<f64>,
) -> (f64, f64) {
    let bounds_for = |step: f64| -> (f64, f64) {
        match baseline {
            None if high <= low => {
                let spread = if low - step < low && high + step > high {
                    step
                } else {
                    let magnitude = if low.abs() == 0.0 { 1.0 } else { low.abs() };
                    step.max(nice_tick_step(magnitude, min_step, TARGET_TICK_INTERVALS))
                };
                let lo = snap_beside(low - spread, spread);
                let hi = snap_beside(high + spread, spread);
                (
                    if lo.is_finite() { lo } else { low },
                    if hi.is_finite() { hi } else { high },
                )
            }
            None => (
                next_tick_beyond(low, step, false),
                next_tick_beyond(high, step, true),
            ),
            Some(base) => (
                if low >= base {
                    base
                } else {
                    next_tick_beyond(low, step, false)
                },
                if high <= base {
                    snap(base + step)
                } else {
                    next_tick_beyond(high, step, true)
                },
            ),
        }
    };
    let span = high - low;
    let first = bounds_for(nice_tick_step(
        if span == 0.0 || span.is_nan() {
            1.0
        } else {
            span
        },
        min_step,
        TARGET_TICK_INTERVALS,
    ));
    bounds_for(nice_tick_step(
        first.1 - first.0,
        min_step,
        TARGET_TICK_INTERVALS,
    ))
}

/// The ends of an axis: the bounds asked for, `auto` elsewhere
/// (`reconcileBounds`). One that isn't finite asks for nothing, nor do two
/// that are reversed or equal; one alone at or past the end the axis would
/// have is kept, and the other end follows it, `whole` where the data along
/// the axis are.
pub(crate) fn reconcile_bounds(min: f64, max: f64, auto: (f64, f64), whole: bool) -> (f64, f64) {
    let around = |bound: f64| {
        let step = if whole && bound.fract() == 0.0 {
            1.0
        } else {
            0.0
        };
        auto_axis_bounds(bound, bound, step, None)
    };
    let bounds = match (min.is_finite(), max.is_finite()) {
        (true, true) => (min, max),
        (true, false) if min >= auto.1 => (min, around(min).1),
        (true, false) => (min, auto.1),
        (false, true) if max <= auto.0 => (around(max).0, max),
        (false, true) => (auto.0, max),
        (false, false) => auto,
    };
    if bounds.0 < bounds.1 { bounds } else { auto }
}

/// Whether what reaches from `extent.0` to `extent.1` lies wholly past an
/// end of the axis `ends` (`pastBounds`); an axis with no numbers has none.
fn past(extent: (f64, f64), ends: (f64, f64)) -> bool {
    extent.1 < ends.0 || extent.0 > ends.1
}

/// How many bins a sample of `count` is divided into, by Sturges' rule.
fn sturges_bin_count(count: usize) -> f64 {
    (crate::fmath::log2(count as f64).ceil() + 1.0).max(1.0)
}

/// The cut points from `lowest`, each `width` on, `count` bins at most
/// (`edgesFrom`).
fn edges_from(lowest: f64, width: f64, count: f64) -> Vec<f64> {
    let mut edges = vec![snap_beside(lowest, width)];
    let mut ind = 1.0;
    while ind <= count {
        let edge = snap_beside(lowest + ind * width, width);
        if !edge.is_finite() || edge <= *edges.last().expect("one edge") {
            break;
        }
        edges.push(edge);
        ind += 1.0;
    }
    edges
}

/// A width for a sample with no spread (`widthWithoutSpread`).
fn width_without_spread(value: f64, min_step: f64) -> f64 {
    let magnitude = if value.abs() == 0.0 { 1.0 } else { value.abs() };
    nice_tick_step(magnitude, min_step, TARGET_TICK_INTERVALS)
}

/// The least and the most of `xs`, finite and not empty.
fn low_high(xs: &[f64]) -> (f64, f64) {
    let low = xs
        .iter()
        .copied()
        .fold(xs[0], |a, c| if c < a { c } else { a });
    let high = xs
        .iter()
        .copied()
        .fold(xs[0], |a, c| if c > a { c } else { a });
    (low, high)
}

/// The cut points a histogram chooses where none are named
/// (`automaticEdges`).
fn automatic_edges(observations: &[f64], min_step: f64) -> Vec<f64> {
    let (low, high) = low_high(observations);
    let width = if high > low {
        nice_tick_step(high - low, min_step, sturges_bin_count(observations.len()))
    } else {
        width_without_spread(low, min_step)
    };
    let lowest = tick_at_or_beyond(low, width, false);
    let count = snap((high - lowest) / width).ceil().max(1.0) + 1.0;
    let mut edges = edges_from(lowest, width, count);
    while edges.len() > 2 && edges[edges.len() - 2] >= high {
        edges.pop();
    }
    if edges.len() < 2 {
        return vec![low, high];
    }
    if edges[0] > low {
        edges[0] = low;
    }
    let last = edges.len() - 1;
    if edges[last] < high {
        edges[last] = high;
    }
    edges
}

/// The cut points of `count` bins of one width (`requestedEdges`).
fn requested_edges(observations: &[f64], count: f64, min_step: f64) -> Vec<f64> {
    let (low, high) = low_high(observations);
    if high <= low {
        let width = width_without_spread(low, min_step);
        let edges = edges_from(tick_at_or_beyond(low, width, false), width / count, count);
        if edges.len() > 1 && edges[0] <= low && edges[edges.len() - 1] >= high {
            return edges;
        }
        return vec![low, high];
    }
    let mut edges = vec![low];
    let n = count as usize;
    let width = high / count - low / count;
    for ind in 1..n {
        let fraction = ind as f64 / count;
        edges.push(snap_beside(low * (1.0 - fraction) + high * fraction, width));
    }
    edges.push(high);
    if edges.windows(2).all(|w| w[1] > w[0]) {
        edges
    } else {
        vec![edges[0], edges[edges.len() - 1]]
    }
}

/// A histogram's cut points and the count between each two, of `values`
/// (its first series) with `bins` written (a count, or cut points; none
/// where empty), each bin `[a, b)` or with `right` `(a, b]`, as the
/// current core's `computeHistogramChartGeometry` chooses them.
pub(crate) fn histogram(values: &[f64], bins: &[f64], right: bool) -> (Vec<f64>, Vec<f64>) {
    let observations: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    let whole = observations.iter().all(|v| v.fract() == 0.0);
    let min_step = if whole { 1.0 } else { 0.0 };
    let requested_count = (bins.len() == 1).then(|| bins[0]);
    let requested_edges_given = (bins.len() > 1).then_some(bins);
    let mut problem = false;
    if let Some(c) = requested_count
        && !(c.fract() == 0.0 && (1.0..=MAX_REQUESTED_BINS).contains(&c))
    {
        problem = true;
    }
    if let Some(e) = requested_edges_given
        && (!e.iter().all(|x| x.is_finite()) || !e.windows(2).all(|w| w[1] >= w[0]))
    {
        problem = true;
    }
    let edges: Vec<f64> = if observations.is_empty() {
        match requested_edges_given {
            Some(e) if !problem => e.to_vec(),
            _ => Vec::new(),
        }
    } else if problem {
        automatic_edges(&observations, min_step)
    } else if let Some(e) = requested_edges_given {
        e.to_vec()
    } else if let Some(c) = requested_count {
        requested_edges(&observations, c, min_step)
    } else {
        automatic_edges(&observations, min_step)
    };
    let mut counts = vec![0.0; edges.len().saturating_sub(1)];
    if edges.len() > 1 {
        count_in_bins(&edges, &observations, right, &mut counts);
    }
    (edges, counts)
}

/// How many of `values` fall in each bin between `cuts`, ascending, into
/// `out` (`countValuesInBins`).
fn count_in_bins(cuts: &[f64], values: &[f64], right: bool, out: &mut [f64]) {
    let mut sorted: Vec<f64> = values.to_vec();
    sorted.order_by(f64::total_cmp);
    let below = |x: f64| sorted.partition_point(|&v| v < x);
    let at_most = |x: f64| sorted.partition_point(|&v| v <= x);
    let last = out.len().saturating_sub(1);
    for (k, o) in out.iter_mut().enumerate() {
        let (lo, hi) = (cuts[k], cuts[k + 1]);
        let (from, to) = if right {
            (if k == 0 { below(lo) } else { at_most(lo) }, at_most(hi))
        } else {
            (below(lo), if k == last { at_most(hi) } else { below(hi) })
        };
        *o = to.saturating_sub(from) as f64;
    }
}

/// How a chart is drawn, for the bounds of its axes ([`bounds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChartKind {
    /// Bars from zero, side by side or stacked.
    Bar {
        /// Whether a position's bars stack.
        stacked: bool,
    },
    /// A box plot of each series.
    Box,
    /// A histogram of its first series, each bin `[a, b)` or with
    /// `right` `(a, b]`.
    Histogram {
        /// Whether a bin holds its upper cut point.
        right: bool,
    },
    /// A pie of its first series.
    Pie,
    /// A line or scatter chart's points.
    Point {
        /// Whether a line runs through them.
        line: bool,
    },
}

/// One series of a chart: its values, and the horizontal coordinate of
/// each where it gives them.
pub(crate) struct Series {
    pub values: Vec<f64>,
    pub x: Option<Vec<f64>>,
}

/// `[xMin, yMin, xMax, yMax]` a chart of `kind` of `series` is drawn with,
/// `written` those asked for (NaN for none) and `bins` what `bins` lists,
/// as the current core's geometry chooses them; NaN for `xMin` and `xMax`
/// where the horizontal axis isn't numeric (`Chart.js` `xMin`, `yMin`).
pub(crate) fn bounds(
    kind: ChartKind,
    series: &[Series],
    written: [f64; 4],
    bins: &[f64],
) -> [f64; 4] {
    let [x_min, y_min, x_max, y_max] = written;
    let y = |low: f64, high: f64, min_step: f64, baseline: Option<f64>| {
        let auto = auto_axis_bounds(low, high, min_step, baseline);
        reconcile_bounds(y_min, y_max, auto, min_step == 1.0)
    };
    match kind {
        ChartKind::Pie => [f64::NAN; 4],
        ChartKind::Bar { stacked } => {
            let whole = series
                .iter()
                .flat_map(|s| &s.values)
                .all(|v| !v.is_finite() || v.fract() == 0.0);
            let (mut above, mut below) = (0.0f64, 0.0f64);
            for (low, high) in bar_extents(series, stacked).into_iter().flatten() {
                above = above.max(high);
                below = below.min(low);
            }
            let (lo, hi) = y(below, above, if whole { 1.0 } else { 0.0 }, Some(0.0));
            [f64::NAN, lo, f64::NAN, hi]
        }
        ChartKind::Box => {
            let observations: Vec<f64> = series
                .iter()
                .flat_map(|s| &s.values)
                .copied()
                .filter(|v| v.is_finite())
                .collect();
            let (low, high) = if observations.is_empty() {
                (0.0, 0.0)
            } else {
                low_high(&observations)
            };
            let whole = observations.iter().all(|v| v.fract() == 0.0);
            let (lo, hi) = y(low, high, if whole { 1.0 } else { 0.0 }, None);
            [f64::NAN, lo, f64::NAN, hi]
        }
        ChartKind::Histogram { right } => {
            let values = series.first().map_or(&[][..], |s| &s.values[..]);
            let (edges, counts) = histogram(values, bins, right);
            let tallest = counts.iter().copied().fold(0.0, f64::max);
            let (lo, hi) = y(0.0, tallest, 1.0, Some(0.0));
            let whole = values
                .iter()
                .filter(|v| v.is_finite())
                .all(|v| v.fract() == 0.0);
            let auto = match (edges.first(), edges.last()) {
                (Some(&first), Some(&last)) if edges.len() >= 2 => {
                    if last > first {
                        (first, last)
                    } else {
                        auto_axis_bounds(first, last, if whole { 1.0 } else { 0.0 }, None)
                    }
                }
                _ => (0.0, 1.0),
            };
            let (x_lo, x_hi) = reconcile_bounds(x_min, x_max, auto, whole);
            [x_lo, lo, x_hi, hi]
        }
        ChartKind::Point { .. } => {
            let numeric = numeric(series);
            let points: Vec<(f64, f64)> =
                series.iter().flat_map(|s| points_of(s, numeric)).collect();
            let range = |pick: fn(&(f64, f64)) -> f64| -> (f64, f64, f64) {
                let xs: Vec<f64> = points.iter().map(pick).collect();
                let (low, high) = if xs.is_empty() {
                    (0.0, 0.0)
                } else {
                    low_high(&xs)
                };
                let whole = xs.iter().all(|v| v.fract() == 0.0);
                (low, high, if whole { 1.0 } else { 0.0 })
            };
            let (low, high, step) = range(|p| p.1);
            let (lo, hi) = y(low, high, step, None);
            if !numeric {
                return [f64::NAN, lo, f64::NAN, hi];
            }
            let (low, high, step) = range(|p| p.0);
            let auto = auto_axis_bounds(low, high, step, None);
            let (x_lo, x_hi) = reconcile_bounds(x_min, x_max, auto, step == 1.0);
            [x_lo, lo, x_hi, hi]
        }
    }
}

/// Whether the horizontal axis of a chart of points is one of numbers: a
/// series gives an `x`.
fn numeric(series: &[Series]) -> bool {
    series.iter().any(|s| s.x.is_some())
}

/// The points of a series that have both coordinates, over their position
/// where the horizontal axis isn't `numeric`.
fn points_of(series: &Series, numeric: bool) -> impl Iterator<Item = (f64, f64)> + '_ {
    series.values.iter().enumerate().filter_map(move |(k, &v)| {
        let x = match numeric {
            true => *series.x.as_ref()?.get(k)?,
            false => (k + 1) as f64,
        };
        (x.is_finite() && v.is_finite()).then_some((x, v))
    })
}

/// How far down and up each bar of each series reaches, from 0 or, `stacked`,
/// from the end of the one before it at its position.
fn bar_extents(series: &[Series], stacked: bool) -> Vec<Vec<(f64, f64)>> {
    let n = series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    // How far each position's stack reaches, up and down.
    let mut reach = vec![(0.0f64, 0.0f64); n];
    let mut extents = Vec::with_capacity(series.len());
    for s in series {
        let mut own = Vec::new();
        for (&v, (up, down)) in s.values.iter().zip(&mut reach) {
            if !v.is_finite() {
                continue;
            }
            let mut ignored = 0.0;
            let from = match (stacked, v < 0.0) {
                (false, _) => &mut ignored,
                (true, true) => down,
                (true, false) => up,
            };
            let to = (*from + v).clamp(-f64::MAX, f64::MAX);
            own.push((from.min(to), from.max(to)));
            *from = to;
        }
        extents.push(own);
    }
    extents
}

/// Whether each series has something drawn in the box for a legend to name
/// (chart.legend), of a chart as [`bounds`] draws it (`chartLegendHasItems`).
/// On a pie and a histogram only the first is drawn, and a box plot has no
/// legend.
pub(crate) fn series_seen(
    kind: ChartKind,
    series: &[Series],
    written: [f64; 4],
    bins: &[f64],
) -> Vec<bool> {
    let [x_min, y_min, x_max, y_max] = bounds(kind, series, written, bins);
    let (xs, ys) = ((x_min, x_max), (y_min, y_max));
    let first = |seen: bool| (0..series.len()).map(|k| k == 0 && seen).collect();
    let values = series.first().map_or(&[][..], |s| &s.values[..]);
    match kind {
        ChartKind::Box => vec![false; series.len()],
        ChartKind::Pie => first(values.iter().any(|v| v.is_finite() && *v > 0.0)),
        ChartKind::Bar { stacked } => bar_extents(series, stacked)
            .iter()
            .map(|bars| bars.iter().any(|&bar| !past(bar, ys)))
            .collect(),
        ChartKind::Histogram { right } => {
            let (edges, counts) = histogram(values, bins, right);
            first(
                values.iter().any(|v| v.is_finite())
                    && edges
                        .windows(2)
                        .zip(&counts)
                        .any(|(e, &count)| !past((e[0], e[1]), xs) && !past((0.0, count), ys)),
            )
        }
        ChartKind::Point { line } => {
            let numeric = numeric(series);
            series
                .iter()
                .map(|s| {
                    let points: Vec<(f64, f64)> = points_of(s, numeric).collect();
                    let seen = |a: (f64, f64), b: (f64, f64)| {
                        !past((a.0.min(b.0), a.0.max(b.0)), xs)
                            && !past((a.1.min(b.1), a.1.max(b.1)), ys)
                    };
                    points.iter().any(|&p| seen(p, p))
                        || line && points.windows(2).any(|p| seen(p[0], p[1]))
                })
                .collect()
        }
    }
}

/// The finite `values` a box plot draws beyond its whiskers, in order:
/// more than one and a half interquartile ranges past the nearer
/// quartile (`boxPlotSummary`).
pub(crate) fn outliers(values: &[f64]) -> Vec<f64> {
    let column: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if column.is_empty() {
        return Vec::new();
    }
    let mut sorted = column.clone();
    sorted.order_by(f64::total_cmp);
    let q1 = super::vector::quantile(&sorted, 0.25);
    let q3 = super::vector::quantile(&sorted, 0.75);
    let (bottom, top) = (q1.min(q3), q1.max(q3));
    let iqr = top - bottom;
    let (lower, upper) = (bottom - 1.5 * iqr, top + 1.5 * iqr);
    column
        .into_iter()
        .filter(|&x| x < lower || x > upper)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_scores_bin_as_the_current_core_bins_them() {
        let scores = [
            52., 61., 63., 68., 70., 71., 75., 78., 84., 91., 55., 58., 60., 62., 65., 66., 70.,
            72., 88., 94.,
        ];
        let (edges, counts) = histogram(&scores, &[], false);
        assert_eq!(edges, [50., 60., 70., 80., 90., 100.]);
        assert_eq!(counts, [3., 7., 6., 2., 2.]);
        assert_eq!(counts.iter().sum::<f64>(), 20.0);
    }

    #[test]
    fn a_count_of_bins_divides_the_range_evenly() {
        let (edges, counts) = histogram(&[0., 1., 2., 3., 4.], &[2.], false);
        assert_eq!(edges, [0., 2., 4.]);
        assert_eq!(counts, [2., 3.]);
    }

    #[test]
    fn outliers_lie_past_the_fences() {
        let scores = [44., 55., 58., 60., 62., 65., 66., 70., 72., 96.];
        assert_eq!(outliers(&scores), [96.]);
    }

    #[test]
    fn bounds_follow_the_current_core() {
        let bar = [Series {
            values: vec![4., 9., 2.],
            x: None,
        }];
        let b = bounds(ChartKind::Bar { stacked: false }, &bar, [f64::NAN; 4], &[]);
        assert_eq!((b[1], b[3]), (0.0, 10.0));
        let b = bounds(
            ChartKind::Bar { stacked: false },
            &bar,
            [f64::NAN, 5.0, f64::NAN, f64::NAN],
            &[],
        );
        assert_eq!((b[1], b[3]), (5.0, 10.0));
        let pts = [Series {
            values: vec![4., 9., 2.],
            x: Some(vec![1., 2., 3.]),
        }];
        let b = bounds(ChartKind::Point { line: false }, &pts, [f64::NAN; 4], &[]);
        assert_eq!(b, [0.0, 0.0, 4.0, 10.0]);
    }

    /// Each as `chart.axes` has it (#5585).
    #[test]
    fn a_lone_bound_past_the_data_is_kept_and_the_other_end_follows() {
        let none = f64::NAN;
        let auto = (0.0, 5.0);
        assert_eq!(reconcile_bounds(6.0, none, auto, true), (6.0, 7.0));
        assert_eq!(reconcile_bounds(5.0, none, auto, true), (5.0, 6.0));
        assert_eq!(reconcile_bounds(none, -3.0, auto, true), (-4.0, -3.0));
        assert_eq!(reconcile_bounds(4.0, none, auto, true), (4.0, 5.0));
        assert_eq!(reconcile_bounds(10.0, 5.0, auto, true), auto);
        assert_eq!(
            reconcile_bounds(f64::NEG_INFINITY, 8.0, auto, true),
            (0.0, 8.0)
        );
        assert_eq!(reconcile_bounds(f64::MAX, none, auto, true), auto);
    }

    #[test]
    fn a_series_all_past_a_bound_has_nothing_for_a_legend() {
        let series = |values: &[f64]| Series {
            values: values.to_vec(),
            x: None,
        };
        let above_5 = [f64::NAN, 5.0, f64::NAN, f64::NAN];
        let two = [series(&[4., 9.]), series(&[2., 1.])];
        let bar = |stacked| ChartKind::Bar { stacked };
        assert_eq!(series_seen(bar(false), &two, above_5, &[]), [true, false]);
        assert_eq!(series_seen(bar(true), &two, above_5, &[]), [true, true]);
        // A line is seen between two points that aren't.
        let to_5 = [f64::NAN, 3.0, f64::NAN, 5.0];
        let crossing = [series(&[1., 9.]), series(&[8., 9.])];
        let point = |line| ChartKind::Point { line };
        assert_eq!(
            series_seen(point(true), &crossing, to_5, &[]),
            [true, false]
        );
        assert_eq!(
            series_seen(point(false), &crossing, to_5, &[]),
            [false, false]
        );
        let none = [f64::NAN; 4];
        assert_eq!(series_seen(ChartKind::Pie, &two, none, &[]), [true, false]);
        assert_eq!(
            series_seen(ChartKind::Pie, &[series(&[0.0])], none, &[]),
            [false]
        );
        let bins = [0., 5., 10.];
        let histogram = ChartKind::Histogram { right: false };
        assert_eq!(series_seen(histogram, &two, none, &bins), [true, false]);
        assert_eq!(series_seen(histogram, &[series(&[])], none, &bins), [false]);
    }

    #[test]
    fn snapping_and_steps() {
        assert_eq!(snap(0.1 * 3.0), 0.3);
        assert_eq!(snap_beside(0.1 * 3.0, 0.1), 0.3);
        // Numbers their first twelve digits don't tell apart (#5623).
        let (low, high) = (1_000_000_000_000_001.0, 1_000_000_000_000_003.0);
        assert_eq!(
            auto_axis_bounds(low, high, 1.0, None),
            (low - 1.0, high + 1.0)
        );
        assert_eq!(
            automatic_edges(&[low, low + 1.0, high], 1.0),
            [low, low + 1.0, high]
        );
        assert_eq!(nice_tick_step(42.0, 1.0, 6.0), 10.0);
        assert_eq!(nice_tick_step(0.00025, 0.0, 5.0), 0.00005);
        assert_eq!(auto_axis_bounds(0.0, 7.0, 1.0, Some(0.0)), (0.0, 8.0));
    }
}
