# A drag is a prop request, and the core declares what it holds

Status: proposed 2026-12-17; its questions decided by the user the same
day (see Decided). Not implemented. For #2862 (the core API, ADR 0120). It refines ADR 0120's Decision 4 ("What a drag means is
the core's") and #3369's move of the bridge's geometry rules into the
core, extends ADR 0006 (point groups and their lookahead) to the shapes
that turn, and would close #3433, #3434 and #3443.

## Context

A renderer used to send the JavaScript core an **intent**: `moveVector`
with `tailcoords` alone, `movePolygon` with one vertex. The component's
action then decided which state to write, and often wrote something
other than what was dragged: `moveVector` writes the displacement so the
head stays when the tail is dragged; `movePolyline` on a `rigid` polygon
writes every vertex, then checks the result and corrects it
(`_attemptConstrainedRigidTranslationReconciliation`, `_keepSimilar`,
tentative writes). That is how the JavaScript core "has dealt with these
cases before".

ADR 0120 replaces intents with **property requests**: a renderer asks for
new values of the public props it shows (`{ component, prop, index?,
value }`), and the verb set is closed. So the question comes back: when
the intuitive result of a drag is not what inverting the requested prop
gives, how does a renderer that only sets props get it? Two cases started
this:

- **A vector's end that depends on the other end.** A drag of one end
  should keep the other end where it is (`vector.drag`), but when one end
  is written from the other (`head="$(v.tail)"`, or both from one point
  `P`), keeping the other end and moving this one contradict each other,
  and the specification says the drag should still move the vector.
- **One vertex of a `rigid` polygon dragged while another vertex is
  constrained.** The polygon should turn, and end in a turn that every
  constrained vertex accepts, or not move (INTERACTION-1.4).

### What the cells core does today

Measured on `main` (55d325c) with the request entry points the core API
uses (`request_points`; scratch tests, not committed):

