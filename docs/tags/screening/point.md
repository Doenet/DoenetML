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

This record changes no test; it says where each would go.

| Line | Test | Sorted as | Where, or why |
| ---- | ---- | --------- | ------------- |
| 102 | point sugar a copy | tag spec case | point-1.1: a reference to another point's coordinates |
| 115 | point sugar a copy, with labels | duplicate | of the test above; the label child is point-1.11: a label child |
| 129 | coords use a copy | tag spec case | point-1.2: coordinates from another point's properties |
| 142 | coords use a copy with label | duplicate | of the test above, with point-1.11: a label child |
| 156 | label uses a copy | open | a label written from another point's label, as math, then edited: point-1.11 has no case for a label from a label |
| 306 | point sugar from single copied math, from mathInput, copied | open | a point from a math input, blank until typed in, and its extend: no statement says what a point from a blank math is |
| 322 | point sugar from single math, from mathInput, copied | duplicate | of the test above |
| 338 | point from vector, from mathInput, copied | duplicate | of the test above (the coordinates through a `<vector>`; point-1.1: a vector, a reference to a point, a reference to a math) |
| 354 | point from copied vector with single sugared math, from mathInput, copied | duplicate | of the test above, with a drag through the vector (INTERACTION-1.2) |
| 422 | test invertible due to fixed | principle case | INTERACTION-1.3, already tagged |
| 440 | test not invertible due to two non-fixed maths | principle case | INTERACTION-2.2, already tagged |
| 502 | define 2D point from 3D point | tag spec case | point-1.2: coordinates from another point's properties (`y`, `z` of a 3D point) |
| 520 | define 2D point from 3D point, copying xj | spec gap now filled | point-1.5 states `x1`, `x2`, `x3` as properties; checked by point-1.5: the coordinates as properties, and the third coordinate of a point of three dimensions |
| 538 | define 2D point from 3D point, separate coordinates | duplicate | of point-1.2: coordinates from another point's properties |
| 554 | define 2D point from double-copied 3D point, separate coordinates | duplicate | of the test above, through two extends (point-2.2) |
| 572 | point on graph that is copied in two ways | tag spec case | point-2.2: an extend in another graph drags the original |
| 645 | point draggable but constrained to x = y^2/10 | spec gap now filled | point-1.6: a coordinate that is a formula of the other follows it (INTERACTION-2.2) |
| 692 | point draggable but constrained to y = sin(x) | duplicate | of the test above |
| 739 | point reflected across line | spec gap now filled | point-1.6: a drag moves the point the coordinates come from |
| 794 | point not draggable | principle case | INTERACTION-1.5, already tagged; point-1.8 checks the property |
| 826 | point on line | tag spec case | point-1.9: constrained to a line |
| 854 | points draggable even with complicated dependence | duplicate | of point-1.6: a coordinate copied from another point, through a math |
| 916 | points related through intermediate math | duplicate | of INTERACTION-1.3 (the test at line 422): a fixed math in the chain |
| 1028 | no dependence on update order | JavaScript internals | it checks that the order of updates in the JavaScript core doesn't change the result |
| 1210 | point constrained to grid, default parameters | tag spec case | point-1.9: constrained to a grid |
| 1224 | point constrained to grid, default parameters, with sugared coordinates | duplicate | of the test above |
| 1239 | point constrained to grid, non-integer grid | tag spec case | point-1.9: a grid with a spacing and an offset |
| 1253 | point constrained to grid, default parameters, 3D | open | a constraint on a point of three dimensions: no statement; the cells core has no 3D point (#3163) |
| 1319 | point constrained to two contradictory grids | spec gap now filled | point-1.9 states that constraints apply in the order written; checked by point-1.9: a grid, then a line, in the order written |
| 1372 | point constrained to grid and line | tag spec case | point-1.9: a grid, then a line, in the order written |
| 1504 | point constrained to graph | tag spec case | point-1.9: held inside its graph |
| 1527 | point constrained to graph 2 | duplicate | of the test above |
| 1546 | three points with one constrained to grid | duplicate | of point-1.9: constrained to a grid with point-1.6: a drag moves the point the coordinates come from |
| 1635 | points constrained to grid with dynamic parameters | open | a constraint's attributes from inputs, changed while the point is held: no case (ATTRIBUTES-1.3 states it generally) |
| 1864 | point attracted to grid, default parameters | tag spec case | point-1.10: attracted to a grid, near and far |
| 1878 | point attracted to grid, default parameters, 3D | open | attraction in three dimensions, as for the 3D constraint above |
| 1952 | point attracted to grid, including grid lines | tag spec case | point-1.10: attracted to grid lines |
| 2016 | point attracted to grid with dynamic parameters | open | as for the constraint with attributes from inputs above |
| 2130 | point attracted to grid, dynamic including grid lines | duplicate | of the test above, with grid lines |
| 2231 | point constrained to line | duplicate | of point-1.9: constrained to a line |
| 2317 | point attracted to line | tag spec case | point-1.10: attracted to a line |
| 2404 | point constrained to lines and points | tag spec case | point-1.9: the nearest of several objects |
| 2496 | point attracted to lines and points | tag spec case | point-1.10: attracted to a point (and a line, as point-1.10: attracted to a line) |
| 2632 | point constrained to union of lines and grid | open | a constraint to a union of objects (`<constraintUnion>`): no statement yet |
| 2746 | point attracted to union of lines and grid | open | an attraction to a union of objects: no statement yet |
| 2925 | point attracted to union of lines and intersections | open | attraction to several lines and to their `<intersection>`s, the intersections first: no statement yet |
| 3210 | point constrained to union of lines and attracted to intersections | open | constraint to a union and attraction to intersections together: no statement yet |
| 3432 | point constrained to union of lines and attracted to intersections | duplicate | of the test above (the same name, a second version) |
| 3655 | sugar coords with defining gap | open | coordinates written with a `<sequence>` between maths, so their number changes with an input: no statement |
| 3750 | copying via x1 and x2 | tag spec case | point-1.5: the coordinates as properties (`x1`, `x2`) |
| 3763 | updating via point children | open | a point whose content is another point, and extends of each: point-1.1 states a point as content only through a reference |
| 3825 | combining different components through copies | duplicate | of point-1.2: coordinates from another point's properties, through extends |
| 3840 | copy prop of copies | duplicate | of point-2.2: an extend in another graph drags the original, and a property of the extend |
| 3913 | nested copies | duplicate | of point-2.2: an extend in another graph drags the original, through two extends |
| 4002 | points depending on each other | tag spec case | point-1.7: two points written from each other |
| 4016 | points depending on each other 2 | tag spec case | point-1.7: the same, written as content |
| 4029 | points depending on each other through intermediaries | duplicate | of point-1.7: two points written from each other, through maths |
| 4048 | points depending on each other through intermediaries 2 | duplicate | of the test above |
| 4068 | points depending on each other, one using coords | duplicate | of point-1.7: two points written from each other, one through `coords` |
| 4083 | points depending on themselves | spec gap now filled | point-1.7: a coordinate written from the point's other coordinate (fails on the cells core, #3163) |
| 4148 | points depending original graph axis limit | open | a coordinate from a graph's `xMin`/`yMax` through a fixed number: the graph's own properties, for a `<graph>` spec |
| 4319 | label points by combining coordinates with other point | tag spec case | point-1.11: a label written from the point's own coordinates (two points' labels) |
| 4341 | label points by combining coordinates with other point 2 | duplicate | of the test above |
| 4363 | update point with constraints | duplicate | of point-1.10: attracted to a point, with points written from its coordinates and a fixed math |
| 4469 | change point dimensions | open | a point's dimension follows a `coords` from an input as it changes, with every property: no statement (point-2.1 says only that a drag keeps it) |
| 4885 | change point dimensions, abbreviated | duplicate | of the test above |
| 4955 | label positioning | open | `labelPosition`: what is rendered, left for the `renders` check |
| 5248 | copy and overwrite coordinates, initial individual components | tag spec case | point-2.2: an extend may change a coordinate, and the rest follow; COPIES-1.10 |
| 5277 | copy and overwrite coordinates, initial xs | duplicate | of the test above, from `xs` |
| 5306 | copy and overwrite coordinates, initial coords | duplicate | of the test above, from `coords` |
| 5335 | copy and overwrite each coordinate in sequence, initial sugar | duplicate | of the test above, through graphs, with drags |
| 5443 | 1D point with 2D constraint does not crash | JavaScript internals | a 1D point with a 2D constraint doesn't crash: robustness of the JavaScript core, nothing an author is told |
| 5513 | display digits propagates | open | `displayDigits`, `displayDecimals`, `padZeros` as shown: the cases check the value (point-1.5: a coordinate's value isn't rounded as it is shown) and PROPERTIES-1.1, not the rendering |
| 5662 | rounding, copy and override | duplicate | of the test above, through extends that change the display settings |
| 5698 | warnings from attractTo and constrainTo | open | a warning for `attractTo`/`constrainTo` of a `<legend>`: belongs to a spec of constraints |
| 5738 | copy point with no arguments, specify individual coordinates | tag spec case | point-2.2: an extend may change a coordinate, and the rest follow; point-1.1: no coordinates is the origin |
| 5882 | 1D point from string, xs, coords, not x | tag spec case | point-1.1: one value is a point of one dimension; point-1.2: x alone is a point of two dimensions; xs or coords of one value is a point of one dimension |
| 5934 | points from vector operations | tag spec case | point-1.1: arithmetic on tuples and points; point-1.6: a point of vector arithmetic drags through it |
| 5998 | handle invalid layer | JavaScript internals | an invalid `layer` from an input: rendering order, not stated for authors |
| 6024 | color point text via style | open | a point's color and style text: left for the `renders` check |
| 6181 | fix location versus fixed | principle case | INTERACTION-1.5, INHERITANCE-1.1, INHERITANCE-1.2, already tagged; point-1.8 checks the properties |
| 6436 | fixLocation written on an extend or copy of a point takes precedence | principle case | INHERITANCE-1.2 (inheritance case: fixLocation through an extend) |
| 6527 | fixLocation written on a copy or extend takes precedence over an enclosing group's | principle case | INHERITANCE-1.2 (inheritance case: fixLocation from a graph); the copy's own fixLocation deciding is INHERITANCE (an attribute written on a copy decides) |
| 6616 | fixLocation written on an extend or copy of a list entry takes precedence | duplicate | of the test above, on an entry of a list of points |
| 6719 | fix location or fixed is communicated so know math from point can't be changed | principle case | INHERITANCE-1.1 (inheritance case: a change through a fixed point stops there) |
| 6862 | hideOffGraphIndicator | open | `hideOffGraphIndicator`: left for the `renders` check |
| 6927 | point can handle matrix-vector multiplication | tag spec case | point-1.1: a matrix times a point (fails on the cells core, #3163) |
| 6976 | point with matrix for coords correctly gives NaN numerical xs | JavaScript internals | already tagged internal |
| 7003 | handle complex point values in graph | open | a point with a complex coordinate: no statement says what it is or whether it is drawn |
| 7084 | style description changes with theme | open | a style description that changes with the theme: left for the `renders` check |
| 7133 | labelPosition handles extra spaces | JavaScript internals | `labelPosition` with spaces around it: attribute parsing, the same for every attribute |
| 7153 | avoidScientificNotation in point latex | open | `avoidScientificNotation` in what is shown: left for the `renders` check |
| 7178 | referencing a point directly in its own label works | principle case | NAMES-1.7 (names case: a point's label may show the point); point-1.11: a label written from the point's own coordinates |
| 7258 | self-referential point in label works via m, math, boolean contexts | duplicate | of the test above, through `<m>`, `<math>` and `<boolean>` |
| 7326 | self-referential point works via number context and via adapted inner point | duplicate | of the test above, through `<number>` and an inner `<point>` |
| 7368 | self-reference inside a nonsensical context like <section> still errors | open | a reference to the point inside a `<section>` in its label is an error: a diagnostics case, not yet written |
| 7388 | self-reference as an <answer>'s award compares the point's coordinates | JavaScript internals | already tagged internal |
| 7481 | a dragged point constrained to a function survives a reload | tag spec case | point-2.3: a point constrained to a function, dragged, then reloaded |
| 7497 | a dragged point attracted to a function survives a reload | duplicate | of the test above, with an attraction |
| 7516 | a dragged endpoint constrained to a function survives a reload | duplicate | of point-2.3, for an `<endpoint>`: belongs to its own tag |
| 7547 | a dragged equilibriumPoint constrained to a function survives a reload | duplicate | of point-2.3, for an `<equilibriumPoint>`: belongs to its own tag |
| 7565 | coordinates written as a child of a copy set its coordinates, as `xs` does | principle case | COPIES-1.10 (copies case: on a point, written coordinates replace the source's) |
| 7677 | a drag keeps a coordinate past those of xs or the content | tag spec case | point-2.1: z is kept by a drag (fails on the cells core, #3163) |
