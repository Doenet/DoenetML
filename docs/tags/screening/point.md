# Screening: `point.test.ts`

Each test in
[`point.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/point.test.ts),
by the line it starts on, sorted into one of:

- **tag spec case**: a case in [`point.md`](../point.md) checks what the test checks.
- **principle case**: a principle case in [`docs/principles/cases`](../../principles/cases)
  checks it, or the test is already tagged with the principle.
- **spec gap now filled**: nothing stated it before the tag spec; a statement in `point.md` now
  does, and a case checks it.
- **JavaScript internals**: it checks how the JavaScript core does something, not what an author
  is told.
- **duplicate**: another test, or case, checks the same thing.
- **open**: nothing states it yet. Most are what is rendered (left for a `renders` check), or
  belong to the spec of another tag.

The last column is the tags each test carries. The tests it maps to a statement (a tag spec case,
a spec gap now filled, a principle case) carry that statement's id, and so do the duplicates that
check the same statement as the test they duplicate; two entries sorted as tag spec cases name a
statement that doesn't state what the test checks, and are left untagged, as they say.

| Line | Test | Sorted as | Where, or why | Tagged with |
| ---- | ---- | --------- | ------------- | ----------- |
| 102 | point sugar a copy | tag spec case | point-1.1: a reference to another point's coordinates | point-1.1 |
| 115 | point sugar a copy, with labels | duplicate | of the test above; the label child is point-1.11: a label child |  |
| 129 | coords use a copy | tag spec case | point-1.2: coordinates from another point's properties | point-1.2 |
| 142 | coords use a copy with label | duplicate | of the test above, with point-1.11: a label child |  |
| 156 | label uses a copy | open | a label written from another point's label, as math, then edited: point-1.11 has no case for a label from a label |  |
| 306 | point sugar from single copied math, from mathInput, copied | open | a point from a math input, blank until typed in, and its extend: no statement says what a point from a blank math is |  |
| 322 | point sugar from single math, from mathInput, copied | duplicate | of the test above |  |
| 338 | point from vector, from mathInput, copied | duplicate | of the test above (the coordinates through a `<vector>`; point-1.1: a vector, a reference to a point, a reference to a math) |  |
| 354 | point from copied vector with single sugared math, from mathInput, copied | duplicate | of the test above, with a drag through the vector (INTERACTION-1.2) |  |
| 422 | test invertible due to fixed | principle case | INTERACTION-1.3, already tagged | INTERACTION-1.3 |
| 440 | test not invertible due to two non-fixed maths | principle case | INTERACTION-2.2, already tagged | INTERACTION-2.2 |
| 502 | define 2D point from 3D point | tag spec case | not tagged: sorted here as point-1.2, but the test writes the coordinates as content, `($source.y,$source.z)`, not as attributes, so point-1.2 doesn't state it; nearer point-1.1 (a reference to another point's coordinates), left for review |  |
| 520 | define 2D point from 3D point, copying xj | spec gap now filled | point-1.5 states `x1`, `x2`, `x3` as properties; checked by point-1.5: the coordinates as properties, and the third coordinate of a point of three dimensions | point-1.5 |
| 542 | define 2D point from 3D point, separate coordinates | duplicate | of point-1.2: coordinates from another point's properties | point-1.2 |
| 562 | define 2D point from double-copied 3D point, separate coordinates | duplicate | of the test above, through two extends (point-2.2) |  |
| 580 | point on graph that is copied in two ways | tag spec case | point-2.2: an extend in another graph drags the original | point-2.2 |
| 657 | point draggable but constrained to x = y^2/10 | spec gap now filled | point-1.6: a coordinate that is a formula of the other follows it (INTERACTION-2.2) | point-1.6 |
| 708 | point draggable but constrained to y = sin(x) | duplicate | of the test above | point-1.6 |
| 759 | point reflected across line | spec gap now filled | point-1.6: a drag moves the point the coordinates come from | point-1.6 |
| 818 | point not draggable | principle case | INTERACTION-1.5, already tagged; point-1.8 checks the property | INTERACTION-1.5 |
| 850 | point on line | tag spec case | not tagged: sorted here as point-1.9, but the point is `($d,3-$d)`, with no constraint; it is point-1.6: a coordinate that is a formula runs backward (INTERACTION-1.3), left for review. point-1.9's case "constrained to a line" is the test at line 2296 |  |
| 878 | points draggable even with complicated dependence | duplicate | of point-1.6: a coordinate copied from another point, through a math |  |
| 940 | points related through intermediate math | duplicate | of INTERACTION-1.3 (the test at line 422): a fixed math in the chain |  |
| 1052 | no dependence on update order | JavaScript internals | it checks that the order of updates in the JavaScript core doesn't change the result |  |
| 1234 | point constrained to grid, default parameters | tag spec case | point-1.9: constrained to a grid | point-1.9 |
| 1252 | point constrained to grid, default parameters, with sugared coordinates | duplicate | of the test above | point-1.9 |
| 1271 | point constrained to grid, non-integer grid | tag spec case | point-1.9: a grid with a spacing and an offset | point-1.9 |
| 1294 | point constrained to grid, default parameters, 3D | open | a constraint on a point of three dimensions: no statement; the cells core has no 3D point (#3163) |  |
| 1360 | point constrained to two contradictory grids | spec gap now filled | point-1.9 states that constraints apply in the order written; checked by point-1.9: a grid, then a line, in the order written | point-1.9 |
| 1417 | point constrained to grid and line | tag spec case | point-1.9: a grid, then a line, in the order written | point-1.9 |
| 1553 | point constrained to graph | tag spec case | point-1.9: held inside its graph | point-1.9 |
| 1580 | point constrained to graph 2 | duplicate | of the test above | point-1.9 |
| 1603 | three points with one constrained to grid | duplicate | of point-1.9: constrained to a grid with point-1.6: a drag moves the point the coordinates come from |  |
| 1692 | points constrained to grid with dynamic parameters | open | a constraint's attributes from inputs, changed while the point is held: no case (ATTRIBUTES-1.3 states it generally) |  |
| 1921 | point attracted to grid, default parameters | tag spec case | point-1.10: attracted to a grid, near and far | point-1.10 |
| 1939 | point attracted to grid, default parameters, 3D | open | attraction in three dimensions, as for the 3D constraint above |  |
| 2013 | point attracted to grid, including grid lines | tag spec case | point-1.10: attracted to grid lines | point-1.10 |
| 2081 | point attracted to grid with dynamic parameters | open | as for the constraint with attributes from inputs above |  |
| 2195 | point attracted to grid, dynamic including grid lines | duplicate | of the test above, with grid lines |  |
| 2296 | point constrained to line | duplicate | of point-1.9: constrained to a line | point-1.9 |
| 2389 | point attracted to line | tag spec case | point-1.10: attracted to a line | point-1.10 |
| 2483 | point constrained to lines and points | tag spec case | point-1.9: the nearest of several objects | point-1.9 |
| 2582 | point attracted to lines and points | tag spec case | point-1.10: attracted to a point (and a line, as point-1.10: attracted to a line) | point-1.10 |
| 2725 | point constrained to union of lines and grid | open | a constraint to a union of objects (`<constraintUnion>`): no statement yet |  |
| 2839 | point attracted to union of lines and grid | open | an attraction to a union of objects: no statement yet |  |
| 3018 | point attracted to union of lines and intersections | open | attraction to several lines and to their `<intersection>`s, the intersections first: no statement yet |  |
| 3303 | point constrained to union of lines and attracted to intersections | open | constraint to a union and attraction to intersections together: no statement yet |  |
| 3525 | point constrained to union of lines and attracted to intersections | duplicate | of the test above (the same name, a second version) |  |
| 3748 | sugar coords with defining gap | open | coordinates written with a `<sequence>` between maths, so their number changes with an input: no statement |  |
| 3843 | copying via x1 and x2 | tag spec case | point-1.5: the coordinates as properties (`x1`, `x2`) | point-1.5 |
| 3856 | updating via point children | open | a point whose content is another point, and extends of each: point-1.1 states a point as content only through a reference |  |
| 3918 | combining different components through copies | duplicate | of point-1.2: coordinates from another point's properties, through extends |  |
| 3933 | copy prop of copies | duplicate | of point-2.2: an extend in another graph drags the original, and a property of the extend |  |
| 4006 | nested copies | duplicate | of point-2.2: an extend in another graph drags the original, through two extends |  |
| 4095 | points depending on each other | tag spec case | point-1.7: two points written from each other | point-1.7 |
| 4113 | points depending on each other 2 | tag spec case | point-1.7: the same, written as content | point-1.7 |
| 4130 | points depending on each other through intermediaries | duplicate | of point-1.7: two points written from each other, through maths | point-1.7 |
| 4153 | points depending on each other through intermediaries 2 | duplicate | of the test above | point-1.7 |
| 4177 | points depending on each other, one using coords | duplicate | of point-1.7: two points written from each other, one through `coords` | point-1.7 |
| 4196 | points depending on themselves | spec gap now filled | point-1.7: a coordinate written from the point's other coordinate (fails on the cells core, #3163) | point-1.7 |
| 4265 | points depending original graph axis limit | open | a coordinate from a graph's `xMin`/`yMax` through a fixed number: the graph's own properties, for a `<graph>` spec |  |
| 4436 | label points by combining coordinates with other point | tag spec case | point-1.11: a label written from the point's own coordinates (two points' labels) | point-1.11 |
| 4462 | label points by combining coordinates with other point 2 | duplicate | of the test above | point-1.11 |
| 4492 | update point with constraints | duplicate | of point-1.10: attracted to a point, with points written from its coordinates and a fixed math |  |
| 4598 | change point dimensions | open | a point's dimension follows a `coords` from an input as it changes, with every property: no statement (point-2.1 says only that a drag keeps it) | INTERACTION-1.1, INTERACTION-1.6, internal |
| 5014 | change point dimensions, abbreviated | duplicate | of the test above |  |
| 5084 | label positioning | open | `labelPosition`: what is rendered, left for the `renders` check |  |
| 5377 | copy and overwrite coordinates, initial individual components | tag spec case | point-2.2: an extend may change a coordinate, and the rest follow (not COPIES-1.10, which is about children written in a copy: these extends write attributes) | point-2.2 |
| 5410 | copy and overwrite coordinates, initial xs | duplicate | of the test above, from `xs` | point-2.2 |
| 5443 | copy and overwrite coordinates, initial coords | duplicate | of the test above, from `coords` | point-2.2 |
| 5476 | copy and overwrite each coordinate in sequence, initial sugar | duplicate | of the test above, through graphs, with drags |  |
| 5584 | 1D point with 2D constraint does not crash | JavaScript internals | a 1D point with a 2D constraint doesn't crash: robustness of the JavaScript core, nothing an author is told |  |
| 5654 | display digits propagates | open | `displayDigits`, `displayDecimals`, `padZeros` as shown: the cases check the value (point-1.5: a coordinate's value isn't rounded as it is shown) and PROPERTIES-1.1, not the rendering |  |
| 5803 | rounding, copy and override | duplicate | of the test above, through extends that change the display settings |  |
| 5839 | warnings from attractTo and constrainTo | open | a warning for `attractTo`/`constrainTo` of a `<legend>`: belongs to a spec of constraints |  |
| 5879 | copy point with no arguments, specify individual coordinates | tag spec case | point-2.2: an extend may change a coordinate, and the rest follow; point-1.1: no coordinates is the origin | point-1.1, point-2.2 |
| 6027 | 1D point from string, xs, coords, not x | tag spec case | point-1.1: one value is a point of one dimension; point-1.2: x alone is a point of two dimensions; xs or coords of one value is a point of one dimension | point-1.1, point-1.2 |
| 6086 | points from vector operations | tag spec case | point-1.1: arithmetic on tuples and points; point-1.6: a point of vector arithmetic drags through it | point-1.1, point-1.6 |
| 6157 | handle invalid layer | JavaScript internals | an invalid `layer` from an input: rendering order, not stated for authors |  |
| 6183 | color point text via style | open | a point's color and style text: left for the `renders` check |  |
| 6340 | fix location versus fixed | principle case | INTERACTION-1.5, INHERITANCE-1.1, INHERITANCE-1.2, already tagged; point-1.8 checks the properties | INTERACTION-1.5, INHERITANCE-1.1, INHERITANCE-1.2 |
| 6595 | fixLocation written on an extend or copy of a point takes precedence | principle case | INHERITANCE-1.2 (inheritance case: fixLocation through an extend) | INHERITANCE-1.2 |
| 6693 | fixLocation written on a copy or extend takes precedence over an enclosing group's | principle case | INHERITANCE-1.2 (inheritance case: fixLocation from a graph); the copy's own fixLocation deciding is INHERITANCE (an attribute written on a copy decides) | INHERITANCE-1.2 |
| 6789 | fixLocation written on an extend or copy of a list entry takes precedence | duplicate | of the test above, on an entry of a list of points |  |
| 6892 | fix location or fixed is communicated so know math from point can't be changed | principle case | INHERITANCE-1.1 (inheritance case: a change through a fixed point stops there) | INHERITANCE-1.1 |
| 7039 | hideOffGraphIndicator | open | `hideOffGraphIndicator`: left for the `renders` check |  |
| 7104 | point can handle matrix-vector multiplication | tag spec case | point-1.1: a matrix times a point (fails on the cells core, #3163) | point-1.1 |
| 7157 | point with matrix for coords correctly gives NaN numerical xs | JavaScript internals | already tagged internal | internal |
| 7184 | handle complex point values in graph | open | a point with a complex coordinate: no statement says what it is or whether it is drawn |  |
| 7265 | style description changes with theme | open | a style description that changes with the theme: left for the `renders` check |  |
| 7314 | labelPosition handles extra spaces | JavaScript internals | `labelPosition` with spaces around it: attribute parsing, the same for every attribute |  |
| 7334 | avoidScientificNotation in point latex | open | `avoidScientificNotation` in what is shown: left for the `renders` check |  |
| 7359 | referencing a point directly in its own label works | principle case | NAMES-1.7 (names case: a point's label may show the point); point-1.11: a label written from the point's own coordinates | NAMES-1.7 |
| 7446 | self-referential point in label works via m, math, boolean contexts | duplicate | of the test above, through `<m>`, `<math>` and `<boolean>` |  |
| 7514 | self-referential point works via number context and via adapted inner point | duplicate | of the test above, through `<number>` and an inner `<point>` |  |
| 7556 | self-reference inside a nonsensical context like <section> still errors | open | a reference to the point inside a `<section>` in its label is an error: a diagnostics case, not yet written |  |
| 7576 | self-reference as an <answer>'s award compares the point's coordinates | JavaScript internals | already tagged internal | internal |
| 7669 | a dragged point constrained to a function survives a reload | tag spec case | point-2.3: a point constrained to a function, dragged, then reloaded | point-2.3 |
| 7689 | a dragged point attracted to a function survives a reload | duplicate | of the test above, with an attraction | point-2.3 |
| 7712 | a dragged endpoint constrained to a function survives a reload | duplicate | of point-2.3, for an `<endpoint>`: belongs to its own tag |  |
| 7743 | a dragged equilibriumPoint constrained to a function survives a reload | duplicate | of point-2.3, for an `<equilibriumPoint>`: belongs to its own tag |  |
| 7761 | coordinates written as a child of a copy set its coordinates, as `xs` does | principle case | COPIES-1.10 (copies case: on a point, written coordinates replace the source's) | COPIES-1.10 |
| 7884 | a drag keeps a coordinate past those of xs or the content | tag spec case | point-2.1: z is kept by a drag (fails on the cells core, #3163) | point-2.1 |
