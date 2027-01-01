//! A `<circle>` whose two points, one or both given by a reference, start
//! farther apart than twice the radius it writes: no such circle exists
//! (`doenet-w0031`, circle.degenerate, #5379). A warning where nothing can
//! bring them nearer, an info where a reader can drag one (DIAGNOSTICS-2.1,
//! DIAGNOSTICS-2.9). Of two points both written the circle's own plan tells
//! (`circle.rs`), and of two a reader drags, [`super::shapes_a_reader_unmakes`].
//!
//! Each reference is followed to the coordinates that say where it is, as
//! the DoenetML writes them: a point's or a math's own, or those an
//! `anchor` gives. What can't be followed has no diagnostic.

use super::{LOOKED_THROUGH, Names, places_written};
use crate::dast::{CopyKind, Dast, NodeId, NodeKind};
use crate::diagnostics::{Diagnostic, texts};
use crate::fx::HashSet;

/// Whose coordinates say where something is: element `0`'s own, or those
/// written in its `anchor`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Spot {
    Value(NodeId),
    Anchor(NodeId),
}

/// Where something is at load, and whose coordinates say so.
type Placed = ([f64; 2], Spot);

/// What an attribute of a thing a reader could drag says that it can't be
/// dragged, or places it by other means than its coordinates.
const HELD: &[&str] = &["fixed", "fixLocation", "draggable"];

/// How many references are followed from one to the next.
const DEEP: usize = 16;

struct Spots<'a> {
    d: &'a Dast,
    names: &'a Names,
    shown: &'a HashSet<NodeId>,
}

