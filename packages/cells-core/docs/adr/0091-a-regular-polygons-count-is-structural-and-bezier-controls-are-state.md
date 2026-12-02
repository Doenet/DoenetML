# A regular polygon's count is structural, and Bézier controls are state

Status: proposed 2026-12-02. Two of the user's decisions of sweep 5: a
`<regularPolygon>`'s `numVertices` is structural, an essential value
whose literal is only its first value, the vertex list following it as a
`<sequence to="$n">`'s numbers follow `$n` (ADR 0041, step 4); and a
`<curve through>`'s Bézier controls are built: movable control vectors,
run-time control directions in essential cells, and
`changeVectorControlDirection`. Follows ADR 0041 (structural sequences),
ADR 0040 (an item per iteration), ADR 0075 (a shape over a repeat's
points), ADR 0049 (a curve) and ADR 0018 (a given value is state when a
student's action can write it).

## Context

A regular polygon's vertices were one `VecOp::RegularPolygon` of `n`
outputs, `n` the literal `numVertices`, so a change of the count (a
`<mathInput bindValueTo="$rp.numVertices">`, which every test of
`regularPolygon.test.ts` makes) could not be built. Its list was static,
`$rp.vertices` a list prop.

A curve's `<bezierControls>` were read when compiled: each written vector
a constant fed to `SymKind::SampleBezier`, which found the rest from the
spline. The current core keeps each point's direction (`none`,
`previous`, `next`, `symmetric`, `both`) as state a renderer changes, and
lets a renderer drag each control vector, writing what gives it as the
direction says; `curve.bezier.test.ts` reads `vectorControlDirections`,
`controlVectors` and `controlPoints` after every change.

## Decision

1. **A regular polygon is a repeat of its vertices.** `<regularPolygon>`
   is a repeat-like type (`structure: Repeat { count: numVertices }`,
   `item: Point`): its count is the given `numVertices` (else `numSides`,
   else a parameter at 3), rounded and held to `MAX_VERTICES`, state a
   student's request writes (a write lands on the written value, or on
   what a reference names); a change rebuilds the document. Its table
   holds its center and first vertex, one instruction over the given
   points and the count (`VecOp::RegularFrame`, by `RegularBy` as before),
   whose inverse translates it for the center alone and turns and scales
   it for the first vertex; vertex `k` is its iteration's point,
   `VecOp::RegularVertex` over the center, the first vertex, the count
   and the iteration's index, whose inverse writes the first vertex the
   asked one turns back to. The sizes follow the count
   (`VecOp::RegularSizes` from the circumradius, `VecOp::RegularRadius`
   from a size given), so a size given keeps its size when the count
   changes, two vertices given keep their places, and a center and a
   vertex keep theirs: what the current core conserves.
2. **A whole drag asks for the center and the first vertex.** Each
   vertex inverts alone, so the bridge's `movePolygon` of several vertices
   asks, as one point group, for what the current core sets from them:
   the center at the mean of every vertex (one not dragged where it is)
   and the first vertex dragged where it was asked. The center (`cx`,
   `cy`) is interactive.
