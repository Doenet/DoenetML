# A shape of three dimensions holds its points' third coordinates in a tuple

Status: accepted 2026-12-23 (#2989; an implementation choice, accepted by the orchestrator). Builds on ADR 0041 (a list's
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

## Decision

Implemented for `<polygon>`, `<polyline>`, `<line>` and `<lineSegment>`
(`SpatialPoints`, `zs`, `SourceReader::spatial_coord`).

1. **The third coordinates are one tuple, planned only where the DoenetML
   writes three dimensions.** A shape's point-list attribute that keeps
   them (`AttrKind::Points { spatial }`) reads a point of three as
   `GivenPoint::Tuple3`. The shape's x and y stay two cells per point, in
   the layout every reader of pairs already reads. Its `zs`, one unnamed
   port, is the math tuple of its points' third coordinates, and
   `numDimensions` is the constant 3. In the plane `zs` is planned absent
   and read by nothing, so it takes no slot (ADR 0123). No 2-D cells, ops
   or perf counts move.
2. **A point of two beside points of three is padded** with a 0 third
   coordinate, with one warning at the attribute
   (`cells-padded-coordinate`, #4072). A point given by a reference has
   the coordinates of the point it names (see the second amendment).
3. **An index reads the third coordinate.** Where the source writes the
   shape with a point of three, `$pg.vertices[k][3]`, `$l.points[$k].z`
   and `$s.endpoints[2][3]` read entry `k` of `zs`. A point of it, or its
   points, read whole are refused, an error at the reference, because a
   whole point is two cells (no silent projection).
4. **A drag moves x and y and keeps z**: the `z` values are not in the
   point group.
5. **The view message sends pairs**, and the renderers draw the first two
   coordinates, as they draw a 3-D point. The area and perimeter of a
   polygon in space, and a polyline's length, which read pairs, are blank.
   A segment's length reads all three.
6. **Not yet, at first:** a shape whose points are references to points of
   three, a segment placed by a midpoint in space, and lists of points of
   mixed dimension. The two amendments below settle these.
7. **Not yet:** a point of more than three coordinates (`<point>(s,t,u,v)</point>`,
   which tags/sort.md sorts by a property) is refused: a point holds an
   `x`, a `y` and a `z` cell only. Holding more would need a point's
   coordinates as a variable-width sequence (as a list's entries are)
   rather than named cells; open (#3444).
   *Amended (#4315):* a point and a vector hold a fourth cell, `x4` (and
   a vector's `tailX4` and `headX4`), which only its content gives, no
   attribute naming it, as `(s,t,u,v)` or a list among its coordinates
   writes it. A point of five or more is still refused. Constraints and
   drawing read its first two or three, as before.

## Consequences

- A planner reads its point-list attribute's widest point at the load,
  as `PlanarPoints` (rectangle) and `written_dims` (point) read theirs.
- Every op over pairs (`PairBy`, `SegmentPolar`, area, perimeter) needs a
  three-coordinate variant or a refusal: the cost of the change, and why
  it is planned only where three dimensions are written.
- Perf: none for a 2-D document. A 3-D shape costs one cell per point more.

## Amendment: a list of points holds each entry's own dimension (2026-12-24)

Accepted by the orchestrator (#2989), settling decision 6's follow-up.
A list of points of mixed dimension keeps each entry's own: `(1, 2),
(3, 4, 5)`, never a third coordinate padded onto a point of two, and a
point of two never shows a blank third anywhere a reader sees it.

- **A list over a value of points** (`<list type="point">` bound to a
  list input, or set as a whole) already holds the math value. Each of
  its points reads its entry's third coordinate as `z` and counts its
  entries as `numDimensions` (`over_value.rs`, `point_item`). So the
  item is a point of two or of three as the value is, and changes when
  the value does.
- **A list of points written as its own pieces** with a piece of other
  than two entries (`(1,2,3) (4,5,6)`, or `(1,2) 2`) is settled as a list
  over a value of its own pieces (`settle_spatial_point_lists`), as one an
  element writes whole is. A list written with pairs alone keeps two
  cells per point, so no 2-D document's cells, ops or perf counts move.
- **A `<sort>` of points with one of other than two coordinates**
  orders them as points (by their coordinates, or `sortByComponent`) but
  holds each entry as its point's value, a math, so `(3, 4, 5)` stays a
  point of three. A sort of points of two keeps its pairs.
- **Not yet:** a `<list type="vector">` of mixed dimension, and a write
  to one entry of a list of points that would change its dimension (an
  error at load, ACTIONS-1.3).

## Amendment: a shape's points given by reference (2026-12-24)

- **A reference to a point of three gives a shape its three coordinates**
  (#2989). Whether it has three is read from the DoenetML
  (`SourceReader::names_three`): its `z`, the coordinates it writes, the
  point its content or its `extend` names, or an entry of a list written as
  its own pieces. The shape is then in space as if the point were written
  in it, and an index into it reads the third coordinate.
- **A segment of one endpoint and a midpoint** is in space where either is,
  the other padded with 0 (decision 2). A slope and a length place a segment
  in the plane, with a warning that the third coordinate is dropped.
- **A rectangle or another shape of the plane** warns of a third coordinate
  it drops from a point named as it does of one written in it.
- **Not yet:** a point whose count of coordinates follows a value (an entry
  of a list input) gives a shape two, or, beside a point of three, a blank
  third. The midpoint or center of a shape in space, read whole, is refused.

## Amendment: a shape in space holds its points whole (2026-12-24)

This replaces `zs` in decisions 1 and 3, following the JavaScript core where
the spec is silent (#4803).

- **`inSpace` replaces `zs`.** The one unnamed port holds a tuple of two:
  the shape's points, a list of tuples, and its center or midpoint (blank
  for a line). `$pg.vertices[2]`, `$pg.vertices`, `$pg.center` and
  `$s.midpoint` show three coordinates in text and in math, and a third
  coordinate read by an index is that of the entry.
- **Elsewhere one is still refused**: a `<point>`, a `<list>` or an
  attribute given a whole point of a shape always in space reads two cells
  per point, so it is an error at the reference.
- **A shape's dimension follows its points'.** One whose points are
  entries of a list over a value (a list input's) is in space while any of
  them has three coordinates, the others padded with 0. Nothing can tell
  this at the load, so no diagnostic says so (ADR 0013). Its area,
  perimeter, slope, equation and intercepts are blank while it is in space.
- **A point, a vector's content or another shape given one of its points or
  its center** follows it: its third coordinate is the one `inSpace` holds,
  read one-way, and its count of coordinates the shape's (2026-12-25).
- **A list given its points** (`<list extend="$pg.vertices"/>`, or as
  pieces among others) is a list over their math, each entry with the
  shape's count of coordinates (2026-12-25). A vertex that is one math is
  read whole (`SymKind::PointInSpace`: padded with 0 to the shape's count,
  and written back without the padding), so a change through the list
  reaches the math once.
- **One math is one point of as many coordinates as its value**: a plain
  `<mathInput>`, or a `<math>` not written as a tuple of another count than
  three, given as a point, a vertex, or a piece of a list of points. It was
  read as a point of two, its third dropped with nothing said.
- A `<repeat>` over a shape's points (`for="$pg.vertices"`, #2989) has a
  point per vertex, its third coordinate and its `numDimensions` read from
  `inSpace` and the shape. A shape made from such an item, or from a point
  inside an iteration (`$r[2].A`), follows its dimension; one made from a
  whole iteration (`vertices="$r[1]"`) still drops a third coordinate, a
  gap to close.
- A shape over a repeat's points (ADR 0075) has, in each vertex, the
  coordinates of that iteration's point. So has one over a list of points
  whose length a value gives (`vertices="$cobweb.vertices"`), two each: it
  is a shape over iterations too, its count the list's live length.
  `$L.vertices` of such a shape, read whole, is still refused.
- A list of maths where points are read (`vertices="$l"`, `<list
  type="point">$l</list>`) is a point from each when each is written as a
  pair. A polyline or a polygon whose `vertices` are one math that lists
  points (a function's `maxima`, a `<mathInput list>`) is a shape over
  iterations, a vertex for each entry the math holds, of its dimension.
  A line and a segment read two points, so such a math last among theirs
  (`through="$P $f.maxima"`), or an `<intersection>`, gives its first ones,
  a blank past its end. Any other (a triple among the written ones, such a
  math before other points, or among a shape's or a curve's) is refused at
  load, a gap to close: it was read as one point, or lost a coordinate,
  with nothing said.
- A point or a vector whose content, `extend` or attribute is a math has as
  many coordinates as the math has entries, up to three; a circle's
  `center` its first two, with the warning of a dropped coordinate. A copy
  of the math is a seed of each.
- A point or a vector made from one vertex of a shape in space (its
  content, `extend`, `copy`, `coords`, a vector's `tail` or `head`), and a
  polygon or a polyline with one among its `vertices`, has all its
  coordinates. A vector between two ends whose counts values give has the
  count they share, and no value while they differ. A line's `through`, a
  segment's `endpoints` and a ray's points take one too. A circle and any
  other reader of one still refuse it: a gap to close.
- A line in space given by one point and a slope or a direction has its
  second point one unit along it, level with the first unless the direction
  (`parallelTo`) has a third coordinate too. A direction in space beside a
  point of two coordinates or none, and a `perpendicularTo` one, is refused
  at load, a gap to close; one that a value gives three coordinates leaves
  a line in the plane without a second point. Each had lost its third
  coordinate with nothing said.
- A `<list>` holding `$P.xs` of a point whose coordinates a value, an
  iteration or a vertex gives is a list of a live length (ADR 0129):
  `<count>` counts each coordinate, and an index reads one.
- `<sum>$l[2].xs</sum>`, a `<count>` and the like read each coordinate of
  the point, as many as it has, wherever an index finds it: an entry of a
  list, a vertex, a point in an iteration. The `xs` of a vertex of a shape
  that may be in space is refused there: a gap to close.
- **Gaps to close, not accepted differences** (the JavaScript core shows
  each with three coordinates): a vector given such a vertex as its tail or
  head has no value; a `copy` of a vertex is an error at load; an `extend`,
  a `<vector>`, a `coords` of a circle's center or the like given a
  `<math>` written `(1,2,3)` is blank, with an info (`doenet-i0053`); and a
  vertex given a value of four coordinates shows its first two, with
  nothing said (#4315).
- **No cost in the plane:** `inSpace` is planned only for a shape with a
  point of three, or one given by an entry of a list over a value.

## Amendment: a ray in space (2026-12-25)

- **A `<ray>` given a point or a direction of three coordinates is in
  space** (#2989), as in the JavaScript core. Its `inSpace` holds a tuple
  whose entries after the first, its list of points, which it has none of,
  are its endpoint, its through point and its direction.
- **What isn't given is at its default**, with a third coordinate of 0:
  the endpoint at the origin and the direction `(1, 0, 0)`.
- **Two of them with different numbers of coordinates give no value**, with
  a warning (`doenet-w0006`), as for a `<vector>`: nothing is padded, unlike
  the points of a polygon.
- **A ray given entries of a list over a value follows them**: two
  coordinates, three, or no value while they disagree, when all of it is
  blank. Nothing can tell this at the load, so no diagnostic says so (ADR
  0013).
- A plain `<mathInput>`'s point counts as many coordinates as its value
  has in a ray too (2026-12-25).
