//! Vector operators: instructions with several inputs and possibly several
//! outputs, used by the geometric components, by choices and by scoring. Each
//! is a pure function of its inputs with a hand-written inverse rule. Inputs
//! are consecutive entries of [`Program::operands`](crate::program::Program::operands), outputs are consecutive
//! cells.
//!
//! Inverse rules; the last column is the inputs each inverse may write
//! ([`VecOp::writes`]):
//!
//! | operator                 | forward                               | inverse (requested outputs → inputs)                                 | writes            |
//! |--------------------------|---------------------------------------|----------------------------------------------------------------------|-------------------|
//! | `Shape` (rigid)          | identity on n points                  | one point requested: rotate (and dilate if allowed) all about the    | the n points,     |
//! |                          |                                       | pivot; several: translate all by the smallest requested shift        | never the pivot   |
//! | `CircleCenterPoint`      | (C, P) → (C, \|P−C\|)                 | center: translate P with C; radius: move P along its ray from C      | C, P              |
//! | `CirclePoints{n}`        | n points → (circumcenter or midpoint, | center: translate every point; radius: scale every point about the   | every point       |
//! |                          | radius)                               | center                                                               |                   |
//! | `CircleTwoPointsRadius`  | (P1, P2, r) → center                  | center: translate both points                                        | P1, P2, never r   |
//! | `PolarSlope`             | (P1, m, d) → P1 + d·(cos θ, sin θ)    | P2: write m = dy/dx and the signed distance d                        | m, d              |
//! | `PolarDirection`         | (P1, u, d) → P1 + d·unit(u) (or ⊥)    | P2: write u = \|u\|·unit(P2 − P1) (rotated back if ⊥) and d = \|P2 − P1\| | u, d              |
//! | `LinePointsFromCoeffs`   | (a, b, c) → two points on ax+by+c=0   | points: translation keeps a, b and rescales c; otherwise all three   | a, b, c           |
//! | `ProjectCircle`          | (P, C, r) → nearest point on circle   | projection: the requested point is projected and written to P        | P                 |
//! | `ProjectLine`            | (P, A, B) → nearest point on line AB  | projection: the requested point is projected and written to P        | P                 |
//! | `First{n}`               | n conditions → position of the first  | none: a request cannot flip a branch                                 | none              |
//! |                          | that holds, or 0                      |                                                                      |                   |
//! | `Choose{n}`              | (choice, n branch cells) → the active | the active branch's cell only                                        | every branch cell,|
//! |                          | branch's cell                         |                                                                      | never the choice  |
//! | `ChooseY{n}`             | as `Choose`, `WHOLE` for no branch    | as `Choose`                                                          | as `Choose`       |
//! | `WeightedMean{n}`        | (n weights, n credits) → (mean,       | none: credit is not set by a request                                 | none              |
//! |                          | total weight)                         |                                                                      |                   |
//! | `Centroid{n}`            | n points → their mean                 | translate every point by the requested center's shift                | every point       |
//! | `SequencePick{m}`        | (draw, from, step, to, m excludes) →  | none: what the seed chose does not move (ADR 0037)                   | none              |
//! |                          | a value of the sequence, less the     |                                                                      |                   |
//! |                          | excludes, the draw indexes            |                                                                      |                   |
//! | `Reduce{op, n}`          | n inputs → one value: a sum, a        | none: an operator component's result is not set by a request, as in  | none              |
//! |                          | statistic or a connective             | the current core                                                     |                   |
//! | `Wrap`                   | (x, lo, hi) → x wrapped into [lo, hi) | projection: the requested value wrapped, written to x                | x                 |
//! | `Pair{by, dim}`          | (P, Q) → (A, B), by [`PairBy`]        | each coordinate apart: a point and an offset keep the offset unless  | P, Q              |
//! |                          |                                       | the far point is asked; a midpoint and an offset move both ends; two |                   |
//! |                          |                                       | points (`Mirror`, `Points`) are written as one point group; corners  |                   |
//! |                          |                                       | (`Corner`, `CornerMirror`) keep the end not asked                    |                   |
//! | `Extent`                 | (a, b) → the distance from a to b     | both ends about their midpoint, the order kept, a negative size 0    | a, b              |
//! | `Span`                   | (lo, hi) → hi − lo                    | both ends about their midpoint; refused for a size not finite and    | lo, hi            |
//! |                          |                                       | positive                                                             |                   |
//! | `AngleAt{reflex}`        | (P1, V, P3) → the angle at V          | none: an angle through points is not set by a request                | none              |
//! | `PolygonMeasures{n}`     | n vertices → perimeter and area       | none: a polygon's measures are not set by a request                  | none              |
//! | `Attract`                | (P, Q, t) → Q when P is within t of   | projection: the requested point written to P, attracted when read    | P                 |
//! |                          | it, else P                            |                                                                      |                   |
//! | `SegmentPolar`           | (P, m, L, t) → the two ends: P at t   | the ends asked, the other held, set m and L from the ends, P the     | P, m, L           |
//! |                          | along them, L·dir(m) apart            | point at t                                                           |                   |
//! | `SegmentMirror`          | (A, M, t) → A and the end that puts M | each end asked moves, the other held: A the first, M the point at t  | A, M              |
//! |                          | at t along them                       |                                                                      |                   |
//! | `Magnitude`             | (d, x1..x4) → the length of the first | scale those d along the vector; a negative one is refused            | x1..x4, never d   |
//! |                          | d of them                             |                                                                      |                   |
//! | `SegmentMeasures`        | (P1, P2) → the slope and length       | slope: turn about the midpoint, the length kept; length: scale about | P1, P2            |
//! |                          |                                       | the midpoint                                                         |                   |
//! | `Turn`                   | (P1, V, a) → V + the unit ray toward  | none: an angle's third point follows its measure                     | none              |
//! |                          | P1 turned by a                        |                                                                      |                   |
//! | `RegularFrame{by}`       | (P, Q, n) → a regular polygon's       | the center alone translates; the first vertex (with the center, or   | P, Q, never n     |
//! |                          | center C and first vertex V, by       | about it) turns and scales it; P and Q as [`RegularBy`] says         |                   |
//! |                          | [`RegularBy`]                         |                                                                      |                   |
//! | `RegularVertex`          | (C, V, n, k) → vertex k: V turned     | the first vertex the requested one turns back to, about C            | V                 |
//! |                          | 2πk/n about C                         |                                                                      |                   |
//! | `RegularSizes`           | (r, n) → the inradius, side length,   | each size asked writes the circumradius it scales                    | r                 |
//! |                          | perimeter and area of circumradius r  |                                                                      |                   |
//! | `RegularRadius{from}`    | (s, n) → the circumradius whose size  | the size of the circumradius asked                                   | s                 |
//! |                          | `from` is s                           |                                                                      |                   |
//! | `BezierControl{..}`      | (τ, the point and its neighbors, the  | as its direction says: the symmetric vector (one side negated), the  | S, A, N, B        |
//! |                          | direction, S, A, N, B) → its control  | previous side's A, the next side's N or B; none from the spline      |                   |
//! |                          | vectors, by its direction             |                                                                      |                   |
//! | `BezierCoordinate{..}`   | (τ, the point and its neighbors, the  | as `BezierControl`'s: the one coordinate that gives it               | S, first, second  |
//! |                          | direction, S, first, second) → one    |                                                                      |                   |
//! |                          | coordinate of one of its vectors      |                                                                      |                   |
//! | `Scan{op, n}`            | n inputs → running sums, products,    | none: an operator component's result is not set by a request         | none              |
//! |                          | minima, maxima, or differences        |                                                                      |                   |
//! | `Sort{n}`                | n inputs → them in order              | none                                                                 | none              |
//! | `ChosenPlaces{n}`        | n ranks → the places ranked, in rank  | the list with each entry asked put in its place, in place order; an  | all               |
//! |                          | order, and how many                   | entry naming no place, or the count, refused                         |                   |
//! | `Shuffle{n}`             | (draw, n inputs) → them in the order  | none: what the seed chose does not move (ADR 0037)                   | none              |
//! |                          | the draw permutes them to             |                                                                      |                   |
//! | `Draws{dist, n, m}`      | (draw, parameters, m excludes) → n    | none: what the seed chose does not move (ADR 0037)                   | none              |
//! |                          | values of a distribution              |                                                                      |                   |
//! | `Moments{dist, m}`       | (parameters, m excludes) → the mean,  | none: a distribution's moments are not set by a request              | none              |
//! |                          | variance and standard deviation; a    |                                                                      |                   |
//! |                          | multivariate one's m means, m         |                                                                      |                   |
//! |                          | variances                             |                                                                      |                   |
//! | `BestFitLine{n}`         | n points → (a, b, c) of the           | none: a fit is not set by a request                                  | none              |
//! |                          | least-squares line ax + by + c = 0    |                                                                      |                   |
//! | `Intersect{a, b}`        | two figures → where they meet, a      | none: an intersection is not set by a request                        | none              |
//! |                          | capped list of points, and how many   |                                                                      |                   |
//! | `Parabola{n, vertex}`    | (a, vertex, n points) → (a, b, c) and | a vertex asked for keeps a; the vertex to the vertex asked for, each | a, the vertex,    |
//! |                          | the vertex of the parabola through    | point vertically onto the parabola asked for (sideways with the      | the points (or a, |
//! |                          | them (or (a, b, c) → the same)        | vertex), a when asked (or a, b, c themselves)                        | b, c)             |
//! | `IntoDomain`             | (x, domain) → x held in the domain,   | projection: the requested value held in the domain, written to x     | x                 |
//! |                          | a step inside an open end             |                                                                      |                   |
//! | `DomainRange`            | (xmin, xmax, lo, hi) → the range cut  | none: a curve's range is not set by a request                        | none              |
//! |                          | to the domain                         |                                                                      |                   |
//! | `DomainHull{n}`          | n domains → the least interval        | none: a piecewise function's domain is not set by a request          | none              |
//! |                          | holding them                          |                                                                      |                   |
//! | `SequenceParams{given}`  | the given of (from, to, step, length) | none: a structural sequence's shape is not set by a request          | none              |
//! |                          | → (from, step, length)                |                                                                      |                   |
//! | `SequenceCount{m}`       | (from, step, length, m excludes) →    | none                                                                 | none              |
//! |                          | how many values are not excluded      |                                                                      |                   |
//! | `SequenceEntry{m}`       | (k, from, step, length, m excludes) → | none                                                                 | none              |
//! |                          | the k-th value not excluded           |                                                                      |                   |
//! | `BinCounts{e, v, right}` | (e cut points, v values) → how many   | none: a count is not set by a request                                | none              |
//! |                          | values fall in each bin between them  |                                                                      |                   |
//! | `Constrain{n_in}`        | (P, a constraint program) → P with    | projection: the requested point constrained, written to P            | P                 |
//! |                          | each constraint applied in order, and |                                                                      |                   |
//! |                          | whether any applied (ADR 0080)        |                                                                      |                   |
//!
//! Inverses that move several points at once hand them to the request
//! engine as one *point group* ([`Produced::group`]).

use crate::fmath;
use crate::index::CellIdx;
use crate::order::InOrder as _;
use crate::program::Range;
use crate::program::scalar::{MISSING, is_blank_number, is_missing, nan_max, nan_min};
use crate::tick::invert::PointRequest;
use std::cmp::Ordering;
use std::f64::consts::{PI, TAU};

/// The point a rigid shape rotates or dilates about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pivot {
    /// The mean of its vertices.
    Centroid,
    /// A vertex, 0-based.
    Vertex(u8),
    /// The point held by the instruction's last two inputs.
    Point,
}

/// How a rigid shape may move. One dragged vertex rotates and, if `dilate`,
/// scales the shape about the pivot; several dragged vertices translate it.
/// `rotate` and `translate` switch those off. How far a pure dilation may
/// shrink the shape is an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RigidOpts {
    /// Whether one dragged vertex also scales the shape.
    pub dilate: bool,
    /// Whether one dragged vertex rotates the shape.
    pub rotate: bool,
    /// Whether several dragged vertices translate the shape.
    pub translate: bool,
    /// The point it rotates and scales about.
    pub pivot: Pivot,
    /// Whether how many points it has is a value, which its last input
    /// holds: a drag that would change it is refused.
    pub counted: bool,
}

impl RigidOpts {
    /// A rigid shape: it rotates about its centroid and translates, never scales.
    pub const RIGID: RigidOpts = RigidOpts {
        dilate: false,
        rotate: true,
        translate: true,
        pivot: Pivot::Centroid,
        counted: false,
    };
}

/// How a [`VecOp::Pair`] makes its two points `A`, `B` from its two input
/// points `P`, `Q`, coordinate by coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PairBy {
    /// `A = P`, `B = P + Q`: a point and an offset (a ray's endpoint and
    /// direction, a rectangle's corner and size). A request on `A` alone
    /// keeps the offset.
    Offset,
    /// `A = P - Q`, `B = P`: the far point and the offset back from it. A
    /// request on `B` alone keeps the offset.
    Back,
    /// `A = P`, `B = 2Q - P`: a point and the midpoint. A request on `A`
    /// alone keeps the midpoint.
    Mirror,
    /// `A = P - Q/2`, `B = P + Q/2`: the midpoint and the offset. A
    /// request on one end keeps the other.
    Center,
    /// `A = P`, `B = Q`: two given points (a rectangle's opposite
    /// corners), which a request moves as one point group.
    Points,
    /// [`PairBy::Offset`] whose ends are corners (a rectangle's corner
    /// and size): a request on one end alone keeps the other, the offset
    /// following, as the current core's rectangle holds the opposite
    /// corner (#3369); on both, the offset is kept.
    Corner,
    /// [`PairBy::Mirror`] whose ends are corners (a rectangle's corner
    /// and center): a request on one end alone keeps the other, the
    /// midpoint following (#3369).
    CornerMirror,
    /// [`PairBy::Corner`] of a square, over a corner and its side twice
    /// (`[px, py, s, s]`), where one size reads the other
    /// (`height="$R.width"`, or both read `$l`): the width's write wins,
    /// and the corner opposite the one asked stays (rectangle.drag,
    /// #5285).
    Square,
    /// [`PairBy::Center`] of a square, over its center and its side
    /// twice: as [`PairBy::Square`], the width's write wins and the
    /// corner opposite the one asked stays (#5285).
    SquareCenter,
}

/// Which of the two angles at a vertex a [`VecOp::AngleAt`] gives, as
/// `chooseReflexAngle` says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reflex {
    /// The one of at most π.
    Never,
    /// The one counterclockwise from the first ray to the second.
    Allowed,
    /// The one of at least π.
    Always,
}

/// How a [`VecOp::RegularFrame`] finds its center `C` and first vertex
/// `V` from its two input points `P`, `Q`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RegularBy {
    /// `C = P`, `V = Q`.
    CenterVertex,
    /// `C = P`, `V = P + Q`.
    CenterOffset,
    /// `V = P`, `C = P + Q`.
    VertexOffset,
    /// `V = P`, and `Q` the next vertex counterclockwise.
    Adjacent,
}

/// What an inverse produces: scalar input requests, and point groups that the
/// engine moves together.
#[derive(Debug, Default)]
pub struct Produced {
    /// Requests on scalar input cells: each cell with its new value.
    pub writes: Vec<(CellIdx, f64)>,
    /// Point groups: the points in each one move together.
    pub groups: Vec<Vec<PointRequest>>,
    /// The positions in `writes` of entries asked to stay as they are: they
    /// matter only against a later write to the same value.
    pub kept: Vec<usize>,
}

impl Produced {
    /// Drop every request, keeping the allocations.
    pub fn clear(&mut self) {
        self.writes.clear();
        self.groups.clear();
        self.kept.clear();
    }
    /// Entry `cell` stays at `value`, what it holds.
    pub fn keep(&mut self, cell: CellIdx, value: f64) {
        self.kept.push(self.writes.len());
        self.writes.push((cell, value));
    }
    /// Request `value` for input `cell`.
    pub fn write(&mut self, cell: CellIdx, value: f64) {
        self.writes.push((cell, value));
    }
    /// Request that `points` move together, as one point group.
    pub fn group(&mut self, points: Vec<PointRequest>) {
        self.groups.push(points);
    }
}

/// A vector operator: one instruction with several outputs, such as a rigid
/// shape's points or a circle through three points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VecOp {
    /// Identity on `n` points (2n outputs) that move rigidly. Inputs are the
    /// 2n coordinates, a pivot point (NaN unless [`Pivot::Point`]), and the
    /// least a pure dilation may shrink the shape to (`minShrink`); then how
    /// many points it has, where that is a value ([`RigidOpts::counted`]).
    Shape {
        /// How many points.
        n: u8,
        /// How the shape may move.
        opts: RigidOpts,
    },
    /// Inputs (cx, cy, px, py); outputs (cx, cy, r).
    CircleCenterPoint,
    /// A vector's magnitude, of as many coordinates as it has: inputs
    /// (d, x1, x2, x3, x4), d from 1 to 4; output the length of the first
    /// d, missing where one is or d is another number.
    Magnitude,
    /// Inputs 2n point coordinates (n = 2 or 3); outputs (cx, cy, r).
    CirclePoints {
        /// How many points: 2 or 3.
        n: u8,
    },
    /// Inputs (x1, y1, x2, y2, r); outputs (cx, cy).
    CircleTwoPointsRadius,
    /// Inputs (x1, y1, m, d); outputs (x2, y2).
    PolarSlope,
    /// Inputs (x1, y1, ux, uy, d); outputs (x2, y2).
    PolarDirection {
        /// Whether to go along `u` turned a quarter turn clockwise instead.
        perpendicular: bool,
    },
    /// Inputs (a, b, c) of ax + by + c = 0; outputs (x1, y1, x2, y2).
    LinePointsFromCoeffs,
    /// Inputs (x, y, cx, cy, r); outputs (x', y').
    ProjectCircle,
    /// Inputs (x, y, x1, y1, x2, y2); outputs (x', y').
    ProjectLine,
    /// A reactive choice's choice cell: inputs are its `n` condition cells; the
    /// output is the 1-based position of the first that holds (nonzero, not
    /// NaN), or 0. No inverse: a request cannot flip a branch.
    First {
        /// How many conditions.
        n: u8,
    },
    /// An interface name of a choice whose branches are all built, or an
    /// entry by a cell index (`$r[$k]`, `$P[$k]`): inputs are the choice
    /// cell and the name's cell in each of the `n` branches; the output is
    /// the active branch's cell, missing when none is active: a choice that is
    /// not an integer from 1 to `n` (ADR 0041). The inverse writes the
    /// active branch only.
    Choose {
        /// How many branches.
        n: u8,
    },
    /// As `Choose`, of the entries' second coordinates (`$pg.vertices[$k]`):
    /// a choice that names no entry gives [`WHOLE`](super::WHOLE), so what
    /// shows the point shows one blank, not two.
    ChooseY {
        /// How many branches.
        n: u8,
    },
    /// A value that follows a source until it is written (ADR 0012,
    /// amended): inputs are a flag, the source and the held value; the
    /// output is the source while the flag is 0 (or not given), else the
    /// held value. Any write takes over: the inverse writes the held value
    /// and sets the flag, and never writes the source (a math input's
    /// prefill, followed until the reader enters a value).
    Follow,
    /// Credit over scored items: inputs are `n` weights then `n` credits;
    /// outputs are the weighted mean and the total weight. The mean is 1 when
    /// the total weight is 0 (nothing scored). No inverse: credit is not set by
    /// a request.
    WeightedMean {
        /// How many scored items.
        n: u8,
    },
    /// Input 0 held between inputs 1 and 2; NaN if any is NaN. A request
    /// projects onto the bounds and writes input 0.
    Clamp,
    /// Inputs 2n point coordinates (n ≥ 1); outputs (cx, cy), their mean:
    /// a polygon's center. A request on it translates every point by the
    /// shift, as one point group.
    Centroid {
        /// How many points.
        n: u16,
    },
    /// A `<selectFromSequence>`'s pick (ADR 0037): inputs are a draw in
    /// `[0, 1)`, `from`, `step`, `to` and `n_exclude` excluded values; the
    /// output is the value of `from, from + step, ..., to` that the draw
    /// indexes among those not excluded, as the JavaScript core's
    /// `getSingleIndex` does. NaN when there is none, which the check
    /// makes sure no build meets. No inverse.
    SequencePick {
        /// How many excluded values follow `to`.
        n_exclude: u8,
    },
    /// One value of `n` inputs ([`Reduction`]): an operator component's
    /// sum, statistic or connective. No inverse.
    Reduce {
        /// What it computes.
        op: Reduction,
        /// How many inputs.
        n: u8,
    },
    /// Input 0 wrapped periodically into the interval between inputs 1
    /// and 2 ([`wrap_periodic`]). A request writes input 0 wrapped.
    Wrap,
    /// Inputs (px, py, qx, qy); outputs (ax, ay, bx, by): two points made
    /// from a point and an offset or a midpoint, as `by` says. A ray's or
    /// a vector's two points, a rectangle's opposite corners. With `dim`
    /// 1, one coordinate of them: inputs (p, q), outputs (a, b), so that
    /// a rectangle's height may read its width (`height="$R.width"`).
    Pair {
        /// How the outputs follow from the inputs.
        by: PairBy,
        /// How many coordinates each point has: 2, 1 for one axis, or 3
        /// for a vector of three (#2989).
        dim: u8,
    },
    /// Inputs (a, b); output the distance from `a` to `b`: a rectangle's
    /// width or height. A request moves both ends about their midpoint.
    Extent,
    /// Inputs (lo, hi); output `hi - lo`: a graph's `xScale`. A request
    /// moves both ends about their midpoint, and is refused for a size
    /// that is not finite and positive (ADR 0084).
    Span,
    /// Inputs (x1, y1, x, y, x3, y3); output the angle at (x, y) from the
    /// ray through the first point to the ray through the third, in
    /// radians, NaN when a coordinate is not finite. No inverse.
    AngleAt {
        /// Which of the two angles.
        reflex: Reflex,
    },
    /// Inputs n points, the vertices of a polygon; outputs its
    /// perimeter and the area it encloses, `|Σ y_i (x_{i+1} - x_{i-1})| /
    /// 2`, as the current core computes them. No inverse.
    PolygonMeasures {
        /// How many vertices.
        n: u16,
        /// Whether an edge goes back from the last to the first; without
        /// it (a polyline) the perimeter is the length of its edges.
        closed: bool,
    },
    /// Inputs (x, y, qx, qy, t); outputs `(qx, qy)` when `(x, y)` is within
    /// `t` of it, else `(x, y)`: a point attracted to what `Q` projects it
    /// onto. A request writes `(x, y)`, and the point is attracted again
    /// where it lands.
    Attract,
    /// As `Attract`, a point held in a region (`region_between_curves.rs`),
    /// whose coordinate that is no number, which nothing holds, is kept as
    /// it is, a symbolic number too (ADR 0139, #5247).
    HeldIn,
    /// Inputs (px, py, m, L, t); outputs a segment's two ends, `P - t L
    /// dir(m)` and `P + (1 - t) L dir(m)`: `P` the point at `t` along it
    /// (an end, or a midpoint), `m` its slope and `L` its signed length
    /// (`dir(m)` points right, up or down when vertical). A request on
    /// either end or both, an end not asked held where it is (#3369),
    /// writes the slope and signed length the ends have, and `P` where it
    /// sits on them, as the current core's `<lineSegment slope length>`
    /// does.
    SegmentPolar {
        /// The slope is the author's: a drag that leaves the segment
        /// vertical writes it Infinity and puts the direction in the
        /// length's sign (#3250, #4424). Else the slope, held, keeps the
        /// direction (`-Infinity` down) and the length stays a distance.
        slope_written: bool,
    },
    /// Inputs (ax, ay, mx, my, t); outputs a segment's two ends, `A` and
    /// `A + (M - A) / t`, so `M` is the point at `t` along it, as the
    /// current core's `<lineSegment endpoints midpoint>` makes it. A
    /// request moves the ends asked and holds the other: `A` the first,
    /// `M` where the point at `t` is.
    SegmentMirror,
    /// Inputs (x1, y1, x2, y2); outputs the segment's slope and length. A
    /// request on the slope turns it about its midpoint, its length kept
    /// and its direction the nearer of the two; one on the length scales it
    /// about its midpoint, as the current core inverts them.
    SegmentMeasures,
    /// Inputs (x1, y1, x, y, a); outputs the point a unit from (x, y) on
    /// the ray through the first point turned counterclockwise by `a`
    /// radians, NaN when an input is not finite: an angle's third point
    /// from its first point, its vertex and its measure. No inverse.
    Turn,
    /// Inputs (px, py, qx, qy, n); outputs a regular polygon of `n`
    /// vertices' center `C` and first vertex `V` (cx, cy, vx, vy), which
    /// follow from the inputs as `by` says (ADR 0091: its count is a
    /// cell, so a vertex is an iteration's own [`VecOp::RegularVertex`]).
    RegularFrame {
        /// How the center and first vertex follow from the inputs.
        by: RegularBy,
    },
    /// Inputs (cx, cy, vx, vy, n, k); outputs vertex `k` (from 0) of the
    /// regular polygon of `n` vertices about `C` whose first is `V`: `V`
    /// turned `2πk/n` counterclockwise about `C`.
    RegularVertex,
    /// Inputs (r, n); outputs the inradius, side length, perimeter and
    /// area of the regular polygon of `n` vertices and circumradius `r`.
    RegularSizes,
    /// Inputs (s, n); outputs the circumradius of the regular polygon of
    /// `n` vertices whose size `from` (an output of
    /// [`VecOp::RegularSizes`], by position) is `s`.
    RegularRadius {
        /// Which size `s` is: 0 the inradius, 1 the side length, 2 the
        /// perimeter, 3 the area.
        from: u8,
    },
    /// Inputs (τ, px−, py−, px, py, px+, py+, dir, Sx, Sy, Ax, Ay, Nx, Ny,
    /// Bx, By); outputs a Bézier spline's point's control vectors toward
    /// the previous point and toward the next (ADR 0091), as its direction
    /// `dir` ([`bezier_controls`](crate::program::bezier_controls)) says,
    /// the current core's `controlVectors`: from the spline through its
    /// neighbors (`none`), the symmetric `S` and its opposite
    /// (`symmetric`), `A` and the spline's on the next side (`previous`),
    /// the spline's on the previous side and `N` (`next`), or `A` and `B`
    /// (`both`). The first point has no previous neighbor, the last no
    /// next (their inputs are not read).
    BezierControl {
        /// The point is the spline's first.
        first: bool,
        /// The point is the spline's last.
        last: bool,
        /// Its tangents are uniform, not centripetal (`splineForm`).
        uniform: bool,
    },
    /// Inputs (τ, px−, py−, px, py, px+, py+, dir, S, a, b); output
    /// coordinate `part` of [`VecOp::BezierControl`]'s (0 and 1 toward the
    /// previous point, 2 and 3 toward the next), from that coordinate alone
    /// of the vectors given: `S`, then `A` twice on the previous side, or
    /// `N` and `B` on the next. For controls whose coordinates read others
    /// of the same curve, where the whole vector would read itself (#5278).
    BezierCoordinate {
        /// The point is the spline's first.
        first: bool,
        /// The point is the spline's last.
        last: bool,
        /// Its tangents are uniform, not centripetal (`splineForm`).
        uniform: bool,
        /// Which output of [`VecOp::BezierControl`] it is.
        part: u8,
    },
    /// `n` inputs to a list of values over their prefixes ([`Scan`]): an
    /// operator component's running sum, product, minimum or maximum (`n`
    /// outputs), or its successive differences (`n - 1`). No inverse.
    Scan {
        /// What it computes.
        op: Scan,
        /// How many inputs.
        n: u8,
    },
    /// `n` inputs in order, increasing, or decreasing when `decreasing`;
    /// a NaN last. No inverse.
    Sort {
        /// How many inputs.
        n: u8,
        /// Whether the greatest comes first.
        decreasing: bool,
    },
    /// `n` ranks, one a place from 1, each 0 for a place not chosen; the
    /// outputs are the places chosen in the order of their ranks (a tie
    /// by place), then the missing value, and last how many they are: a
    /// `selectMultiple` choice input's `selectedIndices` and their count
    /// from its choices' `selectedRank`s (#3695). The
    /// inverse puts each entry asked in the list in its place (an entry
    /// past the list added to it), a place chosen twice kept once, and
    /// writes every rank so the list runs in place order; an entry asked
    /// that names no place (a fraction, or outside 1 to `n`) refuses the
    /// whole, as does the count asked.
    ChosenPlaces {
        /// How many places.
        n: u8,
    },
    /// Inputs a draw in `[0, 1)` and `n` values; the outputs are the values
    /// in an order the draw picks ([`draw_stream`]). No inverse: what the
    /// seed chose does not move (ADR 0037).
    Shuffle {
        /// How many values.
        n: u8,
    },
    /// `n` values of a distribution ([`Dist`]), drawn at load (ADR 0037):
    /// inputs a draw in `[0, 1)`, the distribution's parameters
    /// ([`Dist::n_params`]) and `n_exclude` excluded values. The draw seeds
    /// a stream of uniform numbers ([`draw_stream`]), the first of which is
    /// the draw itself. NaN where the distribution has too few values to
    /// draw from, which the check makes sure no build meets. No inverse.
    Draws {
        /// The distribution.
        dist: Dist,
        /// How many values.
        n: u8,
        /// How many excluded values follow the parameters.
        n_exclude: u8,
        /// Whether a last input, after the combinations avoided, says how
        /// many of the `n` are drawn (a capped list's live length, ADR
        /// 0129): the rest the missing value. A count that is no whole
        /// number from 0 to `n` draws none.
        counted: bool,
    },
    /// The mean, variance and standard deviation of a distribution
    /// ([`Dist`]), a whole distribution's as the current core's samplers
    /// report them: inputs its parameters ([`Dist::n_params`]) and
    /// `n_exclude` excluded values. NaN where the parameters describe no
    /// distribution, and for primes. A
    /// [`Dist::MultivariateHypergeometric`]'s (its excludes the categories'
    /// sizes) is each category's mean, then each one's variance (ADR 0086).
    /// No inverse.
    Moments {
        /// The distribution.
        dist: Dist,
        /// How many excluded values follow the parameters.
        n_exclude: u8,
    },
    /// Inputs 2n point coordinates; outputs (a, b, c) of the least-squares
    /// line `a x + b y + c = 0` through the points whose coordinates are
    /// finite, as `y = m x + k`: (m, -1, k). Points all at one x give the
    /// horizontal line through their mean; no finite point, NaN. No
    /// inverse: a fit is not set by a request.
    BestFitLine {
        /// How many points.
        n: u8,
    },
    /// Where two figures meet (`<intersection>`), as a capped list (ADR
    /// 0041, decision 2): inputs are `a`'s cells then `b`'s
    /// ([`Figure::n_in`]); outputs are [`Figure::cap`] points' coordinates,
    /// those past the points found the missing value, then how many were
    /// found. As the current core finds them: lines and segments cross
    /// once at most, a circle meets a line or a circle twice, and a
    /// polygon or polyline meets as each of its edges does, a point found
    /// twice kept once. No inverse: an intersection is not set by a
    /// request.
    Intersect {
        /// The first figure.
        a: Figure,
        /// The second.
        b: Figure,
    },
    /// The coefficients (a, b, c) of the parabola `y = a x² + b x + c` and
    /// its vertex (x, y), through `through` points (0 to 3), with its
    /// vertex at a point when `vertex`, as the current core finds them.
    /// Inputs: the leading coefficient used where the points leave it
    /// free, the vertex when `vertex`, then the points; with neither, the
    /// three coefficients. A request on the vertex asks for the parabola
    /// of the same `a` with that vertex; one on the coefficients moves the
    /// vertex and the points onto the parabola asked for, and writes the
    /// leading coefficient.
    Parabola {
        /// How many points it passes through.
        through: u8,
        /// Whether a vertex is given (with at most one point).
        vertex: bool,
    },
    /// Input 0 held in the domain of inputs 1 to 4 (lower and upper
    /// endpoints, whether each is closed; [`in_domain`](crate::program::in_domain)):
    /// at a closed end it stops there, at an open one [`open_step`] inside
    /// it; NaN only when input 0 is. A point constrained to a function
    /// with a domain (ADR 0049). A request writes input 0 held.
    IntoDomain,
    /// Inputs (xmin, xmax, lo, hi); outputs (xmin, xmax) cut to the
    /// interval from `lo` to `hi`, an endpoint that is no number no bound:
    /// the range a function's curve is sampled over (ADR 0049). No inverse.
    DomainRange,
    /// Inputs `n` domains of four cells each (lower, upper, lower closed,
    /// upper closed); outputs the least interval holding them, as four
    /// cells, a domain with an endpoint that is no number left out, the
    /// whole line when every one is: a `<piecewiseFunction>`'s domain from
    /// its pieces' (ADR 0049). No inverse.
    DomainHull {
        /// How many domains.
        n: u8,
    },
    /// A structural `<sequence>`'s parameters (ADR 0041): inputs the ones
    /// `given` has a bit for of `from`, `to`, `step` and `length` (bits 0
    /// to 3), in that order; outputs `from`, `step` and `length` as the
    /// current core's `calculateSequenceParameters` gives them from
    /// whichever are given ([`sequence_parameters`]), a length of 0 when
    /// one is no number. With bit 4 ([`WHOLE_STEPS`]), a sequence of
    /// letters': a step worked out from `from`, `to` and `length` is
    /// rounded toward 0, and where that makes a step of 0 between two
    /// values the length is 0 (`sequence.letters`). No inverse.
    SequenceParams {
        /// Which of the four are given, a bit each, and [`WHOLE_STEPS`].
        given: u8,
    },
    /// Inputs `from`, `step`, `length` and `n_exclude` values to leave out;
    /// output how many of `from, from + step, ...` (`length` of them) are
    /// left ([`sequence_values`]): a structural sequence's count, which the
    /// build refuses past the size budget, as any repeat's. A missing
    /// exclude leaves nothing out. No inverse.
    SequenceCount {
        /// How many excluded values follow `length`.
        n_exclude: u8,
    },
    /// Inputs `k`, `from`, `step`, `length` and `n_exclude` values to leave
    /// out; output the `k`-th (from 1) value left, the missing value past
    /// the count: entry `k` of a structural sequence. No inverse.
    SequenceEntry {
        /// How many excluded values follow `length`.
        n_exclude: u8,
    },
    /// Inputs: a value computed, the value written over it (the missing
    /// value while none is), two keys it was written at, and the two keys
    /// now; output the value written while the keys are those it was
    /// written at, else the value computed. A structural sequence's entry
    /// with `fixed` written, keyed by its `from` and `step`, whose written
    /// value is gone once its values move, as the current core's
    /// replacements are (#3799); a select's draw, keyed by the draw (#3892).
    /// Inverse: a value asked for is written, with the keys it lands at.
    SequenceWritten,
    /// Inputs `edges` cut points then `values` values; outputs how many
    /// of the values fall in each of the `edges - 1` bins between them
    /// (`<binCounts>`, ADR 0078), as the current core's
    /// `countValuesInBins` counts: a bin `[a, b)`, its last closed, or
    /// `(a, b]` when `right`, its first closed; a value that is no number
    /// in none. Cut points that do not ascend (one below the one before
    /// it, or no number) describe no bins: every output the missing
    /// value. No inverse: a count is not set by a request.
    BinCounts {
        /// How many cut points.
        edges: u8,
        /// How many values.
        values: u8,
        /// Whether a bin holds its upper cut point instead of its lower.
        right: bool,
        /// Whether one more input, the last, says how many of the cut points
        /// there are: those after them are none, and the bins they end too.
        counted: bool,
    },
    /// A point's constraints (ADR 0080): inputs the point's coordinates as
    /// asked, then a constraint program (`program/constrain.rs`), its
    /// codes constant inputs; outputs the point with each constraint
    /// applied in order, and 1 when any applied, else 0. A request writes
    /// the requested point constrained to the first two inputs.
    Constrain {
        /// How many inputs: 2 and the program's.
        n_in: u8,
        /// Which coordinates a request writes back: 0 both; 1 the first
        /// alone, 2 the second alone, for a program whose constraints hold
        /// each coordinate apart (a grid, a graph's bounds), planned once
        /// per coordinate with the other missing, so neither coordinate
        /// reads the other (CORE-REQUESTS row 175); 3 both, as asked and
        /// not constrained: for a program with a target computed from the
        /// point itself (its place on a function's graph), which at the
        /// request is still the old point's (CORE-REQUESTS row 228).
        axis: u8,
    },
}

