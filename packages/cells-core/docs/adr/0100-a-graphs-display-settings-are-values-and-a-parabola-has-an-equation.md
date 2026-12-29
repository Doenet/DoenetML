# A graph's display settings are values, and a parabola has an equation

Status: proposed 2026-12-03. Sweep 6, graphs and geometry. Follows ADR
0078 decision 7 (an image's layout settled when compiled), ADR 0087 (the
0/1 flags of every type), ADR 0058 (display settings are props), ADR 0080
(a point's constraints) and ADR 0089 (layout is presentation). The
current core's rules are `Graph.js`, `Parabola.js`, `Curve.js` and
`Coords.js`.

## Context

The graph parity tests read, of a `<graph>`, its `size`, `width`,
`horizontalAlign`, `displayMode`, whether it shows its axes, ticks and
tick labels, its navigation and border, and `fixAxes`. The cells core
held these as presentation attributes a renderer reads as written, with
no value, and refused a reference among them. The parabola tests read
its `equation`, constrain points to it, and read its vertex, which the
current core leaves blank when the parabola is a line. `<coords>` was no
tag. A math built from text with cells in it could not be a relation, so
no planner could write an equation over its own props.

## Decision

1. **A graph is laid out as an image is** (ADR 0078 decision 7): `size`,
   `width`, `horizontalAlign` and `displayMode` are props settled from
   their literal attributes (`media::layout`, `medium` by default).
2. **What a graph shows is a 0/1 value of each setting**, given by a
   literal or a reference, as `fixed` is (ADR 0087): `displayXAxis`,
   `displayYAxis`, `displayXAxisTicks`, `displayYAxisTicks`,
   `showNavigation` and `showBorder` (each a constant 1 unless given:
   nothing writes one), and `displayXAxisTickLabels` and
   `displayYAxisTickLabels`, which follow their axis's ticks unless
   given, as the current core's do. `fixAxes` is planned where its hold
   is (`plan/fix.rs`): a type with a prop named as a hold attribute holds
   the attribute's flag as that value, the larger of it and the element's
   `fixed`, so it reads a literal or a reference as the hold does. The
   bridge sends none of them yet: the prototype's graph renderer reads
   none.
3. **A parabola has its `equation`**, `y = a x^2 + b x + c` over its own
   coefficients, numbers folded and their order kept
   (`PlanCtx::own_ports_expr`, `Post::Level`). The builder tree says an
   equation (`Shape::Equation`) when its sides hold cells: a constant
   relation stays as written (`Tree::Written`), as before.
4. **A parabola is a target of a point's constraints**
   (`ConstrainTarget::Project`, code `PARABOLA`): the nearest point on it,
   in the graph's scales when asked, as the current core's
   `Parabola.js` finds it (a cubic, solved as its Cardano code does; a
   line when `a` is 0).
5. **A parabola that is a line has no vertex**: NaN, which the parity
   adapter reads as the current core's blank, as it reads a point's
   coordinate that is NaN.
6. **`<coords>` is a math whose tuples are vectors** (`MathKind::Coords`,
   a variant of `<math>`: `createVectors` always on), settled as itself.
7. **A curve has its `splineForm` and `splineTension`**, as written,
   whatever the curve; a form that is no spline's is refused only on a
   spline, as before.

## Consequences

- A graph carries thirteen more props, mostly constants; its three
  layout texts are given values, which the writable census counts.
- A math whose text is an equation over references builds where it was
  refused (`<math>$a = $b</math>` holds the equation).
- The parity adapter reads a graph's settings, a parabola's equation,
  an equilibrium point's, an endpoint's and an equilibrium line's state,
  and switches them as the bridge does.

## Left

- A graph's `grid` of two numbers (`grid="1 2"`, `grid="1 pi/2"`,
  `grid="$gx $gy"`): refused (`cells-unsupported`), see Migration. A
  legend's `position`.
- A legend's elements (its graph's styles, grouped, with swatches) and
  `displayClosedSwatches`, `layer`; `graphicalDescendants`. (A graph's
  `addControls` is done: its `controlsPosition` and a payload per object a
  reader may move, `graphicalDescendantsForControls`, as the current
  core's `utils/graphControls.js`, CORE-REQUESTS row 198.)
- `<attractTo>` and `<constrainTo>` written with elements instead of
  references: owned constraints have no elements of their own.

## Migration

2026-12-03 (sweep 6, the user's decision): a graph's `xLabelPosition`
(`right`, `left`), `yLabelPosition` (`top`, `bottom`),
`yLabelAlignment` (`left`, `right`) and `grid` (`none`, `medium`,
`dense`; `true` and the bare attribute `medium`, `false` `none`) are
text props, given by a literal or a reference to a text or a boolean,
mapped as the current core maps them (ADR 0089, amended:
`SymKind::TextChoice`). A literal `grid` with a digit in it, two
spacings, is refused (`cells-unsupported`): one text prop cannot hold
two numbers, and whether it becomes two number props (and how a
reference to a math, or a text that reads as numbers, is read) is a
decision still to make. The bridge sends none of them yet: the
prototype's graph renderer reads none; the parity adapter reads them.
Tested by `tests/settings.rs`.

2026-12-08 (sweep 6, the user's decision), from "Left": a `grid` of two
numbers is two number props, `xGridSpacing` and `yGridSpacing`, read
by the renderer beside the text `grid`, as the current core's
`grid` attribute reads (its `#numbers=` choice). A literal parsed as
math and split at white space (`grid="1 2"`, `grid="1 pi/2"`) into
two or more pieces, each constant and positive, gives the first two as
the spacings, and `grid` is the empty text; one
that is neither a choice nor two such numbers (`grid="1"`, `grid="0
1"`, `grid="a b"`) is `none`, with the current core's warning
(`doenet-w0119`). A lone reference (`grid="$g"`) is the text choice as
before (a math there stays refused). References in two or more pieces
(`grid="$gx $gy"`, `grid="$gx 2"`) are math in the tick: the spacings
while both are positive, else missing, and `grid` the empty text while
they are and `none` else; with fewer than two pieces, `none`. The two
spacings are absent (NaN) whenever `grid` is a choice. Departures
from the current core: its `grid` is then the two numbers (a number
list); here `grid` is a text prop, and holds the empty text beside
the spacings, as a prop has one type for every element of its type
and a list is a named sequence, not a table prop (the user's decision:
no new mechanism for it). And `grid=""`, which the current core warns
about, is a bare `grid` here (`medium`): the DAST does not tell an
attribute with an empty value from one with none, a departure at the
parser. Tested by the graph spec and `tests/settings.rs`.
