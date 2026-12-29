//! Sticky groups as a pre-pass on the requests a tick receives. After every
//! build the document records each group's members as cells; a request that
//! names a member's cell is snapped before it is inverted. Requests that
//! reach a member's cells only through inversion are not snapped.

use crate::fx::HashSet;
use crate::order::InOrder as _;
use std::borrow::Cow;

use super::*;
use crate::components::{Encloses, StickyPoints};
use crate::program::{Pivot, RigidOpts, VecOp};
use crate::tick::invert::PointRequest;
use crate::tick::snap::{Member, Params, PointIdx, Pt, Turn, snap_group};

/// One group as cells.
#[derive(Debug, Clone)]
pub(crate) struct StickyTable {
    threshold: CellIdx,
    relative: CellIdx,
    angle: CellIdx,
    /// The enclosing graph's xmin, xmax, ymin, ymax.
    bounds: Option<[CellIdx; 4]>,
    members: Vec<Member>,
    /// Each distinct point's x and y cells; members that share a point
    /// share its index.
    points: Vec<[CellIdx; 2]>,
    /// Member cell -> (point, coordinate).
    index: HashMap<CellIdx, (PointIdx, u8)>,
    /// Per member, the `active` cells of the cases it sits in.
    gates: Vec<Vec<CellIdx>>,
    /// Per member, the point a rigid one turns about, where it names one.
    centers: Vec<Option<[CellIdx; 2]>>,
}

/// Sticky groups: each group's members recorded after a build, and a request on
/// a member snapped before it is inverted.
impl Built {
    /// The sticky groups of a freshly built document. A group whose points
    /// are exactly an earlier group's (a copy of the group) is left out:
    /// snapping twice is not snapping once.
    pub(crate) fn sticky_tables(&self) -> Vec<StickyTable> {
        let mut seen: HashSet<Vec<CellIdx>> = HashSet::default();
        let mut out = Vec::new();
        for g in CompIdx::below(self.components.len()) {
            let Some(Encloses::Sticky {
                threshold,
                relative,
                angle,
            }) = self.component_type(g).encloses()
            else {
                continue;
            };
            let mut t = StickyTable {
                threshold: self.comp_cells(g)[threshold],
                relative: self.comp_cells(g)[relative],
                angle: self.comp_cells(g)[angle],
                bounds: None,
                members: Vec::new(),
                points: Vec::new(),
                index: HashMap::default(),
                gates: Vec::new(),
                centers: Vec::new(),
            };
            if let Some(p) = self.parent(g)
                && let Some(bounds) = self.component_type(p).graph_bounds()
            {
                let c = self.comp_cells(p);
                t.bounds = Some(bounds.map(|pi| c[pi]));
            }
            for (m, gates) in self.components.sticky_members(g) {
                let component_type = self.component_type(m);
                let (shape, points) = component_type.sticky_layout().unwrap();
                let cells = self.comp_cells(m);
                let (first, n) = match points {
                    StickyPoints::Props { first, n } => (first, n),
                    StickyPoints::List => (
                        component_type.prop_defs().len(),
                        component_type.list_len(cells.len()),
                    ),
                };
                let shape_of = (n > 0).then(|| self.shape_of(cells[first])).flatten();
                let mut ids = Vec::with_capacity(n);
                for i in 0..n {
                    let (x, y) = (cells[first + 2 * i], cells[first + 2 * i + 1]);
                    let id = match t.index.get(&x) {
                        Some(&(id, _)) => id,
                        None => {
                            let id = PointIdx::from_index(t.points.len());
                            t.points.push([x, y]);
                            t.index.insert(x, (id, 0));
                            t.index.insert(y, (id, 1));
                            id
                        }
                    };
                    ids.push(id);
                }
                t.members.push(Member {
                    shape,
                    rigid: shape_of.is_some(),
                    turn: shape_of.and_then(|(opts, _)| {
                        opts.rotate.then_some(Turn {
                            pivot: opts.pivot,
                            center: None,
                            dilate: opts.dilate,
                        })
                    }),
                    points: ids,
                });
                t.centers.push(shape_of.and_then(|(_, center)| center));
                t.gates.push(gates);
            }
            let mut key: Vec<CellIdx> = t.points.iter().map(|p| p[0]).collect();
            key.order();
            if !t.points.is_empty() && seen.insert(key) {
                out.push(t);
            }
        }
        out
    }

