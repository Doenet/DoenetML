# Screening: `point.test.ts`

Each test in
[`point.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/point.test.ts),
by the line it starts on, sorted into one of:

- **tag spec case**: a case in [`point.md`](../point.md) checks what the test checks.
- **principle case**: a principle case (a case under a principle in
  [`docs/principles/`](../../principles/README.md#cases)) checks it, or the test is already tagged with the principle.
- **spec gap now filled**: nothing stated it before the tag spec; a statement in `point.md` now
  does, and a case checks it.
- **JavaScript internals**: it reads private state of the JavaScript core, and is tagged
  `internal`.
- **duplicate**: another test, or case, checks the same thing.
- **open**: nothing states it yet. Most are what is rendered (left for a `renders` check), or
  belong to the spec of another tag.

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, a duplicate included. An open test carries no id for what nothing states
yet, only the ids of the parts a statement does cover (the drags of two tests that read coordinates
by entry name, which #3284 proposes to retire). A test sorted as JavaScript internals carries
`internal`, the tag for a test that reads private state ([AGENTS.md](../../../AGENTS.md), "Tagging
tests by principle").

| Line | Test | Sorted as | Where, or why | Tagged with |
| ---- | ---- | --------- | ------------- | ----------- |
| 102 | point sugar a copy | tag spec case | point-1.1: a reference to another point's coordinates; point-1.6: a coordinate copied from another point (the same document, dragged both ways) | point-1.1, point-1.6 |
| 119 | point sugar a copy, with labels | duplicate | of the test above, with point-1.11: a label child | point-1.1, point-1.6, point-1.11 |
| 137 | coords use a copy | tag spec case | point-1.2: coordinates from another point's properties (here in `coords`); the drags are point-1.6: coordinates from attributes are dragged, a drag moves the point the coordinates come from | point-1.2, point-1.6 |
| 154 | coords use a copy with label | duplicate | of the test above, with point-1.11: a label child | point-1.2, point-1.6, point-1.11 |
| 172 | label uses a copy | tag spec case | point-1.11: a label written from another point's label (a case added for this test) | point-1.11 |
| 322 | point sugar from single copied math, from mathInput, copied | principle case | VALUES-1.2: an empty math input is a blank, and a point made from it a blank (VALUES-2.6); INTERACTION-1.6: the forward direction changes the point's dimension; with point-1.1 (a reference to a math, one value, three coordinates), point-1.6 (a drag lands in the input) and point-2.2 (the extend in another graph) | VALUES-1.2, INTERACTION-1.6, point-1.1, point-1.6, point-2.2 |
| 350 | point sugar from single math, from mathInput, copied | duplicate | of the test above, through a `<math>` | VALUES-1.2, INTERACTION-1.6, point-1.1, point-1.6, point-2.2 |
| 378 | point from vector, from mathInput, copied | duplicate | of the test above, through a `<vector>` (point-1.1: a vector, a reference to a point, a reference to a math) | VALUES-1.2, INTERACTION-1.6, point-1.1, point-1.6, point-2.2 |
| 406 | point from copied vector with single sugared math, from mathInput, copied | duplicate | of the test above, with a drag through the vector (INTERACTION-1.2) | VALUES-1.2, INTERACTION-1.6, point-1.1, point-1.6, point-2.2 |
| 486 | test invertible due to fixed | principle case | INTERACTION-1.3, already tagged; point-1.6 states it too (a coordinate that is a formula is changed through it where the formula runs backward) | INTERACTION-1.3, point-1.6 |
| 504 | test not invertible due to two non-fixed maths | principle case | INTERACTION-2.2, already tagged; point-1.6 states it too (a formula that doesn't run backward isn't changed) | INTERACTION-2.2, point-1.6 |
| 566 | define 2D point from 3D point | tag spec case | point-1.1: a reference to another point's coordinates (written as content, so not point-1.2); point-1.5: the third coordinate of a point of three dimensions (`$source.z`); point-1.6: a coordinate copied from another point (the drag lands in `source`) | point-1.1, point-1.5, point-1.6 |
| 588 | define 2D point from 3D point, copying xj | open | it reads the coordinates by entry name (`$source.x2`, `$source.x3`), a form #3284 proposes to retire, so point-1.5 no longer states it; the drag is point-1.6: a coordinate copied from another point | point-1.6 |
| 610 | define 2D point from 3D point, separate coordinates | duplicate | of point-1.2: coordinates from another point's properties, with `$source.z` (point-1.5) and a drag (point-1.6) | point-1.2, point-1.5, point-1.6 |
| 630 | define 2D point from double-copied 3D point, separate coordinates | duplicate | of the test above, through two extends (point-2.2) | point-1.2, point-1.6, point-2.2 |
| 652 | point on graph that is copied in two ways | tag spec case | point-2.2: an extend in another graph drags the original | point-2.2 |
| 729 | point draggable but constrained to x = y^2/10 | spec gap now filled | point-1.6: a coordinate that is a formula of the other follows it (INTERACTION-2.2) | point-1.6 |
| 780 | point draggable but constrained to y = sin(x) | duplicate | of the test above | point-1.6 |
| 831 | point reflected across line | spec gap now filled | point-1.6: a drag moves the point the coordinates come from | point-1.6 |
| 890 | point not draggable | principle case | INTERACTION-1.5, already tagged; point-1.8 states that `draggable="false"` refuses the drag (its case checks the property) | INTERACTION-1.5, point-1.8 |
| 922 | point on line | tag spec case | point-1.6: a coordinate that is a formula runs backward (the same document, `($d, 3-$d)`); not point-1.9, as there is no constraint | point-1.6 |
| 950 | points draggable even with complicated dependence | duplicate | of point-1.6: a coordinate copied from another point, through a math | point-1.6 |
| 1016 | points related through intermediate math | principle case | INTERACTION-1.3 (a fixed math in the chain) and INTERACTION-2.4 (a drag that writes `d` twice takes the first coordinate's write); not a duplicate of the test at line 486, which has no second write | INTERACTION-1.3, INTERACTION-2.4, point-1.6 |
| 1132 | no dependence on update order | principle case | INTERACTION-2.4: `($a,$a)` dragged takes the first coordinate's value, whichever coordinate the other point copies; the test reads only public values, so it isn't JavaScript internals | INTERACTION-2.4, point-1.6 |
| 1320 | point constrained to grid, default parameters | tag spec case | point-1.9: constrained to a grid | point-1.9 |
| 1338 | point constrained to grid, default parameters, with sugared coordinates | duplicate | of the test above | point-1.9 |
| 1357 | point constrained to grid, non-integer grid | tag spec case | point-1.9: a grid with a spacing and an offset | point-1.9 |
| 1380 | point constrained to grid, default parameters, 3D | open | a constraint on a point of three dimensions: no statement; the cells core has no 3D point (#3163) |  |
| 1446 | point constrained to two contradictory grids | spec gap now filled | its value at load is point-1.9 (constraints in the order written). Its drags are point-2.4: a drag writes the constrained drop point and the constraints apply again, so two grids that don't work together move a drop at (3, 2.9) to (7, 5). Checked by point-2.4: two grids that don't work together move a drag twice | `point-1.9`, `point-2.4` |
| 1499 | point constrained to grid and line | tag spec case | point-1.9: a grid, then a line, in the order written | point-1.9 |
| 1635 | point constrained to graph | tag spec case | point-1.9: held inside its graph; the extends in a larger graph, each held inside its own graph and so apart from the original after a drag, are stated nowhere | point-1.9 |
| 1662 | point constrained to graph 2 | duplicate | of the test above | point-1.9 |
| 1685 | three points with one constrained to grid | duplicate | of point-1.9: constrained to a grid with point-1.6: a drag moves the point the coordinates come from | point-1.6, point-1.9 |
| 1778 | points constrained to grid with dynamic parameters | open | a constraint's attributes from inputs, changed while the point is held: no case (ATTRIBUTES-1.3 states it generally) |  |
| 2007 | point attracted to grid, default parameters | tag spec case | point-1.10: attracted to a grid, near and far | point-1.10 |
| 2025 | point attracted to grid, default parameters, 3D | open | attraction in three dimensions, as for the 3D constraint above |  |
| 2099 | point attracted to grid, including grid lines | tag spec case | point-1.10: attracted to grid lines | point-1.10 |
| 2167 | point attracted to grid with dynamic parameters | open | as for the constraint with attributes from inputs above |  |
| 2281 | point attracted to grid, dynamic including grid lines | duplicate | of the test above, with grid lines |  |
| 2382 | point constrained to line | duplicate | of point-1.9: constrained to a line | point-1.9 |
| 2475 | point attracted to line | tag spec case | point-1.10: attracted to a line | point-1.10 |
| 2569 | point constrained to lines and points | tag spec case | point-1.9: the nearest of several objects | point-1.9 |
| 2668 | point attracted to lines and points | tag spec case | point-1.10: attracted to a point (and a line, as point-1.10: attracted to a line) | point-1.10 |
| 2811 | point constrained to union of lines and grid | open | a constraint to a union of objects (`<constraintUnion>`): no statement yet |  |
| 2925 | point attracted to union of lines and grid | open | an attraction to a union of objects: no statement yet |  |
| 3104 | point attracted to union of lines and intersections | open | attraction to several lines and to their `<intersection>`s, the intersections first: no statement yet |  |
| 3389 | point constrained to union of lines and attracted to intersections | open | constraint to a union and attraction to intersections together: no statement yet |  |
| 3611 | point constrained to union of lines and attracted to intersections | duplicate | of the test above (the same name, a second version) |  |
| 3834 | sugar coords with defining gap | principle case | LISTS-1.7: a list in a math, outside brackets, is a blank with a warning, whatever its count; a `<sequence>` between maths gives `＿` and `doenet-w0203`, and an input that changes its count changes nothing | LISTS-1.7 |
| 3933 | copying via x1 and x2 | open | it reads the coordinates by entry name (`$P1.x1`, `$P1.x2`), a form #3284 proposes to retire, so point-1.5 no longer states it; the drags are point-1.6: a coordinate copied from another point | point-1.6 |
| 3950 | updating via point children | open | a point whose content is another point, and extends of each: point-1.1 states a point as content only through a reference |  |
| 4012 | combining different components through copies | duplicate | of point-1.2: coordinates from another point's properties, through extends, with drags (point-1.6) | point-1.2, point-1.6 |
| 4031 | copy prop of copies | duplicate | of point-2.2: an extend in another graph drags the original, and a property of the extend (point-1.5) | point-1.5, point-2.2 |
| 4108 | nested copies | duplicate | of point-2.2: an extend in another graph drags the original, through two extends | point-2.2 |
| 4197 | points depending on each other | tag spec case | point-1.7: two points written from each other | point-1.7 |
| 4215 | points depending on each other 2 | tag spec case | point-1.7: the same, written as content | point-1.7 |
| 4232 | points depending on each other through intermediaries | duplicate | of point-1.7: two points written from each other, through maths | point-1.7 |
| 4255 | points depending on each other through intermediaries 2 | duplicate | of the test above | point-1.7 |
| 4279 | points depending on each other, one using coords | duplicate | of point-1.7: two points written from each other, one through `coords` | point-1.7 |
| 4298 | points depending on themselves | spec gap now filled | point-1.7: a coordinate written from the point's other coordinate (fails on the cells core, #3163) | point-1.7 |
| 4367 | points depending original graph axis limit | open | a coordinate from a graph's `xMin`/`yMax` through a fixed number: the graph's own properties, for a `<graph>` spec |  |
| 4538 | label points by combining coordinates with other point | tag spec case | point-1.11: a label written from the point's own coordinates (two points' labels) | point-1.11 |
| 4564 | label points by combining coordinates with other point 2 | duplicate | of the test above, with the label's references as math, as in point-1.11: a label written from the point's own coordinates | point-1.11 |
| 4594 | update point with constraints | duplicate | of point-1.10: attracted to a point, with points written from its coordinates and a fixed math (point-1.6) | point-1.6, point-1.10 |
| 4704 | change point dimensions | principle case | INTERACTION-1.6: the forward direction changes a point's dimension (`coords="$m"` follows `m`), and INTERACTION-1.1, already tagged. Internal: it reads `x1`, `x2`, `x3`, entry names the schema doesn't list and #3284 proposes to retire | INTERACTION-1.1, INTERACTION-1.6, internal |
| 5120 | change point dimensions, abbreviated | duplicate | of the test above, by public values | INTERACTION-1.6, point-1.5 |
| 5194 | label positioning | open | `labelPosition`: what is rendered, left for the `renders` check |  |
| 5487 | copy and overwrite coordinates, initial individual components | tag spec case | point-2.2: an extend may change a coordinate, and the rest follow (not COPIES-1.10, which is about children written in a copy: these extends write attributes); the extends' labels are INHERITANCE-1.9 (a reference shows its source's label), and the drag of `C3`, which writes `n` twice, INTERACTION-2.4 | INHERITANCE-1.9, INTERACTION-2.4, point-2.2 |
| 5520 | copy and overwrite coordinates, initial xs | duplicate | of the test above, from `xs` | INHERITANCE-1.9, INTERACTION-2.4, point-2.2 |
| 5553 | copy and overwrite coordinates, initial coords | duplicate | of the test above, from `coords` | INHERITANCE-1.9, INTERACTION-2.4, point-2.2 |
| 5586 | copy and overwrite each coordinate in sequence, initial sugar | duplicate | of the test above, through graphs, with drags | point-2.2 |
| 5698 | 1D point with 2D constraint does not crash | open | a point of one dimension given a constraint of two keeps its coordinate: the test reads only `xs`, so it isn't JavaScript internals, and no statement says what a constraint does to a point of another dimension |  |
| 5768 | display digits propagates | principle case | INHERITANCE-1.8: display settings travel with the value (a property, an extend of `coords`, `$P.x`), and a setting written on the component wins; VALUES-2.1: a reference that is the whole content of a `<math>` or `<number>`. point-1.5: a coordinate's value isn't rounded as it is shown checks the first of them | INHERITANCE-1.8, VALUES-2.1 |
| 5930 | rounding, copy and override | principle case | REFERENCES-1.5 (an attribute written on an extend replaces the source's, link by link) and REFERENCES-2.5 (`displayDigits` or `displayDecimals` written on an extend replaces both) | REFERENCES-1.5, REFERENCES-2.5 |
| 5974 | warnings from attractTo and constrainTo | open | a warning for `attractTo`/`constrainTo` of a `<legend>`: belongs to a spec of constraints |  |
| 6014 | copy point with no arguments, specify individual coordinates | tag spec case | point-2.2: an extend may change a coordinate, and the rest follow; point-1.1: no coordinates is the origin | point-1.1, point-2.2 |
| 6162 | 1D point from string, xs, coords, not x | tag spec case | point-1.1: one value is a point of one dimension; point-1.2: x alone is a point of two dimensions; xs or coords of one value is a point of one dimension; point-1.5: numDimensions counts its coordinates, of points of one and three dimensions | point-1.1, point-1.2, point-1.5 |
| 6221 | points from vector operations | tag spec case | point-1.1: arithmetic on tuples and points; point-1.6: a point of vector arithmetic drags through it | point-1.1, point-1.6 |
| 6292 | handle invalid layer | open | a `layer` from a blank input is 0: `layer` is a public property, so it isn't JavaScript internals; it is the drawing order, left for the `renders` check |  |
| 6318 | color point text via style | open | a point's color and style text: left for the `renders` check |  |
| 6475 | fix location versus fixed | principle case | INTERACTION-1.5, INHERITANCE-1.1, INHERITANCE-1.2, already tagged; point-1.8 states the three and checks the properties | INTERACTION-1.5, INHERITANCE-1.1, INHERITANCE-1.2, point-1.8 |
| 6731 | fixLocation written on an extend or copy of a point takes precedence | principle case | INHERITANCE-1.2 (inheritance case: fixLocation through an extend) | INHERITANCE-1.2 |
| 6829 | fixLocation written on a copy or extend takes precedence over an enclosing group's | principle case | INHERITANCE-1.2 (inheritance case: fixLocation from a graph); the copy's own fixLocation deciding is INHERITANCE (an attribute written on a copy decides) | INHERITANCE-1.2 |
| 6925 | fixLocation written on an extend or copy of a list entry takes precedence | duplicate | of the test at line 6731 (fixLocation written on an extend or copy), on an entry of a list of points; not of the test above, which has an enclosing group | INHERITANCE-1.2 |
| 7035 | fix location or fixed is communicated so know math from point can't be changed | principle case | INHERITANCE-1.1 (inheritance case: a change through a fixed point stops there) | INHERITANCE-1.1 |
| 7182 | hideOffGraphIndicator | open | `hideOffGraphIndicator`: left for the `renders` check |  |
| 7247 | point can handle matrix-vector multiplication | tag spec case | point-1.1: a matrix times a point (fails on the cells core, #3163) | point-1.1 |
| 7300 | point with matrix for coords correctly gives NaN numerical xs | JavaScript internals | already tagged internal | internal |
| 7327 | handle complex point values in graph | open | a point with a complex coordinate: no statement says what it is or whether it is drawn |  |
| 7408 | style description changes with theme | open | a style description that changes with the theme: left for the `renders` check |  |
| 7457 | labelPosition handles extra spaces | open | `labelPosition` with spaces around it: a public property, so it isn't JavaScript internals; ATTRIBUTES-1.1 says a keyword is read without case and spaces around a number don't count, but nothing of spaces around a keyword |  |
| 7477 | avoidScientificNotation in point latex | open | `avoidScientificNotation` in what is shown: left for the `renders` check |  |
| 7502 | referencing a point directly in its own label works | principle case | NAMES-1.7 (names case: a point's label may show the point); point-1.11: a label written from the point's own coordinates | NAMES-1.7 |
| 7589 | self-referential point in label works via m, math, boolean contexts | duplicate | of the test above, through `<m>`, `<math>` and `<boolean>` | NAMES-1.7 |
| 7664 | self-referential point works via number context and via adapted inner point | duplicate | of the test above, through `<number>` and an inner `<point>` | NAMES-1.7 |
| 7720 | self-reference inside a nonsensical context like <section> still errors | open | a reference to the point inside a `<section>` in its label is an error: a diagnostics case, not yet written |  |
| 7740 | self-reference as an <answer>'s award compares the point's coordinates | JavaScript internals | already tagged internal | internal |
| 7833 | a dragged point constrained to a function survives a reload | tag spec case | point-2.3: a point constrained to a function, dragged, then reloaded | point-2.3 |
| 7853 | a dragged point attracted to a function survives a reload | duplicate | of the test above, with an attraction | point-2.3 |
| 7876 | a dragged endpoint constrained to a function survives a reload | principle case | SAVING-2.1, for an `<endpoint>`: point-2.3 is about `<point>` | SAVING-2.1 |
| 7916 | a dragged equilibriumPoint constrained to a function survives a reload | principle case | SAVING-2.1, for an `<equilibriumPoint>`: point-2.3 is about `<point>` | SAVING-2.1 |
| 7938 | coordinates written as a child of a copy set its coordinates, as `xs` does | principle case | COPIES-1.10 (copies case: on a point, written coordinates replace the source's) | COPIES-1.10 |
| 8061 | a drag keeps a coordinate past those of xs or the content | tag spec case | point-2.1: z is kept by a drag (fails on the cells core, #3163); point-1.2: z after a shorter xs leaves the coordinates between at 0 | point-1.2, point-2.1 |