3. **A repeat whose items follow its table may be copied.** A type that
   declares `derived_items` (its item is wired from its table alone, no
   state of its own) may be extended (`<regularPolygon extend="$rp"/>`):
   the copy aliases the table, as a bare copy does, and wires its own
   items from it; a clone in a copied container gets a body of its own
   item, keyed by the copy it is in (the build's `repeat_node`), so a copy
   holding two is refused, as two shapes over a repeat's points are.
4. **A repeat-like type names its items.** A type declares the names its
   iterations' items go by (`items_named { names: [vertices], one:
   vertex }`): `$rp.vertices` is `$rp`, `$rp.vertices[2]` and
   `$rp.vertex2` are `$rp[2]`. A `<list type="point">` that extends a repeat-like
   element holding a point per iteration (`extend="$rp.vertices"`) is
   settled as `PointListOverIterations`, a point list over those points
   (ADR 0075's machinery), its points shown and a drag of one writing the
   point it is; so is one extending a `<repeat>` of one point each
   (`extend="$r"`). A shape over a repeat's points does not name its
   vertices: it is settled after the references naming it are planned,
   as the static shape it was (ADR 0075's departure stands).
5. **Bézier controls are state, dragged as their directions say.** Each
   through point has a direction, a code
   (`program::bezier_controls`: none 0, both 1, previous 2, next 3,
   symmetric 4): with no `<bezierControls>` a constant `none`; with them,
   a point with no `<controlVectors>` has `none`, and one with them its
   written direction, `symmetric` unless it says (the current core's
   default, whatever the number of vectors), each a given value a request
   writes. A point's control vectors are `VecOp::BezierControl` over its
   neighbors, its direction and four vectors: the symmetric `S`, the
   previous side's `A`, the next side's `N` (`next`) and `B` (`both`).
   Written vectors give `S`, `A` and `N` (the first, one pair of ports)
   and `B` (the second); a vector not written is state of its own, 1 by
   each coordinate (`S` one, `A` another, `N` and `B` a third), as the
   current core's essential controls. A drag writes what gives the side
   its direction gives: `S` (negated for the next side), `A`, `N` or `B`;
   a side the spline gives (`none`, and the other side of `previous` or
   `next`) is not written. A control point is the point plus its vector,
   a drag of it writing the vector. `SampleBezier` reads every vector as
   given.
6. **A curve's controls are its list's named sequences.** A points list
   may declare named sequences (ADR 0086); the curve's are
   `vectorControlDirections`, `previousControlX`/`Y`, `nextControlX`/`Y`
   and `previousControlPointX`/`Y`, `nextControlPointX`/`Y`, one cell per
   point, interactive and rendered with the points. The bridge sends a
   spline's `numericalControlPoints` and `vectorControlDirections` and
   resolves `moveControlVector` and `changeVectorControlDirection` on
   them; the parity adapter reads `vectorControlDirections`,
   `controlVectors` and `controlPoints` (and their numerical forms).

## Considered options

- **A capped list of vertices** (`MAX_VERTICES` cells, a live count):
  rejected by the user's decision, a structural count.
- **One instruction over every vertex**, the items choosing their output
  by index: an item reaches its repeat only by a reference to a port of
  its table, never one chosen by its iteration, and the vertices would be
  `MAX_VERTICES` outputs. The whole drag the one instruction inverted is
  the bridge's two requests instead.
- **The direction as a string** a text cell holds: the operator would
  compare string ids, and a renderer's change would intern a string;
  a code is what `curveType` already is.

## Consequences

- `regularPolygon.test.ts` passed 29 of 29 (from 4) before `cells`
  retired the typed list tags; now 5, the other 24 refused only for their
  `<pointList extend="$rp.vertices">` (`doenet-e0002`), and 29 with it
  written `<list type="point">`. `curve.bezier.test.ts` passes 14 of 26
  (from 1). `regular_polygon.spec.rs`, `curve.spec.rs`,
  `tests/bezier_controls.rs`, `tests/geometry_triage.rs` and the bridge
  tests hold the rules.
- A regular polygon has no list prop: `$rp.x1` and the like name nothing;
  its vertices are `$rp[k]`, `$rp.vertexK`, `$rp.vertices[k]`. A whole
  drag whose first vertex asked is not the first (`pointCoords` without
  index 0) turns the first vertex about the old center, where the current
  core turns it about the new one.
- A curve through points computes its control vectors and points always
  (an instruction per point and four sums), with or without controls.
- The JavaScript core's default direction is `symmetric` even for two
  written vectors; the cells core followed it, where it read `both` before.
- Not done, by cause (`curve.bezier.test.ts`):
  - **A reference to a curve's control vectors or points**
    (`$c.controlVectors[1][2]`, `$c.controlVectors`; 5 tests). They are four named sequences of numbers, not one prop of
    vectors; a reference to one needs a name for the pair a side makes,
    a design question this ADR leaves open (below).
  - **A control vector as vector arithmetic** (`2(2,-3)+(3,4) 3$P`; 2
    tests): a written vector is a parenthesized pair of numbers or
    references.
  - **Text vectors and `<controlVectors>` interleaved** among
    `<bezierControls>`' children (1 test): the text's vectors are read
    before the elements', as the record holds them apart.
  - `<vectorList>` (1 test; waits for the point/tuple/vector merge); a
    standalone `<controlVectors>`' `direction` and the current core's
    `usedDefault` (1 test); a `<point>` inside math (COMP-1, on hold; 1
    test); and a through point by an index that is no literal shown in
    text, with a curve's critical points (1 test).

  The open question, a reference to a side's control vector: (a) declare
  on the curve a *combined sequence prop*, `controlVectors` naming, per
  point and side, the pair of cells of two named sequences, so
  `$c.controlVectors[k][j]` is a vector of those two cells (a new kind of
  prop: a named sequence of pairs over two sequences); (b) make each side
  a points list of its own (`previousControls`, `nextControls`, two cells
  an entry), so `$c.previousControls[k]` is a point and
  `$c.controlVectors[k][j]` rewrites to it in the reference planner; (c)
  leave references to them out, as the bridge and the adapter need none.

## Migration

Done 2026-12-02, decisions 1 to 6. ADR 0041's step 4 gains a structural
shape, and ADR 0075's machinery a point list over a repeat's points
(each Migration notes it).
