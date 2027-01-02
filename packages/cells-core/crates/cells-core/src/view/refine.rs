//! More points of a curve where it turns: its samples are evenly spaced, so
//! one that turns quickly for its range (`5sin(x)` from -100 to 100, a
//! curve that goes round many times) would be drawn with corners, its
//! peaks cut off. Each step that the curve visibly bends in is halved until
//! it doesn't. Found as the curve is described, so that a curve that is
//! smooth already keeps its samples and is not evaluated again.

use crate::fmath;

/// How often a step is halved.
const ROUNDS: usize = 6;

/// The most points a curve is drawn with.
const MOST: usize = 4000;

/// How far a curve may run from what is drawn of it, in the size of its
/// graph: a third of a pixel.
const OFF: f64 = 1.0 / 1500.0;

/// A point of a curve, and the place it is at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Node {
    pub(crate) t: f64,
    pub(crate) at: [f64; 2],
    /// Whether the step to the next point is drawn as it is.
    pub(crate) done: bool,
}

/// What of the plane a graph shows: its `x` and its `y`, from and to.
pub(crate) type Seen = [[f64; 2]; 2];

/// How far the curve through three points runs from the steps between them,
/// in the size of the graph, each across its own step: as a parabola's,
/// whose middle is off a step by an eighth of its second derivative times
/// the step's square.
fn bends([a, b, c]: [&Node; 3], size: [f64; 2]) -> [f64; 2] {
    let (before, after) = (b.t - a.t, c.t - b.t);
    let part = before / (before + after);
    let scaled = |v: [f64; 2]| [v[0] / size[0], v[1] / size[1]];
    let to = |p: &Node, q: &Node| scaled([0, 1].map(|k| q.at[k] - p.at[k]));
    // How far the middle point is from the line between the others.
    let off = scaled([0, 1].map(|k| b.at[k] - a.at[k] - (c.at[k] - a.at[k]) * part));
    let across = |[x, y]: [f64; 2], share: f64| {
        let length = fmath::hypot(x, y);
        let by = (off[0] * y - off[1] * x).abs() / length * share / 4.0;
        if by.is_finite() { by } else { 0.0 }
    };
    [
        across(to(a, b), before / after),
        across(to(b, c), after / before),
    ]
}

/// Whether a graph shows nothing of a step from `a` to `b`, by half its
/// size on that side.
fn outside(a: [f64; 2], b: [f64; 2], seen: Seen, size: [f64; 2]) -> bool {
    (0..2).any(|k| {
        let margin = size[k] / 2.0;
        a[k].max(b[k]) < seen[k][0] - margin || a[k].min(b[k]) > seen[k][1] + margin
    })
}

/// `nodes` with more between them where the curve bends in a graph that
/// shows `seen`; `curve` gives its points at more places. None when it needs
/// none.
pub(crate) fn refined(
    mut nodes: Vec<Node>,
    seen: Seen,
    mut curve: impl FnMut(&[f64]) -> Vec<[f64; 2]>,
) -> Option<Vec<Node>> {
    let size = seen.map(|[lo, hi]| (hi - lo).abs());
    if !size.iter().all(|s| s.is_finite() && *s > 0.0) {
        return None;
    }
    let drawn = |n: &Node| n.at.iter().all(|v| v.is_finite());
    let mut more = false;
    for _ in 0..ROUNDS {
        let mut halve = vec![false; nodes.len()];
        for (i, of) in nodes.windows(3).enumerate() {
            if of.iter().all(drawn) && !of[0].done && !of[1].done {
                let [before, after] = bends([&of[0], &of[1], &of[2]], size);
                halve[i] |= before > OFF;
                halve[i + 1] |= after > OFF;
            }
        }
        let middle = |i: usize| nodes[i].t + (nodes[i + 1].t - nodes[i].t) / 2.0;
        let places: Vec<(usize, f64)> = (0..nodes.len())
            .filter(|&i| halve[i] && !outside(nodes[i].at, nodes[i + 1].at, seen, size))
            .map(|i| (i, middle(i)))
            .collect();
        if places.is_empty() || nodes.len() + places.len() > MOST {
            break;
        }
        let points = curve(&places.iter().map(|&(_, t)| t).collect::<Vec<_>>());
        let mut found = places.into_iter().zip(points).peekable();
        let mut next = Vec::with_capacity(nodes.len() * 2);
        for (i, mut node) in nodes.into_iter().enumerate() {
            let here = found.next_if(|((k, _), _)| *k == i);
            let new = here.map(|((_, t), at)| Node { t, at, done: false });
            // No point between two that are: left as it was.
            node.done |= new.is_some_and(|n| !drawn(&n));
            next.push(node);
            next.extend(new.filter(drawn));
        }
        nodes = next;
        more = true;
    }
    more.then_some(nodes)
}

#[cfg(test)]
#[path = "refine.test.rs"]
mod tests;