/// The bit of [`VecOp::SequenceParams`]'s `given` that makes its steps
/// whole, as a sequence of letters' are.
pub const WHOLE_STEPS: u8 = 1 << 4;

/// The most values a sequence written in literals has (ADR 0041), an error
/// past it.
pub const MAX_SEQUENCE: usize = 1000;

/// From, step and length of a sequence of numbers, as the current core's
/// `calculateSequenceParameters` gives them from whichever of `from`,
/// `to`, `step` and `length` are given (`from` 1, `step` 1 and `length` 10
/// by default; `to` and `length` give the step); None when all four are.
pub fn sequence_parameters(
    from: Option<f64>,
    to: Option<f64>,
    step: Option<f64>,
    length: Option<f64>,
) -> Option<(f64, f64, f64)> {
    // The count of a run from `a` to `b` by `s`: a ratio floating point
    // leaves just short of a whole number is that number, as
    // [`sequence_count`] counts it (CHOICES-2.5, #3799).
    let count = |a: f64, b: f64, s: f64| sequence_count(a, s, b);
    // A length is a whole number, rounded as an integer attribute is
    // (ATTRIBUTES-1.1, #3799).
    let length = length.map(|l| {
        if l.is_finite() {
            crate::program::js_round(l)
        } else {
            l
        }
    });
    Some(match (from, to) {
        (None, None) => (1.0, step.unwrap_or(1.0), length.unwrap_or(10.0)),
        (None, Some(to)) => {
            let step = step.unwrap_or(1.0);
            let counted = length.is_none();
            let length = length.unwrap_or_else(|| count(1.0, to, step));
            let mut from = to - step * (length - 1.0);
            // Counted back from `to` toward 1, the first value is not
            // before 1, where floating point can leave it when the count
            // was rounded up (CHOICES-2.5): the last is `to`
            // ([`sequence_last`]).
            if counted
                && length >= 2.0
                && ((step > 0.0 && from < 1.0) || (step < 0.0 && from > 1.0))
            {
                from = 1.0;
            }
            (from, step, length)
        }
        (Some(from), None) => (from, step.unwrap_or(1.0), length.unwrap_or(10.0)),
        (Some(from), Some(to)) => match (step, length) {
            (None, None) => (from, 1.0, count(from, to, 1.0)),
            // One value is the first: no step between two (#5989).
            (None, Some(length)) if length == 1.0 => (from, 1.0, length),
            (None, Some(length)) => (from, (to - from) / (length - 1.0), length),
            (Some(step), None) => (from, step, count(from, to, step)),
            (Some(_), Some(_)) => return None,
        },
    })
}

/// The last value of a sequence of numbers when it isn't `from + step
/// (length - 1)` as computed, as the current core's `lastValueOf` gives
/// it: `to`, when the count was rounded up to a whole number or that
/// computation goes past `to` (CHOICES-2.5: a count rounded up ends at
/// `to` exactly, `from="0" to="0.3" step="0.1"` ends at 0.3, not
/// 0.30000000000000004); None otherwise, and for a run of whole numbers
/// from a `from` written, whose values are exact. `given` are the
/// parameters as written, `(from, step, length)` what
/// [`sequence_parameters`] made of them.
pub fn sequence_last(
    given: (Option<f64>, Option<f64>, Option<f64>, Option<f64>),
    (from, step, length): (f64, f64, f64),
) -> Option<f64> {
    let (from_given, to, step_given, length_given) = given;
    let to = to?;
    if length.is_nan() || length < 2.0 {
        return None;
    }
    // The count as computed, when the length is that count rounded.
    let count = match (from_given, step_given, length_given) {
        (_, _, Some(_)) => None,
        (Some(f), Some(s), None) => Some((to - f) / s + 1.0),
        (Some(f), None, None) => Some(to - f + 1.0),
        (None, s, None) => Some((to - 1.0) / s.unwrap_or(1.0) + 1.0),
    };
    let rounded_up = count.is_some_and(|c| length > c.floor());
    let computed = from + step * (length - 1.0);
    let safe = |v: f64| v.fract() == 0.0 && v.abs() <= 9_007_199_254_740_991.0;
    if from_given.is_some() && safe(from) && safe(step) && safe(computed) {
        return None;
    }
    let past = (step > 0.0 && computed > to) || (step < 0.0 && computed < to);
    (rounded_up || past).then_some(to)
}

/// Value `k` (from 0) of `from, from + step, ..., to`, `count` of them:
/// `from + step k`, but the last [`sequence_last`]'s, `to` where the count
/// was rounded up or the computation passes it, as a `<sequence>`'s.
pub(crate) fn sequence_value_at(from: f64, step: f64, to: f64, count: f64, k: u64) -> f64 {
    if k as f64 == count - 1.0
        && let Some(last) = sequence_last(
            (Some(from), Some(to), Some(step), None),
            (from, step, count),
        )
    {
        return last;
    }
    from + step * k as f64
}

/// The numbers `from, from + step, ...`, `length` of them, less those
/// `exclude` holds (within a relative 1e-10), in order: a length that is
/// no whole number, or below 0, is none, as the current core warns and
/// takes.
pub fn sequence_values(
    from: f64,
    step: f64,
    length: f64,
    exclude: &[f64],
) -> impl Iterator<Item = f64> + '_ {
    sequence_values_to(from, step, length, None, exclude)
}

/// [`sequence_values`], the last of them `last` when it is given
/// ([`sequence_last`]).
pub fn sequence_values_to(
    from: f64,
    step: f64,
    length: f64,
    last: Option<f64>,
    exclude: &[f64],
) -> impl Iterator<Item = f64> + '_ {
    let length = if length.is_finite() && length >= 0.0 && length.fract() == 0.0 {
        length as usize
    } else {
        0
    };
    (0..length)
        .map(move |k| match last {
            Some(last) if k + 1 == length => last,
            _ if k == 0 => from,
            _ => from + step * k as f64,
        })
        .filter(move |v| {
            !exclude
                .iter()
                .any(|x| (x - v).abs() <= 1e-10 * v.abs().max(1.0))
        })
}

/// Which of the values of a sequence of numbers `exclude` leaves out, by
/// their places from 0, in order; None where the values are too close
/// together for the place of one to be told from its value.
fn left_out(from: f64, step: f64, length: f64, exclude: &[f64]) -> Option<Vec<usize>> {
    let mut at = Vec::new();
    for &x in exclude.iter().filter(|x| !x.is_nan()) {
        if x.is_infinite() {
            continue;
        }
        if step.is_nan() || step.abs() <= 1e-8 * x.abs().max(1.0) {
            return None;
        }
        let near = ((x - from) / step).round();
        for k in [near - 1.0, near, near + 1.0] {
            if k < 0.0 || k >= length {
                continue;
            }
            let v = if k == 0.0 { from } else { from + step * k };
            if (x - v).abs() <= 1e-10 * v.abs().max(1.0) {
                at.push(k as usize);
            }
        }
    }
    at.order();
    at.dedup();
    Some(at)
}

/// How many values [`sequence_values`] gives.
fn count_left(from: f64, step: f64, length: f64, exclude: &[f64]) -> f64 {
    if !(length.is_finite() && length >= 0.0 && length.fract() == 0.0) {
        return 0.0;
    }
    match left_out(from, step, length, exclude) {
        Some(at) => length - at.len() as f64,
        // One past what any document holds is as good as more.
        None => sequence_values(from, step, length, exclude)
            .take(crate::limits::MAX_COMPONENTS + 1)
            .count() as f64,
    }
}

/// The value at place `k`, from 0, of [`sequence_values`].
fn entry_left(k: usize, from: f64, step: f64, length: f64, exclude: &[f64]) -> Option<f64> {
    let Some(at) = left_out(from, step, length, exclude) else {
        return sequence_values(from, step, length, exclude).nth(k);
    };
    // Each value left out before it moves it one on.
    let k = at.iter().fold(k, |k, &out| k + usize::from(out <= k));
    let whole = length.is_finite() && length.fract() == 0.0;
    (whole && (k as f64) < length).then_some(match k {
        0 => from,
        _ => from + step * k as f64,
    })
}

#[cfg(test)]
mod sequence_places {
    use super::*;

    /// The count and each entry are those of the values listed one by one.
    #[test]
    fn a_count_and_an_entry_are_the_listed_values() {
        for (from, step) in [
            (1.0, 1.0),
            (10.0, -0.1),
            (0.0, 0.3),
            (2.0, 0.0),
            (1.0, 1e-9),
        ] {
            for length in [0.0, 1.0, 7.0, 40.0, 2.5, -1.0, f64::NAN] {
                for ex in [
                    &[][..],
                    &[f64::NAN],
                    &[from],
                    &[3.0, 1.0, 3.0, 9.7, 0.6],
                    &[f64::INFINITY, 2.0, from + step * 6.0],
                ] {
                    let listed: Vec<f64> = sequence_values(from, step, length, ex).collect();
                    let at = format!("{from} {step} {length} {ex:?}");
                    assert_eq!(
                        count_left(from, step, length, ex),
                        listed.len() as f64,
                        "{at}"
                    );
                    for k in 0..listed.len() + 2 {
                        let entry = entry_left(k, from, step, length, ex);
                        assert_eq!(entry, listed.get(k).copied(), "{at}: {k}");
                    }
                }
            }
        }
    }
}

/// What a [`VecOp::Scan`] computes over the prefixes of its inputs, as the
/// current core's list operators (`<cumulativeSum>` and its kin) do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scan {
    /// The running sum.
    Sum,
    /// The running product.
    Product,
    /// The running minimum.
    Min,
    /// The running maximum.
    Max,
    /// Each input less the one before it: one fewer output.
    Differences,
}

/// The order a [`Dist`] of several values leaves them in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Order {
    /// As drawn.
    Unsorted,
    /// Least first.
    Increasing,
    /// Greatest first.
    Decreasing,
}

/// What a [`VecOp::Draws`] draws from, and the parameters it reads after
/// the draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dist {
    /// (from, to): uniform between them.
    Uniform,
    /// (mean, standard deviation): normal.
    Gaussian,
    /// (from, step, to): a value of `from, from + step, ..., to` less the
    /// excludes, as [`VecOp::SequencePick`] draws one; without
    /// replacement, no value twice.
    Sequence {
        /// Whether a value may be drawn again.
        replace: bool,
        /// The order of the values drawn.
        order: Order,
        /// What the values drawn together avoid.
        avoid: Avoid,
        /// Whether the excludes are runs of values, three inputs each, its
        /// first value, its step and how many ([`run_values`]), as more
        /// values than an operator reads are given (#5447).
        runs: bool,
    },
    /// (from, to): a prime from `from` to `to` less the excludes; without
    /// replacement, no prime twice.
    Primes {
        /// Whether a value may be drawn again.
        replace: bool,
        /// The order of the values drawn.
        order: Order,
        /// What the values drawn together avoid.
        avoid: Avoid,
    },
    /// (numDraws): how many of each category `numDraws` items drawn
    /// without replacement take from a population of the categories'
    /// sizes, the inputs after it (one value per category, a
    /// `<sampleMultivariateRandomNumber type="hypergeometric">`'s; ADR
    /// 0067). No value where the sizes are not whole numbers from 0, or
    /// `numDraws` not one from 0 to their total.
    MultivariateHypergeometric,
    /// (logMean, logStandardDeviation): the exponential of a normal value
    /// (ADR 0079).
    LogNormal,
    /// (`k` means, `k` standard deviations, `k` weights): a normal value
    /// of the component a draw picks in proportion to its weight (ADR
    /// 0079).
    NormalMixture {
        /// How many components.
        k: u8,
    },
    /// (numTotal, numSuccesses, numDraws): the successes among `numDraws`
    /// items drawn without replacement (ADR 0079).
    Hypergeometric,
    /// (numTrials, probability): the trials that succeed (ADR 0079).
    Binomial,
    /// (mean): a Poisson value (ADR 0079).
    Poisson,
}

/// What the values a [`Dist::Sequence`] or [`Dist::Primes`] draws
/// together avoid (ADR 0079): the current core draws again, up to 200
/// times, until they avoid it, and gives no value when they never do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Avoid {
    /// Nothing: the values as drawn.
    Nothing,
    /// A common factor: their greatest common divisor is 1 (`coprime`).
    Factor,
    /// `m` combinations, each as many inputs as values drawn after the
    /// excludes, an entry NaN matching any value (`excludeCombinations`).
    Combinations {
        /// How many combinations.
        m: u8,
    },
}

impl Dist {
    /// How many parameters it reads after the draw.
    pub const fn n_params(self) -> usize {
        match self {
            Dist::MultivariateHypergeometric | Dist::Poisson => 1,
            Dist::Uniform
            | Dist::Gaussian
            | Dist::Primes { .. }
            | Dist::LogNormal
            | Dist::Binomial => 2,
            Dist::Sequence { .. } | Dist::Hypergeometric => 3,
            Dist::NormalMixture { k } => 3 * k as usize,
        }
    }

    /// How many inputs the combinations it avoids take, after the
    /// excludes, for `n` values drawn.
    pub const fn n_avoid(self, n: u8) -> usize {
        match self {
            Dist::Sequence {
                avoid: Avoid::Combinations { m },
                ..
            }
            | Dist::Primes {
                avoid: Avoid::Combinations { m },
                ..
            } => m as usize * n as usize,
            _ => 0,
        }
    }
}

/// The most items a [`Dist::MultivariateHypergeometric`] draws one at a
/// time, of those it takes or, fewer, those it leaves; more is no value,
/// as a draw too large to make promptly is refused.
pub(crate) const MAX_HYPERGEOMETRIC_DRAWS: f64 = 1e7;

/// How many of each category `draws` items drawn without replacement
/// take from a population of the sizes in `sizes`, into `out` (one per
/// category): the items drawn one at a time, the `t`-th by the `t`-th
/// value of the draw's stream. NaN throughout where the parameters
/// describe no such population.
fn multivariate_hypergeometric(draw: f64, draws: f64, sizes: &[f64], out: &mut [f64]) {
    if !multivariate_hypergeometric_valid(draws, sizes) {
        out.fill(f64::NAN);
        return;
    }
    let total: f64 = sizes.iter().sum();
    // Past the most draws, the items left are drawn instead, fewer
    // (`sampleMultivariateRandomNumber.unusable-parameters`, #3927).
    let complement = draws > MAX_HYPERGEOMETRIC_DRAWS;
    let draws = if complement { total - draws } else { draws };
    let mut left: Vec<u64> = sizes.iter().map(|&v| v as u64).collect();
    let mut remaining = total as u64;
    out.fill(0.0);
    for t in 0..draws as usize {
        let mut k = (draw_stream(draw, t) * remaining as f64) as u64;
        for (o, n) in out.iter_mut().zip(left.iter_mut()) {
            if k < *n {
                *o += 1.0;
                *n -= 1;
                break;
            }
            k -= *n;
        }
        remaining -= 1;
    }
    if complement {
        for (o, &size) in out.iter_mut().zip(sizes) {
            *o = size - *o;
        }
    }
}

/// What a [`VecOp::Reduce`] computes of its inputs, as the current core's
/// operator components do over their operands. A NaN operand makes a
/// numeric result NaN; a connective passes over it, as a missing operand
/// (ADR 0041).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reduction {
    /// The sum.
    Sum,
    /// The product.
    Product,
    /// The mean.
    Mean,
    /// The median: the middle value, or the mean of the two middle ones.
    Median,
    /// The variance of inputs 1 on: a population's when input 0 holds,
    /// else a sample's.
    Variance,
    /// The square root of [`Reduction::Variance`].
    StandardDeviation,
    /// The sum of the squares.
    SumOfSquares,
    /// Inputs (population, n, sum, sum of squares): the variance of `n`
    /// values with that sum and sum of squares, as [`Reduction::Variance`]
    /// computes it, its square root when `root`: a spread of more values
    /// than one instruction reads, from their sums in chunks.
    VarianceOfSums {
        /// Whether it is the standard deviation.
        root: bool,
    },
    /// The least.
    Min,
    /// The greatest.
    Max,
    /// The first mod the second ([`modulo`](crate::program::scalar::modulo));
    /// NaN unless there are two.
    Mod,
    /// The greatest common divisor; NaN unless every input is an integer.
    Gcd,
    /// The least common multiple; NaN unless every input is an integer.
    Lcm,
    /// 1 when every input holds (nonzero).
    All,
    /// 1 when some input holds.
    Any,
    /// 1 when exactly one input holds.
    Xor,
    /// 1 when every input holds as the first does.
    Iff,
    /// None: 1; one: its negation; two: the first implies the second;
    /// more: 0.
    Implies,
    /// Inputs (x, lim1, lim2, strict): 1 when x lies between the limits,
    /// strictly when `strict` holds.
    Between,
    /// The position (from 1) of the least input, the first of equal ones;
    /// 0 with none.
    ArgMin,
    /// The position (from 1) of the greatest input, the first of equal
    /// ones; 0 with none.
    ArgMax,
    /// The position (from 1) among inputs 1 on of the first equal to input
    /// 0; 0 when none is.
    IndexOf,
    /// The position (from 1) at which input 0 would go among inputs 1 on,
    /// which must be in increasing order (a NaN passed over), else 0:
    /// before any equal ones, or after them when `right`. With `unsorted`
    /// the order is not required, and the position is where input 0 goes
    /// among them sorted. 0 with no inputs after the first.
    SearchSorted {
        /// Whether to go after equal ones.
        right: bool,
        /// Whether the inputs may be in any order.
        unsorted: bool,
    },
    /// One of a `<summaryStatistics>`' statistics of its finite inputs,
    /// passing over every other (a missing one, a NaN, an infinity) as
    /// missing data, as the current core does.
    Statistic(Statistic),
    /// An answer's credit from its awards' (`numAwardsCredited`, ADR
    /// 0077): the sum of the `k` greatest inputs, a NaN passed over, and 1
    /// when the sum is within round-off of 1 or more, as the current
    /// core's `creditAchievedIfSubmit`.
    TopSum {
        /// How many awards are credited; 0 for the count its first input
        /// holds.
        k: u8,
    },
    /// The credit award `j` (from 0) earns of an answer that credits `k`
    /// awards, over inputs (`awarded` of each award, then its
    /// `fractionSatisfied`), as the current core's `awardsUsedIfSubmit`
    /// picks them: its `awarded` when it is satisfied at all and fewer
    /// than `k` satisfied awards rank above it (a greater `awarded`, or
    /// an equal one earlier), else 0. An answer's per-input credit
    /// (`colorInputsSeparately`, ADR 0077).
    AwardCredited {
        /// How many awards are credited; 0 for the count its first input
        /// holds.
        k: u8,
        /// Which award.
        j: u8,
    },
    /// Whether award `j` (from 0) of an answer that credits `k` awards
    /// is used, over the same inputs as `AwardCredited`: 1 when it is
    /// satisfied at all and fewer than `k` satisfied awards rank above
    /// it, else 0. An award with credit 0 that holds is used while a place
    /// is left (`$aw.awarded`, `answer.awards-credited`).
    AwardUsed {
        /// How many awards are credited; 0 for the count its first input
        /// holds.
        k: u8,
        /// Which award.
        j: u8,
    },
    // parsons group
    /// A `<parsons>`' partial credit (its `partialCredit`), as the current
    /// core's `parsonsPartialCredit`, over inputs (the segment of the block
    /// at each place of the solution column, then its score), a segment of
    /// 0 a distractor and a NaN the end of the column: the heaviest run of
    /// blocks whose segments do not decrease, each counting its score (1,
    /// or 0.5 at a wrong indent), less one per distractor placed, over
    /// the `needed` blocks of a solution, held from 0 to 1; 0 with none
    /// needed.
    ParsonsCredit {
        /// How many blocks a solution has.
        needed: u8,
    },
    /// A `<pretzel>`'s credit, as the current core's
    /// `calculatePretzelCredit`, over a triple per problem in document
    /// order (whether it is a distractor, whether its response is `x`,
    /// the number its response writes, NaN for none): 1 when every
    /// distractor's response is `x` and every other's is an integer at
    /// one offset from its place among them (modulo how many there are;
    /// in `circuit` mode, an offset of 1, or 0 for one problem), else 0.
    PretzelCredit {
        /// Whether the first problem comes first (`mode="circuit"`).
        circuit: bool,
    },
    /// A `<matching>`'s credit, as the current core's
    /// `calculateMatchingCredit`, over a triple per premise in document
    /// order (the mask of the responses it is matched to, the mask of its
    /// correct responses, 1 when it takes part): each premise taking part
    /// scores the overlap of the two sets, `|m ∩ c| / |m ∪ c|`, 1 when both
    /// are empty; the credit is their mean with `partial`, else 1 only when
    /// every score is 1. 0 when nothing is matched, or no premise takes
    /// part.
    MatchingCredit {
        /// Partial credit, one share per premise (`matchPartial`).
        partial: bool,
    },
    /// A `<matching>` premise's matches that take part, over the mask of
    /// the responses it is matched to, the mask of the responses shown,
    /// and 1 when the premise is shown: the mask of both, 0 for a hidden
    /// premise.
    MatchesShown,
    /// A `<cardSort>`'s grading, as the current core's
    /// `calculateCardSortCredit`, over a pair per card in the order
    /// written (its pile, its key group): see `program/card_sort.rs`.
    CardSort {
        /// What it gives.
        out: super::card_sort::CardSortOut,
    },
}

/// Whether award `j` of an answer that credits `k` awards is used, over
/// inputs (`awarded` credit of each award, then its `fractionSatisfied`),
/// as the current core's `awardsUsedIfSubmit` picks them: satisfied at all
/// and fewer than `k` satisfied awards ranking above it (a greater credit,
/// or an equal one earlier). `None` for an award past the inputs.
/// How many awards an answer credits, and the inputs after it: `k`, or,
/// for `k` 0 (`numAwardsCredited` given by a reference, #3760), the first
/// input, rounded and at least 1 (1 for a missing count).
fn award_count(k: u8, inp: &[f64]) -> (u8, &[f64]) {
    if k != 0 {
        return (k, inp);
    }
    let Some((&count, rest)) = inp.split_first() else {
        return (1, inp);
    };
    let count = if count.is_nan() {
        1
    } else {
        count.round().clamp(1.0, f64::from(u8::MAX)) as u8
    };
    (count, rest)
}

fn award_rank(k: u8, j: u8, inp: &[f64]) -> Option<bool> {
    let m = inp.len() / 2;
    let j = usize::from(j);
    if j >= m {
        return None;
    }
    let (earned, satisfied) = inp.split_at(m);
    let counts = |i: usize| satisfied[i] > 0.0 && !earned[i].is_nan();
    if !counts(j) {
        return Some(false);
    }
    let above = (0..m)
        .filter(|&i| {
            i != j && counts(i) && (earned[i] > earned[j] || (earned[i] == earned[j] && i < j))
        })
        .count();
    Some(above < usize::from(k))
}