    /// How a rigid polygon moves, whose vertices are outputs of its `Shape`
    /// instruction, and the point it turns about where it names one.
    fn shape_of(&self, cell: CellIdx) -> Option<(RigidOpts, Option<[CellIdx; 2]>)> {
        let instr = &self.program.instrs[self.program.producer_of(cell)?.index()];
        let Some(VecOp::Shape { n, opts }) = self.program.vec_op(&instr.op) else {
            return None;
        };
        let at = 2 * usize::from(n);
        let inputs: Vec<CellIdx> = self.program.needs(cell).inputs().collect();
        let center = match opts.pivot {
            Pivot::Point => Some([*inputs.get(at)?, *inputs.get(at + 1)?]),
            _ => None,
        };
        Some((opts, center))
    }

    /// Snap the requests on member cells, in place. Points a snap moves
    /// that were not requested are appended as scalar requests.
    pub(crate) fn snap_sticky(
        &self,
        requests: &mut Vec<Request>,
        groups: &mut [Vec<PointRequest>],
    ) {
        for t in &self.sticky {
            let cur = |c: CellIdx| self.cells[c.index()];
            let mut requested: Vec<Option<Pt>> = vec![None; t.points.len()];
            let mut ask = |cell: CellIdx, value: f64| {
                if let Some(&(id, k)) = t.index.get(&cell) {
                    let [x, y] = t.points[id.index()];
                    let p = requested[id.index()].get_or_insert([cur(x), cur(y)]);
                    p[k as usize] = value;
                }
            };
            for (cell, value) in asked(requests, groups) {
                ask(cell, *value);
            }
            if requested.iter().all(Option::is_none) {
                continue;
            }
            let current: Vec<Pt> = t.points.iter().map(|&[x, y]| [cur(x), cur(y)]).collect();
            let bounds = t.bounds.map(|b| b.map(cur)).unwrap_or([f64::NAN; 4]);
            let params = Params::new(
                cur(t.threshold),
                cur(t.angle),
                cur(t.relative) != 0.0,
                bounds,
            );
            // In the group's point order, so the requests appended below
            // come in the same order on every run.
            let mut snapped: Vec<(CellIdx, f64)> = Vec::new();
            let mut at: HashMap<CellIdx, usize> = HashMap::default();
            // Members in an inactive case are not there, in the current core.
            // A named pivot is where it is now.
            let members: Cow<[Member]> =
                if t.gates.iter().all(Vec::is_empty) && t.centers.iter().all(Option::is_none) {
                    Cow::Borrowed(&t.members)
                } else {
                    Cow::Owned(
                        t.members
                            .iter()
                            .zip(&t.gates)
                            .zip(&t.centers)
                            .filter(|((_, g), _)| g.iter().all(|&c| cur(c) == 1.0))
                            .map(|((m, _), center)| {
                                let mut m = m.clone();
                                if let (Some(turn), Some(c)) = (&mut m.turn, center) {
                                    turn.center = Some(c.map(cur));
                                }
                                m
                            })
                            .collect(),
                    )
                };
            for (id, [x, y]) in snap_group(&members, &current, &requested, &params)
                .into_iter()
                .flatten()
            {
                let [cx, cy] = t.points[id.index()];
                for (cell, value) in [(cx, x), (cy, y)] {
                    match at.get(&cell) {
                        Some(&i) => snapped[i].1 = value,
                        None => {
                            at.insert(cell, snapped.len());
                            snapped.push((cell, value));
                        }
                    }
                }
            }
            let mut taken = vec![false; snapped.len()];
            for (cell, value) in asked(requests, groups) {
                if let Some(&i) = at.get(&cell) {
                    *value = snapped[i].1;
                    taken[i] = true;
                }
            }
            requests.extend(
                snapped
                    .into_iter()
                    .zip(taken)
                    .filter(|(_, taken)| !taken)
                    .map(|((cell, value), _)| Request { cell, value }),
            );
        }
    }
}

/// Every (cell, requested value) of a tick: the scalar requests, then each
/// point group's coordinates.
fn asked<'r>(
    requests: &'r mut [Request],
    groups: &'r mut [Vec<PointRequest>],
) -> impl Iterator<Item = (CellIdx, &'r mut f64)> {
    let scalar = requests.iter_mut().map(|r| (r.cell, &mut r.value));
    let points = groups
        .iter_mut()
        .flatten()
        .flat_map(|p| p.cells.into_iter().zip(p.values.iter_mut()));
    scalar.chain(points)
}
