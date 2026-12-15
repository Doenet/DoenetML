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
| 102 | point sugar a copy | tag spec case | point.coordinates: a reference to another point's coordinates; point.drag: a coordinate copied from another point (the same document, dragged both ways) | point.coordinates, point.drag |
| 119 | point sugar a copy, with labels | duplicate | of the test above, with point.label: a label child | point.coordinates, point.drag, point.label |
| 137 | coords use a copy | tag spec case | point.attributes: coordinates from another point's properties (here in `coords`); the drags are point.drag: coordinates from attributes are dragged, a drag moves the point the coordinates come from | point.attributes, point.drag |
| 154 | coords use a copy with label | duplicate | of the test above, with point.label: a label child | point.attributes, point.drag, point.label |
| 172 | label uses a copy | tag spec case | point.label: a label written from another point's label (a case added for this test) | point.label |
| 322 | point sugar from single copied math, from mathInput, copied | principle case | VALUES-1.2: an empty math input is a blank, and a point made from it a blank (VALUES-2.6); INTERACTION-1.6: the forward direction changes the point's dimension; with point.coordinates (a reference to a math, one value, three coordinates), point.drag (a drag lands in the input) and point.reference (the extend in another graph) | VALUES-1.2, INTERACTION-1.6, point.coordinates, point.drag, point.reference |
| 350 | point sugar from single math, from mathInput, copied | duplicate | of the test above, through a `<math>` | VALUES-1.2, INTERACTION-1.6, point.coordinates, point.drag, point.reference |
| 378 | point from vector, from mathInput, copied | duplicate | of the test above, through a `<vector>` (point.coordinates: a vector, a reference to a point, a reference to a math) | VALUES-1.2, INTERACTION-1.6, point.coordinates, point.drag, point.reference |
| 406 | point from copied vector with single sugared math, from mathInput, copied | duplicate | of the test above, with a drag through the vector (INTERACTION-1.2) | VALUES-1.2, INTERACTION-1.6, point.coordinates, point.drag, point.reference |
| 486 | test invertible due to fixed | principle case | INTERACTION-1.3, already tagged; point.drag states it too (a coordinate that is a formula is changed through it where the formula runs backward) | INTERACTION-1.3, point.drag |
| 504 | test not invertible due to two non-fixed maths | principle case | INTERACTION-2.2, already tagged; point.drag states it too (a formula that doesn't run backward isn't changed) | INTERACTION-2.2, point.drag |
| 566 | define 2D point from 3D point | tag spec case | point.coordinates: a reference to another point's coordinates (written as content, so not point.attributes); point.properties: the third coordinate of a point of three dimensions (`$source.z`); point.drag: a coordinate copied from another point (the drag lands in `source`) | point.coordinates, point.properties, point.drag |
| 594 | define 2D point from 3D point, copying xj | open | it reads the coordinates by entry name (`$source.x2`, `$source.x3`), a form #3284 proposes to retire, so point.properties no longer states it; the drag is point.drag: a coordinate copied from another point | point.drag |
| 616 | define 2D point from 3D point, separate coordinates | duplicate | of point.attributes: coordinates from another point's properties, with `$source.z` (point.properties) and a drag (point.drag) | point.attributes, point.properties, point.drag |
| 642 | define 2D point from double-copied 3D point, separate coordinates | duplicate | of the test above, through two extends (point.reference) | point.attributes, point.drag, point.reference |
| 670 | point on graph that is copied in two ways | tag spec case | point.reference: an extend in another graph drags the original | point.reference |
| 747 | point draggable but constrained to x = y^2/10 | spec gap now filled | point.drag: a coordinate that is a formula of the other follows it (INTERACTION-2.2) | point.drag |
| 798 | point draggable but constrained to y = sin(x) | duplicate | of the test above | point.drag |
| 849 | point reflected across line | spec gap now filled | point.drag: a drag moves the point the coordinates come from | point.drag |
| 908 | point not draggable | principle case | INTERACTION-1.5, already tagged; point.fixed states that `draggable="false"` refuses the drag (its case checks the property) | INTERACTION-1.5, point.fixed |
| 940 | point on line | tag spec case | point.drag: a coordinate that is a formula runs backward (the same document, `($d, 3-$d)`); not point.constraints, as there is no constraint | point.drag |
| 968 | points draggable even with complicated dependence | duplicate | of point.drag: a coordinate copied from another point, through a math | point.drag |
| 1034 | points related through intermediate math | principle case | INTERACTION-1.3 (a fixed math in the chain) and INTERACTION-2.4 (a drag that writes `d` twice takes the first coordinate's write); not a duplicate of the test at line 486, which has no second write | INTERACTION-1.3, INTERACTION-2.4, point.drag |
| 1150 | no dependence on update order | principle case | INTERACTION-2.4: `($a,$a)` dragged takes the first coordinate's value, whichever coordinate the other point copies; the test reads only public values, so it isn't JavaScript internals | INTERACTION-2.4, point.drag |
| 1338 | point constrained to grid, default parameters | tag spec case | point.constraints: constrained to a grid | point.constraints |
| 1356 | point constrained to grid, default parameters, with sugared coordinates | duplicate | of the test above | point.constraints |
| 1375 | point constrained to grid, non-integer grid | tag spec case | point.constraints: a grid with a spacing and an offset | point.constraints |
| 1398 | point constrained to grid, default parameters, 3D | open | a constraint on a point of three dimensions: no statement; the cells core has no 3D point (#3163) |  |
| 1464 | point constrained to two contradictory grids | spec gap now filled | its value at load is point.constraints (constraints in the order written). Its drags are point.drag-constrained: a drag writes the constrained drop point and the constraints apply again, so two grids that don't work together move a drop at (3, 2.9) to (7, 5). Checked by point.drag-constrained: two grids that don't work together move a drag twice | `point.constraints`, `point.drag-constrained` |
| 1517 | point constrained to grid and line | tag spec case | point.constraints: a grid, then a line, in the order written | point.constraints |
| 1653 | point constrained to graph | tag spec case | point.constraints: held inside its graph; the extends in a larger graph, each held inside its own graph and so apart from the original after a drag, are stated nowhere | point.constraints |
| 1680 | point constrained to graph 2 | duplicate | of the test above | point.constraints |
| 1703 | three points with one constrained to grid | duplicate | of point.constraints: constrained to a grid with point.drag: a drag moves the point the coordinates come from | point.drag, point.constraints |
| 1796 | points constrained to grid with dynamic parameters | open | a constraint's attributes from inputs, changed while the point is held: no case (ATTRIBUTES-1.3 states it generally) |  |
| 2025 | point attracted to grid, default parameters | tag spec case | point.attraction: attracted to a grid, near and far | point.attraction |
| 2043 | point attracted to grid, default parameters, 3D | open | attraction in three dimensions, as for the 3D constraint above |  |
| 2117 | point attracted to grid, including grid lines | tag spec case | point.attraction: attracted to grid lines | point.attraction |
| 2185 | point attracted to grid with dynamic parameters | open | as for the constraint with attributes from inputs above |  |
| 2299 | point attracted to grid, dynamic including grid lines | duplicate | of the test above, with grid lines |  |
| 2400 | point constrained to line | duplicate | of point.constraints: constrained to a line | point.constraints |
| 2493 | point attracted to line | tag spec case | point.attraction: attracted to a line | point.attraction |
| 2587 | point constrained to lines and points | tag spec case | point.constraints: the nearest of several objects | point.constraints |
| 2686 | point attracted to lines and points | tag spec case | point.attraction: attracted to a point (and a line, as point.attraction: attracted to a line) | point.attraction |
| 2829 | point constrained to union of lines and grid | open | a constraint to a union of objects (`<constraintUnion>`): no statement yet |  |
| 2943 | point attracted to union of lines and grid | open | an attraction to a union of objects: no statement yet |  |
| 3122 | point attracted to union of lines and intersections | open | attraction to several lines and to their `<intersection>`s, the intersections first: no statement yet |  |
| 3407 | point constrained to union of lines and attracted to intersections | open | constraint to a union and attraction to intersections together: no statement yet |  |
| 3629 | point constrained to union of lines and attracted to intersections | duplicate | of the test above (the same name, a second version) |  |
| 3852 | sugar coords with defining gap | principle case | LISTS-1.7: a list in a math, outside brackets, is a blank with a warning, whatever its count; a `<sequence>` between maths gives `＿` and `doenet-w0203`, and an input that changes its count changes nothing | LISTS-1.7 |
| 3951 | copying via x1 and x2 | open | it reads the coordinates by entry name (`$P1.x1`, `$P1.x2`), a form #3284 proposes to retire, so point.properties no longer states it; the drags are point.drag: a coordinate copied from another point | point.drag |
| 3968 | updating via point children | open | a point whose content is another point, and extends of each: point.coordinates states a point as content only through a reference |  |
| 4030 | combining different components through copies | duplicate | of point.attributes: coordinates from another point's properties, through extends, with drags (point.drag) | point.attributes, point.drag |
| 4049 | copy prop of copies | duplicate | of point.reference: an extend in another graph drags the original, and a property of the extend (point.properties) | point.properties, point.reference |
| 4126 | nested copies | duplicate | of point.reference: an extend in another graph drags the original, through two extends | point.reference |
| 4215 | points depending on each other | tag spec case | point.written-from-each-other: two points written from each other | point.written-from-each-other |
| 4233 | points depending on each other 2 | tag spec case | point.written-from-each-other: the same, written as content | point.written-from-each-other |
| 4250 | points depending on each other through intermediaries | duplicate | of point.written-from-each-other: two points written from each other, through maths | point.written-from-each-other |
| 4273 | points depending on each other through intermediaries 2 | duplicate | of the test above | point.written-from-each-other |
| 4297 | points depending on each other, one using coords | duplicate | of point.written-from-each-other: two points written from each other, one through `coords` | point.written-from-each-other |
| 4316 | points depending on themselves | spec gap now filled | point.written-from-each-other: a coordinate written from the point's other coordinate (fails on the cells core, #3163) | point.written-from-each-other |
| 4385 | points depending original graph axis limit | open | a coordinate from a graph's `xMin`/`yMax` through a fixed number: the graph's own properties, for a `<graph>` spec |  |
| 4556 | label points by combining coordinates with other point | tag spec case | point.label: a label written from the point's own coordinates (two points' labels) | point.label |
| 4582 | label points by combining coordinates with other point 2 | duplicate | of the test above, with the label's references as math, as in point.label: a label written from the point's own coordinates | point.label |
| 4612 | update point with constraints | duplicate | of point.attraction: attracted to a point, with points written from its coordinates and a fixed math (point.drag) | point.drag, point.attraction |
| 4722 | change point dimensions | principle case | INTERACTION-1.6: the forward direction changes a point's dimension (`coords="$m"` follows `m`), and INTERACTION-1.1, already tagged. Internal: it reads `x1`, `x2`, `x3`, entry names the schema doesn't list and #3284 proposes to retire | INTERACTION-1.1, INTERACTION-1.6, internal |
| 5138 | change point dimensions, abbreviated | duplicate | of the test above, by public values | INTERACTION-1.6, point.properties |
| 5212 | label positioning | open | `labelPosition`: what is rendered, left for the `renders` check |  |
| 5505 | copy and overwrite coordinates, initial individual components | tag spec case | point.reference: an extend may change a coordinate, and the rest follow (not COPIES-1.10, which is about children written in a copy: these extends write attributes); the extends' labels are INHERITANCE-1.9 (a reference shows its source's label), and the drag of `C3`, which writes `n` twice, INTERACTION-2.4 | INHERITANCE-1.9, INTERACTION-2.4, point.reference |
| 5544 | copy and overwrite coordinates, initial xs | duplicate | of the test above, from `xs` | INHERITANCE-1.9, INTERACTION-2.4, point.reference |
| 5583 | copy and overwrite coordinates, initial coords | duplicate | of the test above, from `coords` | INHERITANCE-1.9, INTERACTION-2.4, point.reference |
| 5622 | copy and overwrite each coordinate in sequence, initial sugar | duplicate | of the test above, through graphs, with drags | point.reference |
| 5734 | 1D point with 2D constraint does not crash | open | a point of one dimension given a constraint of two keeps its coordinate: the test reads only `xs`, so it isn't JavaScript internals, and no statement says what a constraint does to a point of another dimension |  |
| 5804 | display digits propagates | principle case | INHERITANCE-1.8: display settings travel with the value (a property, an extend of `coords`, `$P.x`), and a setting written on the component wins; VALUES-2.1: a reference that is the whole content of a `<math>` or `<number>`. point.properties: a coordinate's value isn't rounded as it is shown checks the first of them | INHERITANCE-1.8, VALUES-2.1 |
| 5966 | rounding, copy and override | principle case | REFERENCES-1.5 (an attribute written on an extend replaces the source's, link by link) and REFERENCES-2.5 (`displayDigits` or `displayDecimals` written on an extend replaces both) | REFERENCES-1.5, REFERENCES-2.5 |
| 6010 | warnings from attractTo and constrainTo | open | a warning for `attractTo`/`constrainTo` of a `<legend>`: belongs to a spec of constraints |  |
| 6050 | copy point with no arguments, specify individual coordinates | tag spec case | point.reference: an extend may change a coordinate, and the rest follow; point.coordinates: no coordinates is the origin | point.coordinates, point.reference |
| 6198 | 1D point from string, xs, coords, not x | tag spec case | point.coordinates: one value is a point of one dimension; point.attributes: x alone is a point of two dimensions; xs or coords of one value is a point of one dimension; point.properties: numDimensions counts its coordinates, of points of one and three dimensions | point.coordinates, point.attributes, point.properties |
| 6263 | points from vector operations | tag spec case | point.coordinates: arithmetic on tuples and points; point.drag: a point of vector arithmetic drags through it | point.coordinates, point.drag |
| 6334 | handle invalid layer | open | a `layer` from a blank input is 0: `layer` is a public property, so it isn't JavaScript internals; it is the drawing order, left for the `renders` check |  |
| 6360 | color point text via style | open | a point's color and style text: left for the `renders` check |  |
| 6517 | fix location versus fixed | principle case | INTERACTION-1.5, INHERITANCE-1.1, INHERITANCE-1.2, already tagged; point.fixed states the three and checks the properties | INTERACTION-1.5, INHERITANCE-1.1, INHERITANCE-1.2, point.fixed |
| 6773 | fixLocation written on an extend or copy of a point takes precedence | principle case | INHERITANCE-1.2 (inheritance case: fixLocation through an extend) | INHERITANCE-1.2 |
| 6871 | fixLocation written on a copy or extend takes precedence over an enclosing group's | principle case | INHERITANCE-1.2 (inheritance case: fixLocation from a graph); the copy's own fixLocation deciding is INHERITANCE (an attribute written on a copy decides) | INHERITANCE-1.2 |
| 6967 | fixLocation written on an extend or copy of a list entry takes precedence | duplicate | of the test at line 6773 (fixLocation written on an extend or copy), on an entry of a list of points; not of the test above, which has an enclosing group | INHERITANCE-1.2 |
| 7077 | fix location or fixed is communicated so know math from point can't be changed | principle case | INHERITANCE-1.1 (inheritance case: a change through a fixed point stops there) | INHERITANCE-1.1 |
| 7224 | hideOffGraphIndicator | open | `hideOffGraphIndicator`: left for the `renders` check |  |
| 7289 | point can handle matrix-vector multiplication | tag spec case | point.coordinates: a matrix times a point (fails on the cells core, #3163) | point.coordinates |
| 7342 | point with matrix for coords correctly gives NaN numerical xs | JavaScript internals | already tagged internal | internal |
| 7369 | handle complex point values in graph | open | a point with a complex coordinate: no statement says what it is or whether it is drawn |  |
| 7450 | style description changes with theme | open | a style description that changes with the theme: left for the `renders` check |  |
| 7499 | labelPosition handles extra spaces | open | `labelPosition` with spaces around it: a public property, so it isn't JavaScript internals; ATTRIBUTES-1.1 says a keyword is read without case and spaces around a number don't count, but nothing of spaces around a keyword |  |
| 7519 | avoidScientificNotation in point latex | open | `avoidScientificNotation` in what is shown: left for the `renders` check |  |
| 7544 | referencing a point directly in its own label works | principle case | NAMES-1.7 (names case: a point's label may show the point); point.label: a label written from the point's own coordinates | NAMES-1.7 |
| 7631 | self-referential point in label works via m, math, boolean contexts | duplicate | of the test above, through `<m>`, `<math>` and `<boolean>` | NAMES-1.7 |
| 7706 | self-referential point works via number context and via adapted inner point | duplicate | of the test above, through `<number>` and an inner `<point>` | NAMES-1.7 |
| 7762 | self-reference inside a nonsensical context like <section> still errors | open | a reference to the point inside a `<section>` in its label is an error: a diagnostics case, not yet written |  |
| 7782 | self-reference as an <answer>'s award compares the point's coordinates | JavaScript internals | already tagged internal | internal |
| 7875 | a dragged point constrained to a function survives a reload | tag spec case | point.drag-saved: a point constrained to a function, dragged, then reloaded | point.drag-saved |
| 7895 | a dragged point attracted to a function survives a reload | duplicate | of the test above, with an attraction | point.drag-saved |
| 7918 | a dragged endpoint constrained to a function survives a reload | principle case | SAVING-2.1, for an `<endpoint>`: point.drag-saved is about `<point>` | SAVING-2.1 |
| 7958 | a dragged equilibriumPoint constrained to a function survives a reload | principle case | SAVING-2.1, for an `<equilibriumPoint>`: point.drag-saved is about `<point>` | SAVING-2.1 |
| 7980 | coordinates written as a child of a copy set its coordinates, as `xs` does | principle case | COPIES-1.10 (copies case: on a point, written coordinates replace the source's) | COPIES-1.10 |
| 8103 | a drag keeps a coordinate past those of xs or the content | tag spec case | point.drag-keeps-dimension: z is kept by a drag (fails on the cells core, #3163); point.attributes: z after a shorter xs leaves the coordinates between at 0 | point.attributes, point.drag-keeps-dimension |
