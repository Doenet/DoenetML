# A drag is a prop request, and the core declares what it holds

Status: proposed 2026-12-17. A draft for #2862 (the core API, ADR 0120),
not implemented. It refines ADR 0120's Decision 4 ("What a drag means is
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
| `<vector name="v1" head="$(v1.tail)" tail="(3,4)"/>` | head to (1,2), tail held where it is (the bridge's and the API adapter's rule) | **refused**: the two writes to the tail disagree, so the group is dropped | both at (1,2) (`vector.head-tail`, #3433) |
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
`held_with` is the rule that breaks the first rows above: a held point is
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

Anchors are unconditional. On a part nothing ties to the dragged one, an
anchor writes the value it already has, which changes nothing; a held
value that is a projection asks for what it shows, which is idempotent
(ADR 0003).

### 3. An anchor yields: what was asked wins, and anchors keep no shape

Anchors are added to the request with a lower priority than what the
renderer asked for:

1. **Per essential cell, an asked write wins.** The inversion engine
   already tracks each write's origin (`RequestEngine::origin`). A write
   that comes only from an anchor does not replace one that comes from
   an asked change, and their disagreeing does not count as a conflict
   (ADR 0006's amendment of 2026-12-09 drops a group whose *asked* writes
   disagree, as now).
2. **An anchor is not a member of the point group.** It takes no part in
   the equal-shift rule (ADR 0006) or in the sticky pre-pass (ADR 0007):
   it is held, not dragged.
3. **An anchor refused is silent.** A held anchor (`fixed`, a hold flag)
   drops only itself; it never makes the drag refused or appear in
   `refusedChanges`.

That gives every vector row of the table: `head="$(v1.tail)"` moves both
(the asked head's write to the tail beats the anchor's); a constrained
tail lands on its grid and the head stays; `tail="$(t.displacement)"`
moves to (1,1) and (2,2), as the API adapter already gives; `tail="$P"
head="$P+(2,1)"` moves whole to (1,1) and (3,2). Plain "later write wins"
is not enough: sent as plain requests beside the group, the anchor beat
the drag in the last of these and lost in the first, by the order the
engine happened to visit them.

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

A whole write of every vertex of such a shape (not a drag: a renderer's
reflect button, or a host) is projected onto the motions the shape
allows, by the best fit of the asked vertices, rather than "the smallest
requested shift". A flip is allowed only with `allowReflection`. A drag of
the whole always asks a translation, whose best fit is itself, so a drag
never flips; a reflect button writes the reflected vertices and needs no
verb.

### 5. What a renderer gets back

The `CallResult` of ADR 0120, with two additions:

- **The requested props are always in the diff.** A request's diff
  carries every prop it named, changed or not. A renderer that moved its
  own drawing under the pointer (JSXGraph does) then always learns where
  the core put it, including "where it was" when nothing moved, without
  waiting for the pointer's release. The prototype's renderers resync on
  release today (`graph-vector.tsx`, `resync`); this makes that a contract
  and covers mid-drag. Cost: a few values per drag event.
- **A change that wrote nothing is reported.** A request the core
  accepted but resolved to no write (a formula that doesn't run backward,
  INTERACTION-2.2; a whole object with a point that can't move,
  INTERACTION-1.4; a rigid shape no candidate fits; a group whose asked
  writes disagree) is listed in `refusedChanges` with a new reason,
  `unchanged`. A change that landed somewhere other than asked (projected
  onto a curve, snapped to a grid, a turn corrected) is not a refusal:
  the diff says where it went. So the wrapper that builds `interacted`
  statements can skip a drag that did nothing, from the result alone.

### 6. `writable` and the gates

`writable` keeps ADR 0120's meaning and #3369's per-item form. Anchors
and renames make nothing writable that was not: an anchored prop need
not be writable (an end a reader may not drag can still be held). A
request naming more than one part of a shape is a drag of the whole,
gated by `draggable`; one part, by the part's flag (`headDraggable`,
`verticesDraggable`, …), with the refusal reason #3369 settles. A
whole-drag refusal names every requested prop.

