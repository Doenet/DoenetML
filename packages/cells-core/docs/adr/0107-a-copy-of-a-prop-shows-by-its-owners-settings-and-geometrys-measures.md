# A copy of a prop shows by its owner's settings, and geometry's measures

Status: proposed 2026-12-09. From the sweep-7 triage of the geometry
parity files. Settles ADR 0071's open item on a point's settings for a
copy of a prop, refines ADR 0026's refuse analysis for vector
instructions, and adds props the current core has to the angle, the
segment's diagnostics, the polygon and the polyline.

## Context

The geometry files' wrong values had a few causes the core could fix
without a new principle:

- A copy of a prop (`<number extend="$c.radius"/>`, `<vector
  extend="$v.displacement"/>`, `<point extend="$v.tail"/>`) and a
  reference to one in text (`<p>$g.xMin</p>`, `$ml[1]`) showed by the
  default display settings. The current core's prop copies shadow the
  owner's settings (`returnNumberDisplayAttributeComponentShadowing`), so
  `$c1a.radius` shows `1234.6` when `c1a` writes `displayDigits="4"
  displayDecimals="1"`. ADR 0071 left this open, since a copy of a prop
  is no reference to a component and keeps no record of its owner.
- A point's text (and a vector's, which had none) printed ten significant
  digits, where a math's text rounds (ADR 0071).
- A mathInput bound to a default vector's tail or head was refused as
  reaching its source twice: the refuse analysis counted every output of
  a vector instruction as reached through all its inputs, while a pair's
  tail reads only its first point.
- Props and attributes the current core has were missing: an angle's
  `radius` and `emphasizeRightAngle`, a polygon's `area` and `perimeter`,
  `allowReflection` and the reflect action, a segment's infos on the
  placing attributes it does not use, and `<angle degrees="90"/>` was a
  number of radians where the current core has `pi/2`.

## Decision

1. **A copy of a prop shows by its owner's settings.** A build records,
   for each element that extends a prop and each reference placed as a
   prop's value, the component that owns the prop
   (`ComponentTable::settings_from`). A component's display settings are
   looked for in it and its referents, then the list it is an entry of,
   then the owner of the prop it or a referent copies and the owner's
   referents (`Document::settings_chain`); the bridge's `settingsChain`
   reads the same through the wasm's `settings_from`. Its own settings
   still win, digits and decimals together (ADR 0058).
2. **A pair's text rounds.** A point's text, and a vector's (its
   displacement), shows each coordinate by the display settings, as a
   math's does.
3. **A vector output counts only the inputs it reads.** Each vector
   instruction's output names the inputs it reads
   (`VecOp::output_reads`; every input for an operator that does not say);
   the refuse analysis takes the most paths over those.
4. **Geometry's props as the current core has them.**
   - An angle's `radius` (math, 1 by default, with its expression) and
     `emphasizeRightAngle` (a boolean, true by default), both drawn. A
     number of degrees is an expression, so its radians are the engine's
     simplified conversion (`pi/2`); a number of radians stays a number.
   - A polygon's and a triangle's `perimeter` and `area`: one new vector
     operator, `PolygonMeasures`, over the vertices, as the current core
     sums them (the shoelace sum's absolute value; the edges in order). No
     request sets them. A polyline keeps its `length`.
   - `allowReflection` on a polygon, a triangle and a polyline, a boolean
     prop, and the bridge's `reflectPolygon` and `reflectPolyline`: every
     vertex mirrored across the vertical line through their mean, asked
     for as one point group; nothing while it is false.
   - A segment's infos (`doenet-i0001` to `i0003`) on `slope`, `length`,
     `midpoint` and `midpointOffset` it does not use, as the current core
     words them.

## Consequences

- A copy of a prop takes its owner's settings wherever the owner writes
  them, including through a chain of extends (`$c1a.radius` where `c1a`
  extends `c1`). The list test that recorded `$ml[1]` at the defaults
  now has the current core's `3.1416`.
- A polygon and a triangle cost one more instruction each; a sticky
  group's members are read whole, so theirs are live (`tests/live.rs`).
- A rigid polygon does not reflect: its inverse keeps a rotation, and the
  current core's reflection passes an override (`isReflection`) through
  the rigid update that no request here carries.

## Migration

- *Done 2026-12-09 (sweep 7):* decisions 1 to 4. Parity readers: an
  angle's `radius` and `emphasizeRightAngle`, a polygon's
  `allowReflection`, the reflect actions, and a Bézier spline's `fs`
  (from its through points and control vectors, as the current core's
  `returnBezierFunctions`).
- *Done 2026-12-25:* `reflectPolygon` and `reflectPolyline` are actions of
  a polygon, a triangle and a polyline, for a `<callAction>` too. A rigid
  shape reflects: the request goes to the points it holds rigid
  (`ActionView::mirror`). An action names the prop that refuses it
  (`ActionDecl::only_if`): written `false` it is an error at the
  `<callAction>`, false by a value an info at the click.
- Left: an angle's `chooseReflexAngle` by
  reference and between identical lines; a circle's symbolic area and
  circumference; a graph's `xLabel` and `yLabel` props.
