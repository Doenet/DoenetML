# Shapes keep their shape through point groups on requests, not through instructions

Status: accepted. Written before ADRs carried a status line.

A whole-shape drag is a *point group*: the renderer asks for several points
at once (`Document::request_points`), and an inverse that moves several
points (a circle's center or radius) produces one too. Before the request
engine queues a group it asks what each point would actually become, by
inverting the group on a scratch copy of the cells and evaluating forward
(`tick::invert::realize`), writing no cell. If a strict subset of the points is
held back, all by the same shift, the shift is applied to the rest, so a line
dragged against a grid-snapped point stays parallel to itself and a circle
keeps its radius. That is the only context an inverse ever gets: realized
values of points requested together, inside the same tick.

A free line, segment or polygon therefore has no instruction of its own: its
point cells alias the points' cells, and a vertex defined from its siblings
is an ordinary dependency, not a cycle. A `rigid` polygon is the exception:
the document asks for the coupling, so one identity instruction owns its
vertices and its inverse projects the requested change onto a rigid motion
or similarity, extending ADR 0003 from scalar to vector projection.

## Considered options

- A second pass in an action layer or in the core (compare after the tick,
  re-request), which is how the current core does it. Rejected: it is the
  mechanism this round set out to avoid, and it makes a drag cost two ticks.
- One identity instruction per free shape, with the equal-shift rule inside
  its inverse. Built first; rejected because the instruction couples every
  output to every input, so a shape whose own vertex refers to another of
  its vertices became a dependency cycle (seven of the current core's tests).
- Per-point identity instructions tagged with a group id, gathered by the
  engine. Equivalent in behavior to the chosen option with one more concept;
  rejected as the larger core.
- Declaring constraints so a shape inverse could compose them. Rejected as
  lookahead with more machinery: a chain from a derived cell to its essential
  cell is already a function the core can evaluate.

## Consequences

- Shape preservation is a property of the interaction, not of the document:
  the same two point requests sent as scalars move only what they name. The
  document's essential set and reference integrity are unchanged either way.
- The hard part of an inverse (make the requested cell equal the value) never
  needs context; the soft part (keep what was dragged together together)
  needs realized sibling values and nothing from earlier ticks.
- Lookahead costs one inversion of the group plus a copy of the cell array,
  about a tenth of a tick at 160,000 cells; a dirty overlay would make it
  proportional to the group if that ever mattered.

## Amendment: the lookahead steps as a tick does (2026-10-29)

As accepted, a lookahead stepped symbolic instructions past their memo and
the engine kept a scratch layer, forgetting every expression the lookahead
stored (`Program::lookahead`, `step_lookahead`, `Engine::begin_scratch`),
so that it left the memo and the engine as it found them. Neither needs
protecting. A symbolic instruction's memo is keyed by the input values it
last ran on, so whatever it holds after a lookahead, the next real step
reruns on other inputs and reuses it on the same ones, and either way
answers right. The engine only grows, and an expression it already holds
is found, not stored again; the handles a lookahead makes stay valid, as
every handle of the session does. So the lookahead now runs the ordinary
`Program::step` on its copy of the cells, and the scratch layer is gone.
What a lookahead adds to the engine that the tick after it does not
(positions a constraint then moved) stays, as any expression a tick once
computed does.
- When two requests in one group or tick reach one essential cell, the later
  one wins, as everywhere in this core; the current core keeps the first.
  (Amended 2026-12-09: a group of several points whose writes disagree is
  dropped, below. Amended 2026-12-18: the first wins, below.)

## Amendment: which points an inverse moves as one group (2026-11-30)

An inverse that writes back two *given points* writes them as one group,
so a whole drag against a constrained one moves the other by the same
shift, as the current core's `movePolygon` corrects a rectangle by two
vertices or a vertex and its center, a vector by its tail and head: a
rectangle's two opposite corners (`Pair` by `Points`, an identity) and its
vertex and center (`Pair` by `Mirror`), a regular polygon's center and
vertex or two adjacent vertices. A point and an offset or a size (a ray's
endpoint and direction, a rectangle's corner and width) are written apart:
the offset is not a point, and shifting it would turn or resize the shape.
A rectangle given by a point and a size pairs each axis apart (`Pair` of
`dim` 1), so that one size may read the other (`height="$R.width"`)
without a loop; there the two writes are scalars, and a corner drag that
writes the height back through the width does so about the center the
rectangle had before the drag (the later write wins, as above).

## Amendment: a whole drag whose writes disagree is dropped (2026-12-09)

A group of several points whose vertices are expressions of one shared
point (a polygon's `$P` and `3$P`) cannot move every vertex by one shift:
`$P` asks `P` to move by the shift, `3$P` by a third of it. Each wrote `P`
in turn and the later write won, so a request on the shape's center
(`Centroid`'s inverse, a group of every vertex) or a whole drag landed
where the order of the writes put it (asking `cx = 100` gave 28), and
asking again moved it: the round trip classed it unstable.

The group's lookahead now also reports whether its inversion wrote one
essential cell two different values (`Inversion::conflicting`; values
equal within rounding are the same). If it did, the group is dropped
whole, as a refused request is (ADR 0026), before the equal-shift rule.
Writes that agree are kept: `$P` and `$P+(2,0)` both move `P` by the
shift, and such a drag lands as before.

- The rule is the lookahead's, so it covers a group of two points or
  more: the renderer's whole drag and the groups inverses produce. Two
  requests outside one group (the x and y of one point, a rectangle's
  width and height written as scalars) still meet by the later one
  winning, as above.
- The current core lands such a drag wherever its updates leave it. None
  of its tests drag such a shape whole (`polygon.test.ts`, "polygon from
  vector operations", drags one vertex at a time).
- Considered: solving for the shared point, so that the center lands.
  The vertices would then move by different shifts, not the translation a
  whole drag asks for, and the solve needs the linear map from the shared
  essential cells to the requested ones, which no inverse has. Also
  considered: refusing at build time by counting a `Centroid`'s inputs as
  separate paths (ADR 0026, which counts a vector operator as one node).
  That would refuse `$P` and `$P+(2,0)` too, which move together.

## Amendment: the first write wins (2026-12-18)

INTERACTION-2.4 says: "When one drag or one entry writes the same value
through two paths, the first write wins: for a point, its first
coordinate's" (#3328). The later write winning made the result follow the
order the inversion resolved the writes in, not the order they were asked
in: `<point>($a,$a)</point>` dragged to (3, 5) set `a` to 5, and
`(3, 2$P1.x+1)` dragged to (-3, 5) landed at (2, 5), `x` solved from the
dropped `y`.

- **Each write has a rank:** the place, among the requests asked, of the
  one it descends from. A point's x ranks before its y. A point group ranks
  before the scalar requests beside it, which are what a sticky group's
  snap added (the members it moves along). What an inverse writes takes the
  lowest rank among the outputs asked of it.
- **Of two writes to one essential cell, the lower rank's is kept**, the
  earlier one's at equal rank. So the first coordinate's write wins
  whichever path reaches the cell first: `(2$P2.y+1, 3)` dragged to
  (9, -7) lands at (9, 4).
- **A group whose writes disagree is still dropped whole** (the amendment of
  2026-12-09): `conflicting` is set as before.
- **The compile's refusal is unchanged.** A value that reaches the asked
  cell along two paths of one operator (`$n * $n`, ADR 0015) is still
  refused. A typed entry into `($a,$a)` is one request on a symbolic
  tuple, which that analysis refuses; it is left for a change to it.

The tick holds one rank per write and per pending cell, 16 bytes more per
tick in the perf gate's counts.


## Amendment: a drag whose writes disagree deforms (2026-12-23)

INTERACTION-1.4 says a whole object whose points read one value in
different ways (`<lineSegment endpoints="($x, 1) (2$x, 3)"/>`) moves and
deforms, taking what the writes give, as the current core lands it; only
a `rigid` shape stays put. A segment's and a line's two points are now a
point group (#3369), so that a point constrained to a grid carries the
other by where it lands, and the drop above would have held them still.

- **A renderer's drag (a group asked at the top) whose writes disagree is
  written as asked, point by point**, the first write to a cell kept
  (the amendment of 2026-12-18), with no equal shift.
- **Still dropped whole:** a group an inverse makes (a `Centroid`'s, whose
  request must round-trip: `cx = 100` is refused as before), and a group
  whose points one vector instruction makes (a `rigid` polygon's frame).
- **A point asked where it is** (the end a drag of the other holds, a
  vector's or a ray's anchor) is not carried by the equal shift, and is
  let go, the rest of the group kept, when holding it is what conflicts.