## Scenarios

What a renderer sends is in every row a request for the part or parts
dragged; the column says which mechanism gives the intuitive result.

| Scenario | Intuitive result | Mechanism | Status |
| --- | --- | --- | --- |
| A vector's head dragged; head written from its own tail | both ends move together | anchor yields (3) | fixes #3433 |
| A vector's tail dragged; tail constrained to a grid | tail snaps, head stays | anchor outside the group (3) | fixes #3434 |
| A vector's tail dragged; tail written from its own displacement | the vector moves; where is unspecified | anchor yields (3) | fixes #3443 |
| A vector's tail dragged; head `$P+(2,1)`, tail `$P` | moves whole | anchor yields (3) | new case |
| A whole vector, one end on a grid | rigid, by where that end lands | ADR 0006 | holds |
| A ray's or placed segment's one end | the other end stays | anchor (2) | moves from `held_with` and `actions.ts` |
| A rectangle's corner | the opposite corner stays | anchor (2) | moves from `actions.ts` |
| A line by a point and a direction, dragged whole | translates by its first point | rule function (2) | moves from `actions.ts` |
| A regular polygon's vertex or whole | turns and scales about its center; or translates | rule function (2) | moves from `actions.ts`; #3369 |
| A circle by center, radius from a through point, dragged | translates, through point with it | rename (2) and `CircleCenterPoint` | holds |
| A rigid polygon's vertex, another vertex constrained | a turn every vertex accepts, else none | correction (4) | new |
| A rigid polygon's vertex, another vertex `fixed` | stays | correction (4) | fixes a deformation |
| `preserveSimilarity`, one vertex, another constrained | a turn and scale the vertices accept | correction (4) | new |
| A rigid polygon reflected (a reflect button) | flips if `allowReflection` | best-fit projection (4) | replaces `reflectPolygon` |
| A point constrained to a curve or grid, or attracted | lands on it | inversion's projection (ADR 0080, 0003) | holds; the diff says where |
| A point whose x is written from its y | the first coordinate's write wins | INTERACTION-2.4 | holds |
| A segment dragged by its body, an end `fixed` | stays | ADR 0006 | holds, `unchanged` reported |
| A segment whose ends' writes disagree, dragged whole | moves and deforms (INTERACTION-1.4) | not this ADR | #3163 |
| A point on a vertex shared by a polygon and a segment | both follow | inversion | holds |
| A slider bound to a sequence | its index moves | inversion | holds |
| A `mathInput` bound to a formula that doesn't run backward | snaps back | INTERACTION-2.2, `unchanged` reported | holds |
| A point drawn as a turned copy, `($P.x cos t − $P.y sin t, …)`, dragged | `P` turns back | **not covered**: each coordinate reaches `P` by two paths, so ADR 0026 refuses it; it would need a linear-map vector operator. The API is unaffected. | refused |
| A rigid shape turned through a constraint and released | keeps its pivot | **not covered**: the current core keeps the unconstrained vertices across ticks so the pivot doesn't drift; this core keeps no history (ADR 0007) | may translate |
| A rigid shape's one-vertex drag in a sticky group | snaps | **not covered** (ADR 0007's gap) | not snapped |

## Considered options