/// [`Reduction::ParsonsCredit`] over `inp`: the segments of the blocks
/// placed, then their scores.
fn parsons_credit(needed: u8, inp: &[f64]) -> f64 {
    let n = inp.len() / 2;
    let (segments, scores) = inp.split_at(n);
    if needed == 0 {
        return 0.0;
    }
    let mut placed: Vec<(f64, f64)> = Vec::with_capacity(n);
    let mut distractors = 0.0;
    for (&segment, &score) in segments.iter().zip(scores) {
        if segment.is_nan() {
            break;
        }
        if segment == 0.0 {
            distractors += 1.0;
        } else {
            placed.push((segment, if score.is_nan() { 0.5 } else { score }));
        }
    }
    // The heaviest run with segments in non-decreasing order, O(n²).
    let mut best: Vec<f64> = placed.iter().map(|p| p.1).collect();
    for i in 0..placed.len() {
        for j in 0..i {
            if placed[j].0 <= placed[i].0 {
                best[i] = best[i].max(best[j] + placed[i].1);
            }
        }
    }
    let score = best.iter().copied().fold(0.0, f64::max) - distractors;
    (score / f64::from(needed)).clamp(0.0, 1.0)
}

/// The set of places a matching holds as a number, a bit each; none for
/// what is no whole number.
fn mask(x: f64) -> u64 {
    if x.is_finite() && x >= 0.0 && x.fract() == 0.0 {
        x as u64
    } else {
        0
    }
}

/// [`Reduction::MatchingCredit`] over `inp`: a triple per premise.
fn matching_credit(partial: bool, inp: &[f64]) -> f64 {
    let premises: Vec<(u64, u64)> = inp
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|t| t[2] == 1.0)
        .map(|t| (mask(t[0]), mask(t[1])))
        .collect();
    if premises.is_empty() || premises.iter().all(|&(m, _)| m == 0) {
        return 0.0;
    }
    let scores: Vec<f64> = premises
        .iter()
        .map(|&(m, c)| {
            let union = (m | c).count_ones();
            if union == 0 {
                1.0
            } else {
                f64::from((m & c).count_ones()) / f64::from(union)
            }
        })
        .collect();
    if partial {
        scores.iter().sum::<f64>() / scores.len() as f64
    } else if scores.iter().all(|&s| s == 1.0) {
        1.0
    } else {
        0.0
    }
}

/// [`Reduction::PretzelCredit`] over `inp`: a triple per problem.
fn pretzel_credit(circuit: bool, inp: &[f64]) -> f64 {
    let problems: Vec<&[f64; 3]> = inp.as_chunks::<3>().0.iter().collect();
    let effective = problems.iter().filter(|p| p[0] != 1.0).count();
    let all_x = problems.iter().all(|p| p[1] == 1.0);
    if effective == 0 {
        return if all_x { 1.0 } else { 0.0 };
    }
    let m = effective as f64;
    let expected = if circuit {
        Some(if effective == 1 { 0.0 } else { 1.0 })
    } else {
        None
    };
    let mut offset0: Option<f64> = None;
    let mut place = 0.0;
    for p in &problems {
        if p[0] == 1.0 {
            if p[1] != 1.0 {
                return 0.0;
            }
            continue;
        }
        let r = p[2];
        if !r.is_finite() || r.fract() != 0.0 {
            return 0.0;
        }
        // As the current core's `%`: the remainder takes the sign of
        // what it divides.
        let offset = (r - place + m) % m;
        place += 1.0;
        match expected.or(offset0) {
            Some(want) if offset != want => return 0.0,
            Some(_) => {}
            None => offset0 = Some(offset),
        }
    }
    1.0
}

/// How far below 1 an answer's summed credit still counts as 1: the
/// current core's `CREDIT_ROUNDOFF_TOLERANCE`, so six awards of `1/6`
/// give full credit.
pub(crate) const CREDIT_ROUNDOFF: f64 = 1e-12;

/// A statistic of a column of numbers ([`Reduction::Statistic`]), as the
/// current core's `<summaryStatistics>` computes it: of the finite values
/// only, each but `Count` with no value over none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Statistic {
    /// The arithmetic mean.
    Mean,
    /// The sample standard deviation.
    Stdev,
    /// The sample variance (over one less than the count; NaN for one value).
    Variance,
    /// The standard error of the mean: the standard deviation over the
    /// square root of the count.
    Stderr,
    /// How many values there are: 0 for none.
    Count,
    /// The least.
    Minimum,
    /// The 25th percentile, interpolated between the values around it.
    Quartile1,
    /// The middle value, or the midpoint of the two middle ones.
    Median,
    /// The 75th percentile, interpolated.
    Quartile3,
    /// The greatest.
    Maximum,
    /// The greatest less the least.
    Range,
    /// The sum, left to right.
    Sum,
}

impl Statistic {
    /// Every statistic, in the order the current core lists them.
    pub const ALL: [Statistic; 12] = [
        Statistic::Mean,
        Statistic::Stdev,
        Statistic::Variance,
        Statistic::Stderr,
        Statistic::Count,
        Statistic::Minimum,
        Statistic::Quartile1,
        Statistic::Median,
        Statistic::Quartile3,
        Statistic::Maximum,
        Statistic::Range,
        Statistic::Sum,
    ];

    /// Its name, as `statisticsToDisplay` writes it (lower-cased).
    pub const fn name(self) -> &'static str {
        match self {
            Statistic::Mean => "mean",
            Statistic::Stdev => "stdev",
            Statistic::Variance => "variance",
            Statistic::Stderr => "stderr",
            Statistic::Count => "count",
            Statistic::Minimum => "minimum",
            Statistic::Quartile1 => "quartile1",
            Statistic::Median => "median",
            Statistic::Quartile3 => "quartile3",
            Statistic::Maximum => "maximum",
            Statistic::Range => "range",
            Statistic::Sum => "sum",
        }
    }

    /// Its value over `inp`, of the finite inputs only: the blank for
    /// none of them (#5706), but a count and a sum, which are 0.
    pub fn eval(self, inp: &[f64]) -> f64 {
        let mut xs: Vec<f64> = inp.iter().copied().filter(|v| v.is_finite()).collect();
        let n = xs.len();
        if self == Statistic::Count {
            return n as f64;
        }
        if n == 0 {
            return match self {
                Statistic::Sum => 0.0,
                _ => crate::program::MISSING,
            };
        }
        let sum = || xs.iter().fold(0.0, |a, &c| a + c);
        let variance = |xs: &[f64]| {
            // A sample's, which one value has none of (`variance.sample`,
            // #1862): NaN, as `<variance>`'s is.
            let mean = xs.iter().fold(0.0, |a, &c| a + c) / xs.len() as f64;
            let squares = xs.iter().fold(0.0, |a, &c| a + (c - mean) * (c - mean));
            squares / (xs.len() - 1) as f64
        };
        let least = |xs: &[f64]| xs.iter().copied().fold(f64::INFINITY, f64::min);
        let most = |xs: &[f64]| xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        match self {
            Statistic::Mean => sum() / n as f64,
            Statistic::Sum => sum(),
            Statistic::Variance => variance(&xs),
            Statistic::Stdev => variance(&xs).sqrt(),
            Statistic::Stderr => variance(&xs).sqrt() / (n as f64).sqrt(),
            Statistic::Minimum => least(&xs),
            Statistic::Maximum => most(&xs),
            Statistic::Range => most(&xs) - least(&xs),
            Statistic::Quartile1 | Statistic::Median | Statistic::Quartile3 => {
                xs.order_by(f64::total_cmp);
                match self {
                    Statistic::Quartile1 => quantile(&xs, 0.25),
                    Statistic::Quartile3 => quantile(&xs, 0.75),
                    _ => {
                        let m = n / 2;
                        if n % 2 == 1 {
                            xs[m]
                        } else {
                            // Summed first, exact for a normal double;
                            // halved apart only where the sum overflows.
                            let s = xs[m - 1] + xs[m];
                            if s.is_finite() {
                                s / 2.0
                            } else {
                                xs[m - 1] / 2.0 + xs[m] / 2.0
                            }
                        }
                    }
                }
            }
            Statistic::Count => unreachable!("counted above"),
        }
    }
}

/// The `p` quantile of sorted `xs`, interpolated linearly between the two
/// values around position `p (n - 1)`, as math.js's `quantileSeq` does.
pub(crate) fn quantile(xs: &[f64], p: f64) -> f64 {
    let index = p * (xs.len() - 1) as f64;
    let frac = index.fract();
    let k = index.floor() as usize;
    // Two equal values are that value, not a rounding error away from it.
    if frac == 0.0 || xs[k] == xs[k + 1] {
        xs[k]
    } else {
        xs[k] * (1.0 - frac) + xs[k + 1] * frac
    }
}

/// How numbers `a` and `b` compare as items of a list (LISTS-2.5): by value,
/// NaN, which has none, after every number and equal to another; None for a
/// blank, which equals nothing and has no place.
fn rank(a: f64, b: f64) -> Option<Ordering> {
    if is_missing(a) || is_missing(b) {
        return None;
    }
    Some(match (a.is_nan(), b.is_nan()) {
        (false, false) => a.partial_cmp(&b)?,
        (a, b) => a.cmp(&b),
    })
}

impl Reduction {
    /// Its value over `inp`, as the current core computes it.
    pub fn eval(self, inp: &[f64]) -> f64 {
        let n = inp.len() as f64;
        let bit = |b: bool| if b { 1.0 } else { 0.0 };
        // A connective's operands: a NaN is a missing one, passed over.
        let truths = || inp.iter().filter(|v| !v.is_nan()).map(|&v| v != 0.0);
        match self {
            Reduction::Sum => inp.iter().sum(),
            Reduction::Product => inp.iter().product(),
            Reduction::Mean => inp.iter().sum::<f64>() / n,
            Reduction::Median => {
                if inp.is_empty() || inp.iter().any(|v| v.is_nan()) {
                    return f64::NAN;
                }
                let mut v = inp.to_vec();
                v.order_by(f64::total_cmp);
                let m = v.len() / 2;
                if v.len() % 2 == 1 {
                    v[m]
                } else {
                    (v[m - 1] + v[m]) / 2.0
                }
            }
            Reduction::Variance => variance(inp),
            Reduction::StandardDeviation => variance(inp).sqrt(),
            Reduction::SumOfSquares => inp.iter().map(|x| x * x).sum(),
            Reduction::VarianceOfSums { root } => match *inp {
                [population, n, sum, squares] => {
                    let v = spread(population, n, sum, squares);
                    if root { v.sqrt() } else { v }
                }
                _ => f64::NAN,
            },
            Reduction::Min => inp.iter().fold(f64::INFINITY, |a, &c| {
                if a.is_nan() || c.is_nan() {
                    f64::NAN
                } else {
                    a.min(c)
                }
            }),
            Reduction::Max => inp.iter().fold(f64::NEG_INFINITY, |a, &c| {
                if a.is_nan() || c.is_nan() {
                    f64::NAN
                } else {
                    a.max(c)
                }
            }),
            Reduction::Mod => match *inp {
                [a, b] => crate::program::scalar::modulo(a, b),
                _ => f64::NAN,
            },
            Reduction::Gcd | Reduction::Lcm
                if !inp.iter().all(|v| v.is_finite() && v.fract() == 0.0) =>
            {
                f64::NAN
            }
            Reduction::Gcd => gcd(inp),
            Reduction::Lcm => {
                // As the current core: the product over the gcd of the
                // products of the others.
                let prod: f64 = inp.iter().product();
                let others: Vec<f64> = inp.iter().map(|v| prod / v).collect();
                (prod / gcd(&others)).abs()
            }
            Reduction::All => bit(truths().all(|t| t)),
            Reduction::Any => bit(truths().any(|t| t)),
            Reduction::Xor => bit(truths().filter(|&t| t).count() == 1),
            Reduction::Iff => {
                let mut it = truths();
                let first = it.next();
                bit(it.all(|t| Some(t) == first))
            }
            Reduction::Implies => {
                let v: Vec<bool> = truths().collect();
                bit(match v[..] {
                    [] => true,
                    [a] => !a,
                    [a, b] => !a || b,
                    _ => false,
                })
            }
            Reduction::ArgMin | Reduction::ArgMax => {
                if inp.is_empty() {
                    return 0.0;
                }
                let wanted = match self {
                    Reduction::ArgMin => Ordering::Less,
                    _ => Ordering::Greater,
                };
                let mut best: Option<usize> = None;
                for (k, &x) in inp.iter().enumerate() {
                    let better = match best {
                        None => !is_missing(x),
                        Some(b) => rank(x, inp[b]) == Some(wanted),
                    };
                    if better {
                        best = Some(k);
                    }
                }
                // Every one a blank: no position (argMin.blank-items).
                best.map_or(crate::program::MISSING, |k| (k + 1) as f64)
            }
            Reduction::IndexOf => match inp.split_first() {
                Some((&target, xs)) => xs
                    .iter()
                    // A NaN equals nothing, another NaN included (#4342).
                    .position(|&x| !x.is_nan() && rank(x, target) == Some(Ordering::Equal))
                    .map_or(0.0, |k| (k + 1) as f64),
                None => f64::NAN,
            },
            Reduction::SearchSorted { right, unsorted } => {
                let Some((&target, xs)) = inp.split_first() else {
                    return f64::NAN;
                };
                // A blank target has no place, nor has NaN among numbers, as
                // a symbol there has none (LISTS-2.12).
                if xs.is_empty()
                    || is_missing(target)
                    || target.is_nan() && !xs.iter().any(|x| x.is_nan() && !is_missing(*x))
                {
                    return 0.0;
                }
                let before = |x: f64| match rank(x, target) {
                    Some(Ordering::Less) => true,
                    Some(Ordering::Equal) => right,
                    _ => false,
                };
                if unsorted {
                    return (xs.iter().filter(|&&x| before(x)).count() + 1) as f64;
                }
                let ordered = xs
                    .iter()
                    .filter(|x| !is_missing(**x))
                    .collect::<Vec<_>>()
                    .windows(2)
                    .all(|w| rank(*w[0], *w[1]) != Some(Ordering::Greater));
                if !ordered {
                    return 0.0;
                }
                let mut index = 1;
                for (k, &x) in xs.iter().enumerate() {
                    if before(x) {
                        index = k + 2;
                    }
                }
                index as f64
            }
            Reduction::Statistic(stat) => stat.eval(inp),
            Reduction::TopSum { k } => {
                let (k, inp) = award_count(k, inp);
                let mut v: Vec<f64> = inp.iter().copied().filter(|x| !x.is_nan()).collect();
                v.order_by(|a, b| b.total_cmp(a));
                let sum: f64 = v.iter().take(usize::from(k)).sum();
                if sum > 1.0 - CREDIT_ROUNDOFF {
                    1.0
                } else {
                    sum
                }
            }
            Reduction::ParsonsCredit { needed } => parsons_credit(needed, inp),
            Reduction::PretzelCredit { circuit } => pretzel_credit(circuit, inp),
            Reduction::MatchingCredit { partial } => matching_credit(partial, inp),
            Reduction::MatchesShown => match *inp {
                [matched, shown, 1.0] => (mask(matched) & mask(shown)) as f64,
                _ => 0.0,
            },
            Reduction::CardSort { out } => super::card_sort::card_sort(out, inp),
            Reduction::AwardCredited { k, j } => {
                let (n, rest) = award_count(k, inp);
                match award_rank(n, j, rest) {
                    Some(true) => award_count(k, inp).1[usize::from(j)],
                    Some(false) => 0.0,
                    None => f64::NAN,
                }
            }
            Reduction::AwardUsed { k, j } => {
                let (n, rest) = award_count(k, inp);
                match award_rank(n, j, rest) {
                    Some(used) => f64::from(u8::from(used)),
                    None => f64::NAN,
                }
            }
            Reduction::Between => match *inp {
                [x, l1, l2, strict] => {
                    let strict = strict != 0.0 && !strict.is_nan();
                    let (lo, hi) = if l1 < l2 || (!strict && l1 == l2) {
                        (l1, l2)
                    } else if l2 < l1 {
                        (l2, l1)
                    } else {
                        return 0.0;
                    };
                    bit(if strict {
                        x > lo && x < hi
                    } else {
                        x >= lo && x <= hi
                    })
                }
                _ => f64::NAN,
            },
        }
    }
}

/// The variance of `inp[1..]` as the current core computes it: the sum of
/// squares less the squared sum over the count, over the count when
/// `inp[0]` holds (a population's), else over one less.
fn variance(inp: &[f64]) -> f64 {
    let Some((&population, xs)) = inp.split_first() else {
        return f64::NAN;
    };
    let n = xs.len() as f64;
    let (sum, squares) = xs.iter().fold((0.0, 0.0), |(s, q), &x| (s + x, q + x * x));
    spread(population, n, sum, squares)
}

/// The variance of `n` values of sum `sum` and sum of squares `squares`:
/// a population's when `population` holds, else a sample's.
fn spread(population: f64, n: f64, sum: f64, squares: f64) -> f64 {
    let spread = squares - sum * sum / n;
    if population != 0.0 && !population.is_nan() {
        spread / n
    } else {
        spread / (n - 1.0)
    }
}

/// The greatest common divisor of integers, by Euclid's algorithm as the
/// current core runs it: never negative, 0 when every input is 0. A NaN
/// (an lcm's `0 / 0`) ends a step as 0 does, as the current core's `!y`
/// does, so an lcm with a 0 is NaN, not a loop that never ends.
fn gcd(inp: &[f64]) -> f64 {
    inp.iter().fold(0.0, |mut x: f64, &v| {
        let mut y = v;
        while y != 0.0 && !y.is_nan() {
            (x, y) = (y, x % y);
        }
        x.abs()
    })
}

/// `x` wrapped periodically into the interval between `lo` and `hi`
/// (either order), as the current core's `<wrapNumberPeriodic>`: `lo` when
/// they are equal, NaN when `x` is not finite.
pub(super) fn wrap_periodic(x: f64, lo: f64, hi: f64) -> f64 {
    if !x.is_finite() || lo.is_nan() || hi.is_nan() {
        return f64::NAN;
    }
    if lo == hi {
        return lo;
    }
    let (lo, hi) = if lo > hi { (hi, lo) } else { (lo, hi) };
    lo + crate::program::scalar::modulo(x - lo, hi - lo)
}

/// How many values `from, from + step, ..., to` holds, as every sequence
/// counts them (CHOICES-2.5, the current core's `sequenceLengthOf`): the
/// count `(to - from) / step + 1` rounded down, except that one floating
/// point leaves just below a whole number is that number, within
/// `8 ε max(|from|, |to|) / |step|` (none when all three are whole
/// numbers), after `1e-14` of it is added: `from="1000" to="1000.3"
/// step="0.1"` has 4 values, `to="2.9999999999"` from 1 has 2. A whole
/// number, below 1 when the sequence is empty.
pub fn sequence_count(from: f64, step: f64, to: f64) -> f64 {
    let safe = |v: f64| v.fract() == 0.0 && v.abs() <= 9_007_199_254_740_991.0;
    let tolerance = if safe(from) && safe(to) && safe(step) {
        0.0
    } else {
        let t = 8.0 * f64::EPSILON * from.abs().max(to.abs()) / step.abs();
        if t.is_finite() { t } else { 0.0 }
    };
    let counted = ((to - from) / step + 1.0) * (1.0 + 1e-14);
    let length = counted.floor();
    let shortfall = length + 1.0 - counted;
    if shortfall < 0.5 && shortfall <= tolerance {
        length + 1.0
    } else {
        length
    }
}

/// The fewest values `from, from + step, ..., to` holds for parameters in
/// the ranges: at a corner of their box, where it is least; NaN-free, and
/// below 1 when a step may be 0 or a range is ⊤.
pub fn fewest_in_sequence(from: Range, step: Range, to: Range) -> f64 {
    let (Range::Span(f0, f1), Range::Span(s0, s1), Range::Span(t0, t1)) = (from, step, to) else {
        return f64::NEG_INFINITY;
    };
    if s0 <= 0.0 && s1 >= 0.0 {
        return f64::NEG_INFINITY;
    }
    let mut fewest = f64::INFINITY;
    for f in [f0, f1] {
        for s in [s0, s1] {
            for t in [t0, t1] {
                let n = sequence_count(f, s, t);
                fewest = fewest.min(if n.is_nan() { f64::NEG_INFINITY } else { n });
            }
        }
    }
    fewest
}

/// The position (0-based) of `x` in `from, from + step, ...` of `count`
/// values, when it is one of them.
pub fn sequence_index(from: f64, step: f64, count: f64, x: f64) -> Option<u64> {
    let k = (x - from) / step;
    let r = k.round();
    ((k - r).abs() <= 1e-10 * r.abs().max(1.0) && r >= 0.0 && r < count).then_some(r as u64)
}

/// A draw that names its picks rather than drawing them: what a
/// document's variant decides (ADR 0085). `digits`, each below `base`, are
/// the picks in order (a selection's positions in its sequence, from 0; a
/// shuffle's order, from 0); the draw is below 0, `-(1 + digits in base
/// `base`, least first)`, which no draw in `[0, 1)` is.
pub(crate) fn forced_draw(digits: &[u64], base: u64) -> f64 {
    let base = base.max(1);
    let code = digits
        .iter()
        .rev()
        .fold(0u64, |a, &d| a.saturating_mul(base).saturating_add(d));
    -(1.0 + code as f64)
}

/// The `n` picks a [`forced_draw`] names, each below `base`; None for a
/// draw in `[0, 1)`.
fn forced_picks(draw: f64, n: usize, base: u64) -> Option<Vec<u64>> {
    if draw.is_nan() || draw >= 0.0 || base == 0 {
        return None;
    }
    let mut code = (-draw - 1.0) as u64;
    Some(
        (0..n)
            .map(|_| {
                let d = code % base;
                code /= base;
                d
            })
            .collect(),
    )
}

/// The value a draw in `[0, 1)` picks from `from, from + step, ..., to`
/// less `excludes`; NaN when there is none. A forced draw names the
/// position it picks.
fn sequence_pick(draw: f64, from: f64, step: f64, to: f64, excludes: &[f64]) -> f64 {
    if step == 0.0 || [draw, from, step, to].iter().any(|v| !v.is_finite()) {
        return f64::NAN;
    }
    let count = sequence_count(from, step, to);
    if count < 1.0 {
        return f64::NAN;
    }
    if let Some(k) = forced_picks(draw, 1, count as u64) {
        return sequence_value_at(from, step, to, count, k[0]);
    }
    let mut out: Vec<u64> = excludes
        .iter()
        .filter_map(|&x| sequence_index(from, step, count, x))
        .collect();
    out.order();
    out.dedup();
    let left = count - out.len() as f64;
    if left < 1.0 {
        return f64::NAN;
    }
    // The draw's position among the values left, then past the excluded
    // ones at or before it.
    let mut k = ((draw * left) as u64).min(left as u64 - 1);
    for &x in &out {
        if x <= k {
            k += 1;
        }
    }
    sequence_value_at(from, step, to, count, k)
}