| Document | Drag | Today | Specified |
| --- | --- | --- | --- |
| `<vector name="v1" head="$(v1.tail)" tail="(3,4)"/>` | head to (1,2), tail held where it is (the bridge's rule; `held_with` does the same for a ray) | **refused**: the two writes to the tail disagree, so the group is dropped | both at (1,2) (`vector.head-tail`, #3433) |
| the same | head to (1,2) alone | both at (1,2) | the same |
| `tail="$P"` on a grid, `head="$Q"` | tail to (−3,−9), head held | tail (−5,−9), **head (−6,2)**: the held head joins the point group, so it moves by the grid's correction | head stays at (−4,2) (`vector.drag`, #3434) |
| `<vector name="t" tail="$(t.displacement)" displacement="(3,4)"/>` | tail to (1,1), head held | **refused** (the writes disagree) | the vector moves; where is unspecified (#3443) |
| `tail="$P" head="$P+(2,1)"` | tail to (1,1), head held | **refused** | the vector moves: (1,1) to (3,2), as the JavaScript core |
| `<polygon rigid vertices="$A (4,0) (0,3)"/>`, `A` on an integer grid | vertex 2 to (0,4) | **deforms**: `A` snaps to (3,1) off the turn, the other two turn | a turn every constrained vertex accepts, or none (INTERACTION-1.4) |
| the same with `A` `fixed` | vertex 2 to (0,4) | **deforms**: `A` stays, the other two turn | stays (INTERACTION-1.4: a point that can't move holds the whole) |
| the same with vertex 2 written `($A.x+4, $A.y)` | vertex 2 to (0,4) | **deforms** (two writes to `A` disagree; only a group of several points is dropped for that) | a turn, or none |
| the same with `A` on a grid | the whole polygon by (0.3,0.3) | stays (ADR 0006's equal shift) | stays: the grid holds `A` back |

So the hard part is not the API. A renderer already sends the right
request in every row: the end or the vertex it dragged. What is missing
is in the core: a way to say *what a drag of this prop holds* that yields
when the document says otherwise, and a correction for shapes that turn.

The bridge's renderer-action table (`doenetml-worker/src/cells/actions.ts`)
keeps today's rules (a vector's or ray's other end, a rectangle's opposite
corner, a placed segment's other end, a line by direction moved by its
first point, a regular polygon's center and first vertex). It is deleted
at ADR 0120's migration step 9. The API adapter has started moving them
into the core as two lookups in `document/table.rs`: `write_prop` (a
circle's `center` is written as `numericalCenter`) and `held_with` (one
point of a ray held where it is, added to the request's point group).
That rule (the bridge's, and `held_with`'s for a ray) breaks the first rows above: a held point is
an ordinary member of the point group, with the same priority as what was
dragged.

## Decision

### 1. A renderer sends only what it dragged, as ADR 0120 says

Nothing new goes on the wire. A drag of a part is a request for that
part (`head`, `vertices` with `index`); a drag of the whole is one
request naming every part (`tail` and `head`, every vertex). The core
reads "one part" or "the whole" from the request's shape, as the current
core reads it from its action's arguments. A renderer needs no rule of
any type: it learns which props are the parts from `writable` and the
schema, and draws whatever the result's diff says.

A request through the API is a reader's direct manipulation. What follows
applies only to it. A change that reaches the same cells from inside the
document (a point that extends `$v.tail`, an input bound to a vertex, an
`<updateValue>`) is a change, not a drag, and moves the vector or shape
as the document says (ADR 0070, Decision 3; `vector.change`).

### 2. Each type declares, per prop, what a drag of it holds and where it writes

The declaration lives beside the props in the component's definition,
and replaces the `write_prop` and `held_with` matches:

- **Anchors.** The props a request on this prop asks to stay where they
  are, unless the same request names them: a vector's `head` anchors its
  `tail` and the reverse; a ray's `endpoint` and `through`; a segment's
  two ends; a rectangle's vertex its opposite vertex.
- **Renames.** The prop a request on this prop writes: a circle's
  `center` writes `numericalCenter`.
- **A rule function**, only where the write depends on values: a whole
  drag of a line given by a point and a direction or slope writes its
  first point only; a regular polygon's whole drag writes its center (the
  mean of the asked vertices) and its first vertex. Today there are two.

Anchors are unconditional: a vector's head anchors its tail however the
vector is written. Which definitions the hold matters for is not
declared. It follows from where the anchor's write lands (section 3; it
is checked against every vector case of the specification in "Checking
the claim" below):

- **The other part is its own stored value** (`tail` and `head` both
  written, or both from points): the asked change doesn't touch it, and
  the anchor writes the value it already has. The anchor changes nothing.
- **The other part is derived through the displacement** (a vector
  written with its displacement, or with neither end): the asked change
  alone would move it, since a change keeps the displacement
  (`vector.change`). The anchor writes the displacement back so the part
  stays. This is where a drag differs from a change, and the anchor is
  what makes it differ.
- **The other part is written from the dragged one, or both from one
  value** (`head="$(v.tail)"`, `tail="$P" head="$P+(2,1)"`): the anchor's
  write lands on a value the asked change already wrote, so it is
  dropped, and the vector moves as its definition says.

A held value that is a projection (a point on a grid) asks for what it
shows, which is idempotent (ADR 0003).

### 3. An anchor yields: it is resolved after what was asked, and may not undo it

Anchors are resolved in a second step of the same tick, after the asked
change:

1. **The asked change first.** The renderer's requests are inverted and
   realized on a copy of the cells, as a point group's lookahead already
   is (ADR 0006, `tick::invert::realize`). This gives their essential
   writes, and where every point lands, constraints applied.
2. **Then the anchors, against that result.** Each anchor is inverted
   from the realized cells, not the current ones. It may not write an
   essential cell that step 1 wrote: such a write is dropped. So an anchor
   holds a part where the part is independent of what was dragged, and
   yields where the part is written from it, or both from one value.
3. **An anchor is not a member of the point group.** It takes no part in
   the equal-shift rule (ADR 0006) or in the sticky pre-pass (ADR 0007):
   it is held, not dragged.
4. **An anchor refused is silent.** An anchor dropped by step 2, or by a
   hold (`fixed`, a hold flag), never makes the drag refused.

The writes of both steps are then applied as one tick. The cost is one
lookahead and a second inversion, both over the few cells of one shape,
on a drag of a part only (a whole drag has no anchors).

**Why the order and not a priority.** A first draft gave each write a
priority instead (per essential cell, an asked write beats an anchor's,
in one inversion). Measured, it fails where both parts are outputs of one
vector operator (a vector given by an end and its displacement is one
`Pair`): the operator receives the asked end and the anchored end
together and writes the displacement from the *requested* end, before a
constraint moves it. With `head="$Q"` on a grid and a displacement, a
head drag then moves the tail by the grid's correction, which is #3434
again by another path, and the same holds for a grid-constrained tail
with a displacement. The priority also landed `tail="$(v.displacement)"`
only by the coincidence that its writes happened in a favorable order.
Resolving the anchor after the asked change is realized needs no
knowledge of how any operator combines its outputs, and gives every row
of the table below.

### 4. A shape that turns is corrected by the motions its vertices accept

ADR 0006's lookahead realizes a point group on a copy of the cells and,
when a strict subset is held back by one shift, applies that shift to
the rest. That is the translation case of a more general rule, which a
`rigid` or `preserveSimilarity` shape (the `Shape` vector operator, ADR
0006) needs for a one-vertex drag:

1. Compute the motion the drag asks for, as `invert_rigid` does: a turn
   (and a scale, if allowed) about the pivot for one vertex; a
   translation for several.
2. Realize it. If every vertex lands where the motion puts it, it is the
   result.
3. Otherwise, for each vertex that landed elsewhere, form the motion of
   the same kind that takes that vertex to where it landed (the turn about
   the pivot through its landing point, scaled when dilation is allowed;
   the shift, for a translation). Realize each candidate; keep those in
   which every vertex lands where the candidate puts it.
4. Take the kept candidate nearest the asked motion (by where the dragged
   vertex ends, from where it was asked). If there is none, the drag is
   refused whole: no vertex moves.

This is the current core's `_keepSimilar` (`Polyline.js`), done with
lookaheads inside one tick instead of tentative writes across two. It
costs one realization per vertex that landed elsewhere, at most 31 (the
rigid limit), each about a tenth of a tick at 160,000 cells (ADR 0006).
A fixed vertex is the case where the only candidate is no motion, so the
shape stays, which fixes the deforming rows above. The equal-shift rule
becomes step 3 for a translation.

**Measured cost.** A one-vertex drag of a rigid polygon of 30 vertices
(a regular 30-gon), as one tick today, natively in a release build: 6.3
µs with no vertex constrained, 6.6 µs with one vertex on a grid, 10.9 µs
with all 30 on a grid (3 vertices: 1.7 µs). A candidate is one lookahead
of the same request, which does less than a tick (no writes kept, no
diff), so a tick bounds it. With one vertex constrained, at most one
candidate is formed: the drag costs at most about 2 ticks, 13 µs. In the
worst case, every vertex constrained and every one landing elsewhere, 30
candidates: at most about 31 ticks, 340 µs, well inside one frame
(16 ms) even if WebAssembly is several times slower. A drag of a shape that
isn't `rigid` or `preserveSimilarity`, or that lands as asked, costs
nothing more.

A whole write of every vertex of such a shape (not a drag: a renderer's
reflect button, or a host) is projected onto the motions the shape
allows, by the best fit of the asked vertices, rather than "the smallest
requested shift". A flip is allowed only with `allowReflection`. A drag of
the whole always asks a translation, whose best fit is itself, so a drag
never flips; a reflect button writes the reflected vertices and needs no
verb.

### 5. What a renderer gets back

The `CallResult` of ADR 0120, with one addition: **the requested props
are always in the diff.** A request's diff carries every prop it named,
changed or not. A renderer that moved its own drawing under the pointer
(JSXGraph does) then always learns where the core put it, including
"where it was" when nothing moved, without waiting for the pointer's
release. The prototype's renderers resync on release today
(`graph-vector.tsx`, `resync`); this makes that a contract and covers
mid-drag. Cost: a few values per drag event.

A change the core accepted but that moved nothing (a formula that doesn't
run backward, INTERACTION-2.2; a whole object with a point that can't
move, INTERACTION-1.4; a rigid shape no candidate fits) is **not** a
refusal, and adds nothing to `refusedChanges`: the core accepted it, and
the echoed props show that nothing moved. `refusedChanges` stays for
writes the consumer may not make (ADR 0120). The wrapper that builds
`interacted` statements, if it wants to skip a drag that did nothing,
compares the echoed values with the ones before.

### 6. `writable` and the gates

`writable` keeps ADR 0120's meaning and #3369's per-item form. Anchors
and renames make nothing writable that was not: an anchored prop need
not be writable (an end a reader may not drag can still be held). A
request naming more than one part of a shape is a drag of the whole,
gated by `draggable`; one part, by the part's flag (`headDraggable`,
`verticesDraggable`, …), with the refusal reason #3369 settles. A
whole-drag refusal names every requested prop.

## Checking the claim: every vector case, and the shapes that turn

Measured on `main` (55d325c) with scratch tests that are not committed.
**Bridge** is today's renderer-action rule (the other end held as a member
of the point group, `actions.ts`'s `moveBoth`). **Asked alone** is what
the API adapter sends today (only the dragged end). **Proposal** is the
asked end, then the other end anchored after it, as in section 3; it was
run by inverting the asked end in one tick, then the anchor in a second
tick that may not write an essential cell the first wrote. **First draft**
is the priority rule section 3 rejects, shown where it differs. Each
vector is dragged by its head to (2,3) and by its tail to (−3,−9); results
read tail → head. ✓ meets the specification, ✗ doesn't.

| Vector, at load | Part | Specification | Bridge | Asked alone | Proposal | Why (where the writes land) |
| --- | --- | --- | --- | --- | --- | --- |
| `tail="(1,2)"`: (1,2)→(2,2) | head | tail stays | ✓ | ✓ | ✓ | the head writes the displacement; the tail is stored |
| | tail | head stays | ✓ (−3,−9)→(2,2) | ✗ (−3,−9)→(−2,−9) | ✓ | a change keeps the displacement, so the head follows; the anchor writes the displacement back from the new tail |
| `head="(-3,4)"`: (0,0)→(−3,4) | head, tail | the other stays | ✓ | ✓ | ✓ | the head is stored; a tail drag writes the displacement |
| `displacement="(-5,-6)"`, `<vector/>`, `<vector>(3,4)</vector>` | head | tail stays | ✓ | ✓ | ✓ | the head writes the displacement |
| | tail | head stays | ✓ | ✗ head moves with the tail | ✓ | as for `tail` alone: the anchor writes the displacement |
| `tail="(7,-8)" head="(-1,-2)"`, and `tail="$A" head="$B"` | head, tail | the other stays | ✓ | ✓ | ✓ | both ends stored; the anchor writes the value it has |
| `tail="(3,-4)" displacement="(5,6)"`, and `tail="(1,2)"` with content | head | tail stays | ✓ | ✓ | ✓ | the head writes the displacement |
| | tail | head stays | ✓ | ✗ head moves | ✓ | the anchor writes the displacement |
| `head="(-7,8)" displacement="(9,10)"`: (−16,−2)→(−7,8) | head | tail stays | ✓ | ✗ (−7,−7)→(2,3) | ✓ | a head change keeps the displacement (`vector.change`); the anchor writes it back |
| | tail | head stays | ✓ | ✓ | ✓ | the tail writes the displacement |
| displacement a point as content, `<vector><point name="P">(-4,2)</point></vector>` | head | the head passes back to `P` | ✓ | ✓ | ✓ | the head writes `P` |
| | tail | head stays | ✓ | ✗ head moves | ✓ | the anchor writes `P`, the displacement |
| `head="$(v1.tail)" tail="(3,4)"` | head | both move: (2,3)→(2,3) | ✗ refused (#3433) | ✓ | ✓ | the asked head writes the tail; the anchor's write to the tail is dropped |
| | tail | (not in the specification) | ✗ refused | (−3,−9)→(−3,−9) | the same | as above |
| `tail="$(v5.head)" head="(3,4)"` | head, tail | (not in the specification) | ✗ refused | both move | the same | the mirror of `v1` |
| `head="$(v2.displacement)" displacement="(3,4)"` | head | tail stays at the origin | ✓ | ✓ | ✓ | the head is the displacement |
| | tail | not refused; the tail is the origin, and the vector changes | (0,0)→(6,13) | the same | the same | the tail writes the displacement; the anchor's write to it is dropped. The head can't stay: the definition fixes the tail. |
| `tail="$(v4.displacement)" displacement="(3,4)"` | head | not refused; where is unspecified | (−1,−1)→(−2,−2) | the same | the same | the head writes the displacement |
| | tail | not refused; where is unspecified | ✗ refused (#3443) | (−3,−9)→(−6,−18) | the same | the tail is the displacement; the anchor's write is dropped. The current core gives another place (it writes the head's displacement last); both meet the specification. First draft: (9,17)→(18,34), the tail not where dragged. |
| `tail="$P" head="$P+(2,1)"` | head | (not in the specification) | ✗ refused | (0,2)→(2,3) | the same | both ends write `P`; the anchor's write is dropped, so the vector moves whole, as in the current core |
| | tail | (not in the specification) | ✗ refused | (−3,−9)→(−1,−8) | the same | as above |
| `tail="$P"` on a 5×3 grid, `head="$Q"`: (5,0)→(−4,2) | tail | tail snaps, head stays (`vector.drag`) | ✗ (−5,−9)→(−6,2) (#3434) | ✓ | ✓ | the anchor is outside the group, so the grid's correction isn't shared |
| | head | tail stays | ✓ | ✓ | ✓ | |
| `tail="$S"`, `head="$R"` on the grid: (4,1)→(−5,3) | head | head snaps, tail stays | ✗ tail to (2,1) | ✓ | ✓ | the mirror of the row above |
| `tail="$P"` on the grid, `displacement="(1,1)"`: (5,0)→(6,1) | tail | tail snaps to (−5,−9), head stays | ✗ head to (4,1) | ✗ (−5,−9)→(−4,−8) | ✓ head (6,1) | the anchor writes the displacement from where the tail *landed*. First draft: ✗ head (4,1), the displacement written from the unsnapped tail. |
| `head="$Q"` on the grid, `displacement="(1,1)"`: (4,−1)→(5,0) | head | head snaps to (0,3), tail stays | ✗ tail to (2,−1) | ✗ (−1,2)→(0,3) | ✓ tail (4,−1) | as above. First draft: ✗ tail (2,−1). |

**A whole drag has no anchors**, so the three columns are the same for
it, and it is not changed by this ADR. Measured with a shift of (3,2):
every definition translates; an end on a grid moves the vector rigidly
by where that end lands (`vector.drag`); `head="$(v2.displacement)"`
doesn't move and `tail="$(v4.displacement)"` deforms, both of which the
specification leaves unspecified.

**A change is not a drag**, so it gets no anchors: the three
`vector.change` cases (a point that extends the tail, the head or the
displacement of each of the six definitions), the `<updateValue>` case,
the case of a point that extends the tail of a vector written with its
displacement (`vector.drag`), and `vector.displacement`'s content written
back are resolved exactly as today. The draggable flags
(`vector.drag-parts`) are gates (section 6, #3369), not anchors.

**The answer to "do unconditional anchors account for the setups".** For
every vector definition in the specification, and the extra ones above,
yes: no anchor needs a condition, and none of the right answers depends
on the order in which the core happens to write. What decides each row is
where the anchor's write lands, by the three cases of section 2. Two
caveats, stated plainly:

- **The first draft's rule did depend on coincidence.** A priority inside
  one inversion is right only where the two ends reach their stored
  values through separate operators. It fails for an end on a grid with a
  displacement, and lands `tail="$(v4.displacement)"` by write order.
  That is why section 3 orders the steps instead.
- **"The other end stays" is a request, not a guarantee.** Where the
  definition ties the ends (the `v1`, `v2`, `v4`, `v5` and `$P+(2,1)`
  rows), it doesn't stay, by design. Where the specification says where
  such a vector lands, the proposal meets it; where it says "unspecified",
  the proposal's answer (the dragged end lands where asked whenever the
  definition allows) differs from the current core's in one row (`v4`).

### The shapes that turn

A `rigid` triangle `$A (4,0) (0,3)` (`A` at the origin), dragged by vertex
2 to (0,4) (vertex 3 to (1,4) where vertex 2 is written from `A`; the
centroid is the pivot). **Corrected** is section 4's rule, simulated by
requesting each candidate turn on a fresh document and checking every
vertex.

| `A` is | Today | Corrected | Why |
| --- | --- | --- | --- |
| free | turns: (2.98,0.75) (0.18,3.6) (0.84,−1.35) | the same | every vertex lands where the turn puts it |
| on an integer grid | ✗ deforms: `A` (3,1), the others turned | ✓ turns to (3,1) (−0.2,3.4) (1.2,−1.4) | the turn that takes `A` to (3,1) is exact, since (3,1) is as far from the centroid as `A` |
| on a grid of spacing 10 | ✗ deforms: `A` stays, the others turn | ✓ stays | `A` snaps back; the only candidate is no motion |
| `fixed` | ✗ deforms (`A`'s write dropped, the others applied) | ✓ stays | the same |
| free, vertex 2 written `($A.x+4, $A.y)` | ✗ deforms | ✓ stays (refused) | vertex 2 can only move with `A`, horizontally from it, so no turn fits |
| constrained to the unit circle (triangle (1,0) (3,0) (2,2)) | ✗ deforms | stays (refused) | see below |
| `preserveSimilarity`, on an integer grid, vertex 2 to (0,5) | ✗ deforms | ✓ turns and scales to (4,0) (0.32,5.76) (−0.32,−2.76) | with a scale allowed, any landing point is reached by one similarity |

**Where it falls short.** A candidate is made from where a constrained
vertex landed. A rigid turn keeps each vertex's distance from the pivot,
so the candidate fits only if the landing point happens to be at that
distance: a grid point that is (the integer-grid row), or the vertex not
moving (the spacing-10 row). A vertex constrained to a curve lands at the
curve's nearest point, which is rarely at that distance, so the drag is
refused even when some turn would put the vertex on the curve. Finding
that turn needs the intersection of the vertex's circle with the curve, a
solver per constraint, which is out of scope here. The current core
builds its candidates the same way (`_keepSimilar`), so it is expected to
refuse the same drags; to be measured. With `preserveSimilarity`, a
scale lets the candidate reach any landing point, so these drags are
corrected.

## Scenarios

What a renderer sends is in every row a request for the part or parts
dragged; the column says which mechanism gives the intuitive result.

| Scenario | Intuitive result | Mechanism | Status |
| --- | --- | --- | --- |
| A vector's head dragged; head written from its own tail | both ends move together | anchor yields (3) | fixes #3433 |
| A vector's tail dragged; tail constrained to a grid | tail snaps, head stays | anchor outside the group (3) | fixes #3434 |
| A vector's end dragged; that end on a grid, the vector written with its displacement | the end snaps, the other stays | anchor after the asked change (3) | fixes a case the bridge and the adapter both get wrong |
| A vector's tail dragged; tail written from its own displacement | the vector moves; where is unspecified | anchor yields (3) | fixes #3443 |
| A vector's tail dragged; head `$P+(2,1)`, tail `$P` | moves whole | anchor yields (3) | new case |
| A whole vector, one end on a grid | rigid, by where that end lands | ADR 0006 | holds |
| A ray's or placed segment's one end | the other end stays | anchor (2) | moves from `held_with` and `actions.ts` |
| A rectangle's corner | the opposite corner stays | anchor (2) | moves from `actions.ts` |
| A line by a point and a direction, dragged whole | translates by its first point | rule function (2) | moves from `actions.ts` |
| A regular polygon's vertex or whole | turns and scales about its center; or translates | rule function (2) | moves from `actions.ts`; #3369 |
| A circle by center, radius from a through point, dragged | translates, through point with it | rename (2) and `CircleCenterPoint` | holds |
| A rigid polygon's vertex, another vertex on a grid | a turn every vertex accepts, else none | correction (4) | new |
| A rigid polygon's vertex, another vertex `fixed` | stays | correction (4) | fixes a deformation |
| A rigid polygon's vertex, another vertex on a curve | a turn that keeps it on the curve | **not covered**: refused (4) | see above |
| `preserveSimilarity`, one vertex, another constrained | a turn and scale the vertices accept | correction (4) | new |
| A rigid polygon reflected (a reflect button) | flips if `allowReflection` | best-fit projection (4) | replaces `reflectPolygon` |
| A point constrained to a curve or grid, or attracted | lands on it | inversion's projection (ADR 0080, 0003) | holds; the diff says where |
| A point whose x is written from its y | the first coordinate's write wins | INTERACTION-2.4 | holds |
| A segment dragged by its body, an end `fixed` | stays | ADR 0006 | holds; the echo shows it didn't move |
| A segment whose ends' writes disagree, dragged whole | moves and deforms (INTERACTION-1.4) | not this ADR | #3163 |
| A point on a vertex shared by a polygon and a segment | both follow | inversion | holds |
| A slider bound to a sequence | its index moves | inversion | holds |
| A `mathInput` bound to a formula that doesn't run backward | snaps back | INTERACTION-2.2 | holds; the echo shows the value |
| A point drawn as a turned copy, `($P.x cos t − $P.y sin t, …)`, dragged | `P` turns back | **not covered**: each coordinate reaches `P` by two paths, so ADR 0026 refuses it; it would need a linear-map vector operator. The API is unaffected. | refused |
| A rigid shape turned through a constraint and released | keeps its pivot | **not covered**: the current core keeps the unconstrained vertices across ticks so the pivot doesn't drift; this core keeps no history (ADR 0007) | may translate |
| A rigid shape's one-vertex drag in a sticky group | snaps | **not covered** (ADR 0007's gap) | not snapped |

## Considered options

- **The core resolves a prop request by declared per-type rules
  (chosen).** Nothing on the wire changes; the rules are data beside the
  props, plus two small functions; the ordered anchors (3) and the
  correction (4) are general mechanisms in the request engine, not code
  per component. Cost: about 80 lines for the anchors (a lookahead of the
  asked change, then a second inversion that may not write what the first
  wrote, anchors kept out of the group), about 150 for the correction
  (candidates and their lookaheads, beside `invert_rigid`), about 60 for
  the best-fit projection, and moving `actions.ts`'s rules into the
  declarations (#3369 does that in any case).
- **Hold the partner as an ordinary point-group member** (today's
  `held_with` and the bridge). Rejected: measured above, it refuses or
  misplaces ten of the vector rows.
- **A priority per essential cell, in one inversion** (this ADR's first
  draft). Rejected: measured above, it misplaces the two rows of an end
  on a grid with a displacement, and lands one row only by write order.
- **Conditional anchors** (declared per definition: hold the tail only
  when the vector is written with its displacement). Not needed: the
  ordered anchors give every row without a condition, and a condition per
  definition would have to list the self-referencing forms too.
- **A priority on the wire**: the renderer sends the dragged part and the
  parts to hold, ranked. It works, but the renderer must then know each
  type's rule, which is what the user asked to avoid, and every consumer
  (tests, headless, an exam server) must repeat it.
- **Named intents for these drags** (`moveVector`, `movePolygon` as
  verbs). Rejected: it reopens ADR 0120's closed verb set and brings back
  a vocabulary per component. Every case found here can be told from the
  request's shape, one part or all of them; none needs a verb. Reflection
  looked like one, and becomes a whole write (4).
- **A second tick that compares and re-requests**, as the current core
  does. Rejected for the reasons ADR 0006 gave: two ticks per drag event,
  and the core's lookahead already sees the result before writing.
- **A "drag in progress" flag on requests.** Not needed: nothing in these
  rules depends on a drag being in progress, and ADR 0120 already leaves
  saves and events during a drag to the wrapper.

## Consequences

- Renderers send only what they dragged, and read only the diff. No
  rule of any type is in a renderer, an adapter or the bridge.
- `held_with` and `write_prop` become a declaration per type, and
  `actions.ts`'s geometry goes with it, as #3369 plans.
- A request through the API and a change from inside the document can
  differ for the same cells (anchors apply only to the first). That is
  the specification's distinction (a drag of the tail against a point
  that extends the tail) and ADR 0070's.
- A drag of one part costs one lookahead and a second inversion more
  than today; a whole drag costs the same.
- The `Shape` operator's several-points inverse changes from "the
  smallest requested shift" to a best fit. For a translation, which is
  every whole drag, the result is the same.
- The diff of a request always names the requested props.
  `RefusalReason` is unchanged.

## Proposed specification cases

Not added to `docs/principles` or `docs/tags`; proposed for the spec's
owner. Those marked "to be measured" need the JavaScript core's numbers
before they are written as cases.

1. **`vector.drag`**: "an end written from the other end's point moves
   the vector whole":
   `<graph><point name="P">(0,0)</point><vector name="h" tail="$P"
   head="$P+(2,1)"/></graph>`; drag `h` by its tail to (1,1): tail (1,1),
   head (3,2); then by its head to (5,5): tail (3,4), head (5,5).
2. **`vector.drag`**: "an end on a grid, in a vector written with its
   displacement, snaps, and the other end stays":
   `<graph><point name="Q">(4,1)<constrainToGrid dx="5" dy="3"/></point>
   <vector name="v" head="$Q" displacement="(1,1)"/></graph>`; at load
   tail (4,−1), head (5,0); drag `v` by its head to (2,3): head (0,3),
   tail (4,−1). And the tail form: `tail="$P"` with `P` on the grid,
   (5,0)→(6,1); drag the tail to (−3,−9): tail (−5,−9), head (6,1). To be
   measured.
3. **`vector.drag`**: the three existing expected failures (#3433, #3434,
   #3443) pass; no new case.
4. **INTERACTION-1.4**: "a rigid polygon dragged by one vertex, another
   on a grid, ends in a turn the grid accepts":
   `<graph><point name="A">(0,0)<constrainToGrid dx="1" dy="1"/></point>
   <polygon name="pg" rigid vertices="$A (4,0) (0,3)"/></graph>`; drag
   vertex 2 to (0,4). The turn about the centroid (4/3, 1) that takes `A`
   to the grid point (3,1) it lands on is exact (both are 5/3 from the
   centroid), so the vertices end at (3,1), (−0.2,3.4), (1.2,−1.4). To be
   measured against the JavaScript core.
5. **INTERACTION-1.4**: "a rigid polygon with a fixed vertex doesn't turn":
   the same with `<point name="A" fixed>(0,0)</point>`; drag vertex 2 to
   (0,4): the vertices stay.
6. **INTERACTION-1.4**: "a rigid polygon whose constraints accept no turn
   doesn't move": `A` on a grid of spacing 10, the same drag; the vertices
   stay. To be measured.
7. **INTERACTION-1.4** (or a new `polygon.reflect`): a rigid polygon with
   `allowReflection` reflected by its button flips; without it, nothing
   changes.

## Decided

The user decided these on 2026-12-17, each as recommended:

1. **Where a vector's definition ties its ends, the dragged end lands
   where asked whenever the definition allows** (the `v4` row), rather
   than at the current core's place. The specification leaves it
   unspecified.
2. **A rigid or similar one-vertex drag the constraints reject is
   refused whole**: no vertex moves, as INTERACTION-1.4 says. A rigid
   shape with a vertex on a curve therefore turns only rarely (above).
3. **The requested props are always in the diff.** No new refusal
   reason: a change that moved nothing shows in the echoed values.
4. **Reflection is a whole write of the vertices**, projected by best
   fit (4), with no verb. If the best fit proves fragile for a nearly
   symmetric shape, a `trigger` on the polygon is the fallback.
5. **The number** is settled at merge (0124 is taken on another branch).

## Not covered

Each stays open; none changes the API.

- **A turned copy dragged**: `($P.x cos t − $P.y sin t, …)`. Each
  coordinate reaches `P` by two paths, so ADR 0026 refuses the drag; it
  would need a linear-map vector operator.
- **A rigid shape's pivot across ticks**: the current core keeps the
  unconstrained vertices across ticks, so a shape turned through a
  constraint keeps its pivot; this core keeps no history, so it may
  translate (ADR 0007).
- **Sticky snapping of a rigid one-vertex drag** (ADR 0007's gap).
- **A rigid vertex on a curve**: refused unless the curve's nearest point
  is at the vertex's distance from the pivot (4, "Where it falls short").

## Migration

1. Replace `write_prop` and `held_with` with a per-type declaration of
   anchors, renames and rule functions, beside the props.
2. Resolve anchors after the asked change: realize it, then invert the
   anchors against the result, dropping any write to an essential cell it
   wrote; keep anchors out of the point group and the sticky pre-pass;
   make an anchor's drop silent. The three `vector.md` expected failures
   should then pass, with the vector rows above as tests.
3. The rigid correction (4), with the polygon rows above as tests, and
   the best-fit projection for a whole write.
4. The requested props echoed in the diff (`doenetml-core`'s `request`).
5. With #3369: move `actions.ts`'s remaining rules (line by direction,
   regular polygon, rectangle) into the declarations, then delete it at
   ADR 0120's step 9.