impl Spots<'_> {
    fn tag(&self, n: NodeId) -> Option<&str> {
        (self.d.kind(n) == NodeKind::Element && !self.shown.contains(&n)).then(|| self.d.str(n))
    }

    fn solid<'n>(&'n self, nodes: &'n [NodeId]) -> impl Iterator<Item = NodeId> + 'n {
        (nodes.iter().copied())
            .filter(|&n| self.d.kind(n) != NodeKind::Text || !self.d.str(n).trim().is_empty())
    }

    /// The one node among `nodes` beside blank text.
    fn only(&self, nodes: &[NodeId]) -> Option<NodeId> {
        let mut solid = self.solid(nodes);
        solid.next().filter(|_| solid.next().is_none())
    }

    /// The coordinates `nodes` write, `(5,0)`.
    fn written(&self, nodes: &[NodeId]) -> Option<[f64; 2]> {
        let n = (self.only(nodes)).filter(|&n| self.d.kind(n) == NodeKind::Text)?;
        match &places_written(self.d.str(n))?[..] {
            [place] => Some(place.at),
            _ => None,
        }
    }

    /// The element the name alone `m` names (`$q`).
    fn named(&self, m: NodeId) -> Option<NodeId> {
        super::named_whole(self.d, self.names, m)
    }

    /// The element `n` is made from, and how.
    fn source(&self, n: NodeId) -> Option<(NodeId, CopyKind)> {
        let kind = self.d.copy_kind(n)?;
        let from = self.only(self.d.attr_children(self.d.attr_peek(n, "extend")?))?;
        Some((self.named(from)?, kind))
    }

    /// Where the value of the `<math>` or the `<point>` `n` is.
    fn value(&self, n: NodeId, deep: usize) -> Option<Placed> {
        const PLAIN: &[&str] = &["name", "styleNumber", "anchor", "extend", "labelIsName"];
        let d = self.d;
        if deep == 0
            || !matches!(self.tag(n)?, "math" | "point")
            || (d.attrs(n)).any(|a| {
                let name = d.attr_name(a);
                !PLAIN.contains(&name) && !HELD.contains(&name) && CopyKind::of_attr(name).is_none()
            })
        {
            return None;
        }
        if d.copy_kind(n).is_none() {
            return Some((self.written(d.children(n))?, Spot::Value(n)));
        }
        if self.solid(d.children(n)).next().is_some() {
            return None;
        }
        let (from, kind) = self.source(n)?;
        let (at, spot) = self.value(from, deep - 1)?;
        match kind {
            CopyKind::Extend => Some((at, spot)),
            CopyKind::Copy => Some((at, Spot::Value(n))),
            CopyKind::CopyWithState => None,
        }
    }

    /// Where the `anchor` of `n`, a value drawn in a graph, puts it.
    fn anchor(&self, n: NodeId, deep: usize) -> Option<Placed> {
        let d = self.d;
        if deep == 0 || self.tag(n)? == "point" {
            return None;
        }
        if let Some(a) = d.attr_peek(n, "anchor") {
            let nodes = d.attr_children(a);
            if let Some(at) = self.written(nodes) {
                return Some((at, Spot::Anchor(n)));
            }
            return self.value(self.named(self.only(nodes)?)?, deep - 1);
        }
        let (from, kind) = self.source(n)?;
        let (at, spot) = self.anchor(from, deep - 1)?;
        match (kind, spot) {
            // Coordinates the source writes are the copy's own; what its
            // reference reads, the copy's reference reads too (COPIES-1.1).
            (CopyKind::Copy, Spot::Anchor(_)) => Some((at, Spot::Anchor(n))),
            (CopyKind::CopyWithState, _) => None,
            _ => Some((at, spot)),
        }
    }

    /// The elements the entries of the `<list>` `n` are, none for one
    /// written as text.
    fn entries(&self, n: NodeId, deep: usize) -> Option<Vec<Option<NodeId>>> {
        let d = self.d;
        if deep == 0 || self.tag(n)? != "list" {
            return None;
        }
        if let Some((from, kind)) = self.source(n) {
            let own = self.solid(d.children(n)).next().is_some();
            return (kind == CopyKind::Extend && !own).then(|| self.entries(from, deep - 1))?;
        }
        let mut out = Vec::new();
        for c in self.solid(d.children(n)) {
            match d.kind(c) {
                NodeKind::Text if d.str(c).contains(['(', ',']) => return None,
                NodeKind::Text => out.extend(d.str(c).split_whitespace().map(|_| None)),
                NodeKind::Macro => out.push(Some(self.named(c)?)),
                NodeKind::Element => match self.tag(c)? {
                    "math" | "number" | "text" | "point" => out.push(Some(c)),
                    _ => return None,
                },
                NodeKind::Other => return None,
            }
        }
        Some(out)
    }

    /// Where what reference `m` names is: `$q`, `$m.anchor`,
    /// `$l[1].anchor`, or `$r[1].m` of a repeat.
    fn reference(&self, m: NodeId) -> Option<Placed> {
        let d = self.d;
        let path: Vec<&str> = d.macro_path(m).iter().map(|&s| d.strings.get(s)).collect();
        let indices: Vec<Vec<&[NodeId]>> = (d.macro_parts(m))
            .map(|part| d.part_indices(part).collect())
            .collect();
        let (first, mut rest) = path.split_first()?;
        let mut n = self.names.only(d, first)?;
        if indices.iter().skip(1).any(|i| !i.is_empty()) {
            return None;
        }
        match &indices[0][..] {
            [] => {}
            &[index] => {
                let index = self.only(index).filter(|&i| d.kind(i) == NodeKind::Text)?;
                let index: usize = d.str(index).trim().parse().ok()?;
                match self.tag(n)? {
                    "list" => n = (*self.entries(n, DEEP)?.get(index.checked_sub(1)?)?)?,
                    "repeat" | "repeatForSequence" => {
                        let (inner, after) = rest.split_first()?;
                        let named = self.names.only(d, inner)?;
                        if !d.holds(n, named) {
                            return None;
                        }
                        (n, rest) = (named, after);
                    }
                    _ => return None,
                }
            }
            _ => return None,
        }
        match rest {
            [] => self.value(n, DEEP),
            ["anchor"] => self.anchor(n, DEEP),
            _ => None,
        }
    }

    /// The coordinates a drag moves: those of each point, and the anchor of
    /// each value, that a `<graph>` not fixed draws, alone or as an entry
    /// of a list.
    fn dragged(&self) -> HashSet<Spot> {
        let d = self.d;
        // What a source holds, what is made from it holds too.
        let free = |mut n: NodeId| {
            for _ in 0..DEEP {
                if HELD.iter().any(|a| d.attr_peek(n, a).is_some()) {
                    return false;
                }
                match self.source(n) {
                    Some((from, _)) => n = from,
                    None => return true,
                }
            }
            false
        };
        let mut moved = HashSet::default();
        let mut todo: Vec<NodeId> = NodeId::below(d.len())
            .filter(|&n| self.tag(n) == Some("graph") && free(n))
            .flat_map(|n| d.children(n).iter().copied())
            .collect();
        let mut add = |n: NodeId| {
            if free(n) {
                let placed = match self.tag(n) {
                    Some("point") => self.value(n, DEEP),
                    _ => self.anchor(n, DEEP),
                };
                moved.extend(placed.map(|(_, spot)| spot));
            }
        };
        while let Some(n) = todo.pop() {
            let n = match d.kind(n) {
                NodeKind::Text | NodeKind::Other => continue,
                NodeKind::Macro => match self.named(n) {
                    Some(n) => n,
                    None => continue,
                },
                NodeKind::Element => n,
            };
            match self.tag(n) {
                Some(t) if LOOKED_THROUGH.contains(&t) => todo.extend(d.children(n)),
                Some("list") if free(n) => {
                    (self.entries(n, DEEP).unwrap_or_default().into_iter())
                        .flatten()
                        .for_each(&mut add);
                }
                Some("list") | None => {}
                Some(_) => add(n),
            }
        }
        moved
    }

    /// Whether something other than a drag of what stands at it may write
    /// `spot`, as far as the DoenetML shows: a reference to what is there,
    /// or to what holds that, where more than its value is read.
    fn may_be_written(&self, spot: Spot) -> bool {
        let d = self.d;
        let at = |n: NodeId| {
            [self.value(n, DEEP), self.anchor(n, DEEP)]
                .into_iter()
                .flatten()
                .any(|(_, s)| s == spot)
        };
        let all = || NodeId::below(d.len()).filter(|&n| self.tag(n).is_some());
        let there: Vec<NodeId> = all().filter(|&n| at(n)).collect();
        let reads = |m: NodeId| {
            d.kind(m) == NodeKind::Macro
                && (d.macro_path(m).iter()).any(|&part| {
                    (self.names.only(d, d.strings.get(part)))
                        .is_some_and(|n| there.iter().any(|&t| d.holds(n, t)))
                })
        };
        all().any(|n| {
            let tag = d.str(n);
            let shows = matches!(tag, "p" | "text" | "list" | "graph" | "setup")
                || LOOKED_THROUGH.contains(&tag);
            !shows && d.children(n).iter().any(|&m| reads(m))
                || d.attrs(n).any(|a| {
                    let name = d.attr_name(a);
                    let only_reads = name == "anchor"
                        || tag == "circle" && name == "through"
                        || CopyKind::of_attr(name).is_some();
                    !only_reads && d.attr_children(a).iter().any(|&m| reads(m))
                })
        })
    }
}

