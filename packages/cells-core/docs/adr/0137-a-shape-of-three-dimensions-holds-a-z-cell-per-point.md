# A shape of three dimensions holds a `z` cell per point

Status: proposed 2026-12-23 (#2989). Builds on ADR 0041 (a list's
entries are cells after the type's table) and ADR 0006 (point groups).

## Context

A `<point>` and a `<vector>` have one to three coordinates (#2989): a
point's `numDimensions` is fixed at the load, a constant, from what gives
its coordinates, and its third coordinate is a `z` cell that is the blank
for a point of two.

The shapes whose points are a list or a table have two cells per point:

- `ListPoints::Table` pairs a line's or a segment's `x1`, `y1` and `x2`,
  `y2`;
- `ListPoints::Given` with `EntryKind::Point` stores a polygon's, a
  polyline's or a list of points' entries two cells each;
- a drag moves a point group two cells per point (`tick/invert.rs`);
- the view message sends each vertex as a pair, and area, perimeter,
  slope, length and the like read pairs.

So `<polygon vertices="(1,2,3) (4,5,6) (7,8,9)"/>`,
`<line through="(1,2,3) (4,5,6)"/>` and `<lineSegment endpoints="(1,2,3)
(2,4,5)"/>` are refused, `cells-bad-math` (expected 2 coordinates, got 3).
The spec makes them shapes in three dimensions, `numDimensions` 3, a point
of two beside one of three padded with a 0, with a warning (#4072). That is
about seven markers: line ×2, lineSegment ×3, polygon ×2 and polyline ×1.
A list of points of mixed dimension, a `<sort>` of points of three and a
list input typed with a point of three are the same layout problem.

## Decision (proposed)

1. **A third cell per point, planned only where the DoenetML writes three
   dimensions.** A shape whose points, read at the load, have at most two
   coordinates keeps its layout, so no 2-D document's cells, ops or perf
   counts move. One with a point of three plans `numDimensions` as the
   constant 3 and a `z` cell per point: `ListPoints::Table` gains a third
   name per point (`z1`, `z2`), and a `Given` point list is three cells per
   entry (`EntryKind::Point3`). `coords.len()` already gives a `Given`
   list's width, so most readers follow it.
2. **A point of two beside points of three is padded** with a 0 third
   coordinate, with one warning at the attribute (#4072).
3. **A drag moves x and y and keeps z**, as a 3-D point's drag does: the
   renderer sends pairs, a point group stays two cells per point, and the
   `z` cells are not in it. A request on a `z` cell (an input bound to
   `$pg.vertex1.z`) is a plain write.
4. **The view message sends a 3-D shape's points as triples**, and the 2-D
   renderers draw the first two coordinates, as they draw a 3-D point.
   Area and perimeter of a polygon of three dimensions are the blank until
   the spec says otherwise. Length, midpoint and the like read the triples.
5. **Lists of points of mixed dimension**, the layout problem in (b), keep
   two cells per entry under this ADR. A follow-up decides whether a list
   of points holds the entry's dimension per entry or the list's largest.

## Consequences

- A planner reads its point-list attribute's widest point at the load,
  as `PlanarPoints` (rectangle) and `written_dims` (point) read theirs.
- Every op over pairs (`PairBy`, `SegmentPolar`, area, perimeter) needs a
  three-coordinate variant or a refusal: the cost of the change, and why
  it is planned only where three dimensions are written.
- Perf: none for a 2-D document. A 3-D shape costs one cell per point more.