- **The core resolves a prop request by declared per-type rules
  (chosen).** Nothing on the wire changes; the rules are data beside the
  props, plus two small functions; the yield (3) and the correction (4)
  are general mechanisms in the request engine, not code per component.
  Cost: about 80 lines for the yield (a priority on an origin, anchors
  kept out of the group), about 150 for the correction (candidates and
  their lookaheads, beside `invert_rigid`), about 60 for the best-fit
  projection, and moving `actions.ts`'s rules into the declarations
  (#3369 does that in any case).
- **Hold the partner as an ordinary point-group member** (today's
  `held_with`). Rejected: measured above, it refuses or misplaces four of
  the vector rows.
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
- The `Shape` operator's several-points inverse changes from "the
  smallest requested shift" to a best fit. For a translation, which is
  every whole drag, the result is the same.
- `RefusalReason` gains `unchanged`; the diff of a request always names
  the requested props.

## Proposed specification cases

Not added to `docs/principles` or `docs/tags`; proposed for the spec's
owner. Those marked "to be measured" need the JavaScript core's numbers
before they are written as cases.

1. **`vector.drag`**: "an end written from the other end's point moves
   the vector whole":
   `<graph><point name="P">(0,0)</point><vector name="h" tail="$P"
   head="$P+(2,1)"/></graph>`; drag `h` by its tail to (1,1): tail (1,1),
   head (3,2); by its head to (5,5): tail (3,4), head (5,5).
2. **`vector.drag`**: the three existing expected failures (#3433, #3434,
   #3443) pass; no new case.
3. **INTERACTION-1.4**: "a rigid polygon dragged by one vertex, another
   on a grid, ends in a turn the grid accepts":
   `<graph><point name="A">(0,0)<constrainToGrid dx="1" dy="1"/></point>
   <polygon name="pg" rigid vertices="$A (4,0) (0,3)"/></graph>`; drag
   vertex 2 to (0,4). The turn about the centroid (4/3, 1) that takes `A`
   to the grid point (3,1) it lands on is exact (both are 5/3 from the
   centroid), so the vertices end at (3,1), (−0.2,3.4), (1.2,−1.4). To be
   measured against the JavaScript core.
4. **INTERACTION-1.4**: "a rigid polygon with a fixed vertex doesn't turn":
   the same with `<point name="A" fixed>(0,0)</point>`; drag vertex 2 to
   (0,4): the vertices stay.
5. **INTERACTION-1.4**: "a rigid polygon whose constraints accept no turn
   doesn't move": `A` on a grid of spacing 10, the same drag; the vertices
   stay. To be measured.
6. **INTERACTION-1.4** (or a new `polygon.reflect`): a rigid polygon with
   `allowReflection` reflected by its button flips; without it, nothing
   changes.

## Open questions

Each with the recommended answer.

1. **Is the yield rule (an asked write beats an anchor's, per essential
   cell) the behavior wanted, rather than the current core's first write
   wins?** Recommended: yes. Where they differ (a tail written from its
   own displacement) the specification leaves the result unspecified,
   and "what the reader dragged lands" is the simpler rule to state.
2. **Should a rigid one-vertex drag the constraints reject be refused
   whole (no motion), or fall back to letting the shape deform?**
   Recommended: refused, as INTERACTION-1.4 says. It is the rule that
   costs the core least (no partial results to reason about).
3. **A new refusal reason `unchanged` for a change the core accepted but
   resolved to no write.** Recommended: yes, one reason for every such
   cause; the diagnostics, not the reason, say which.
4. **The requested props always in the diff.** Recommended: yes; the
   alternative is a renderer convention (resync after every result), which
   the prototype half-follows today.
5. **Reflection as a whole write, not a verb.** Recommended: yes, with
   the best-fit projection (4). If the best fit proves fragile for a
   nearly symmetric shape, a `trigger` on the polygon is the fallback,
   since ADR 0120's `trigger` already takes one component.
6. **The number of this ADR.** 0124 is taken on another branch; renumber
   at merge if 0125 is too.

## Migration

1. Replace `write_prop` and `held_with` with a per-type declaration of
   anchors, renames and rule functions, beside the props.
2. Give the inversion engine's origin a priority; keep anchors out of the
   point group and the sticky pre-pass; make an anchor's drop silent. The
   three `vector.md` expected failures should then pass.
3. The rigid correction (4), with the polygon cases above, and the
   best-fit projection for a whole write.
4. `unchanged` in `RefusalReason`, and the requested props echoed in the
   diff (`doenetml-core`'s `request`).
5. With #3369: move `actions.ts`'s remaining rules (line by direction,
   regular polygon, rectangle) into the declarations, then delete it at
   ADR 0120's step 9.