pub(super) fn unmade_circles(d: &Dast, shown: &HashSet<NodeId>, names: &Names) -> Vec<Diagnostic> {
    let spots = Spots { d, names, shown };
    let mut out = Vec::new();
    let mut dragged = None;
    for n in NodeId::below(d.len()) {
        if spots.tag(n) != Some("circle")
            || d.copy_kind(n).is_some()
            || d.attr_peek(n, "center").is_some()
        {
            continue;
        }
        let (Some(radius), Some(through)) = (d.attr_peek(n, "radius"), d.attr_peek(n, "through"))
        else {
            continue;
        };
        let radius = (spots.only(d.attr_children(radius)))
            .filter(|&t| d.kind(t) == NodeKind::Text)
            .and_then(|t| d.str(t).trim().parse::<f64>().ok())
            .filter(|r| r.is_finite());
        let Some(radius) = radius else { continue };
        let mut points: Vec<([f64; 2], Option<Spot>)> = Vec::new();
        // Whether each is a `<point>` a reader drags, which another tells.
        let mut told = true;
        let mut followed = true;
        for c in spots.solid(d.attr_children(through)) {
            if d.kind(c) == NodeKind::Text {
                told = false;
                match places_written(d.str(c)) {
                    Some(places) => points.extend(places.iter().map(|p| (p.at, None))),
                    None => followed = false,
                }
            } else {
                told &= super::dragged_point(d, names, c).is_some();
                match spots.reference(c) {
                    Some((at, spot)) => points.push((at, Some(spot))),
                    None => followed = false,
                }
            }
        }
        let (&[(p, a), (q, b)], true, false) = (&points[..], followed, told) else {
            continue;
        };
        let given: Vec<Spot> = [a, b].into_iter().flatten().collect();
        let far = (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);
        if given.is_empty() || radius >= 0.0 && 4.0 * radius * radius >= far {
            continue;
        }
        let dragged = dragged.get_or_insert_with(|| spots.dragged());
        let distance = (far.sqrt() * 100.0).round() / 100.0;
        let message = format!(
            "Cannot calculate circle: given that the distance between the two points is {distance}, the specified radius {radius} is too small."
        );
        let mut told = if given.iter().any(|spot| dragged.contains(spot)) {
            Diagnostic::info("doenet-w0031", Some(n), message)
        } else if given.iter().any(|&spot| spots.may_be_written(spot)) {
            continue;
        } else {
            Diagnostic::warning("doenet-w0031", Some(n), message)
        };
        told.args = texts(vec![
            ("distance", distance.to_string()),
            ("radius", radius.to_string()),
        ]);
        told.attribute = Some("through".to_string());
        out.push(told);
    }
    out
}