/// The `i`-th number in `[0, 1)` of the stream a draw seeds: the draw
/// itself, then splitmix64 over its bits, so one draw (a scope constant,
/// ADR 0037) gives as many independent numbers as an instruction needs.
pub(crate) fn draw_stream(draw: f64, i: usize) -> f64 {
    if i == 0 {
        return draw;
    }
    let seed = (draw * (1u64 << 53) as f64) as u64;
    let mut z = seed
        .wrapping_add((i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// `n` positions among `count` (0-based), less the `excluded` ones (sorted,
/// no repeats, each below `count`), drawn from the stream `draw` seeds:
/// with `replace`, any position left each time; without, no position
/// twice. None when too few positions are left; with nothing excluded, the
/// first is the draw scaled by the count, as [`VecOp::SequencePick`]'s.
fn pick_positions(
    draw: f64,
    count: u64,
    excluded: &[u64],
    n: usize,
    replace: bool,
) -> Option<Vec<u64>> {
    let left = count.checked_sub(excluded.len() as u64)?;
    // A forced draw made for other picks (a copy that selects more than
    // the draw it shares was made for) names a position twice: drawn
    // instead.
    if let Some(picks) = forced_picks(draw, n, count)
        && (replace
            || picks
                .iter()
                .enumerate()
                .all(|(i, p)| !picks[..i].contains(p)))
    {
        return Some(picks);
    }
    // A forced draw drawn from: a number in [0, 1) its code gives.
    let draw = if draw < 0.0 {
        ((-draw) * 0.618_033_988_749_894_9).fract()
    } else {
        draw
    };
    let mut blocked = excluded.to_vec();
    let mut picks = Vec::with_capacity(n);
    for i in 0..n {
        let avail = if replace {
            left
        } else {
            left.checked_sub(i as u64)?
        };
        if avail == 0 {
            return None;
        }
        let mut k = ((draw_stream(draw, i) * avail as f64) as u64).min(avail - 1);
        // Past the blocked positions at or before it, in order.
        for &x in &blocked {
            if x <= k {
                k += 1;
            }
        }
        picks.push(k);
        if !replace {
            let at = blocked.partition_point(|&x| x < k);
            blocked.insert(at, k);
        }
    }
    Some(picks)
}

/// The most a `<selectPrimeNumbers>` may draw below, and the widest range
/// it may draw from: what one sieve of a range holds.
pub const MAX_PRIME: f64 = 1e12;
/// The widest range of primes a draw sieves (see [`MAX_PRIME`]).
pub const MAX_PRIME_SPAN: f64 = 1e6;

/// The primes from `from` to `to`, in order; None when the range is not
/// finite, reaches past [`MAX_PRIME`] or is wider than [`MAX_PRIME_SPAN`].
pub fn primes_between(from: f64, to: f64) -> Option<Vec<u64>> {
    if !from.is_finite() || !to.is_finite() {
        return None;
    }
    let (lo, hi) = (from.ceil().max(2.0), to.floor());
    if hi < lo {
        return Some(Vec::new());
    }
    if hi > MAX_PRIME || hi - lo > MAX_PRIME_SPAN {
        return None;
    }
    let (lo, hi) = (lo as u64, hi as u64);
    // The primes up to the root, then those marking off the range.
    let root = (hi as f64).sqrt() as u64 + 1;
    let mut small = vec![true; root as usize + 1];
    let mut seg = vec![true; (hi - lo + 1) as usize];
    for p in 2..=root {
        if !small[p as usize] {
            continue;
        }
        let mut m = p * p;
        while m <= root {
            small[m as usize] = false;
            m += p;
        }
        let mut m = (p * p).max(lo.div_ceil(p) * p);
        while m <= hi {
            seg[(m - lo) as usize] = false;
            m += p;
        }
    }
    Some(
        seg.iter()
            .enumerate()
            .filter(|&(_, &prime)| prime)
            .map(|(k, _)| lo + k as u64)
            .collect(),
    )
}

/// The standard normal quantile of `p` in `(0, 1)` (Acklam's rational
/// approximation, with one step of Halley's method).
pub(super) fn normal_quantile(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    let tail = |q: f64| {
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    let x = if p < 0.02425 {
        tail((-2.0 * fmath::ln(p)).sqrt())
    } else if p > 1.0 - 0.02425 {
        -tail((-2.0 * fmath::ln(1.0 - p)).sqrt())
    } else {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    };
    // One Halley step against the normal distribution function.
    let e = 0.5 * erfc(-x / std::f64::consts::SQRT_2) - p;
    let u = e * (2.0 * std::f64::consts::PI).sqrt() * fmath::exp(x * x / 2.0);
    x - u / (1.0 + x * u / 2.0)
}

/// The complementary error function (Numerical Recipes' `erfcc`, to about
/// 1e-7, which the Halley step in [`normal_quantile`] refines past).
fn erfc(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let r = t * fmath::exp(
        -z * z - 1.265_512_23
            + t * (1.000_023_68
                + t * (0.374_091_96
                    + t * (0.096_784_18
                        + t * (-0.186_288_06
                            + t * (0.278_868_07
                                + t * (-1.135_203_98
                                    + t * (1.488_515_87
                                        + t * (-0.822_152_23 + t * 0.170_872_77)))))))),
    );
    if x >= 0.0 { r } else { 2.0 - r }
}

/// `values` in `order`, a NaN last whichever way.
fn sort_values(values: &mut [f64], order: Order) {
    match order {
        Order::Unsorted => {}
        Order::Increasing => {
            values.order_by(|a, b| a.is_nan().cmp(&b.is_nan()).then(a.total_cmp(b)))
        }
        Order::Decreasing => {
            values.order_by(|a, b| a.is_nan().cmp(&b.is_nan()).then(b.total_cmp(a)))
        }
    }
}

/// What a [`VecOp::Scan`] gives of `inp`, into `out`. A blank makes a
/// running value a blank from there on (VALUES-2.3, #5709), and a NaN a
/// running minimum or maximum NaN, as `Math.min` does.
fn scan(op: Scan, inp: &[f64], out: &mut [f64]) {
    if op == Scan::Differences {
        for (k, w) in inp.windows(2).enumerate() {
            out[k] = w[1] - w[0];
        }
        return;
    }
    let mut running = f64::NAN;
    for (k, &x) in inp.iter().enumerate() {
        running = if k == 0 {
            x
        } else {
            match op {
                Scan::Sum => running + x,
                Scan::Product => running * x,
                _ if is_blank_number(running) || is_blank_number(x) => MISSING,
                Scan::Min if running.is_nan() || x.is_nan() => f64::NAN,
                Scan::Max if running.is_nan() || x.is_nan() => f64::NAN,
                Scan::Min => running.min(x),
                Scan::Max => running.max(x),
                Scan::Differences => unreachable!("taken above"),
            }
        };
        out[k] = running;
    }
}

/// How many of `values` fall in each bin between the cut points `cuts`,
/// into `out` (one per bin), as the current core's `countValuesInBins`
/// (`utils/binning.ts`) counts: a bin `[a, b)`, the last closed at its
/// upper cut point, or `(a, b]` when `right`, the first closed at its
/// lower one; a value that is no number (NaN, the missing value) in no
/// bin. Cut points that do not ascend, one below the one before it or no
/// number, describe no bins: every count the missing value.
fn bin_counts(cuts: &[f64], values: &[f64], right: bool, out: &mut [f64]) {
    if cuts.iter().any(|c| c.is_nan()) || !cuts.windows(2).all(|w| w[1] >= w[0]) {
        out.fill(crate::program::MISSING);
        return;
    }
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| !v.is_nan()).collect();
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

/// `values` permuted by the stream `draw` seeds (Fisher and Yates), into
/// `out`.
fn shuffle(draw: f64, values: &[f64], out: &mut [f64]) {
    out.copy_from_slice(values);
    if !draw.is_finite() {
        out.fill(f64::NAN);
        return;
    }
    // The order a document's variant names (ADR 0085).
    if let Some(order) = forced_picks(draw, values.len(), values.len() as u64) {
        for (o, &k) in out.iter_mut().zip(&order) {
            *o = values[k as usize];
        }
        return;
    }
    for i in (1..out.len()).rev() {
        let j = ((draw_stream(draw, out.len() - 1 - i) * (i + 1) as f64) as usize).min(i);
        out.swap(i, j);
    }
}

/// What a draw or a distribution's moment that cannot be is: the blank,
/// not NaN (DIAGNOSTICS-2.5; #3938).
fn blank_nan(out: &mut [f64]) {
    for o in out.iter_mut().filter(|o| o.is_nan()) {
        *o = crate::program::MISSING;
    }
}

/// The values of `runs`, three numbers each: the first value, the step and
/// how many ([`Dist::Sequence`]'s `runs`).
pub fn run_values(runs: &[f64]) -> impl Iterator<Item = f64> {
    runs.chunks_exact(3).flat_map(|run| {
        let (from, step, count) = (run[0], run[1], run[2]);
        (0..count.max(0.0) as u64).map(move |k| from + step * k as f64)
    })
}

/// What a [`VecOp::Draws`] gives, into `out`: one value per output, every
/// one NaN when the distribution cannot give them.
fn draws(dist: Dist, draw: f64, params: &[f64], excludes: &[f64], combos: &[f64], out: &mut [f64]) {
    let n = out.len();
    // A normal mixture's parameters are checked as its own; a missing
    // hypergeometric parameter is no value, as any other's.
    if !draw.is_finite() || params.iter().any(|v| !v.is_finite()) {
        out.fill(f64::NAN);
        return;
    }
    match dist {
        Dist::MultivariateHypergeometric => {
            multivariate_hypergeometric(draw, params[0], excludes, out);
        }
        Dist::Uniform => {
            let (from, to) = (params[0], params[1]);
            for (i, o) in out.iter_mut().enumerate() {
                *o = from + draw_stream(draw, i) * (to - from);
            }
        }
        Dist::Gaussian => {
            let (mean, sd) = (params[0], params[1]);
            if sd < 0.0 {
                out.fill(f64::NAN);
                return;
            }
            let scale = (1u64 << 53) as f64;
            for (i, o) in out.iter_mut().enumerate() {
                // Off 0, which has no quantile.
                let u = (draw_stream(draw, i) * scale + 0.5) / scale;
                *o = mean + sd * normal_quantile(u);
            }
        }
        Dist::LogNormal => super::dists::lognormal(draw, params[0], params[1], out),
        Dist::NormalMixture { k } => super::dists::normal_mixture(draw, params, k as usize, out),
        Dist::Hypergeometric => {
            super::dists::hypergeometric(draw, params[0], params[1], params[2], out);
        }
        Dist::Binomial => super::dists::binomial(draw, params[0], params[1], out),
        Dist::Poisson => super::dists::poisson(draw, params[0], out),
        Dist::Sequence {
            replace,
            order,
            avoid,
            runs,
        } => {
            let (from, step, to) = (params[0], params[1], params[2]);
            let of_runs: Vec<f64> = match runs {
                true => run_values(excludes).collect(),
                false => Vec::new(),
            };
            let excludes = if runs { &of_runs[..] } else { excludes };
            let count = sequence_count(from, step, to);
            let valid = step != 0.0 && count >= 1.0 && count < u64::MAX as f64;
            let mut excluded: Vec<u64> = if valid {
                excludes
                    .iter()
                    .filter_map(|&x| sequence_index(from, step, count, x))
                    .collect()
            } else {
                Vec::new()
            };
            excluded.order();
            excluded.dedup();
            let pick = |draw: f64| {
                let picks = pick_positions(draw, count as u64, &excluded, n, replace)?;
                Some(
                    picks
                        .into_iter()
                        .map(|k| sequence_value_at(from, step, to, count, k))
                        .collect(),
                )
            };
            // The values left to draw, where few enough to search.
            let left = || {
                let avail = (count as u64).checked_sub(excluded.len() as u64)?;
                (avail <= super::dists::MAX_LEFT).then(|| {
                    let values = (0..count as u64)
                        .filter(|k| excluded.binary_search(k).is_err())
                        .map(|k| sequence_value_at(from, step, to, count, k))
                        .collect();
                    (values, replace)
                })
            };
            avoiding(valid, draw, avoid, combos, pick, left, order, out);
        }
        Dist::Primes {
            replace,
            order,
            avoid,
        } => {
            let primes = primes_between(params[0], params[1]);
            let mut excluded: Vec<u64> = match &primes {
                Some(primes) => excludes
                    .iter()
                    .filter(|x| x.fract() == 0.0 && **x >= 0.0)
                    .filter_map(|&x| primes.binary_search(&(x as u64)).ok())
                    .map(|k| k as u64)
                    .collect(),
                None => Vec::new(),
            };
            excluded.order();
            excluded.dedup();
            let valid = primes.is_some();
            let primes = primes.unwrap_or_default();
            let pick = |draw: f64| {
                let picks = pick_positions(draw, primes.len() as u64, &excluded, n, replace)?;
                Some(
                    picks
                        .into_iter()
                        .map(|k| primes[k as usize] as f64)
                        .collect(),
                )
            };
            let left = || {
                let values: Vec<f64> = (0..primes.len() as u64)
                    .filter(|k| excluded.binary_search(k).is_err())
                    .map(|k| primes[k as usize] as f64)
                    .collect();
                Some((values, replace))
            };
            avoiding(valid, draw, avoid, combos, pick, left, order, out);
        }
    }
}

/// How many times values drawn together are drawn again until they avoid
/// what they must, as the current core's 200 chances.
const AVOID_TRIES: usize = 200;

/// The values `pick` draws from the stream `draw` seeds, drawn again from
/// streams of their own until they avoid what `avoid` says (`combos` the
/// excluded combinations), then put in `order`, into `out`; NaN when the
/// distribution is no distribution (`valid` false), `pick` finds too few
/// values, or no draw avoids it. Without anything to avoid the first draw
/// is the values, as it always was.
#[allow(clippy::too_many_arguments)]
fn avoiding(
    valid: bool,
    draw: f64,
    avoid: Avoid,
    combos: &[f64],
    pick: impl Fn(f64) -> Option<Vec<f64>>,
    left: impl Fn() -> Option<(Vec<f64>, bool)>,
    order: Order,
    out: &mut [f64],
) {
    out.fill(f64::NAN);
    if !valid {
        return;
    }
    let tries = if avoid == Avoid::Nothing {
        1
    } else {
        AVOID_TRIES
    };
    for t in 0..tries {
        // Each try past the first from a stream of its own, seeded far
        // past any number of the draw's own stream a pick reads.
        let d = if t == 0 {
            draw
        } else {
            draw_stream(draw, AVOID_STREAM + t)
        };
        let Some(values) = pick(d) else {
            return;
        };
        let avoided = match avoid {
            Avoid::Nothing => true,
            Avoid::Factor => super::dists::gcd(&values) == 1.0,
            Avoid::Combinations { .. } => !super::dists::matches_combination(&values, combos),
        };
        if avoided {
            out.copy_from_slice(&values);
            sort_values(out, order);
            return;
        }
    }
    // None of the tries avoids the combinations: one of the draws that
    // do, picked from the draw, where they are few enough to search, so a
    // selection never fails by chance (CHOICES-2.4, #4636).
    if let Avoid::Combinations { .. } = avoid
        && let Some((values, replace)) = left()
        && let Some((_, Some(found))) =
            super::dists::draw_avoiding(&values, out.len(), replace, combos, |count| {
                (draw_stream(draw, AVOID_STREAM + tries) * count as f64) as u64
            })
    {
        out.copy_from_slice(&found);
        sort_values(out, order);
        return;
    }
    // Nor is one coprime, where few values are coprime with the rest (1
    // among many even numbers): a draw with one of its values replaced by
    // one that makes it so (CHOICES-2.5, #5447).
    if avoid == Avoid::Factor
        && let Some((values, replace)) = left()
    {
        for t in 1..=tries {
            let at = |k: usize| draw_stream(draw, AVOID_STREAM + tries + 3 * t + k);
            let Some(mut found) = pick(at(0)) else {
                return;
            };
            let place = (at(1) * found.len() as f64) as usize;
            let from = (at(2) * values.len() as f64) as usize;
            if super::dists::make_coprime(&mut found, place, &values, from, replace) {
                out.copy_from_slice(&found);
                sort_values(out, order);
                return;
            }
        }
    }
}

/// Where in a draw's stream the seeds of the tries [`avoiding`] makes
/// past the first start.
const AVOID_STREAM: usize = 1 << 20;

/// Whether `draws` items drawn from a population of the sizes in `sizes`
/// describe a multivariate hypergeometric the current core draws from:
/// whole numbers, no more draws than items, a total it counts exactly and
/// a draw it makes promptly.
fn multivariate_hypergeometric_valid(draws: f64, sizes: &[f64]) -> bool {
    let whole = |v: f64| v.is_finite() && v >= 0.0 && v.fract() == 0.0;
    let total: f64 = sizes.iter().sum();
    sizes.iter().all(|&v| whole(v))
        && whole(draws)
        && draws <= total
        && total <= (1u64 << 53) as f64
        && draws.min(total - draws) <= MAX_HYPERGEOMETRIC_DRAWS
}

/// Each category's mean, then each one's variance, into `out`, of how
/// many of `draws` items drawn without replacement from a population of
/// the sizes in `sizes` are of it, as the current core's
/// `<sampleMultivariateRandomNumber>` reports them (ADR 0086): `n K / N`
/// and `n p (1 - p) (N - n) / (N - 1)`, 0 for a population too small to
/// divide by; NaN throughout where the parameters describe none.
fn multivariate_hypergeometric_moments(draws: f64, sizes: &[f64], out: &mut [f64]) {
    let k = sizes.len();
    if !multivariate_hypergeometric_valid(draws, sizes) {
        out.fill(f64::NAN);
        return;
    }
    let total: f64 = sizes.iter().sum();
    for (i, &size) in sizes.iter().enumerate() {
        out[i] = if total > 0.0 {
            draws * size / total
        } else {
            0.0
        };
        out[k + i] = if total > 1.0 {
            let p = size / total;
            draws * p * (1.0 - p) * (total - draws) / (total - 1.0)
        } else {
            0.0
        };
    }
}

/// What a [`VecOp::Moments`] gives, into `out`: the mean, the variance
/// and the standard deviation of the distribution `dist` with
/// parameters `params`, less `excludes` for a sequence, as the current
/// core's samplers report them (a whole distribution's, not a sample's);
/// NaN where the parameters describe none, and for primes.
fn moments(dist: Dist, params: &[f64], excludes: &[f64], out: &mut [f64]) {
    let (mean, variance) = if params.iter().any(|v| !v.is_finite()) {
        (f64::NAN, f64::NAN)
    } else {
        match dist {
            Dist::Uniform => {
                let (from, to) = (params[0], params[1]);
                ((from + to) / 2.0, (to - from) * (to - from) / 12.0)
            }
            Dist::Gaussian => {
                let (mean, sd) = (params[0], params[1]);
                if sd >= 0.0 {
                    (mean, sd * sd)
                } else {
                    (f64::NAN, f64::NAN)
                }
            }
            Dist::Sequence { .. } => sequence_moments(params[0], params[1], params[2], excludes),
            Dist::Primes { .. } | Dist::MultivariateHypergeometric => (f64::NAN, f64::NAN),
            Dist::LogNormal => super::dists::lognormal_moments(params[0], params[1]),
            Dist::NormalMixture { k } => super::dists::normal_mixture_moments(params, k as usize),
            Dist::Hypergeometric => {
                super::dists::hypergeometric_moments(params[0], params[1], params[2])
            }
            Dist::Binomial => super::dists::binomial_moments(params[0], params[1]),
            Dist::Poisson => super::dists::poisson_moments(params[0]),
        }
    };
    out[0] = mean;
    out[1] = variance;
    out[2] = variance.sqrt();
}

/// The mean and variance of `from, from + step, ..., to` less `excludes`,
/// every value equally likely: in closed form over the whole sequence,
/// less each value it excludes (once, however often it is excluded).
fn sequence_moments(from: f64, step: f64, to: f64, excludes: &[f64]) -> (f64, f64) {
    let count = sequence_count(from, step, to);
    if step == 0.0 || count.is_nan() || count < 1.0 || count >= u64::MAX as f64 {
        return (f64::NAN, f64::NAN);
    }
    let mut excluded: Vec<u64> = excludes
        .iter()
        .filter_map(|&x| sequence_index(from, step, count, x))
        .collect();
    excluded.order();
    excluded.dedup();
    let left = count - excluded.len() as f64;
    if left < 1.0 {
        return (f64::NAN, f64::NAN);
    }
    if excluded.is_empty() {
        let mean = from + step * (count - 1.0) / 2.0;
        return (mean, (count * count - 1.0) * step * step / 12.0);
    }
    // About the sequence's own middle, so a sequence far from 0 keeps its
    // precision: the values are `mid + step * d`, `d` from `-(count - 1) /
    // 2` to `(count - 1) / 2`.
    let mid = from + step * (count - 1.0) / 2.0;
    let (mut s1, mut s2) = (0.0, (count * count - 1.0) * count / 12.0);
    for &k in &excluded {
        let d = k as f64 - (count - 1.0) / 2.0;
        s1 -= d;
        s2 -= d * d;
    }
    let mean_d = s1 / left;
    (
        mid + step * mean_d,
        step * step * (s2 / left - mean_d * mean_d),
    )
}

/// Most inputs a vector operator reads.
pub use crate::limits::MAX_VEC_IN;

/// `x` held between `lo` and `hi`; NaN if any is NaN (unlike `f64::clamp`,
/// which panics on bounds out of order).
/// The least interval holding the domains `ds` (four cells each), leaving
/// out a domain with an endpoint that is no number; the whole line, open at
/// both ends, when none is left. An end shared by several is closed when
/// any of them closes it, as the current core's `<piecewiseFunction>`
/// finds its domain.
fn domain_hull(ds: &[f64]) -> [f64; 4] {
    let mut hull: Option<[f64; 4]> = None;
    for d in ds.as_chunks::<4>().0 {
        if d[0].is_nan() || d[1].is_nan() {
            continue;
        }
        let h = hull.get_or_insert([d[0], d[1], d[2], d[3]]);
        if d[0] < h[0] {
            (h[0], h[2]) = (d[0], d[2]);
        } else if d[0] == h[0] && d[2] != 0.0 {
            h[2] = 1.0;
        }
        if d[1] > h[1] {
            (h[1], h[3]) = (d[1], d[3]);
        } else if d[1] == h[1] && d[3] != 0.0 {
            h[3] = 1.0;
        }
    }
    hull.unwrap_or([f64::NEG_INFINITY, f64::INFINITY, 0.0, 0.0])
}

/// How far inside an open end of a domain [`VecOp::IntoDomain`] holds a
/// value: a millionth of the end's size, at least a millionth, and no more
/// than half the domain's width.
fn open_step(end: f64, width: f64) -> f64 {
    let step = 1e-6 * end.abs().max(1.0);
    if width.is_finite() {
        step.min(width / 2.0)
    } else {
        step
    }
}

/// `x` held in the domain `d` (lower, upper, lower closed, upper closed):
/// past an end it stops there when the end is closed, an [`open_step`]
/// inside it when open. An endpoint that is no number is no bound.
pub(crate) fn into_domain(x: f64, d: &[f64]) -> f64 {
    let (lo, hi, lo_closed, hi_closed) = (d[0], d[1], d[2], d[3]);
    if x.is_nan() {
        return x;
    }
    let width = hi - lo;
    if !lo.is_nan() && lo.is_finite() && (x < lo || (x == lo && lo_closed == 0.0)) {
        return if lo_closed != 0.0 {
            lo
        } else {
            lo + open_step(lo, width)
        };
    }
    if !hi.is_nan() && hi.is_finite() && (x > hi || (x == hi && hi_closed == 0.0)) {
        return if hi_closed != 0.0 {
            hi
        } else {
            hi - open_step(hi, width)
        };
    }
    x
}

/// `x` held between `lo` and `hi`; NaN when any is NaN.
fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    super::scalar::nan_min(super::scalar::nan_max(x, lo), hi)
}

/// The input position of the active branch of a `Choose` over `n`
/// branches, from its choice cell's value rounded to an integer (NAMES-1.3,
/// decided over ADR 0041 §3 on #2880: `$l[$i]` with `i` = 2.4 reads entry
/// 2): one from 1 to `n`. Any other value chooses none.
fn active_branch(choice: f64, n: u8) -> Option<usize> {
    let k = choice.round();
    (k >= 1.0 && k <= n as f64).then_some(k as usize)
}

impl VecOp {
    /// How many input cells it reads.
    pub const fn n_in(&self) -> usize {
        match *self {
            VecOp::Shape { n, opts } => 2 * n as usize + 3 + opts.counted as usize,
            VecOp::CircleCenterPoint => 4,
            VecOp::Magnitude => 1 + MAGNITUDE_DIMS,
            VecOp::CirclePoints { n } => 2 * n as usize,
            VecOp::CircleTwoPointsRadius => 5,
            VecOp::PolarSlope => 4,
            VecOp::PolarDirection { .. } => 5,
            VecOp::LinePointsFromCoeffs => 3,
            VecOp::ProjectCircle => 5,
            VecOp::ProjectLine => 6,
            VecOp::First { n } => n as usize,
            VecOp::Choose { n } | VecOp::ChooseY { n } => n as usize + 1,
            VecOp::Follow => 3,
            VecOp::WeightedMean { n } => 2 * n as usize,
            VecOp::Clamp => 3,
            VecOp::Centroid { n } => 2 * n as usize,
            VecOp::SequencePick { n_exclude } => 4 + n_exclude as usize,
            VecOp::Reduce { n, .. } => n as usize,
            VecOp::Wrap => 3,
            VecOp::Pair { dim, .. } => 2 * dim as usize,
            VecOp::RegularFrame { .. } => 5,
            VecOp::RegularVertex => 6,
            VecOp::RegularSizes | VecOp::RegularRadius { .. } => 2,
            VecOp::BezierControl { .. } => 16,
            VecOp::BezierCoordinate { .. } => 11,
            VecOp::Extent | VecOp::Span => 2,
            VecOp::AngleAt { .. } => 6,
            VecOp::PolygonMeasures { n, .. } => 2 * n as usize,
            VecOp::Turn => 5,
            VecOp::Attract | VecOp::HeldIn => 5,
            VecOp::SegmentPolar { .. } | VecOp::SegmentMirror => 5,
            VecOp::SegmentMeasures => 4,
            VecOp::Scan { n, .. } | VecOp::Sort { n, .. } => n as usize,
            VecOp::ChosenPlaces { n } => n as usize,
            VecOp::Shuffle { n } => n as usize + 1,
            VecOp::Draws {
                dist,
                n,
                n_exclude,
                counted,
            } => 1 + dist.n_params() + n_exclude as usize + dist.n_avoid(n) + counted as usize,
            VecOp::Moments { dist, n_exclude } => dist.n_params() + n_exclude as usize,
            VecOp::BestFitLine { n } => 2 * n as usize,
            VecOp::Intersect { a, b } => a.n_in() + b.n_in(),
            VecOp::Parabola {
                through: 0,
                vertex: false,
            } => 3,
            VecOp::Parabola { through, vertex } => 1 + 2 * vertex as usize + 2 * through as usize,
            VecOp::IntoDomain => 5,
            VecOp::DomainRange => 4,
            VecOp::DomainHull { n } => 4 * n as usize,
            VecOp::SequenceParams { given } => (given & 0xF).count_ones() as usize,
            VecOp::SequenceCount { n_exclude } => 3 + n_exclude as usize,
            VecOp::SequenceEntry { n_exclude } => 4 + n_exclude as usize,
            VecOp::SequenceWritten => 6,
            VecOp::BinCounts {
                edges,
                values,
                counted,
                ..
            } => edges as usize + values as usize + counted as usize,
            VecOp::Constrain { n_in, .. } => n_in as usize,
        }
    }

    /// The input positions its inverse may write, as a mask (the table's
    /// last column).
    pub fn writes(&self) -> u64 {
        let first = |k: usize| if k >= 64 { u64::MAX } else { (1u64 << k) - 1 };
        match *self {
            VecOp::Shape { n, .. } => first(2 * n as usize),
            VecOp::CircleCenterPoint | VecOp::CircleTwoPointsRadius => first(4),
            VecOp::CirclePoints { n } => first(2 * n as usize),
            VecOp::Magnitude => first(1 + MAGNITUDE_DIMS) & !1,
            VecOp::PolarSlope => 0b1100,
            VecOp::PolarDirection { .. } => 0b11100,
            VecOp::LinePointsFromCoeffs => 0b111,
            VecOp::ProjectCircle | VecOp::ProjectLine | VecOp::Attract | VecOp::HeldIn => 0b11,
            VecOp::Constrain { axis, .. } => match axis {
                1 => 0b01,
                2 => 0b10,
                _ => 0b11,
            },
            VecOp::SegmentPolar { .. } | VecOp::SegmentMirror | VecOp::SegmentMeasures => first(4),
            VecOp::First { .. }
            | VecOp::WeightedMean { .. }
            | VecOp::SequencePick { .. }
            | VecOp::Reduce { .. }
            | VecOp::Scan { .. }
            | VecOp::Sort { .. }
            | VecOp::Shuffle { .. }
            | VecOp::Draws { .. }
            | VecOp::Moments { .. } => 0,
            VecOp::ChosenPlaces { n } => first(n as usize),
            VecOp::Choose { n } | VecOp::ChooseY { n } => first(n as usize + 1) & !1,
            // The flag and the held value; never the source.
            VecOp::Follow => 0b101,
            VecOp::Clamp | VecOp::Wrap => 1,
            VecOp::SequenceWritten => 0b1110,
            VecOp::Centroid { n } => first(2 * n as usize),
            VecOp::Pair { dim, .. } => first(2 * dim as usize),
            VecOp::RegularFrame { .. } => first(4),
            VecOp::RegularVertex => 0b1100,
            VecOp::RegularSizes | VecOp::RegularRadius { .. } => 1,
            VecOp::BezierControl { .. } => 0xff00,
            VecOp::BezierCoordinate { .. } => 0b111 << 8,
            VecOp::Extent | VecOp::Span => first(2),
            VecOp::AngleAt { .. }
            | VecOp::PolygonMeasures { .. }
            | VecOp::Turn
            | VecOp::BestFitLine { .. }
            | VecOp::Intersect { .. } => 0,
            VecOp::Parabola { .. } => first(self.n_in()),
            VecOp::IntoDomain => 1,
            VecOp::DomainRange | VecOp::DomainHull { .. } => 0,
            VecOp::SequenceParams { .. }
            | VecOp::SequenceCount { .. }
            | VecOp::SequenceEntry { .. }
            | VecOp::BinCounts { .. } => 0,
        }
    }

    /// The input positions output `k` reads, as a mask: bit `i` for input
    /// `i`; every input for an operator that says no more. The refuse
    /// analysis (`program/refuse.rs`) counts paths through it by output,
    /// so a request on outputs that do not read an input reaches that
    /// input along no path (a vector's tail does not read its
    /// displacement, ADR 0107).
    pub fn output_reads(&self, k: usize) -> u64 {
        match *self {
            VecOp::Pair { by, dim } => {
                let d = dim as usize;
                let (j, b) = (k % d, k >= d);
                let (p, q) = (1u64 << j, 1u64 << (d + j));
                match (by, b) {
                    (
                        PairBy::Offset
                        | PairBy::Mirror
                        | PairBy::Points
                        | PairBy::Corner
                        | PairBy::CornerMirror
                        | PairBy::Square,
                        false,
                    ) => p,
                    (PairBy::Back, true) => p,
                    (PairBy::Points, true) => q,
                    _ => p | q,
                }
            }
            // A request lands on P as asked, whatever its attraction: Q,
            // computed from P (a point held in a region, as
            // `region_between_curves.rs` plans it), is no second path.
            VecOp::Attract | VecOp::HeldIn => 0b11,
            _ => u64::MAX,
        }
    }

    /// A range holding every value its first output can take from inputs
    /// in `inputs` (ADR 0037, `program/range.rs`): ⊤ for an operator with
    /// no rule. `First` is a position or 0; `Choose` the branch its one
    /// known choice chooses, ⊤ when it may choose none (NaN); `Clamp`
    /// its input held between its bounds.
    pub fn range(&self, inputs: &[Range]) -> Range {
        match *self {
            VecOp::First { n } => Range::Span(0.0, n as f64),
            // A choice that is no integer chooses none (NaN), so only one
            // known branch has a range.
            VecOp::Choose { n } | VecOp::ChooseY { n } => {
                match inputs.first().and_then(|r| r.as_point()) {
                    Some(k) if active_branch(k, n).is_some() => inputs[k as usize],
                    _ => Range::Top,
                }
            }
            // As the forward pass: a flag of 0 or NaN follows the source.
            VecOp::Follow => match inputs.first().and_then(|r| r.as_point()) {
                Some(f) if f == 0.0 || f.is_nan() => inputs[1],
                Some(_) => inputs[2],
                _ => Range::Top,
            },
            VecOp::Clamp => match inputs {
                [x, lo, hi] => x.corners(*lo, f64::max).corners(*hi, f64::min),
                _ => Range::Top,
            },
            // A value from `from` toward `to`: between them, given a step
            // of one sign, the last never past `to` (`sequence_value_at`);
            // with a step that may be 0, NaN.
            VecOp::SequencePick { n_exclude } => match inputs {
                // NaN unless every sequence holds a value its excludes
                // leave.
                [_, from, step, to, ..]
                    if fewest_in_sequence(*from, *step, *to) < 1.0 + n_exclude as f64 =>
                {
                    Range::Top
                }
                [_, from, step, to, ..] => match (*from, *step, *to) {
                    (Range::Span(f, _), Range::Span(lo, _), Range::Span(_, t)) if lo > 0.0 => {
                        Range::span(f, t)
                    }
                    (Range::Span(_, f), Range::Span(_, hi), Range::Span(t, _)) if hi < 0.0 => {
                        Range::span(t, f)
                    }
                    _ => Range::Top,
                },
                _ => Range::Top,
            },
            // A uniform value lies between its bounds; a sequence's, as
            // one pick's, when every sequence holds as many values as it
            // draws.
            VecOp::Draws {
                dist,
                n,
                n_exclude,
                counted,
            } => match (dist, inputs) {
                (Dist::Uniform, [Range::Span(lo, hi), from, to, ..])
                    if *lo >= 0.0 && *hi <= 1.0 =>
                {
                    from.hull(*to)
                }
                (Dist::Sequence { runs: true, .. }, _) => Range::Top,
                (Dist::Sequence { replace, .. }, [_, from, step, to, ..]) => {
                    // Counted: as many as the count can be, at most `n`.
                    let n = match inputs.last() {
                        Some(Range::Span(_, hi)) if counted => hi.clamp(0.0, n as f64),
                        Some(_) if counted => n as f64,
                        _ => n as f64,
                    };
                    let need = if replace { 1.0 } else { n };
                    if fewest_in_sequence(*from, *step, *to) < need + n_exclude as f64 {
                        Range::Top
                    } else {
                        VecOp::SequencePick { n_exclude: 0 }.range(&inputs[..4])
                    }
                }
                _ => Range::Top,
            },
            _ => Range::Top,
        }
    }

    /// How many cells it writes.
    pub fn n_out(&self) -> usize {
        match *self {
            VecOp::Shape { n, .. } => 2 * n as usize,
            VecOp::CircleCenterPoint | VecOp::CirclePoints { .. } => 3,
            VecOp::Magnitude => 1,
            VecOp::CircleTwoPointsRadius => 2,
            VecOp::PolarSlope | VecOp::PolarDirection { .. } => 2,
            VecOp::LinePointsFromCoeffs => 4,
            VecOp::ProjectCircle | VecOp::ProjectLine | VecOp::Attract | VecOp::HeldIn => 2,
            VecOp::SegmentPolar { .. } | VecOp::SegmentMirror => 4,
            VecOp::SegmentMeasures => 2,
            VecOp::PolygonMeasures { .. } => 2,
            VecOp::First { .. }
            | VecOp::Choose { .. }
            | VecOp::ChooseY { .. }
            | VecOp::Follow
            | VecOp::Clamp
            | VecOp::SequencePick { .. }
            | VecOp::Reduce { .. }
            | VecOp::Wrap
            | VecOp::Extent
            | VecOp::Span
            | VecOp::AngleAt { .. } => 1,
            VecOp::WeightedMean { .. } | VecOp::Centroid { .. } | VecOp::Turn => 2,
            VecOp::Pair { dim, .. } => 2 * dim as usize,
            VecOp::RegularFrame { .. } | VecOp::RegularSizes | VecOp::BezierControl { .. } => 4,
            VecOp::RegularVertex => 2,
            VecOp::RegularRadius { .. } | VecOp::BezierCoordinate { .. } => 1,
            VecOp::Scan {
                op: Scan::Differences,
                n,
            } => (n as usize).saturating_sub(1),
            VecOp::Scan { n, .. } | VecOp::Sort { n, .. } | VecOp::Shuffle { n } => n as usize,
            VecOp::ChosenPlaces { n } => n as usize + 1,
            VecOp::Draws { n, .. } => n as usize,
            VecOp::Moments {
                dist: Dist::MultivariateHypergeometric,
                n_exclude,
            } => 2 * n_exclude as usize,
            VecOp::Moments { .. } => 3,
            VecOp::BestFitLine { .. } => 3,
            VecOp::Intersect { a, b } => 2 * Figure::cap(a, b) + 1,
            VecOp::Parabola { .. } => 5,
            VecOp::IntoDomain => 1,
            VecOp::DomainRange => 2,
            VecOp::DomainHull { .. } => 4,
            VecOp::SequenceParams { .. } => 3,
            VecOp::SequenceCount { .. } | VecOp::SequenceEntry { .. } | VecOp::SequenceWritten => 1,
            VecOp::BinCounts { edges, .. } => (edges as usize).saturating_sub(1),
            VecOp::Constrain { .. } => 3,
        }
    }

    /// Whether its output is one of its inputs, as it is, chosen by a cell:
    /// a symbolic number passes through it, and a write of one back (`a` of
    /// `$pg.vertices[$k]`, ADR 0139).
    pub fn picks(&self) -> bool {
        matches!(self, VecOp::Choose { .. } | VecOp::ChooseY { .. })
    }

    /// Whether it is a point's constraints: a coordinate that is no number
    /// stays as it is, a symbolic number too, forward and back (ADR 0139).
    pub fn constrains(&self) -> bool {
        matches!(self, VecOp::Constrain { .. })
    }

    /// Whether a coordinate that is no number, which nothing holds, is its
    /// input as it is, a symbolic number too (ADR 0139): a point's
    /// constraints, a point held in a region
    /// (regionBetweenCurveXAxis.constraint, #5247), and a cobweb's vertex
    /// left at a `defaultPoint` of `(a,b)` (#5535).
    pub fn keeps_unheld(&self) -> bool {
        matches!(
            self,
            VecOp::Constrain { .. } | VecOp::HeldIn | VecOp::Attract
        )
    }

    /// The input a `Choose` picks while its choice cell holds `choice`, by
    /// position among its inputs; none for any other operator, or a
    /// choice that picks no branch.
    pub fn picked(&self, choice: f64) -> Option<usize> {
        match *self {
            VecOp::Choose { n } | VecOp::ChooseY { n } => active_branch(choice, n),
            _ => None,
        }
    }

    /// Whether a missing input makes every output missing (ADR 0046): a
    /// shape, a projection, a fit or a numeric or boolean reduction made
    /// from a missing value is missing. A choice, a selection, a reorder
    /// and a comparison read a missing input as the NaN it is, so it
    /// passes through as a value (a sort puts it last) or compares false.
    /// A scan reads one as NaN too, so each output is missing from the
    /// first missing input in its prefix on, as the current core's are,
    /// and a capped list's missing entries past its live length leave its
    /// live ones (ADR 0129, amended).
    pub fn strict_in_missing(&self) -> bool {
        match *self {
            VecOp::Shape { .. }
            | VecOp::Scan { .. }
            | VecOp::First { .. }
            | VecOp::Choose { .. }
            | VecOp::ChooseY { .. }
            | VecOp::WeightedMean { .. }
            | VecOp::SequencePick { .. }
            | VecOp::Sort { .. }
            | VecOp::ChosenPlaces { .. }
            | VecOp::Shuffle { .. }
            | VecOp::Draws { .. }
            // A missing exclude (past a live list's end, #3011) excludes
            // nothing; a missing parameter is still no mean.
            | VecOp::Moments { .. }
            | VecOp::SequenceParams { .. }
            | VecOp::SequenceCount { .. }
            | VecOp::SequenceEntry { .. }
            | VecOp::SequenceWritten
            | VecOp::BinCounts { .. }
            | VecOp::Constrain { .. }
            | VecOp::Intersect { .. } => false,
            // A fit leaves out each point that is no numbers, a missing one
            // among them (past the end of a collect, #3847).
            VecOp::BestFitLine { .. } => false,
            // A point left where it is when what attracts it is missing,
            // a coordinate missing of its own kept (a point held in a
            // region, `region_between_curves.rs`).
            VecOp::Attract | VecOp::HeldIn => false,
            // A blank in one coordinate is that one's, of both points
            // (VALUES-2.3, #4478).
            VecOp::Pair { .. } => false,
            // Those past its count are no part of it.
            VecOp::Magnitude => false,
            VecOp::Reduce { op, .. } => !matches!(
                op,
                Reduction::Between
                    | Reduction::ArgMin
                    | Reduction::ArgMax
                    | Reduction::IndexOf
                    | Reduction::SearchSorted { .. }
                    | Reduction::Statistic(_)
                    | Reduction::TopSum { .. }
                    | Reduction::AwardCredited { .. }
                    | Reduction::AwardUsed { .. }
                    | Reduction::ParsonsCredit { .. }
                    | Reduction::PretzelCredit { .. }
                    | Reduction::MatchingCredit { .. }
                    | Reduction::MatchesShown
                    | Reduction::CardSort { .. }
            ),
            _ => true,
        }
    }

    /// The input output `k` is as it is, where it is one: a vector's tail,
    /// which its pair passes on. Such an output keeps a symbolic number
    /// (ADR 0139); every other is cleared of one.
    #[inline]
    pub fn passes(&self, k: usize) -> Option<usize> {
        match *self {
            VecOp::Pair { by, dim } => {
                let d = dim as usize;
                let (j, second) = (k % d, k >= d);
                match (by, second) {
                    (
                        PairBy::Offset
                        | PairBy::Corner
                        | PairBy::Mirror
                        | PairBy::CornerMirror
                        | PairBy::Square
                        | PairBy::Points,
                        false,
                    )
                    | (PairBy::Back, true) => Some(j),
                    (PairBy::Points, true) => Some(d + j),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Forward evaluation. `inp` holds the input values, `out` receives
    /// `n_out()` values; every output is missing when an input is and the
    /// operator is strict in it ([`VecOp::strict_in_missing`]).
    pub fn eval(&self, inp: &[f64], out: &mut [f64]) {
        // At distance zero a slope's two points coincide whatever the
        // slope, a missing one too (two points dragged onto each other).
        if *self == VecOp::PolarSlope
            && inp[3] == 0.0
            && !inp[..2].iter().any(|&x| crate::program::is_blank_number(x))
        {
            out[..2].copy_from_slice(&inp[..2]);
            return;
        }
        // A slope that is no number (`slope="m"`) gives no second point: a
        // blank, as the current core's.
        if *self == VecOp::PolarSlope && inp[2].is_nan() {
            out.fill(crate::program::MISSING);
            return;
        }
        if self.strict_in_missing() && inp.iter().any(|&x| crate::program::is_blank_number(x)) {
            out.fill(crate::program::MISSING);
            return;
        }
        match *self {
            VecOp::Shape { n, .. } => out.copy_from_slice(&inp[..2 * n as usize]),
            VecOp::CircleCenterPoint => {
                out[0] = inp[0];
                out[1] = inp[1];
                out[2] = fmath::hypot(inp[2] - inp[0], inp[3] - inp[1]);
            }
            VecOp::Magnitude => {
                out[0] = match magnitude_of(inp) {
                    Some(xs) if !xs.iter().any(|&x| crate::program::is_blank_number(x)) => {
                        match *xs {
                            [x, y] => fmath::hypot(x, y),
                            _ => xs.iter().map(|x| x * x).sum::<f64>().sqrt(),
                        }
                    }
                    _ => crate::program::MISSING,
                };
            }
            VecOp::CirclePoints { n } => {
                let (cx, cy) = center_of_points(inp, n as usize);
                out[0] = cx;
                out[1] = cy;
                out[2] = fmath::hypot(inp[0] - cx, inp[1] - cy);
                // Points that make no circle (three in a line) leave its
                // center and radius blank (VALUES-1.2, #4168).
                no_shape(inp, out);
            }
            VecOp::CircleTwoPointsRadius => {
                let (cx, cy) = circle_two_points_radius(inp[0], inp[1], inp[2], inp[3], inp[4]);
                out[0] = cx;
                out[1] = cy;
                // Two points too far apart for the radius: as above.
                no_shape(inp, out);
            }
            VecOp::PolarSlope => {
                // At distance zero the points coincide whatever the slope
                // (including an undefined one).
                let (cos, sin) = if inp[3] == 0.0 {
                    (0.0, 0.0)
                } else {
                    slope_direction(inp[2])
                };
                out[0] = inp[0] + inp[3] * cos;
                out[1] = inp[1] + inp[3] * sin;
            }
            VecOp::PolarDirection { perpendicular } => {
                let (ux, uy) = unit(inp[2], inp[3]);
                let (dx, dy) = if perpendicular { (uy, -ux) } else { (ux, uy) };
                out[0] = inp[0] + inp[4] * dx;
                out[1] = inp[1] + inp[4] * dy;
            }
            VecOp::LinePointsFromCoeffs => {
                // Math coefficients (`y = a x + b`) place it nowhere.
                let symbolic = inp[..3]
                    .iter()
                    .any(|&v| super::symbolic_handle(v).is_some());
                let [x1, y1, x2, y2] = if symbolic {
                    [super::MISSING; 4]
                } else {
                    line_points_from_coeffs(inp[0], inp[1], inp[2])
                };
                out[0] = x1;
                out[1] = y1;
                out[2] = x2;
                out[3] = y2;
            }
            // Kept apart from ProjectLine (unlike `invert`, which shares
            // `project`): merging these arms slowed every vector op's eval,
            // wording-10000's tick by 8%.
            VecOp::ProjectCircle => {
                let (x, y) = project_circle(inp[0], inp[1], inp[2], inp[3], inp[4]);
                out[0] = x;
                out[1] = y;
            }
            VecOp::ProjectLine => {
                let (x, y) = project_line(inp[0], inp[1], inp[2], inp[3], inp[4], inp[5]);
                out[0] = x;
                out[1] = y;
            }
            VecOp::First { n } => {
                out[0] = inp[..n as usize]
                    .iter()
                    .position(|&c| c != 0.0 && !c.is_nan())
                    .map_or(0.0, |k| (k + 1) as f64);
            }
            VecOp::Choose { n } | VecOp::ChooseY { n } => {
                let none = match self {
                    VecOp::ChooseY { .. } => crate::program::WHOLE,
                    _ => crate::program::MISSING,
                };
                out[0] = active_branch(inp[0], n).map_or(none, |k| inp[k]);
            }
            VecOp::Follow => {
                out[0] = if inp[0] == 0.0 || inp[0].is_nan() {
                    inp[1]
                } else {
                    inp[2]
                };
            }
            VecOp::WeightedMean { n } => {
                let (w, c) = inp[..2 * n as usize].split_at(n as usize);
                // A weight below 0 counts as 0 (#4813): one that took away
                // from the total could make a mean of any number.
                let total: f64 = w.iter().map(|w| w.max(0.0)).sum();
                out[0] = if total == 0.0 {
                    1.0
                } else {
                    let credit = |(w, c): (&f64, &f64)| w.max(0.0) * c;
                    w.iter().zip(c).map(credit).sum::<f64>() / total
                };
                out[1] = total;
            }
            VecOp::Clamp => out[0] = clamp(inp[0], inp[1], inp[2]),
            VecOp::Centroid { n } => {
                let (cx, cy) = centroid(inp, n as usize);
                out[0] = cx;
                out[1] = cy;
            }
            VecOp::SequencePick { n_exclude } => {
                out[0] = sequence_pick(
                    inp[0],
                    inp[1],
                    inp[2],
                    inp[3],
                    &inp[4..4 + n_exclude as usize],
                );
            }
            VecOp::Reduce { op, n } => out[0] = op.eval(&inp[..n as usize]),
            VecOp::Wrap => out[0] = wrap_periodic(inp[0], inp[1], inp[2]),
            VecOp::SequenceWritten => {
                let same = |a: f64, b: f64| a.to_bits() == b.to_bits();
                let kept = !inp[1].is_nan() && same(inp[2], inp[4]) && same(inp[3], inp[5]);
                out[0] = if kept { inp[1] } else { inp[0] };
            }
            VecOp::Pair { by, dim } => {
                let d = dim as usize;
                for j in 0..d {
                    let blank = |x: f64| crate::program::is_blank_number(x);
                    let (a, b) = if blank(inp[j]) || blank(inp[d + j]) {
                        (crate::program::MISSING, crate::program::MISSING)
                    } else {
                        pair(by, inp[j], inp[d + j])
                    };
                    out[j] = a;
                    out[d + j] = b;
                }
            }
            VecOp::Extent => out[0] = (inp[1] - inp[0]).abs(),
            VecOp::Span => out[0] = inp[1] - inp[0],
            VecOp::AngleAt { reflex } => out[0] = angle_at(inp, reflex),
            VecOp::PolygonMeasures { n, closed } => {
                let [perimeter, area] = polygon_measures(inp, n as usize, closed);
                out[0] = perimeter;
                out[1] = area;
            }
            VecOp::SegmentPolar { .. } => {
                let [x1, y1, x2, y2] = segment_polar(&inp[..5]);
                out[0] = x1;
                out[1] = y1;
                out[2] = x2;
                out[3] = y2;
            }
            VecOp::SegmentMirror => {
                let (t, [ax, ay, mx, my]) = (inp[4], [inp[0], inp[1], inp[2], inp[3]]);
                out[0] = ax;
                out[1] = ay;
                out[2] = if t == 0.0 {
                    f64::NAN
                } else {
                    ax + (mx - ax) / t
                };
                out[3] = if t == 0.0 {
                    f64::NAN
                } else {
                    ay + (my - ay) / t
                };
            }
            VecOp::SegmentMeasures => {
                let (dx, dy) = (inp[2] - inp[0], inp[3] - inp[1]);
                // The blank where a coordinate isn't a number, as where one
                // is blank (lineSegment.slope, #3441).
                out[0] = if dx.is_nan() || dy.is_nan() {
                    crate::program::MISSING
                } else {
                    crate::program::scalar::upright(dy / dx)
                };
                out[1] = fmath::hypot(dx, dy);
            }
            VecOp::Attract | VecOp::HeldIn => {
                let (dx, dy) = (inp[0] - inp[2], inp[1] - inp[3]);
                let size = match self {
                    VecOp::Attract => inp[0].abs().max(inp[1].abs()),
                    _ => 0.0,
                };
                let t = crate::program::constrain::reach(inp[4], size);
                let near = dx * dx + dy * dy <= t * t;
                out[0] = if near { inp[2] } else { inp[0] };
                out[1] = if near { inp[3] } else { inp[1] };
            }
            VecOp::Turn => {
                let [x1, y1, vx, vy, a] = [inp[0], inp[1], inp[2], inp[3], inp[4]];
                let theta = fmath::atan2(y1 - vy, x1 - vx) + a;
                let finite = [x1, y1, vx, vy, a].iter().all(|v| v.is_finite());
                out[0] = if finite {
                    vx + fmath::cos(theta)
                } else {
                    f64::NAN
                };
                out[1] = if finite {
                    vy + fmath::sin(theta)
                } else {
                    f64::NAN
                };
            }
            VecOp::RegularFrame { by } => {
                let ([cx, cy], [vx, vy]) = regular_center_vertex(inp[4], by, inp);
                out[..4].copy_from_slice(&[cx, cy, vx, vy]);
                // One given is as it is, a symbol too.
                match by {
                    RegularBy::CenterVertex => {}
                    RegularBy::CenterOffset => blank_nans(&mut out[2..4]),
                    RegularBy::VertexOffset | RegularBy::Adjacent => blank_nans(&mut out[..2]),
                }
            }
            VecOp::RegularVertex => {
                let [x, y] = regular_vertex(inp);
                out[0] = x;
                out[1] = y;
                blank_nans(&mut out[..2]);
            }
            VecOp::RegularSizes => {
                for (k, o) in out.iter_mut().enumerate() {
                    *o = regular_size(k as u8, inp[0], inp[1]);
                }
                blank_nans(out);
            }
            VecOp::RegularRadius { from } => {
                out[0] = regular_radius(from, inp[0], inp[1]);
            }
            VecOp::BezierControl {
                first,
                last,
                uniform,
            } => {
                let [c0, c1] = bezier_control(first, last, uniform, inp);
                out[..4].copy_from_slice(&[c0[0], c0[1], c1[0], c1[1]]);
            }
            VecOp::BezierCoordinate {
                first,
                last,
                uniform,
                part,
            } => {
                let (part, next) = (part as usize, part >= 2);
                // The one coordinate, in its place among the vectors'.
                let mut all = [f64::NAN; 16];
                all[..8].copy_from_slice(&inp[..8]);
                let j = part % 2;
                all[8 + j] = inp[8];
                all[if next { 12 } else { 10 } + j] = inp[9];
                all[14 + j] = inp[10];
                out[0] = bezier_control(first, last, uniform, &all)[part / 2][j];
            }
            VecOp::Scan { op, n } => scan(op, &inp[..n as usize], out),
            VecOp::Sort { n, decreasing } => {
                out.copy_from_slice(&inp[..n as usize]);
                let order = if decreasing {
                    Order::Decreasing
                } else {
                    Order::Increasing
                };
                sort_values(out, order);
            }
            VecOp::Shuffle { n } => shuffle(inp[0], &inp[1..=n as usize], out),
            VecOp::ChosenPlaces { n } => {
                let places = chosen_places(&inp[..n as usize]);
                for (k, o) in out.iter_mut().enumerate() {
                    *o = places.get(k).map_or(crate::program::MISSING, |&p| p as f64);
                }
                out[n as usize] = places.len() as f64;
            }
            VecOp::Draws {
                dist,
                n,
                n_exclude,
                counted,
            } => {
                let k = dist.n_params();
                let at = 1 + k + n_exclude as usize;
                let excludes = &inp[1 + k..at];
                let combos = &inp[at..at + dist.n_avoid(n)];
                // Counted: the first `m` drawn as a draw of `m` is, the
                // rest missing (ADR 0129).
                let m = if counted {
                    let c = inp[at + dist.n_avoid(n)];
                    if c.fract() == 0.0 && (0.0..=n as f64).contains(&c) {
                        c as usize
                    } else {
                        0
                    }
                } else {
                    out.len()
                };
                let (drawn, past) = out.split_at_mut(m);
                // One value has no other to share a factor with: `coprime`
                // does nothing then (#3933).
                let dist = match dist {
                    Dist::Sequence {
                        replace,
                        order,
                        avoid: Avoid::Factor,
                        runs,
                    } if m <= 1 => Dist::Sequence {
                        replace,
                        order,
                        avoid: Avoid::Nothing,
                        runs,
                    },
                    dist => dist,
                };
                if m > 0 {
                    draws(dist, inp[0], &inp[1..=k], excludes, combos, drawn);
                }
                blank_nan(drawn);
                past.fill(crate::program::MISSING);
            }
            VecOp::Moments {
                dist: Dist::MultivariateHypergeometric,
                n_exclude,
            } => {
                multivariate_hypergeometric_moments(inp[0], &inp[1..=n_exclude as usize], out);
                blank_nan(out);
            }
            VecOp::Moments { dist, n_exclude } => {
                let k = dist.n_params();
                moments(dist, &inp[..k], &inp[k..k + n_exclude as usize], out);
                blank_nan(out);
            }
            VecOp::BestFitLine { n } => {
                let [m, k] = best_fit_line(&inp[..2 * n as usize]);
                // Through no points there is no line: blanks (#5462).
                out[..3].copy_from_slice(&if m.is_nan() {
                    [crate::program::MISSING; 3]
                } else {
                    [m, -1.0, k]
                });
            }
            VecOp::Intersect { a, b } => {
                let points = intersect(a, b, inp);
                let cap = Figure::cap(a, b);
                for (k, o) in out[..2 * cap].iter_mut().enumerate() {
                    // Past the points there are is no point at all, a
                    // blank (`is_whole`), and not one of blank coordinates.
                    *o = match points.get(k / 2) {
                        Some(p) => p[k % 2],
                        None if k % 2 == 1 => crate::program::WHOLE,
                        None => crate::program::MISSING,
                    };
                }
                out[2 * cap] = points.len() as f64;
                // A regular polygon's count grown past the room for it:
                // no answer, rather than some of the points.
                if points.len() > cap {
                    out.fill(crate::program::MISSING);
                }
            }
            VecOp::Parabola { through, vertex } => {
                let [a, b, c] = parabola(inp, through as usize, vertex);
                // No parabola goes through the points: blank (VALUES-1.2).
                if [a, b, c].iter().any(|v| v.is_nan()) {
                    out.fill(crate::program::MISSING);
                } else {
                    let [vx, vy] = parabola_vertex(a, b, c);
                    out.copy_from_slice(&[a, b, c, vx, vy]);
                }
            }
            VecOp::IntoDomain => out[0] = into_domain(inp[0], &inp[1..5]),
            VecOp::DomainRange => {
                let (lo, hi) = (inp[2], inp[3]);
                out[0] = if lo.is_nan() {
                    inp[0]
                } else {
                    nan_max(inp[0], lo)
                };
                out[1] = if hi.is_nan() {
                    inp[1]
                } else {
                    nan_min(inp[1], hi)
                };
            }
            VecOp::DomainHull { n } => out.copy_from_slice(&domain_hull(&inp[..4 * n as usize])),
            VecOp::SequenceParams { given } => {
                let mut it = inp.iter().copied();
                let mut take =
                    |bit: u8| (given & (1 << bit) != 0).then(|| it.next().unwrap_or(f64::NAN));
                let (from, to, step, length) = (take(0), take(1), take(2), take(3));
                let [f, mut s, mut l] = sequence_parameters(from, to, step, length)
                    .map_or([f64::NAN; 3], |(f, s, l)| [f, s, l]);
                // A whole step, toward 0 so the values never pass `to`; one
                // of 0 between two values honors no length: nothing.
                if given & WHOLE_STEPS != 0
                    && let (Some(a), Some(b), None, Some(_)) = (from, to, step, length)
                    && s.is_finite()
                {
                    if s.trunc() == 0.0 && a != b {
                        l = 0.0;
                    }
                    s = s.trunc();
                }
                // A value that is no number makes no sequence; a step
                // only counts when there is a second value, so a run of
                // one from `from` to `to` (a step of `(to - from) / 0`) is
                // `from`, as the current core's `sequenceValueAt` takes it.
                let step_counts = !(l.is_finite() && l.round() <= 1.0);
                out.copy_from_slice(&if f.is_finite()
                    && l.is_finite()
                    && (s.is_finite() || !step_counts)
                {
                    [f, s, l]
                } else {
                    [f, s, 0.0]
                });
            }
            VecOp::SequenceCount { n_exclude } => {
                let ex = &inp[3..3 + n_exclude as usize];
                out[0] = count_left(inp[0], inp[1], inp[2], ex);
            }
            VecOp::SequenceEntry { n_exclude } => {
                // An index is read rounded (NAMES-1.3).
                let k = inp[0].round();
                let ex = &inp[4..4 + n_exclude as usize];
                out[0] = if k >= 1.0 {
                    entry_left(k as usize - 1, inp[1], inp[2], inp[3], ex)
                        .unwrap_or(crate::program::MISSING)
                } else {
                    crate::program::MISSING
                };
            }
            VecOp::BinCounts {
                edges,
                values,
                right,
                counted,
            } => {
                let (mut cuts, vals) = inp.split_at(edges as usize);
                let mut out = out;
                if counted {
                    // None of a count that is none.
                    let n = (vals[values as usize] as usize).min(cuts.len());
                    cuts = &cuts[..n];
                    let (bins, past) = out.split_at_mut(n.saturating_sub(1));
                    past.fill(crate::program::MISSING);
                    out = bins;
                }
                bin_counts(cuts, &vals[..values as usize], right, out);
            }
            VecOp::Constrain { n_in, .. } => {
                let (x, y, used) = super::constrain::apply(inp[0], inp[1], &inp[2..n_in as usize]);
                out[0] = x;
                out[1] = y;
                out[2] = f64::from(u8::from(used));
            }
        }
    }

    /// Joint inverse. `inputs` are the input cells, `inp` their current
    /// values, `cur` the outputs' current values, `desired` the requested
    /// output values (None = not requested this tick). Appends scalar
    /// requests and point groups to `out`. Returns false to drop the request.
    pub fn invert(
        &self,
        inputs: &[CellIdx],
        inp: &[f64],
        cur: &[f64],
        desired: &[Option<f64>],
        out: &mut Produced,
    ) -> bool {
        let want = |k: usize| desired[k].unwrap_or(cur[k]);
        let point = |i: usize, x: f64, y: f64| PointRequest {
            cells: [inputs[2 * i], inputs[2 * i + 1]],
            values: [x, y],
        };
        match *self {
            VecOp::ChosenPlaces { n } => {
                invert_chosen_places(n as usize, inputs, inp, desired, out)
            }
            VecOp::Shape { n, opts } => invert_rigid(n as usize, opts, inputs, inp, desired, out),
            VecOp::CircleCenterPoint => {
                // A negative radius puts the point on the other side of the
                // center, as the current core does.
                let (cx, cy) = (cur[0], cur[1]);
                let (ncx, ncy, nr) = (want(0), want(1), want(2));
                let (ux, uy) = direction_or_up(inp[2] - cx, inp[3] - cy);
                let p = point(1, ncx + nr * ux, ncy + nr * uy);
                if desired[0].is_some() || desired[1].is_some() {
                    // Center and point travel together; the engine keeps them
                    // together if one of them is held back.
                    out.group(vec![point(0, ncx, ncy), p]);
                } else {
                    out.group(vec![p]);
                }
                true
            }
            VecOp::Magnitude => {
                let (Some(xs), m, to) = (magnitude_of(inp), cur[0], want(0)) else {
                    return false;
                };
                if !(to >= 0.0 && m.is_finite()) {
                    return false;
                }
                // One of no length lies in no direction: up, or along the
                // line ([`direction_or_up`]).
                let up = usize::from(xs.len() > 1);
                for (k, &x) in xs.iter().enumerate() {
                    let along = match m {
                        0.0 => f64::from(k == up),
                        m => x / m,
                    };
                    out.write(inputs[1 + k], to * along);
                }
                true
            }
            VecOp::CirclePoints { n } => {
                let n = n as usize;
                let (cx, cy, r) = (cur[0], cur[1], cur[2]);
                let (ncx, ncy) = (want(0), want(1));
                let scale = if let Some(nr) = desired[2] {
                    if r == 0.0 || !r.is_finite() {
                        1.0
                    } else {
                        // A negative radius is 0 (circle.definition).
                        nr.max(0.0) / r
                    }
                } else {
                    1.0
                };
                // Points all at the center (a radius of 0 was entered) lie in
                // no direction: evenly around it, the first above, as one
                // point alone is ([`direction_or_up`]), so that a circle
                // can grow again.
                let regrown = desired[2].filter(|nr| r == 0.0 && *nr > 0.0);
                let pts = (0..n)
                    .map(|i| match regrown {
                        Some(nr) => {
                            let turn = std::f64::consts::TAU * i as f64 / n as f64;
                            let (sin, cos) = crate::fmath::sin_cos(turn);
                            // Exactly below, for the second of two.
                            let sin = if 2 * i == n { 0.0 } else { sin };
                            point(i, ncx + nr * sin, ncy + nr * cos)
                        }
                        None => point(
                            i,
                            ncx + (inp[2 * i] - cx) * scale,
                            ncy + (inp[2 * i + 1] - cy) * scale,
                        ),
                    })
                    .collect();
                out.group(pts);
                true
            }
            VecOp::CircleTwoPointsRadius => {
                let (dx, dy) = (want(0) - cur[0], want(1) - cur[1]);
                if !dx.is_finite() || !dy.is_finite() {
                    return false;
                }
                out.group(vec![
                    point(0, inp[0] + dx, inp[1] + dy),
                    point(1, inp[2] + dx, inp[3] + dy),
                ]);
                true
            }
            VecOp::PolarSlope => {
                let (dx, dy) = (want(0) - inp[0], want(1) - inp[1]);
                let d = fmath::hypot(dx, dy);
                // The distance carries the sign of dx, as in the current core.
                let d = if dx < 0.0 { -d } else { d };
                out.write(inputs[2], dy / dx);
                out.write(inputs[3], d);
                true
            }
            VecOp::PolarDirection { perpendicular } => {
                let (dx, dy) = (want(0) - inp[0], want(1) - inp[1]);
                let d = fmath::hypot(dx, dy);
                // A zero displacement has no direction: keep the current one.
                if d > 0.0 {
                    let (ux, uy) = unit(dx, dy);
                    let (ux, uy) = if perpendicular { (-uy, ux) } else { (ux, uy) };
                    // What gives the direction turns, as long as it was.
                    let long = fmath::hypot(inp[2], inp[3]);
                    let long = if long > 0.0 && long.is_finite() {
                        long
                    } else {
                        1.0
                    };
                    out.write(inputs[2], long * ux);
                    out.write(inputs[3], long * uy);
                }
                out.write(inputs[4], d);
                true
            }
            VecOp::LinePointsFromCoeffs => {
                let (a, b) = (inp[0], inp[1]);
                let (x1, y1, x2, y2) = (want(0), want(1), want(2), want(3));
                if ![x1, y1, x2, y2].iter().all(|v| v.is_finite()) {
                    return false;
                }
                let (na, nb) = (y2 - y1, x1 - x2);
                if na == 0.0 && nb == 0.0 {
                    return false;
                }
                // Same direction as before: a translation. Keep a and b as the
                // author wrote them and move the constant.
                let same_slope = close_rel(na * b, nb * a);
                if same_slope && a.is_finite() && b.is_finite() {
                    out.write(inputs[2], -(a * x1 + b * y1));
                } else {
                    out.write(inputs[0], na);
                    out.write(inputs[1], nb);
                    out.write(inputs[2], -(na * x1 + nb * y1));
                }
                true
            }
            VecOp::ProjectCircle | VecOp::ProjectLine => {
                let (x, y) = self.project(want(0), want(1), &inp[2..]);
                out.write(inputs[0], x);
                out.write(inputs[1], y);
                true
            }
            VecOp::Attract | VecOp::HeldIn => {
                out.write(inputs[0], want(0));
                out.write(inputs[1], want(1));
                true
            }
            VecOp::SegmentPolar { slope_written } => {
                let t = inp[4];
                // One end asked alone holds the other where it is, as the
                // current core's segment does (#3369).
                let (e1, e2) = ([want(0), want(1)], [want(2), want(3)]);
                let (m, l) = slope_and_signed_length(e1, e2, inp[2], slope_written);
                let p = [e1[0] + t * (e2[0] - e1[0]), e1[1] + t * (e2[1] - e1[1])];
                let next = [p[0], p[1], m, l];
                if !next[0].is_finite() || !next[1].is_finite() || next[3].is_nan() {
                    return false;
                }
                if next[0] != inp[0] || next[1] != inp[1] {
                    out.group(vec![point(0, next[0], next[1])]);
                }
                if next[2] != inp[2] {
                    out.write(inputs[2], next[2]);
                }
                if next[3] != inp[3] {
                    out.write(inputs[3], next[3]);
                }
                true
            }
            VecOp::SegmentMirror => {
                let t = inp[4];
                let asked_second = desired[2].is_some() || desired[3].is_some();
                if t == 0.0 {
                    // The point at 0 is the first end: the second has no
                    // place, and the first moves alone.
                    if asked_second {
                        return false;
                    }
                    out.group(vec![point(0, want(0), want(1))]);
                    return true;
                }
                let (e1, e2) = ([want(0), want(1)], [want(2), want(3)]);
                let m = [e1[0] + t * (e2[0] - e1[0]), e1[1] + t * (e2[1] - e1[1])];
                write_points(inputs, inp, &[e1[0], e1[1], m[0], m[1]], false, out)
            }
            VecOp::SegmentMeasures => {
                let [x1, y1, x2, y2] = [inp[0], inp[1], inp[2], inp[3]];
                if ![x1, y1, x2, y2].iter().all(|v| v.is_finite()) {
                    return false;
                }
                let (cx, cy) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
                let len = fmath::hypot(x2 - x1, y2 - y1);
                let (cur_x, cur_y) = ((x2 - x1) / len, (y2 - y1) / len);
                let (half, (dx, dy)) = match (desired[0], desired[1]) {
                    (_, Some(l)) => {
                        if !l.is_finite() || l < 0.0 || len == 0.0 {
                            return false;
                        }
                        (l / 2.0, (cur_x, cur_y))
                    }
                    (Some(m), None) => {
                        if m.is_nan() || len == 0.0 {
                            return false;
                        }
                        let (mut dx, mut dy) = slope_direction(m);
                        // The nearer of the two directions with that slope.
                        if m.is_finite() && cur_x * dx + cur_y * dy < 0.0 {
                            (dx, dy) = (-dx, -dy);
                        }
                        (len / 2.0, (dx, dy))
                    }
                    (None, None) => return false,
                };
                let next = [
                    cx - half * dx,
                    cy - half * dy,
                    cx + half * dx,
                    cy + half * dy,
                ];
                if next.iter().any(|v| !v.is_finite()) {
                    return false;
                }
                out.group(vec![point(0, next[0], next[1]), point(1, next[2], next[3])]);
                true
            }
            VecOp::First { .. }
            | VecOp::WeightedMean { .. }
            | VecOp::SequencePick { .. }
            | VecOp::Reduce { .. }
            | VecOp::Scan { .. }
            | VecOp::Sort { .. }
            | VecOp::Shuffle { .. }
            | VecOp::Draws { .. }
            | VecOp::Moments { .. }
            | VecOp::BestFitLine { .. }
            | VecOp::Intersect { .. }
            | VecOp::DomainRange
            | VecOp::DomainHull { .. }
            | VecOp::SequenceParams { .. }
            | VecOp::SequenceCount { .. }
            | VecOp::SequenceEntry { .. }
            | VecOp::BinCounts { .. } => false,
            // The point asked for, constrained: a drag comes to rest
            // where the constraints put it (ADR 0080).
            VecOp::Constrain { n_in, axis } => {
                let (x, y) = (want(0), want(1));
                let (x, y) = if axis == 3 {
                    (x, y)
                } else {
                    let (to_x, to_y, _) = super::constrain::apply(x, y, &inp[2..n_in as usize]);
                    let kept = |asked: f64, to: f64| if to.is_nan() { asked } else { to };
                    (kept(x, to_x), kept(y, to_y))
                };
                if axis != 2 {
                    out.write(inputs[0], x);
                }
                if axis != 1 {
                    out.write(inputs[1], y);
                }
                true
            }
            VecOp::Parabola { through, vertex } => {
                // A vertex asked for keeps `a`.
                let abc = if desired[3].is_some() || desired[4].is_some() {
                    parabola_at_vertex(want(0), want(3), want(4))
                } else {
                    [want(0), want(1), want(2)]
                };
                let asked_a = desired[0].is_some();
                invert_parabola(through as usize, vertex, inputs, inp, abc, asked_a, out)
            }
            VecOp::Choose { n } | VecOp::ChooseY { n } => {
                match (active_branch(inp[0], n), desired[0]) {
                    (Some(k), Some(d)) => {
                        out.write(inputs[k], d);
                        true
                    }
                    _ => false,
                }
            }
            // A write takes over from the source, whatever the flag is.
            // The flag is set whether or not `held` takes the write: that
            // relies on `held` being an essential given math, as the math
            // input plans it (ADR 0012), which always does; a held that
            // could refuse would leave the output on a stale value.
            VecOp::Follow => match desired[0] {
                Some(d) => {
                    out.write(inputs[2], d);
                    out.write(inputs[0], 1.0);
                    true
                }
                None => false,
            },
            VecOp::Clamp => match desired[0] {
                Some(d) => {
                    out.write(inputs[0], clamp(d, inp[1], inp[2]));
                    true
                }
                None => false,
            },
            VecOp::IntoDomain => match desired[0] {
                Some(d) if !d.is_nan() => {
                    out.write(inputs[0], into_domain(d, &inp[1..5]));
                    true
                }
                _ => false,
            },
            VecOp::SequenceWritten => match desired[0] {
                Some(d) if !d.is_nan() => {
                    out.write(inputs[1], d);
                    out.write(inputs[2], inp[4]);
                    out.write(inputs[3], inp[5]);
                    true
                }
                _ => false,
            },
            VecOp::Wrap => match desired[0].map(|d| wrap_periodic(d, inp[1], inp[2])) {
                Some(x) if !x.is_nan() => {
                    out.write(inputs[0], x);
                    true
                }
                _ => false,
            },
            VecOp::Centroid { n } => {
                let (dx, dy) = (want(0) - cur[0], want(1) - cur[1]);
                if !dx.is_finite() || !dy.is_finite() {
                    return false;
                }
                out.group(
                    (0..n as usize)
                        .map(|i| point(i, inp[2 * i] + dx, inp[2 * i + 1] + dy))
                        .collect(),
                );
                true
            }
            VecOp::Pair {
                by: by @ (PairBy::Square | PairBy::SquareCenter),
                dim: 2,
            } => {
                // The width as the x axis asks it, the corner not asked
                // kept; the y axis keeps its end not asked, the side
                // following the width (#5285). Over the corner
                // (`Square`) or the center (`SquareCenter`).
                let asked =
                    |k: usize| desired[k].is_some_and(|v| super::symbolic_handle(v).is_none());
                let end = |k: usize| if asked(k) { want(k) } else { cur[k] };
                let side = end(2) - end(0);
                // The y axis's low end.
                let low = match (asked(1), asked(3)) {
                    (true, false) => cur[3] - side,
                    (true, true) => want(1),
                    (false, _) => cur[1],
                };
                let (x, y) = match by {
                    PairBy::Square => (end(0), low),
                    _ => ((end(0) + end(2)) / 2.0, low + side / 2.0),
                };
                if ![x, y, side].iter().all(|v| v.is_finite()) {
                    return false;
                }
                for (i, v) in [(0, x), (1, y), (2, side)] {
                    if v != inp[i] {
                        out.write(inputs[i], v);
                    }
                }
                true
            }
            VecOp::Pair { by, dim } => {
                let d = dim as usize;
                // Its points have as many coordinates as the vector.
                let mut next = inp[..2 * d].to_vec();
                for j in 0..d {
                    // A symbolic number asked for is no number to compute
                    // with: the end stays as it is (ADR 0139).
                    let asked =
                        |k: usize| desired[k].is_some_and(|v| super::symbolic_handle(v).is_none());
                    let (asked_a, asked_b) = (asked(j), asked(d + j));
                    let end = |k: usize| if asked(k) { want(k) } else { cur[k] };
                    let (a, b) = (end(j), end(d + j));
                    let (p, q) = (inp[j], inp[d + j]);
                    // What is computed from both ends, as it was where only
                    // rounding moves it.
                    let scale = a.abs().max(b.abs());
                    let size = unless_rounding(b - a, q, scale);
                    let middle = (a + b) / 2.0;
                    let (np, nq) = match by {
                        PairBy::Offset => (a, if asked_b { size } else { q }),
                        PairBy::Back => (b, if asked_a { size } else { q }),
                        PairBy::Mirror if !asked_b => (a, q),
                        PairBy::Center | PairBy::SquareCenter => {
                            (unless_rounding(middle, p, scale), size)
                        }
                        PairBy::Points => (a, b),
                        // `want` of an end not asked is where it is.
                        PairBy::Corner | PairBy::Square => (a, size),
                        PairBy::Mirror | PairBy::CornerMirror => {
                            (a, unless_rounding(middle, q, scale))
                        }
                    };
                    next[j] = np;
                    next[d + j] = nq;
                }
                if let [a, b, c, d4] = next[..] {
                    // Two points move as one group, so a whole drag
                    // against a constrained one keeps the other's place
                    // relative to it, as the current core's movePolygon
                    // does; a point and an offset move apart.
                    let together =
                        matches!(by, PairBy::Mirror | PairBy::Points | PairBy::CornerMirror);
                    return write_points(inputs, inp, &[a, b, c, d4], together, out);
                }
                // One coordinate (a rectangle's axis), or three or four (a
                // vector's, #2989): each input written apart. An input
                // left as it is (a coordinate that isn't a number, a
                // symbolic number) doesn't block the others.
                let kept = |i: usize| next[i].to_bits() == inp[i].to_bits();
                if (0..2 * d).any(|i| !kept(i) && !next[i].is_finite()) {
                    return false;
                }
                // A rectangle's place comes before its size, also where it
                // stays as it is (INTERACTION-2.4).
                let placed = matches!(by, PairBy::Corner | PairBy::Center);
                for i in 0..2 * d {
                    if !kept(i) && next[i] != inp[i] {
                        out.write(inputs[i], next[i]);
                    } else if placed && i < d {
                        out.keep(inputs[i], inp[i]);
                    }
                }
                true
            }
            VecOp::Extent => {
                let Some(w) = desired[0].filter(|w| !w.is_nan()) else {
                    return false;
                };
                let (a, b) = (inp[0], inp[1]);
                let mid = (a + b) / 2.0;
                let half = w.max(0.0) / 2.0 * if b < a { -1.0 } else { 1.0 };
                if !mid.is_finite() || !half.is_finite() {
                    return false;
                }
                out.write(inputs[0], mid - half);
                out.write(inputs[1], mid + half);
                true
            }
            VecOp::Span => {
                let Some(w) = desired[0].filter(|w| w.is_finite() && *w > 0.0) else {
                    return false;
                };
                let mid = inp[0] / 2.0 + inp[1] / 2.0;
                let (lo, hi) = (mid - w / 2.0, mid + w / 2.0);
                if !mid.is_finite() || !lo.is_finite() || !hi.is_finite() {
                    return false;
                }
                out.write(inputs[0], lo);
                out.write(inputs[1], hi);
                true
            }
            VecOp::AngleAt { .. } | VecOp::PolygonMeasures { .. } | VecOp::Turn => false,
            VecOp::RegularFrame { by } => {
                let n = inp[4];
                let ([cx, cy], [vx, vy]) = regular_center_vertex(n, by, inp);
                let center_asked = desired[0].is_some() || desired[1].is_some();
                let vertex_asked = desired[2].is_some() || desired[3].is_some();
                // The center alone translates it; the first vertex turns
                // and scales it about the center asked, else its own.
                let center = [want(0), want(1)];
                let v = if vertex_asked {
                    [want(2), want(3)]
                } else if center_asked {
                    [vx + center[0] - cx, vy + center[1] - cy]
                } else {
                    return false;
                };
                // The offset, as it was where only rounding moves it.
                let u = [0, 1].map(|k| {
                    let held = match by {
                        RegularBy::CenterOffset => inp[2 + k],
                        RegularBy::VertexOffset => -inp[2 + k],
                        _ => f64::NAN,
                    };
                    let scale = v[k].abs().max(center[k].abs());
                    unless_rounding(v[k] - center[k], held, scale)
                });
                let next = match by {
                    RegularBy::CenterVertex => [center[0], center[1], v[0], v[1]],
                    RegularBy::CenterOffset => [center[0], center[1], u[0], u[1]],
                    RegularBy::VertexOffset => [v[0], v[1], -u[0], -u[1]],
                    RegularBy::Adjacent => {
                        let (s, c) = fmath::sin_cos(TAU / n);
                        [
                            v[0],
                            v[1],
                            center[0] + u[0] * c - u[1] * s,
                            center[1] + u[0] * s + u[1] * c,
                        ]
                    }
                };
                // Two given points (the center and a vertex, two
                // vertices) move as one group, as `Pair`'s do.
                let together = matches!(by, RegularBy::CenterVertex | RegularBy::Adjacent);
                write_points(inputs, inp, &next, together, out)
            }
            // The first vertex that the one asked is, turned back about
            // the center: the polygon turns and scales about it.
            VecOp::RegularVertex => {
                let (n, k) = (inp[4], inp[5]);
                let (dx, dy) = (want(0) - inp[0], want(1) - inp[1]);
                let (s, c) = fmath::sin_cos(-k * TAU / n);
                let v = [inp[0] + dx * c - dy * s, inp[1] + dx * s + dy * c];
                if v.iter().any(|x| !x.is_finite()) {
                    return false;
                }
                out.group(vec![PointRequest {
                    cells: [inputs[2], inputs[3]],
                    values: v,
                }]);
                true
            }
            VecOp::RegularSizes => {
                let Some(k) = (0..4).find(|&k| desired[k].is_some()) else {
                    return false;
                };
                let r = regular_radius(k as u8, want(k), inp[1]);
                // A negative size is refused (regularPolygon.change).
                if !r.is_finite() || r < 0.0 {
                    return false;
                }
                out.write(inputs[0], r);
                true
            }
            // A side's vector writes what gives it, as its direction says;
            // a side the spline gives is not written.
            VecOp::BezierControl { .. } => {
                use super::bezier_controls::{BOTH, NEXT, PREVIOUS, SYMMETRIC};
                let side = |k: usize| desired[k].is_some() || desired[k + 1].is_some();
                let mut write = |at: usize, v: [f64; 2]| {
                    out.group(vec![PointRequest {
                        cells: [inputs[at], inputs[at + 1]],
                        values: v,
                    }]);
                };
                let (prev, next) = ([want(0), want(1)], [want(2), want(3)]);
                let (s, a, n, b) = (8, 10, 12, 14);
                match inp[7] {
                    SYMMETRIC if side(0) => write(s, prev),
                    SYMMETRIC if side(2) => write(s, [-next[0], -next[1]]),
                    PREVIOUS if side(0) => write(a, prev),
                    NEXT if side(2) => write(n, next),
                    BOTH if side(0) || side(2) => {
                        if side(0) {
                            write(a, prev);
                        }
                        if side(2) {
                            write(b, next);
                        }
                    }
                    _ => return false,
                }
                true
            }
            VecOp::BezierCoordinate { part, .. } => {
                use super::bezier_controls::{BOTH, NEXT, PREVIOUS, SYMMETRIC};
                let next = part >= 2;
                match inp[7] {
                    SYMMETRIC if next => out.write(inputs[8], -want(0)),
                    SYMMETRIC => out.write(inputs[8], want(0)),
                    PREVIOUS if !next => out.write(inputs[9], want(0)),
                    NEXT if next => out.write(inputs[9], want(0)),
                    BOTH => out.write(inputs[if next { 10 } else { 9 }], want(0)),
                    _ => return false,
                }
                true
            }
            VecOp::RegularRadius { from } => {
                let s = regular_size(from, want(0), inp[1]);
                if !s.is_finite() {
                    return false;
                }
                out.write(inputs[0], s);
                true
            }
        }
    }
}

/// `new`, or `old` where the two differ by no more than the rounding of a
/// coordinate of size `scale`. A shape moved without a change of its size
/// writes none: where one value gives both its place and its size, the size
/// it had would be written over the move.
fn unless_rounding(new: f64, old: f64, scale: f64) -> f64 {
    if (new - old).abs() <= 1e-12 * scale {
        old
    } else {
        new
    }
}

/// Writes the two input points (inputs 0, 1 and 2, 3) an inverse moved to
/// `next`, those that changed: `together`, as one point group (two points
/// a whole drag moves, which the engine keeps together against a
/// constrained one), else each as a group of its own (a point and an
/// offset). False when one is not finite.
fn write_points(
    inputs: &[CellIdx],
    inp: &[f64],
    next: &[f64; 4],
    together: bool,
    out: &mut Produced,
) -> bool {
    if next.iter().any(|v| !v.is_finite()) {
        return false;
    }
    let changed: Vec<PointRequest> = (0..2)
        .filter(|&i| next[2 * i] != inp[2 * i] || next[2 * i + 1] != inp[2 * i + 1])
        .map(|i| PointRequest {
            cells: [inputs[2 * i], inputs[2 * i + 1]],
            values: [next[2 * i], next[2 * i + 1]],
        })
        .collect();
    if together {
        if !changed.is_empty() {
            out.group(changed);
        }
    } else {
        for p in changed {
            out.group(vec![p]);
        }
    }
    true
}

/// One coordinate of a [`VecOp::Pair`]'s two outputs from its inputs'.
/// [`pair`] over maths, for a pair one of whose coordinates is a
/// symbolic number (ADR 0139).
pub(crate) fn pair_math(
    by: PairBy,
    p: math_expressions::Expr,
    q: math_expressions::Expr,
) -> (math_expressions::Expr, math_expressions::Expr) {
    use math_expressions::Expr;
    let neg = |e: Expr| Expr::Neg(Box::new(e));
    let half = |e: Expr| Expr::Div(Box::new(e), Box::new(crate::sym::engine::number(2.0)));
    match by {
        PairBy::Offset | PairBy::Corner | PairBy::Square => (p.clone(), Expr::Add(vec![p, q])),
        PairBy::Back => (Expr::Add(vec![p.clone(), neg(q)]), p),
        PairBy::Mirror | PairBy::CornerMirror => (
            p.clone(),
            Expr::Add(vec![
                Expr::Mul(vec![crate::sym::engine::number(2.0), q]),
                neg(p),
            ]),
        ),
        PairBy::Center | PairBy::SquareCenter => (
            Expr::Add(vec![p.clone(), neg(half(q.clone()))]),
            Expr::Add(vec![p, half(q)]),
        ),
        PairBy::Points => (p, q),
    }
}

fn pair(by: PairBy, p: f64, q: f64) -> (f64, f64) {
    match by {
        PairBy::Offset | PairBy::Corner | PairBy::Square => (p, p + q),
        PairBy::Back => (p - q, p),
        PairBy::Mirror | PairBy::CornerMirror => (p, 2.0 * q - p),
        PairBy::Center | PairBy::SquareCenter => (p - q / 2.0, p + q / 2.0),
        PairBy::Points => (p, q),
    }
}

/// The angle at `(inp[2], inp[3])` from the ray through `(inp[0], inp[1])`
/// counterclockwise to the ray through `(inp[4], inp[5])`, in `[0, 2π)`,
/// then the one `reflex` chooses; a blank when a coordinate is not finite,
/// or a ray's point is the vertex, which gives it no direction
/// (angle.degenerate).
fn angle_at(inp: &[f64], reflex: Reflex) -> f64 {
    let (vx, vy) = (inp[2], inp[3]);
    if inp[..6].iter().any(|v| !v.is_finite()) || inp[..2] == inp[2..4] || inp[4..6] == inp[2..4] {
        return crate::program::MISSING;
    }
    let mut r = fmath::atan2(inp[5] - vy, inp[4] - vx) - fmath::atan2(inp[1] - vy, inp[0] - vx);
    if r < 0.0 {
        r += TAU;
    }
    match reflex {
        Reflex::Never if r > PI => TAU - r,
        Reflex::Always if r <= PI => TAU - r,
        _ => r,
    }
}

/// Each of `xs` that is no number, a blank: a measure or a coordinate
/// worked out from what is no number (VALUES-1.2).
fn blank_nans(xs: &mut [f64]) {
    for x in xs.iter_mut().filter(|x| x.is_nan()) {
        *x = crate::program::MISSING;
    }
}

/// A regular polygon's center and first vertex from its inputs, of `n`
/// vertices.
fn regular_center_vertex(n: f64, by: RegularBy, inp: &[f64]) -> ([f64; 2], [f64; 2]) {
    let (p, q) = ([inp[0], inp[1]], [inp[2], inp[3]]);
    match by {
        RegularBy::CenterVertex => (p, q),
        RegularBy::CenterOffset => (p, [p[0] + q[0], p[1] + q[1]]),
        RegularBy::VertexOffset => ([p[0] + q[0], p[1] + q[1]], p),
        // The center is an inradius from the side's midpoint, to its left,
        // computed as the current core does, to the last bit.
        RegularBy::Adjacent => {
            let (sx, sy) = (q[0] - p[0], q[1] - p[1]);
            let side = (sx.powi(2) + sy.powi(2)).sqrt();
            let inradius = side / (2.0 * fmath::tan(PI / n));
            let (ux, uy) = (-sy / side, sx / side);
            (
                [
                    (p[0] + q[0]) / 2.0 + ux * inradius,
                    (p[1] + q[1]) / 2.0 + uy * inradius,
                ],
                p,
            )
        }
    }
}

/// Vertex `k` (from 0) of a regular polygon of `n` vertices about `C`
/// whose first is `V`, from inputs (cx, cy, vx, vy, n, k).
fn regular_vertex(inp: &[f64]) -> [f64; 2] {
    let ([cx, cy], [vx, vy], n, k) = ([inp[0], inp[1]], [inp[2], inp[3]], inp[4], inp[5]);
    let (s, c) = fmath::sin_cos(k * TAU / n);
    let (ux, uy) = (vx - cx, vy - cy);
    [cx + ux * c - uy * s, cy + ux * s + uy * c]
}

/// A regular polygon's size `k` (0 the inradius, 1 the side length, 2 the
/// perimeter, 3 the area) per its circumradius `r`, of `n` vertices.
fn regular_size(k: u8, r: f64, n: f64) -> f64 {
    match k {
        0 => r * fmath::cos(PI / n),
        1 => r * 2.0 * fmath::sin(PI / n),
        2 => r * 2.0 * n * fmath::sin(PI / n),
        _ => r * r * n / 2.0 * fmath::sin(TAU / n),
    }
}

/// The circumradius whose size `k` ([`regular_size`]) is `s`; negative for
/// a negative one, which a polygon can't use.
fn regular_radius(k: u8, s: f64, n: f64) -> f64 {
    match k {
        0..=2 => s / regular_size(k, 1.0, n),
        _ if s < 0.0 => -(-s / regular_size(k, 1.0, n)).sqrt(),
        _ => (s / regular_size(k, 1.0, n)).sqrt(),
    }
}

/// A Bézier spline's point's control vectors toward the previous point
/// and toward the next ([`VecOp::BezierControl`]'s inputs `inp`).
fn bezier_control(first: bool, last: bool, uniform: bool, inp: &[f64]) -> [[f64; 2]; 2] {
    use super::bezier_controls::{BOTH, NEXT, NONE, PREVIOUS, SYMMETRIC};
    let tension = inp[0];
    let p = [inp[3], inp[4]];
    let prev = (!first).then(|| [inp[1], inp[2]]);
    let next = (!last).then(|| [inp[5], inp[6]]);
    let at = |k: usize| [inp[k], inp[k + 1]];
    let neg = |v: [f64; 2]| [-v[0], -v[1]];
    // One side alone, from the neighbor on that side
    // (`curve.control-directions`, #5259), or at an end from the other.
    let toward = |side: Option<[f64; 2]>| super::spline_vector(tension, uniform, side, p, None);
    match inp[7] {
        NONE => {
            let v = super::spline_vector(tension, uniform, prev, p, next);
            [v, neg(v)]
        }
        SYMMETRIC => [at(8), neg(at(8))],
        PREVIOUS => [at(10), toward(next.or(prev))],
        NEXT => [toward(prev.or(next)), at(12)],
        BOTH => [at(10), at(14)],
        _ => [[f64::NAN; 2]; 2],
    }
}

/// The least-squares line `y = m x + k` through the points of `p` (`x1, y1,
/// x2, y2, ...`) whose coordinates are finite, as `[m, k]`: the current
/// core's normal equations, which give slope 0 through the mean when the
/// points share one x. NaN with no such point; the blank where one is
/// missing, both its coordinates blank (VALUES-2.3). A point that is there
/// with one blank coordinate (`(,4)`) is left out, as one with a symbol is
/// (bestFitLine.not-points, #5463).
pub(super) fn best_fit_line(p: &[f64]) -> [f64; 2] {
    let blank = crate::program::is_blank_number;
    if p.as_chunks::<2>()
        .0
        .iter()
        .any(|xy| blank(xy[0]) && blank(xy[1]))
    {
        return [crate::program::MISSING; 2];
    }
    let points = || {
        p.as_chunks::<2>()
            .0
            .iter()
            .filter(|xy| xy[0].is_finite() && xy[1].is_finite())
    };
    let n = points().count() as f64;
    if n == 0.0 {
        return [f64::NAN, f64::NAN];
    }
    let (mx, my) = points().fold((0.0, 0.0), |(sx, sy), xy| (sx + xy[0], sy + xy[1]));
    let (mx, my) = (mx / n, my / n);
    let (sxx, sxy) = points().fold((0.0, 0.0), |(sxx, sxy), xy| {
        let dx = xy[0] - mx;
        (sxx + dx * dx, sxy + dx * (xy[1] - my))
    });
    let m = if sxx == 0.0 { 0.0 } else { sxy / sxx };
    [m, my - m * mx]
}

/// Where the line through `inp[0..4]` crosses the one through `inp[4..8]`,
/// as the current core finds it; None when they are parallel or the same
/// (to within 1e-14), a coordinate is not finite, or a segment among them
/// misses the crossing.
/// A figure an [`VecOp::Intersect`] meets another at: its cells, in
/// order, are a line's or segment's two points, a circle's center and
/// radius, or a polygon's or polyline's vertices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Figure {
    /// A line through two points, or the segment between them.
    Line {
        /// Whether it is the segment.
        segment: bool,
    },
    /// A circle: its center and radius.
    Circle,
    /// A polygon (`closed`) or polyline of `n` vertices.
    Poly {
        /// How many vertices.
        n: u8,
        /// Whether its last vertex joins its first.
        closed: bool,
    },
    /// A regular polygon: its center, its first vertex and how many
    /// vertices it has, a live count (ADR 0091).
    Regular {
        /// The most edges whose meetings with a circle, or with another
        /// regular polygon, there is room for.
        edges: u8,
    },
}

impl Figure {
    /// How many cells it takes among the inputs.
    pub const fn n_in(self) -> usize {
        match self {
            Figure::Line { .. } => 4,
            Figure::Circle => 3,
            Figure::Poly { n, .. } => 2 * n as usize,
            Figure::Regular { .. } => 5,
        }
    }

    /// How many edges a polygon or polyline has; 1 for anything else.
    fn edges(self) -> usize {
        match self {
            Figure::Poly { n, closed: true } if n > 2 => n as usize,
            Figure::Poly { n, .. } => (n as usize).saturating_sub(1),
            Figure::Regular { edges } => edges as usize,
            _ => 1,
        }
    }

    /// The most points two figures meet at, the cap of their capped list:
    /// one where two lines or segments cross, two where a circle meets
    /// one, a polygon's or polyline's as many as its edges' together, but
    /// a regular polygon's, convex, two with each line or edge.
    pub fn cap(a: Figure, b: Figure) -> usize {
        match (a, b) {
            (Figure::Regular { edges: m }, Figure::Regular { edges: n }) => {
                return 2 * m.min(n) as usize;
            }
            (Figure::Regular { .. }, Figure::Line { .. } | Figure::Poly { .. }) => {
                return 2 * b.edges();
            }
            (Figure::Line { .. } | Figure::Poly { .. }, Figure::Regular { .. }) => {
                return 2 * a.edges();
            }
            _ => {}
        }
        let per_edge = match (a, b) {
            (Figure::Circle, _) | (_, Figure::Circle) => 2,
            _ => 1,
        };
        a.edges() * b.edges() * per_edge
    }

    /// The figure as pieces a meeting is found between, each with its
    /// cells: a polygon's or polyline's edges as segments, else itself.
    fn pieces(self, cells: &[f64]) -> Vec<(Figure, [f64; 4])> {
        match self {
            Figure::Poly { n, .. } => (0..self.edges())
                .map(|k| {
                    let (p, q) = (k, (k + 1) % n as usize);
                    (
                        Figure::Line { segment: true },
                        [
                            cells[2 * p],
                            cells[2 * p + 1],
                            cells[2 * q],
                            cells[2 * q + 1],
                        ],
                    )
                })
                .collect(),
            Figure::Regular { .. } => {
                let n = cells[4];
                let at = |k: usize| {
                    regular_vertex(&[cells[0], cells[1], cells[2], cells[3], n, k as f64])
                };
                // Its count is a whole number, at most `MAX_PLACED_VERTICES`.
                let n = if n >= 1.0 {
                    (n as usize).min(crate::limits::MAX_PLACED_VERTICES)
                } else {
                    0
                };
                (0..n)
                    .map(|k| {
                        let ([x1, y1], [x2, y2]) = (at(k), at((k + 1) % n));
                        (Figure::Line { segment: true }, [x1, y1, x2, y2])
                    })
                    .collect()
            }
            f => {
                let mut c = [f64::NAN; 4];
                c[..f.n_in()].copy_from_slice(&cells[..f.n_in()]);
                vec![(f, c)]
            }
        }
    }
}

/// Where figures `a` and `b` meet, from their cells `inp`, in the current
/// core's order: by piece of `a`, then piece of `b`, a point found twice
/// kept once where a polygon or polyline is one of them.
fn intersect(a: Figure, b: Figure, inp: &[f64]) -> Vec<[f64; 2]> {
    let (ca, cb) = inp.split_at(a.n_in());
    let mut points: Vec<[f64; 2]> = Vec::new();
    // The ends two segments along one line share, after the crossings.
    let mut ends: Vec<[f64; 2]> = Vec::new();
    for (fa, xa) in a.pieces(ca) {
        for (fb, xb) in b.pieces(cb) {
            points.extend(meet(fa, &xa, fb, &xb));
            let segment = Figure::Line { segment: true };
            if (fa, fb) == (segment, segment) {
                ends.extend(shared_end(&xa, &xb));
            }
        }
    }
    points.append(&mut ends);
    // A regular polygon's vertices are turned about its center, so a point
    // two of its edges share is found apart by rounding: one all the same.
    let regular = |f| matches!(f, Figure::Regular { .. });
    let near = if regular(a) || regular(b) {
        let size = |p: &[f64; 2]| p[0].abs().max(p[1].abs());
        1e-12 * points.iter().map(size).fold(1.0, f64::max)
    } else {
        0.0
    };
    let poly = |f| regular(f) || matches!(f, Figure::Poly { .. });
    if poly(a) || poly(b) {
        let mut kept: Vec<[f64; 2]> = Vec::with_capacity(points.len());
        for p in points {
            let same = |q: &[f64; 2]| (p[0] - q[0]).abs() <= near && (p[1] - q[1]).abs() <= near;
            if !kept.iter().any(same) {
                kept.push(p);
            }
        }
        points = kept;
    }
    points
}

/// Where two lines, segments or circles meet.
fn meet(a: Figure, xa: &[f64; 4], b: Figure, xb: &[f64; 4]) -> Vec<[f64; 2]> {
    match (a, b) {
        (Figure::Line { segment: s1 }, Figure::Line { segment: s2 }) => {
            let mut inp = [0.0; 8];
            inp[..4].copy_from_slice(xa);
            inp[4..].copy_from_slice(xb);
            intersect_lines(&inp, s1, s2).map_or(Vec::new(), |(x, y)| vec![[x, y]])
        }
        (Figure::Circle, Figure::Circle) => intersect_circles(xa, xb),
        (Figure::Line { segment }, Figure::Circle) => intersect_line_circle(xa, segment, xb),
        (Figure::Circle, Figure::Line { segment }) => intersect_line_circle(xb, segment, xa),
        _ => Vec::new(),
    }
}

/// Where two circles (center, radius) meet, as the current core's
/// `intersectTwoCircles` finds it: nowhere for one center.
fn intersect_circles(c1: &[f64], c2: &[f64]) -> Vec<[f64; 2]> {
    let (x1, y1, r1, x2, y2, r2) = (c1[0], c1[1], c1[2], c2[0], c2[1], c2[2]);
    if ![x1, y1, r1, x2, y2, r2].iter().all(|v| v.is_finite()) {
        return Vec::new();
    }
    let (dx, dy) = (x2 - x1, y2 - y1);
    let dr2 = r1 * r1 - r2 * r2;
    let sr2 = r1 * r1 + r2 * r2;
    let dist2 = dx * dx + dy * dy;
    if dist2 == 0.0 {
        return Vec::new();
    }
    let d = 2.0 * sr2 / dist2 - dr2 * dr2 / (dist2 * dist2) - 1.0;
    if d < 0.0 {
        return Vec::new();
    }
    let c = dr2 / (2.0 * dist2);
    let (x, y) = ((x1 + x2) / 2.0 + c * dx, (y1 + y2) / 2.0 + c * dy);
    if d == 0.0 {
        return vec![[x, y]];
    }
    let h = d.sqrt() / 2.0;
    vec![[x + h * dy, y - h * dx], [x - h * dy, y + h * dx]]
}

/// Where a line or segment (two points) meets a circle (center, radius),
/// as the current core's `intersectLineAndCircle` finds it.
fn intersect_line_circle(l: &[f64], segment: bool, c: &[f64]) -> Vec<[f64; 2]> {
    let (cx, cy, r) = (c[0], c[1], c[2]);
    if !l[..4].iter().chain(&c[..3]).all(|v| v.is_finite()) {
        return Vec::new();
    }
    let (x1, y1, x2, y2) = (l[0] - cx, l[1] - cy, l[2] - cx, l[3] - cy);
    let (dx, dy) = (x2 - x1, y2 - y1);
    let dr2 = dx * dx + dy * dy;
    if dr2 == 0.0 {
        return Vec::new();
    }
    let det = x1 * y2 - x2 * y1;
    let d = r * r * dr2 - det * det;
    if d < 0.0 {
        return Vec::new();
    }
    let (x, y) = (cx + det * dy / dr2, cy - det * dx / dr2);
    let mut points = if d == 0.0 {
        vec![[x, y]]
    } else {
        let sq = d.sqrt();
        let sign = if dy < 0.0 { -1.0 } else { 1.0 };
        let (xs, ys) = (sign * dx * sq / dr2, dy.abs() * sq / dr2);
        vec![[x + xs, y + ys], [x - xs, y - ys]]
    };
    if segment {
        // Between the endpoints, along x unless the segment is vertical.
        points.retain(|&[x, y]| {
            let (x, y) = (x - cx, y - cy);
            if x2 != x1 {
                x >= x1.min(x2) && x <= x1.max(x2)
            } else {
                y >= y1.min(y2) && y <= y1.max(y2)
            }
        });
    }
    points
}

/// The end that segments `a` and `b` along one line share, where they share
/// nothing else; None where they overlap, are apart or aren't along one
/// line (`intersection.points`, #5541).
fn shared_end(a: &[f64; 4], b: &[f64; 4]) -> Option<[f64; 2]> {
    let &[x1, y1, x2, y2] = a;
    let &[x3, y3, x4, y4] = b;
    let d = (x1 - x2) * (y3 - y4) - (x3 - x4) * (y1 - y2);
    // As `intersect_lines` tells parallel ones, whose crossing it leaves.
    if d.is_nan() || d.abs() >= 1e-14 {
        return None;
    }
    let ways = |[p, q]: [[f64; 2]; 2]| [(p, q), (q, p)];
    for (p, q) in ways([[x1, y1], [x2, y2]]) {
        for (r, s) in ways([[x3, y3], [x4, y4]]) {
            // They go opposite ways from the end they share.
            let along = (q[0] - p[0]) * (s[0] - p[0]) + (q[1] - p[1]) * (s[1] - p[1]);
            if p == r && along <= 0.0 {
                return Some(p);
            }
        }
    }
    None
}

fn intersect_lines(inp: &[f64], segment1: bool, segment2: bool) -> Option<(f64, f64)> {
    let [x1, y1, x2, y2, x3, y3, x4, y4] = <[f64; 8]>::try_from(&inp[..8]).ok()?;
    if !inp[..8].iter().all(|v| v.is_finite()) {
        return None;
    }
    let (dx12, dx34, dy12, dy34) = (x1 - x2, x3 - x4, y1 - y2, y3 - y4);
    let d = dx12 * dy34 - dx34 * dy12;
    if d.abs() < 1e-14 {
        return None;
    }
    let (dx13, dy13) = (x1 - x3, y1 - y3);
    let misses = |num: f64| {
        let num = num * d.signum();
        num < 0.0 || num > d.abs()
    };
    if segment1 && misses(dx13 * dy34 - dy13 * dx34) {
        return None;
    }
    if segment2 && misses(dx13 * dy12 - dy13 * dx12) {
        return None;
    }
    let det12 = x1 * y2 - x2 * y1;
    let det34 = x3 * y4 - x4 * y3;
    Some((
        (det12 * dx34 - det34 * dx12) / d,
        (det12 * dy34 - det34 * dy12) / d,
    ))
}

/// The parabola with vertex (x, y) and leading coefficient `a`.
fn parabola_at_vertex(a: f64, x: f64, y: f64) -> [f64; 3] {
    [a, -2.0 * a * x, a * x * x + y]
}

/// The parabola through (x1, y1) and (x2, y2) with leading coefficient
/// `a`; at the vertex when they are the same point; NaN when they differ
/// only in y.
fn parabola_through_two(a: f64, [x1, y1]: [f64; 2], [x2, y2]: [f64; 2]) -> [f64; 3] {
    if x1 == x2 {
        if y1 == y2 {
            parabola_at_vertex(a, x1, y1)
        } else {
            [f64::NAN; 3]
        }
    } else {
        let b = (y1 - y2 - a * (x1 * x1 - x2 * x2)) / (x1 - x2);
        [a, b, y1 - a * x1 * x1 - b * x1]
    }
}

/// The vertex of `y = a x² + b x + c`; blank when `a` is 0 (a line has
/// none, VALUES-2.3, #5871).
fn parabola_vertex(a: f64, b: f64, c: f64) -> [f64; 2] {
    if a == 0.0 {
        return [crate::program::MISSING; 2];
    }
    let x = -b / (2.0 * a);
    [x, c - b * b / (4.0 * a)]
}

/// A [`VecOp::Parabola`]'s (a, b, c) from its inputs, as the current core
/// computes them: NaN when a coordinate is not finite or the points allow
/// no parabola.
fn parabola(inp: &[f64], through: usize, vertex: bool) -> [f64; 3] {
    if inp.iter().any(|v| !v.is_finite()) {
        return [f64::NAN; 3];
    }
    if through == 0 && !vertex {
        return [inp[0], inp[1], inp[2]];
    }
    let a = inp[0];
    let points = if vertex { &inp[3..] } else { &inp[1..] };
    let pt = |i: usize| [points[2 * i], points[2 * i + 1]];
    if vertex {
        let (vx, vy) = (inp[1], inp[2]);
        return match through {
            0 => parabola_at_vertex(a, vx, vy),
            1 => {
                let [px, py] = pt(0);
                if px == vx {
                    // A point on the vertex says nothing of `a`; one above
                    // or below it allows no parabola.
                    if py == vy {
                        parabola_at_vertex(a, vx, vy)
                    } else {
                        [f64::NAN; 3]
                    }
                } else {
                    parabola_at_vertex((py - vy) / ((px - vx) * (px - vx)), vx, vy)
                }
            }
            _ => [f64::NAN; 3],
        };
    }
    match through {
        1 => {
            let [x, y] = pt(0);
            parabola_at_vertex(a, x, y)
        }
        2 => parabola_through_two(a, pt(0), pt(1)),
        3 => {
            let ([x1, y1], [x2, y2], [x3, y3]) = (pt(0), pt(1), pt(2));
            let (u1, u2) = (x1 * x1 - x3 * x3, x2 * x2 - x3 * x3);
            let (v1, v2) = (x1 - x3, x2 - x3);
            let (z1, z2) = (y1 - y3, y2 - y3);
            let det = u1 * v2 - u2 * v1;
            if det != 0.0 {
                let a = (z1 * v2 - z2 * v1) / det;
                let b = (z2 * u1 - z1 * u2) / det;
                return [a, b, y1 - b * x1 - a * x1 * x1];
            }
            // Points that coincide count once; two at one x but different
            // y allow no parabola.
            let same = |p: [f64; 2], q: [f64; 2]| p == q;
            let (p1, p2, p3) = (pt(0), pt(1), pt(2));
            if same(p1, p2) && same(p1, p3) {
                parabola_at_vertex(a, x1, y1)
            } else if same(p1, p2) {
                parabola_through_two(a, p1, p3)
            } else if same(p1, p3) || same(p2, p3) {
                parabola_through_two(a, p1, p2)
            } else {
                [f64::NAN; 3]
            }
        }
        _ => [f64::NAN; 3],
    }
}

/// A [`VecOp::Parabola`]'s inverse, as the current core's: the vertex
/// moves to the vertex of the parabola `abc` asks for and each point
/// moves vertically onto it (with a vertex, the point moves sideways with
/// the vertex first; points that coincide move together to the vertex);
/// the leading coefficient is written when `a` was asked. False when the
/// parabola asked for has no finite vertex where one is needed.
/// The places, from 1, whose rank is set (above 0), in the order of
/// their ranks, a tie by place (`VecOp::ChosenPlaces`).
pub(super) fn chosen_places(ranks: &[f64]) -> Vec<usize> {
    let mut chosen: Vec<(f64, usize)> = ranks
        .iter()
        .enumerate()
        .filter(|&(_, &r)| r > 0.0)
        .map(|(j, &r)| (r, j + 1))
        .collect();
    chosen.order_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    chosen.into_iter().map(|(_, j)| j).collect()
}

/// `VecOp::ChosenPlaces`'s inverse: each entry asked put in the list of
/// the places chosen (past its end, added), a place listed twice kept
/// once, the list in place order, and every rank written so; false for
/// an entry asked that names no place.
fn invert_chosen_places(
    n: usize,
    inputs: &[CellIdx],
    inp: &[f64],
    desired: &[Option<f64>],
    out: &mut Produced,
) -> bool {
    if desired[n].is_some() {
        return false;
    }
    let mut places = chosen_places(&inp[..n]);
    for (k, d) in desired.iter().enumerate() {
        let Some(d) = *d else { continue };
        if d.fract() != 0.0 || d < 1.0 || d > n as f64 {
            return false;
        }
        match places.get_mut(k) {
            Some(p) => *p = d as usize,
            None => places.push(d as usize),
        }
    }
    places.order();
    places.dedup();
    let mut ranks = vec![0.0; n];
    for (r, &p) in places.iter().enumerate() {
        ranks[p - 1] = (r + 1) as f64;
    }
    for (k, r) in ranks.into_iter().enumerate() {
        out.write(inputs[k], r);
    }
    true
}

fn invert_parabola(
    through: usize,
    vertex: bool,
    inputs: &[CellIdx],
    inp: &[f64],
    [a, b, c]: [f64; 3],
    asked_a: bool,
    out: &mut Produced,
) -> bool {
    if ![a, b, c].iter().all(|v| v.is_finite()) || inp.iter().any(|v| !v.is_finite()) {
        return false;
    }
    if through == 0 && !vertex {
        // The coefficients themselves.
        if asked_a {
            out.write(inputs[0], a);
        }
        for (k, v) in [(1, b), (2, c)] {
            if v != inp[k] {
                out.write(inputs[k], v);
            }
        }
        return true;
    }
    let first = if vertex { 3 } else { 1 };
    let pt = |i: usize| [inp[first + 2 * i], inp[first + 2 * i + 1]];
    let on = |x: f64| [x, (a * x + b) * x + c];
    let top = || parabola_vertex(a, b, c);
    let mut moves: Vec<(usize, [f64; 2])> = Vec::new();
    if vertex {
        let v = top();
        moves.push((1, v));
        if through == 1 {
            let dx = v[0] - inp[1];
            moves.push((first, on(pt(0)[0] + dx)));
        }
    } else {
        let xs: Vec<f64> = (0..through).map(|i| pt(i)[0]).collect();
        let distinct = |i: usize| !xs[..i].contains(&xs[i]);
        let n_distinct = (0..through).filter(|&i| distinct(i)).count();
        // One point, or points all at one x: they go to the vertex.
        let all_at_vertex = n_distinct == 1;
        for (i, &x) in xs.iter().enumerate() {
            moves.push((first + 2 * i, if all_at_vertex { top() } else { on(x) }));
        }
    }
    if moves.iter().flat_map(|(_, p)| p).any(|v| !v.is_finite()) {
        return false;
    }
    for (k, [x, y]) in moves {
        out.group(vec![PointRequest {
            cells: [inputs[k], inputs[k + 1]],
            values: [x, y],
        }]);
    }
    if asked_a {
        out.write(inputs[0], a);
    }
    true
}

// ---------------------------------------------------------------------------
// Rigid shape inverse
// ---------------------------------------------------------------------------

/// The point a shape of `n` points turns about, from its instruction's
/// inputs.
pub(crate) fn shape_pivot(n: usize, pivot: Pivot, inp: &[f64]) -> (f64, f64) {
    match pivot {
        Pivot::Centroid => centroid(inp, n),
        Pivot::Vertex(k) if (k as usize) < n => (inp[2 * k as usize], inp[2 * k as usize + 1]),
        Pivot::Vertex(_) => centroid(inp, n),
        Pivot::Point => {
            let (x, y) = (inp[2 * n], inp[2 * n + 1]);
            if x.is_finite() && y.is_finite() {
                (x, y)
            } else {
                centroid(inp, n)
            }
        }
    }
}

fn invert_rigid(
    n: usize,
    opts: RigidOpts,
    inputs: &[CellIdx],
    inp: &[f64],
    desired: &[Option<f64>],
    out: &mut Produced,
) -> bool {
    let specified: Vec<usize> = (0..n)
        .filter(|&i| desired[2 * i].is_some() || desired[2 * i + 1].is_some())
        .collect();
    if specified.is_empty() {
        return false;
    }
    let requested: Vec<f64> = (0..2 * n).map(|k| desired[k].unwrap_or(inp[k])).collect();
    if requested.iter().any(|v| !v.is_finite()) {
        return false;
    }
    {
        let RigidOpts {
            dilate,
            rotate,
            translate,
            pivot,
            counted: _,
        } = opts;
        let min_shrink = inp[2 * n + 2];
        let one = specified.len() == 1;
        let (rotate, dilate) = (one && rotate, one && dilate);
        if !(rotate || dilate || translate) {
            return false;
        }
        let (px, py) = shape_pivot(n, pivot, inp);
        let target: Vec<f64> = if rotate || dilate {
            let i = specified[0];
            let (ox, oy) = (inp[2 * i] - px, inp[2 * i + 1] - py);
            let (mx, my) = (requested[2 * i] - px, requested[2 * i + 1] - py);
            let om2 = ox * ox + oy * oy;
            // The vertex a shape scales about scales, and turns, nothing.
            if om2 == 0.0 && dilate {
                return false;
            }
            let (c, s) = if rotate {
                let theta = fmath::atan2(my, mx) - fmath::atan2(oy, ox);
                let stretch = if dilate {
                    // No nearer the pivot than `min_shrink` (#4142).
                    (mx * mx + my * my).sqrt().max(min_shrink) / om2.sqrt()
                } else {
                    1.0
                };
                (stretch * fmath::cos(theta), stretch * fmath::sin(theta))
            } else {
                // Dilation only: project the drag onto the vertex's ray and
                // refuse to shrink below `min_shrink`.
                let om = om2.sqrt();
                let dot = mx * ox + my * oy;
                let factor = if matches!(
                    dot.partial_cmp(&(min_shrink * om)),
                    None | Some(std::cmp::Ordering::Less)
                ) {
                    min_shrink / om
                } else {
                    dot / om2
                };
                (factor, 0.0)
            };
            (0..n)
                .flat_map(|j| {
                    let (rx, ry) = (inp[2 * j] - px, inp[2 * j + 1] - py);
                    [c * rx - s * ry + px, s * rx + c * ry + py]
                })
                .collect()
        } else {
            // Translate by the smallest requested shift in each axis.
            let mut min = [f64::INFINITY, f64::INFINITY];
            for k in 0..2 * n {
                if let Some(v) = desired[k] {
                    let d = v - inp[k];
                    if d.abs() < min[k % 2].abs() {
                        min[k % 2] = d;
                    }
                }
            }
            for m in &mut min {
                if !m.is_finite() {
                    *m = 0.0;
                }
            }
            (0..2 * n).map(|k| inp[k] + min[k % 2]).collect()
        };
        for k in 0..2 * n {
            out.write(inputs[k], target[k]);
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

fn close_rel(a: f64, b: f64) -> bool {
    let scale = a.abs().max(b.abs()).max(1.0);
    (a - b).abs() <= 1e-12 * scale
}

fn unit(x: f64, y: f64) -> (f64, f64) {
    let m = fmath::hypot(x, y);
    if m == 0.0 {
        (f64::NAN, f64::NAN)
    } else {
        (x / m, y / m)
    }
}

/// Unit direction, or straight up when the two points coincide.
fn direction_or_up(x: f64, y: f64) -> (f64, f64) {
    let m = fmath::hypot(x, y);
    if m == 0.0 || !m.is_finite() {
        (0.0, 1.0)
    } else {
        (x / m, y / m)
    }
}

/// How many coordinates a [`VecOp::Magnitude`] may read.
const MAGNITUDE_DIMS: usize = 4;

/// The coordinates a [`VecOp::Magnitude`] of inputs `inp` measures; none
/// for a count that is not one of theirs.
pub(crate) fn magnitude_of(inp: &[f64]) -> Option<&[f64]> {
    let d = active_branch(inp[0], MAGNITUDE_DIMS as u8)?;
    Some(&inp[1..=d])
}

/// (cos θ, sin θ) for θ = atan(m), exact for the axis cases.
fn slope_direction(m: f64) -> (f64, f64) {
    if m == 0.0 {
        (1.0, 0.0)
    } else if m == f64::INFINITY {
        (0.0, 1.0)
    } else if m == f64::NEG_INFINITY {
        (0.0, -1.0)
    } else {
        let t = fmath::atan(m);
        (fmath::cos(t), fmath::sin(t))
    }
}

/// A [`VecOp::SegmentPolar`]'s two ends from its inputs (P, m, L, t).
fn segment_polar(inp: &[f64]) -> [f64; 4] {
    let ([px, py], m, l, t) = ([inp[0], inp[1]], inp[2], inp[3], inp[4]);
    // At length zero the ends coincide whatever the slope.
    let (dx, dy) = if l == 0.0 {
        (0.0, 0.0)
    } else {
        let (cx, cy) = slope_direction(m);
        (l * cx, l * cy)
    };
    [
        px - t * dx,
        py - t * dy,
        px + (1.0 - t) * dx,
        py + (1.0 - t) * dy,
    ]
}

/// The slope and signed length that put `e2` from `e1` along `dir(m)`, as
/// the current core's `getSlopeAndSignedLength`: the length carries the
/// sign of the run; a vertical segment's slope is ∞, whichever way it
/// points, and its length carries the sign of the rise, where the slope
/// is the author's (#3250, #4424); else its slope is ±∞ and its length
/// the distance, as the current core's. Ends that coincide keep
/// `fallback` with length 0.
fn slope_and_signed_length(
    e1: [f64; 2],
    e2: [f64; 2],
    fallback: f64,
    slope_written: bool,
) -> (f64, f64) {
    let (dx, dy) = (e2[0] - e1[0], e2[1] - e1[1]);
    if dx == 0.0 && dy == 0.0 {
        (fallback, 0.0)
    } else if dx == 0.0 && slope_written {
        (f64::INFINITY, dy)
    } else if dx == 0.0 {
        (f64::INFINITY.copysign(dy), dy.abs())
    } else {
        (dy / dx, fmath::hypot(dx, dy) * dx.signum())
    }
}

/// Outputs of numbers that make no shape, blank: where every input is a
/// number and an output is NaN, every output is the missing value
/// (VALUES-1.2, #4168). An input that is no number keeps its NaN.
fn no_shape(inp: &[f64], out: &mut [f64]) {
    if out.iter().any(|x| x.is_nan()) && !inp.iter().any(|x| x.is_nan()) {
        out.fill(crate::program::MISSING);
    }
}

fn centroid(p: &[f64], n: usize) -> (f64, f64) {
    let (mut sx, mut sy) = (0.0, 0.0);
    for i in 0..n {
        sx += p[2 * i];
        sy += p[2 * i + 1];
    }
    (sx / n as f64, sy / n as f64)
}

/// The perimeter of the polygon of `n` points, without its closing edge
/// unless `closed`, and the area it encloses, as the current core's
/// `perimeter`, `length` and `area` compute them.
fn polygon_measures(p: &[f64], n: usize, closed: bool) -> [f64; 2] {
    let at = |i: usize| [p[2 * (i % n)], p[2 * (i % n) + 1]];
    let (mut perimeter, mut area2) = (0.0, 0.0);
    for i in 0..n {
        let ([x0, y0], [x1, y1]) = (at(i), at(i + 1));
        // As the current core sums them, to the last bit.
        let (dx, dy) = (x1 - x0, y1 - y0);
        if closed || i + 1 < n {
            perimeter += (dx * dx + dy * dy).sqrt();
        }
        area2 += at(i + 1)[1] * (at(i + 2)[0] - x0);
    }
    [perimeter, (area2 / 2.0).abs()]
}

/// Midpoint of two points, or circumcenter of three (NaN when collinear;
/// coincident points fall back to the center of the distinct ones).
fn center_of_points(p: &[f64], n: usize) -> (f64, f64) {
    if n == 2 {
        return ((p[0] + p[2]) / 2.0, (p[1] + p[3]) / 2.0);
    }
    let (ax, ay, bx, by, cx, cy) = (p[0], p[1], p[2], p[3], p[4], p[5]);
    let same = |x1: f64, y1: f64, x2: f64, y2: f64| x1 == x2 && y1 == y2;
    if same(ax, ay, bx, by) && same(ax, ay, cx, cy) {
        return (ax, ay);
    }
    if same(ax, ay, bx, by) {
        return ((ax + cx) / 2.0, (ay + cy) / 2.0);
    }
    if same(ax, ay, cx, cy) || same(bx, by, cx, cy) {
        return ((ax + bx) / 2.0, (ay + by) / 2.0);
    }
    let d = 2.0 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
    if d == 0.0 {
        return (f64::NAN, f64::NAN);
    }
    let (a2, b2, c2) = (ax * ax + ay * ay, bx * bx + by * by, cx * cx + cy * cy);
    let ux = (a2 * (by - cy) + b2 * (cy - ay) + c2 * (ay - by)) / d;
    let uy = (a2 * (cx - bx) + b2 * (ax - cx) + c2 * (bx - ax)) / d;
    (ux, uy)
}

/// The current core's closed form for a circle of radius `r` through two
/// points: NaN when the points are too far apart, the point-on-top rule
/// when they coincide.
fn circle_two_points_radius(x1: f64, y1: f64, x2: f64, y2: f64, r: f64) -> (f64, f64) {
    let dist2 = (x1 - x2).powi(2) + (y1 - y2).powi(2);
    let r2 = r * r;
    if r < 0.0 || 4.0 * r2 < dist2 {
        return (f64::NAN, f64::NAN);
    }
    if dist2 == 0.0 {
        return (x1, y1 - r);
    }
    let root = ((4.0 * r2 - dist2) * dist2).sqrt();
    let cx = 0.5 * (dist2 * (x1 + x2) + (y1 - y2) * root) / dist2;
    let cy = 0.5 * (dist2 * (y1 + y2) + (x2 - x1) * root) / dist2;
    (cx, cy)
}

/// Two points on ax + by + c = 0, oriented as the current core orients them
/// (toward +x, or +y for a vertical line).
fn line_points_from_coeffs(a: f64, b: f64, c: f64) -> [f64; 4] {
    let denom = a * a + b * b;
    if denom == 0.0 || !denom.is_finite() || !c.is_finite() {
        return [f64::NAN; 4];
    }
    let sign = if b > 0.0 {
        -1.0
    } else if b < 0.0 {
        1.0
    } else if a < 0.0 {
        -1.0
    } else {
        1.0
    };
    let (ax, bx, cx) = (a * sign, b * sign, c * sign);
    [
        (2.0 * bx - ax * cx) / denom,
        (-2.0 * ax - bx * cx) / denom,
        (bx - ax * cx) / denom,
        -(ax + bx * cx) / denom,
    ]
}

impl VecOp {
    /// The point of a projection's curve nearest (x, y); `onto` is the
    /// circle (cx, cy, r) or the line's two points.
    #[inline]
    fn project(&self, x: f64, y: f64, onto: &[f64]) -> (f64, f64) {
        match self {
            VecOp::ProjectCircle => project_circle(x, y, onto[0], onto[1], onto[2]),
            _ => project_line(x, y, onto[0], onto[1], onto[2], onto[3]),
        }
    }
}

fn project_circle(x: f64, y: f64, cx: f64, cy: f64, r: f64) -> (f64, f64) {
    let (dx, dy) = (x - cx, y - cy);
    let m = fmath::hypot(dx, dy);
    if m == 0.0 {
        return (cx, cy + r);
    }
    (cx + dx / m * r, cy + dy / m * r)
}

fn project_line(x: f64, y: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> (f64, f64) {
    let (dx, dy) = (x2 - x1, y2 - y1);
    let len2 = dx * dx + dy * dy;
    if len2 == 0.0 {
        return (x1, y1);
    }
    let t = ((x - x1) * dx + (y - y1) * dy) / len2;
    (x1 + t * dx, y1 + t * dy)
}

/// Every input a vector inverse writes, as a scalar write or a point of a
/// group, is one [`VecOp::writes`] declares; and every inverse round-trips:
/// what it writes, evaluated again, gives the requested outputs, or a
/// projection that asking again leaves where it is.
#[cfg(test)]
mod writes {
    use super::*;

    fn ops() -> Vec<VecOp> {
        let dilating = RigidOpts {
            dilate: true,
            pivot: Pivot::Point,
            ..RigidOpts::RIGID
        };
        let fixed_pivot = RigidOpts {
            rotate: false,
            dilate: true,
            pivot: Pivot::Vertex(1),
            ..RigidOpts::RIGID
        };
        vec![
            VecOp::Shape {
                n: 3,
                opts: RigidOpts::RIGID,
            },
            VecOp::Shape {
                n: 3,
                opts: dilating,
            },
            VecOp::Shape {
                n: 2,
                opts: fixed_pivot,
            },
            VecOp::CircleCenterPoint,
            VecOp::Magnitude,
            VecOp::CirclePoints { n: 2 },
            VecOp::CirclePoints { n: 3 },
            VecOp::CircleTwoPointsRadius,
            VecOp::PolarSlope,
            VecOp::PolarDirection {
                perpendicular: false,
            },
            VecOp::PolarDirection {
                perpendicular: true,
            },
            VecOp::LinePointsFromCoeffs,
            VecOp::ProjectCircle,
            VecOp::ProjectLine,
            VecOp::First { n: 2 },
            VecOp::Choose { n: 3 },
            VecOp::ChooseY { n: 3 },
            VecOp::WeightedMean { n: 2 },
            VecOp::Clamp,
            VecOp::Centroid { n: 3 },
            VecOp::SequencePick { n_exclude: 0 },
            VecOp::SequencePick { n_exclude: 2 },
            VecOp::Reduce {
                op: Reduction::Sum,
                n: 3,
            },
            VecOp::Reduce {
                op: Reduction::Variance,
                n: 4,
            },
            VecOp::Reduce {
                op: Reduction::Between,
                n: 4,
            },
            VecOp::Wrap,
            VecOp::Pair {
                by: PairBy::Offset,
                dim: 2,
            },
            VecOp::Pair {
                by: PairBy::Offset,
                dim: 1,
            },
            VecOp::Pair {
                by: PairBy::Back,
                dim: 2,
            },
            VecOp::Pair {
                by: PairBy::Back,
                dim: 1,
            },
            VecOp::Pair {
                by: PairBy::Mirror,
                dim: 2,
            },
            VecOp::Pair {
                by: PairBy::Mirror,
                dim: 1,
            },
            VecOp::Pair {
                by: PairBy::Center,
                dim: 2,
            },
            VecOp::Pair {
                by: PairBy::Center,
                dim: 1,
            },
            VecOp::Pair {
                by: PairBy::Points,
                dim: 2,
            },
            VecOp::Pair {
                by: PairBy::Corner,
                dim: 1,
            },
            VecOp::Pair {
                by: PairBy::CornerMirror,
                dim: 2,
            },
            VecOp::Extent,
            VecOp::Span,
            VecOp::AngleAt {
                reflex: Reflex::Never,
            },
            VecOp::AngleAt {
                reflex: Reflex::Always,
            },
            VecOp::PolygonMeasures { n: 3, closed: true },
            VecOp::Turn,
            VecOp::Attract,
            VecOp::HeldIn,
            VecOp::SegmentPolar {
                slope_written: true,
            },
            VecOp::SegmentMirror,
            VecOp::SegmentMeasures,
            VecOp::RegularFrame {
                by: RegularBy::CenterVertex,
            },
            VecOp::RegularFrame {
                by: RegularBy::CenterOffset,
            },
            VecOp::RegularFrame {
                by: RegularBy::VertexOffset,
            },
            VecOp::RegularFrame {
                by: RegularBy::Adjacent,
            },
            VecOp::RegularVertex,
            VecOp::RegularSizes,
            VecOp::RegularRadius { from: 0 },
            VecOp::RegularRadius { from: 3 },
            VecOp::BezierControl {
                first: false,
                last: false,
                uniform: false,
            },
            VecOp::BezierControl {
                first: true,
                last: false,
                uniform: true,
            },
            VecOp::BezierCoordinate {
                first: false,
                last: false,
                uniform: false,
                part: 1,
            },
            VecOp::BezierCoordinate {
                first: true,
                last: false,
                uniform: true,
                part: 2,
            },
            VecOp::Scan {
                op: Scan::Sum,
                n: 3,
            },
            VecOp::Scan {
                op: Scan::Max,
                n: 3,
            },
            VecOp::Scan {
                op: Scan::Differences,
                n: 3,
            },
            VecOp::Sort {
                n: 3,
                decreasing: false,
            },
            VecOp::Shuffle { n: 3 },
            VecOp::ChosenPlaces { n: 3 },
            VecOp::Draws {
                dist: Dist::Uniform,
                n: 2,
                n_exclude: 0,
                counted: false,
            },
            VecOp::Draws {
                dist: Dist::Gaussian,
                n: 2,
                n_exclude: 0,
                counted: false,
            },
            VecOp::Draws {
                dist: Dist::Sequence {
                    replace: false,
                    order: Order::Increasing,
                    avoid: Avoid::Nothing,
                    runs: false,
                },
                n: 2,
                n_exclude: 1,
                counted: false,
            },
            VecOp::Draws {
                dist: Dist::Primes {
                    replace: true,
                    order: Order::Unsorted,
                    avoid: Avoid::Nothing,
                },
                n: 2,
                n_exclude: 1,
                counted: false,
            },
            VecOp::Moments {
                dist: Dist::Sequence {
                    replace: true,
                    order: Order::Unsorted,
                    avoid: Avoid::Nothing,
                    runs: false,
                },
                n_exclude: 1,
            },
            VecOp::Draws {
                dist: Dist::Sequence {
                    replace: true,
                    order: Order::Unsorted,
                    avoid: Avoid::Combinations { m: 1 },
                    runs: false,
                },
                n: 2,
                n_exclude: 0,
                counted: false,
            },
            VecOp::Draws {
                dist: Dist::NormalMixture { k: 2 },
                n: 2,
                n_exclude: 0,
                counted: false,
            },
            VecOp::Draws {
                dist: Dist::Hypergeometric,
                n: 2,
                n_exclude: 0,
                counted: false,
            },
            VecOp::BestFitLine { n: 3 },
            VecOp::Intersect {
                a: Figure::Line { segment: false },
                b: Figure::Line { segment: true },
            },
            VecOp::Intersect {
                a: Figure::Circle,
                b: Figure::Poly { n: 3, closed: true },
            },
            VecOp::Parabola {
                through: 0,
                vertex: false,
            },
            VecOp::Parabola {
                through: 1,
                vertex: false,
            },
            VecOp::Parabola {
                through: 2,
                vertex: false,
            },
            VecOp::Parabola {
                through: 3,
                vertex: false,
            },
            VecOp::Parabola {
                through: 0,
                vertex: true,
            },
            VecOp::Parabola {
                through: 1,
                vertex: true,
            },
            VecOp::IntoDomain,
            VecOp::DomainRange,
            VecOp::DomainHull { n: 2 },
            VecOp::SequenceParams { given: 0b0110 },
            VecOp::SequenceCount { n_exclude: 1 },
            VecOp::SequenceEntry { n_exclude: 1 },
            VecOp::SequenceWritten,
            VecOp::BinCounts {
                edges: 3,
                values: 2,
                right: false,
                counted: false,
            },
            VecOp::BinCounts {
                edges: 3,
                values: 2,
                right: false,
                counted: true,
            },
            VecOp::Constrain { n_in: 7, axis: 0 },
        ]
    }

    /// Input values: generic, with zeros, with a NaN, and a choice of
    /// each branch for [`Choose`].
    fn inputs(n: usize) -> Vec<Vec<f64>> {
        let generic: Vec<f64> = (0..n).map(|k| 0.5 + k as f64 * 1.25).collect();
        let zeros = vec![0.0; n];
        let mut nan = generic.clone();
        nan[n - 1] = f64::NAN;
        let mut out = vec![generic, zeros, nan];
        for choice in 1..=3 {
            let mut v: Vec<f64> = (0..n).map(|k| k as f64 + 2.0).collect();
            v[0] = choice as f64;
            out.push(v);
        }
        out
    }

    #[test]
    fn every_vector_inverse_writes_a_declared_input() {
        for op in ops() {
            let (n_in, n_out) = (op.n_in(), op.n_out());
            let cells: Vec<CellIdx> = CellIdx::below(n_in).collect();
            for inp in inputs(n_in) {
                let mut cur = vec![0.0; n_out];
                op.eval(&inp, &mut cur);
                // Each output alone, then all together, asked to move.
                let mut asks: Vec<Vec<Option<f64>>> = (0..n_out)
                    .map(|k| {
                        let mut d = vec![None; n_out];
                        d[k] = Some(cur[k] + 1.5);
                        d
                    })
                    .collect();
                asks.push(cur.iter().map(|v| Some(v - 0.75)).collect());
                for desired in asks {
                    let mut out = Produced::default();
                    op.invert(&cells, &inp, &cur, &desired, &mut out);
                    let written = out
                        .writes
                        .iter()
                        .map(|w| w.0)
                        .chain(out.groups.iter().flatten().flat_map(|p| p.cells));
                    for c in written {
                        assert!(
                            op.writes() & (1 << c.index()) != 0,
                            "{op:?} at {inp:?}, asked {desired:?}, wrote input {c}, which it does not declare"
                        );
                    }
                }
            }
        }
    }

    fn close(a: f64, b: f64) -> bool {
        a == b
            || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
            || (a.is_nan() && b.is_nan())
    }

    /// `inp` with everything `out` writes, as the request engine writes it
    /// when nothing holds an input back.
    fn written(inp: &[f64], out: &Produced) -> Vec<f64> {
        let mut next = inp.to_vec();
        for &(c, v) in &out.writes {
            next[c.index()] = v;
        }
        for p in out.groups.iter().flatten() {
            next[p.cells[0].index()] = p.values[0];
            next[p.cells[1].index()] = p.values[1];
        }
        next
    }

    /// The outputs after asking `desired` of `op` at `inp`, or None when the
    /// inverse drops it.
    fn after(op: VecOp, inp: &[f64], desired: &[Option<f64>]) -> Option<(Vec<f64>, Vec<f64>)> {
        let cells: Vec<CellIdx> = CellIdx::below(op.n_in()).collect();
        let mut cur = vec![0.0; op.n_out()];
        op.eval(inp, &mut cur);
        let mut out = Produced::default();
        if !op.invert(&cells, inp, &cur, desired, &mut out) {
            return None;
        }
        let next = written(inp, &out);
        let mut got = vec![0.0; op.n_out()];
        op.eval(&next, &mut got);
        Some((next, got))
    }

    /// The outputs a request asks together: a point's two coordinates, as
    /// a renderer drags a point, and each other output alone.
    fn requested_together(op: VecOp) -> Vec<Vec<usize>> {
        let points = |n: usize| (0..n).map(|i| vec![2 * i, 2 * i + 1]);
        match op {
            VecOp::Shape { n, .. } => points(n as usize).collect(),
            VecOp::CircleCenterPoint | VecOp::CirclePoints { .. } => vec![vec![0, 1], vec![2]],
            VecOp::CircleTwoPointsRadius
            | VecOp::PolarSlope
            | VecOp::PolarDirection { .. }
            | VecOp::ProjectCircle
            | VecOp::ProjectLine
            | VecOp::Attract
            | VecOp::HeldIn => points(1).collect(),
            VecOp::SegmentPolar { .. } | VecOp::SegmentMirror => points(2).collect(),
            VecOp::SegmentMeasures => vec![vec![0], vec![1]],
            VecOp::Magnitude => vec![vec![0]],
            VecOp::LinePointsFromCoeffs | VecOp::Pair { dim: 2, .. } => points(2).collect(),
            VecOp::Pair { .. } => vec![vec![0], vec![1]],
            VecOp::Centroid { .. } => points(1).collect(),
            VecOp::RegularFrame { .. } => points(2).collect(),
            VecOp::RegularVertex => points(1).collect(),
            VecOp::BezierControl { .. } => points(2).collect(),
            VecOp::BezierCoordinate { .. } => vec![vec![0]],
            VecOp::RegularSizes | VecOp::RegularRadius { .. } => {
                (0..op.n_out()).map(|k| vec![k]).collect()
            }
            VecOp::First { .. }
            | VecOp::Choose { .. }
            | VecOp::ChooseY { .. }
            | VecOp::Follow
            | VecOp::WeightedMean { .. }
            | VecOp::Clamp
            | VecOp::SequencePick { .. }
            | VecOp::Reduce { .. }
            | VecOp::Wrap
            | VecOp::Extent
            | VecOp::Span
            | VecOp::AngleAt { .. }
            | VecOp::PolygonMeasures { .. }
            | VecOp::Turn
            | VecOp::Scan { .. }
            | VecOp::Sort { .. }
            | VecOp::ChosenPlaces { .. }
            | VecOp::Shuffle { .. }
            | VecOp::Draws { .. }
            | VecOp::Moments { .. }
            | VecOp::BestFitLine { .. }
            | VecOp::Intersect { .. } => (0..op.n_out()).map(|k| vec![k]).collect(),
            VecOp::Parabola { .. } => vec![vec![0], vec![1], vec![2], vec![3, 4]],
            VecOp::IntoDomain => vec![vec![0]],
            VecOp::DomainRange
            | VecOp::DomainHull { .. }
            | VecOp::SequenceParams { .. }
            | VecOp::SequenceCount { .. }
            | VecOp::SequenceEntry { .. }
            | VecOp::SequenceWritten
            | VecOp::BinCounts { .. } => (0..op.n_out()).map(|k| vec![k]).collect(),
            VecOp::Constrain { .. } => points(1).collect(),
        }
    }

    /// A pick with nothing excluded is the draw a pick made before it was
    /// an instruction (ADR 0037): `from + step * k`, `k` the draw scaled by
    /// the count, so every pick a seed gave is the one it gives; but the
    /// last of a sequence whose computation passes `to` is `to`
    /// (CHOICES-2.5: 0.3, not 0.30000000000000004).
    #[test]
    fn a_sequence_pick_is_the_draw_scaled_by_the_count() {
        let params = [
            (1.0, 1.0, 5.0),
            (2.0, 1.0, 5.0),
            (0.0, 0.1, 0.3),
            (-3.0, 0.5, 4.25),
            (10.0, -2.0, 1.0),
            (3.0, 1.0, 3.0),
        ];
        for (from, step, to) in params {
            let count = ((to - from) / step + 1e-10_f64).floor() + 1.0;
            for i in 0..1000u64 {
                let h = {
                    let mut z = i.wrapping_add(0x9e37_79b9_7f4a_7c15);
                    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
                    z ^ (z >> 31)
                };
                let draw = (h >> 11) as f64 / (1u64 << 53) as f64;
                let k = ((h >> 11) as f64 / (1u64 << 53) as f64 * count as u32 as f64) as u32;
                let k = k.min(count as u32 - 1);
                let before = if (from, step, to) == (0.0, 0.1, 0.3) && k == 3 {
                    0.3
                } else {
                    from + step * k as f64
                };
                let mut out = [0.0];
                VecOp::SequencePick { n_exclude: 0 }.eval(&[draw, from, step, to], &mut out);
                assert_eq!(
                    out[0].to_bits(),
                    before.to_bits(),
                    "{from} {step} {to} at {draw}"
                );
            }
        }
        // Excluded values are skipped, and every value left is drawn.
        let mut seen = std::collections::BTreeSet::new();
        for i in 0..200 {
            let mut out = [0.0];
            VecOp::SequencePick { n_exclude: 2 }
                .eval(&[i as f64 / 200.0, 1.0, 1.0, 5.0, 2.0, 4.0], &mut out);
            seen.insert(out[0] as i64);
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [1, 3, 5]);
    }

    /// Every vector operator's range rule holds what it gives from
    /// inputs sampled in the ranges, as `program::scalar::ranges` checks
    /// the scalar ones.
    #[test]
    fn every_vector_range_holds_what_it_gives() {
        let spans = [
            Range::Span(1.0, 1.0),
            Range::Span(1.0, 2.5),
            Range::Span(-2.0, 3.0),
            Range::Span(0.5, 4.0),
            Range::Span(-1e3, 1e3),
        ];
        for op in ops() {
            let n = op.n_in();
            // Each input in a span chosen by its position and a shift.
            for shift in 0..spans.len() {
                let ranges: Vec<Range> = (0..n).map(|k| spans[(k + shift) % spans.len()]).collect();
                let rule = op.range(&ranges);
                for sample in 0..=8 {
                    let inp: Vec<f64> = ranges
                        .iter()
                        .enumerate()
                        .map(|(k, r)| match *r {
                            Range::Span(lo, hi) => {
                                let t = ((sample + k) % 9) as f64 / 8.0;
                                lo + (hi - lo) * t
                            }
                            Range::Top => 0.0,
                        })
                        .collect();
                    let mut out = vec![0.0; op.n_out()];
                    op.eval(&inp, &mut out);
                    let v = out[0];
                    let ok = match rule {
                        Range::Top => true,
                        Range::Span(lo, hi) => !v.is_nan() && lo <= v && v <= hi,
                    };
                    assert!(
                        ok,
                        "{op:?} over {ranges:?} at {inp:?} gave {v}, outside {rule:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_vector_inverse_round_trips() {
        let mut failures = Vec::new();
        for op in ops() {
            let n_out = op.n_out();
            for inp in inputs(op.n_in()) {
                let mut cur = vec![0.0; n_out];
                op.eval(&inp, &mut cur);
                // Each point or other output alone, asked to move, then all
                // together.
                let mut asks: Vec<Vec<Option<f64>>> = requested_together(op)
                    .into_iter()
                    .map(|ks| {
                        let mut d = vec![None; n_out];
                        for (j, k) in ks.into_iter().enumerate() {
                            d[k] = Some(cur[k] + 1.5 - j as f64);
                        }
                        d
                    })
                    .collect();
                asks.push(cur.iter().map(|v| Some(v - 0.75)).collect());
                for desired in asks {
                    let Some((next, got)) = after(op, &inp, &desired) else {
                        continue;
                    };
                    let asked: Vec<usize> = (0..n_out).filter(|&k| desired[k].is_some()).collect();
                    let exact = asked.iter().all(|&k| close(got[k], desired[k].unwrap()));
                    if !exact {
                        // A projection: asking again, for what it gave or for
                        // the first values, leaves it where it is.
                        let again: Vec<Option<f64>> =
                            (0..n_out).map(|k| desired[k].map(|_| got[k])).collect();
                        let lands = |d: &[Option<f64>]| match after(op, &next, d) {
                            None => true,
                            Some((_, g)) => asked.iter().all(|&k| close(g[k], got[k])),
                        };
                        if !lands(&again) || !lands(&desired) {
                            failures.push(format!(
                                "{op:?} at {inp:?}: asked {desired:?}, got {got:?}, and asking again moves it"
                            ));
                        }
                    }
                    // The rules the operators state (the module documentation).
                    if let VecOp::Shape { n, opts } = op
                        && !opts.dilate
                        && inp.iter().all(|v| v.is_finite())
                    {
                        let d = |p: &[f64], i: usize, j: usize| {
                            fmath::hypot(p[2 * i] - p[2 * j], p[2 * i + 1] - p[2 * j + 1])
                        };
                        for i in 0..n as usize {
                            for j in i + 1..n as usize {
                                if !close(d(&inp, i, j), d(&next, i, j)) {
                                    failures.push(format!(
                                        "{op:?} at {inp:?}: asked {desired:?}, and points {i} and {j} moved apart"
                                    ));
                                }
                            }
                        }
                    }
                    let circle =
                        matches!(op, VecOp::CircleCenterPoint | VecOp::CirclePoints { .. });
                    if circle && desired[2].is_none() && !close(got[2], cur[2]) {
                        failures.push(format!(
                            "{op:?} at {inp:?}: asked {desired:?}, and the radius changed from {} to {}",
                            cur[2], got[2]
                        ));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    fn eval(op: VecOp, inp: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; op.n_out()];
        op.eval(inp, &mut out);
        out
    }

    /// The fits the current core's tests check: four points, one point,
    /// points at one x, and a point that is not finite passed over.
    #[test]
    fn a_best_fit_line_is_the_least_squares_line() {
        let fit = |p: &[f64]| {
            eval(
                VecOp::BestFitLine {
                    n: (p.len() / 2) as u8,
                },
                p,
            )
        };
        assert_eq!(
            fit(&[1.0, 2.0, 1.0, 6.0, 7.0, 3.0, 7.0, -1.0]),
            [-0.5, -1.0, 4.5]
        );
        assert_eq!(
            fit(&[-5.0, -8.0, 3.0, 5.0, -5.0, -10.0, 3.0, 9.0]),
            [2.0, -1.0, 1.0]
        );
        assert_eq!(fit(&[3.0, 4.0]), [0.0, -1.0, 4.0]);
        assert_eq!(fit(&[-5.0, -8.0, -5.0, 0.0]), [0.0, -1.0, -4.0]);
        assert_eq!(fit(&[3.0, 4.0, f64::NAN, 1.0, -5.0, 0.0]), [0.5, -1.0, 2.5]);
        assert!(fit(&[f64::NAN, 1.0]).iter().all(|v| v.is_nan()));
    }

    #[test]
    fn lines_cross_where_both_pass() {
        let cross = |segment1, segment2, p: &[f64]| {
            eval(
                VecOp::Intersect {
                    a: Figure::Line { segment: segment1 },
                    b: Figure::Line { segment: segment2 },
                },
                p,
            )
        };
        let lines = [-8.0, -7.0, 8.0, 9.0, 4.0, 6.0, -4.0, -6.0];
        assert_eq!(cross(false, false, &lines), [2.0, 3.0, 1.0]);
        // Parallel or the same: none, the point missing.
        let none = cross(false, false, &[1.0, 2.0, 2.0, 2.0, 3.0, 2.0, 4.0, 2.0]);
        assert!(crate::program::is_missing(none[0]) && none[2] == 0.0);
        // A segment that stops short of the crossing misses it.
        let short = [-8.0, -7.0, 0.0, 1.0, 4.0, 6.0, -4.0, -6.0];
        assert_eq!(cross(false, false, &short), [2.0, 3.0, 1.0]);
        assert_eq!(cross(true, false, &short)[2], 0.0);
        assert_eq!(cross(false, true, &short), [2.0, 3.0, 1.0]);
    }

    /// Circles meet a line or a circle twice, once where tangent; a
    /// polygon meets as its edges do, a vertex counted once.
    #[test]
    fn figures_meet_up_to_their_cap() {
        let meet = |a, b, p: &[f64]| eval(VecOp::Intersect { a, b }, p);
        let line = Figure::Line { segment: false };
        // The line x = 4 and the circle about (4, 5) of radius 2.
        let lc = meet(line, Figure::Circle, &[4.0, 1.0, 4.0, -4.0, 4.0, 5.0, 2.0]);
        assert_eq!(lc, [4.0, 7.0, 4.0, 3.0, 2.0]);
        // Tangent: once, the second point missing.
        let tangent = meet(line, Figure::Circle, &[4.0, 1.0, 4.0, -4.0, 3.0, 5.0, 1.0]);
        assert_eq!(tangent[..2], [4.0, 5.0]);
        assert!(crate::program::is_missing(tangent[2]) && tangent[4] == 1.0);
        // Two circles about (3, 4) and (3, 6), radius 1: touching once.
        let cc = meet(
            Figure::Circle,
            Figure::Circle,
            &[3.0, 4.0, 1.0, 3.0, 6.0, 1.0],
        );
        assert_eq!((cc[0], cc[1], cc[4]), (3.0, 5.0, 1.0));
        // The same circle twice: none.
        let same = meet(
            Figure::Circle,
            Figure::Circle,
            &[3.0, 4.0, 1.0, 3.0, 4.0, 1.0],
        );
        assert_eq!(same[4], 0.0);
        // The unit triangle and the unit square share three vertices.
        let tri = Figure::Poly { n: 3, closed: true };
        let sq = Figure::Poly { n: 4, closed: true };
        let pp = meet(
            tri,
            sq,
            &[
                0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0,
            ],
        );
        assert_eq!(pp[2 * 12], 3.0);
        assert_eq!(pp[..6], [1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
    }

    /// Two segments along one line that share only an end meet there,
    /// whichever way each is written; overlapping or apart, nowhere (#5541).
    #[test]
    fn segments_along_one_line_meet_at_a_shared_end() {
        let s = Figure::Line { segment: true };
        let meet = |p: &[f64]| eval(VecOp::Intersect { a: s, b: s }, p);
        for p in [
            [0.0, 0.0, 3.0, 3.0, 3.0, 3.0, 5.0, 5.0],
            [3.0, 3.0, 0.0, 0.0, 5.0, 5.0, 3.0, 3.0],
            [3.0, 5.0, 3.0, 3.0, 3.0, 3.0, 3.0, -1.0],
        ] {
            assert_eq!(meet(&p), [3.0, 3.0, 1.0], "{p:?}");
        }
        for p in [
            [0.0, 0.0, 3.0, 3.0, 0.0, 0.0, 3.0, 3.0],
            [0.0, 0.0, 3.0, 3.0, 3.0, 3.0, 0.0, 0.0],
            [0.0, 0.0, 3.0, 3.0, 2.0, 2.0, 3.0, 3.0],
            [0.0, 0.0, 3.0, 3.0, 4.0, 4.0, 5.0, 5.0],
            [0.0, 0.0, 3.0, 3.0, 0.0, 1.0, 3.0, 4.0],
        ] {
            assert_eq!(meet(&p)[2], 0.0, "{p:?}");
        }
    }

    /// The coefficients the current core finds, and an inverse that moves
    /// the points onto the parabola asked for.
    #[test]
    fn a_parabola_passes_through_its_points() {
        let p = |through, vertex, inp: &[f64]| {
            eval(VecOp::Parabola { through, vertex }, inp)[..3].to_vec()
        };
        // One point is the vertex; two take `a`; three fix all.
        assert_eq!(p(1, false, &[1.0, 1.0, 2.0]), [1.0, -2.0, 3.0]);
        assert_eq!(p(2, false, &[1.0, 1.0, 2.0, 3.0, 4.0]), [1.0, -3.0, 4.0]);
        assert_eq!(
            p(3, false, &[1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
            [0.0, 1.0, 1.0]
        );
        let abc = p(3, false, &[1.0, -1.0, 1.0, 0.0, 0.0, 2.0, 4.0]);
        assert_eq!(abc, [1.0, 0.0, 0.0]);
        // A vertex, and a vertex with a point that sets `a`.
        assert_eq!(p(0, true, &[2.0, 1.0, 2.0]), [2.0, -4.0, 4.0]);
        assert_eq!(p(1, true, &[1.0, 1.0, 2.0, 3.0, 4.0]), [0.5, -1.0, 2.5]);
        // Two points at one x, or a point above the vertex: none.
        assert!(p(2, false, &[1.0, 1.0, 2.0, 1.0, 3.0])[0].is_nan());
        assert!(p(1, true, &[1.0, 1.0, 2.0, 1.0, 4.0])[0].is_nan());

        // Asking for y = 2x² - x + 1 of three points moves each vertically.
        let op = VecOp::Parabola {
            through: 3,
            vertex: false,
        };
        let inp = [1.0, -1.0, 1.0, 0.0, 0.0, 2.0, 4.0];
        let desired = [Some(2.0), Some(-1.0), Some(1.0), None, None];
        let (next, got) = after(op, &inp, &desired).unwrap();
        assert_eq!(got[..3], [2.0, -1.0, 1.0]);
        assert_eq!(next, [2.0, -1.0, 4.0, 0.0, 1.0, 2.0, 7.0]);
        // With a vertex and a point, the point moves sideways with it.
        let op = VecOp::Parabola {
            through: 1,
            vertex: true,
        };
        let desired = [None, Some(-3.0), None, None, None];
        let (next, got) = after(op, &[1.0, 1.0, 2.0, 3.0, 4.0], &desired).unwrap();
        assert!(close(got[1], -3.0) && close(got[0], 0.5) && close(got[2], 2.5));
        assert!(close(next[1], 3.0) && close(next[3], 5.0));
        // The vertex of y = x² - 2x + 3 is (1, 2); asking for (2, 0)
        // keeps `a` and moves the one point, the vertex, there.
        let op = VecOp::Parabola {
            through: 1,
            vertex: false,
        };
        let inp = [1.0, 1.0, 2.0];
        assert_eq!(eval(op, &inp)[3..], [1.0, 2.0]);
        let desired = [None, None, None, Some(2.0), Some(0.0)];
        let (next, got) = after(op, &inp, &desired).unwrap();
        assert_eq!(next, [1.0, 2.0, 0.0]);
        assert_eq!(got, [1.0, -4.0, 4.0, 2.0, 0.0]);
    }
}

/// A multivariate hypergeometric draw (ADR 0067): its values sum to the
/// draws, each at most its category's size, and over many seeds each
/// category's mean is the population's share of the draws.
#[cfg(test)]
mod hypergeometric {
    use super::*;

    #[test]
    fn draws_sum_to_the_draws_with_the_expected_means() {
        let sizes = [5.0, 3.0, 2.0];
        let mut totals = [0.0; 3];
        let runs = 4000;
        for r in 0..runs {
            let draw = (r as f64 + 0.5) / runs as f64;
            let mut out = [0.0; 3];
            multivariate_hypergeometric(draw, 4.0, &sizes, &mut out);
            assert_eq!(out.iter().sum::<f64>(), 4.0);
            for (k, (&o, &s)) in out.iter().zip(&sizes).enumerate() {
                assert!(o <= s);
                totals[k] += o;
            }
        }
        for (k, &s) in sizes.iter().enumerate() {
            let mean = totals[k] / runs as f64;
            assert!((mean - 4.0 * s / 10.0).abs() < 0.05, "{k}: {mean}");
        }
    }

    #[test]
    fn no_population_no_value() {
        let mut out = [0.0; 2];
        multivariate_hypergeometric(0.5, 11.0, &[5.0, 5.0], &mut out);
        assert!(out.iter().all(|v| v.is_nan()));
        multivariate_hypergeometric(0.5, 1.0, &[1.5, 5.0], &mut out);
        assert!(out.iter().all(|v| v.is_nan()));
    }

    #[test]
    fn statistics_pass_over_what_is_no_finite_number() {
        let xs = [2.0, f64::NAN, 4.0, f64::INFINITY, 4.0, 10.0];
        assert_eq!(Statistic::Count.eval(&xs), 4.0);
        assert_eq!(Statistic::Variance.eval(&xs), 12.0);
        assert_eq!(Statistic::Quartile1.eval(&xs), 3.5);
        assert!(Statistic::Mean.eval(&[]).is_nan());
        assert_eq!(Statistic::Count.eval(&[]), 0.0);
        assert_eq!(Statistic::Sum.eval(&[f64::NAN]), 0.0);
    }
}
