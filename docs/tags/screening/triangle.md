# Screening: the `<triangle>` tests

Where each of the JavaScript core's `<triangle>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`triangle.md`](../triangle.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`triangle.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/triangle.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Most tests drag a triangle and points extending its vertices by the entry names `vertex1`,
`vertex2` and `vertex3`, which PROPERTIES-1.5 still reads, with a warning.

## [`triangle.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/triangle.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 69 | triangle with no children | tag spec case | `triangle.vertices: the default triangle, and one or two vertices written`, `triangle.drag: dragged whole, then by its second vertex, and restored after a reload`, `triangle.drag: points extending its vertices drag them, and move with it`, `PROPERTIES-1.5: a point's entry name is still read, with a warning` | The default triangle. Points extending each vertex, by the entry names `vertex1`…, and the triangle dragged whole, then each point: the vertex moves. |  |
| 88 | triangle with empty vertices | open: pending a decision | #4169, `triangle.drag: dragged whole, then by its second vertex, and restored after a reload`, `triangle.drag: points extending its vertices drag them, and move with it`, `PROPERTIES-1.5: a point's entry name is still read, with a warning` | As the test at line 69, with `vertices=""`, which both cores draw as the default triangle, with no diagnostic. Whether an empty `vertices` is a value a triangle takes, or one it can't use, is open (#4169), so no case checks it; the cases named check the rest. |  |
| 107 | triangle with one vertex specified | tag spec case | `triangle.vertices: the default triangle, and one or two vertices written`, `triangle.drag: dragged whole, then by its second vertex, and restored after a reload`, `triangle.drag: points extending its vertices drag them, and move with it`, `PROPERTIES-1.5: a point's entry name is still read, with a warning` | As the test at line 69, with one vertex written; the rest from the default. |  |
| 126 | triangle with two vertices specified | tag spec case | `triangle.vertices: the default triangle, and one or two vertices written`, `triangle.drag: dragged whole, then by its second vertex, and restored after a reload`, `triangle.drag: points extending its vertices drag them, and move with it`, `PROPERTIES-1.5: a point's entry name is still read, with a warning` | As the test at line 69, with two vertices written. |  |
| 145 | triangle with three vertices specified | tag spec case | `triangle.drag: dragged whole, then by its second vertex, and restored after a reload`, `triangle.drag: points extending its vertices drag them, and move with it`, `PROPERTIES-1.5: a point's entry name is still read, with a warning` | As the test at line 69, with three vertices written. |  |
| 164 | copy triangle and overwrite vertices | principle, no case yet | `REFERENCES-1.4`, `REFERENCES-1.4: a segment's extend that writes its first endpoint keeps it, and shares the second`, `REFERENCES-1.4: a polygon and its extend drag together; a rectangle's extend that writes its height keeps it`, `triangle.vertices: the default triangle, and one or two vertices written` | Extends of the default triangle writing one, two or three vertices keep them and share the rest, in a group and the group's extend; each dragged whole and by a vertex. REFERENCES-1.4 states it; no case has a triangle's extend that writes some of its vertices. |  |
| 389 | constrain to triangle | tag spec case | `point.constraints: constrained to the sides of a polygon or a polyline, and following the polygon when it moves` | A point constrained to a triangle's sides, dragged around it: to the nearest side, or a vertex past its end. |  |
| 538 | reflect triangle via individual vertices | principle case | `INTERACTION-1.3: a tuple writes the coordinates that run backward`, `INTERACTION-1.2: a vertex written from another polygon's vertex moves that polygon` | A second triangle whose vertices are the first's with their coordinates swapped (read by the names `vertexX1_2`… and by index): a drag of either, whole, runs back to the other. |  |
| 558 | reflect triangle via individual vertices, one vertex specified | principle case | `INTERACTION-1.3: a tuple writes the coordinates that run backward`, `INTERACTION-1.2: a vertex written from another polygon's vertex moves that polygon`, `triangle.vertices: the default triangle, and one or two vertices written` | As the test at line 538, with one vertex of the first triangle written, the rest from the default. |  |
| 631 | triangle with one vertex refection of other | principle case | `INTERACTION-1.3: a tuple writes the coordinates that run backward`, `INTERACTION-1.2: a polygon's or a polyline's vertex written from a point moves the point, dragged alone or whole` | A vertex from a hidden point whose coordinates are another vertex's point, swapped: a drag of each vertex alone runs back through the points. |  |
| 654 | triangle with one vertex refection of other with internal references | open: unstated, checkable now |  | A first vertex reading the second vertex of its own triangle, swapped (`vertexX2_2`): whether a vertex may read a later vertex of its own polygon, and how a drag runs through it, is stated nowhere. |  |
| 671 | triangle with one vertex refection of other with internal references, one vertex specified | open: unstated, checkable now |  | As the test at line 654, with only the first vertex written: stated nowhere. |  |
| 688 | area and perimeter | tag spec case | `triangle.properties: the number of vertices and sides, the area and the perimeter`, `triangle.drag: dragged whole, then by its second vertex, and restored after a reload` | The area and perimeter of the default triangle, and after its vertices are dragged. |  |
| 732 | Rigid triangle | open: pending a decision | #3804, `triangle.drag: points extending its vertices drag them, and move with it` | A `rigid` triangle dragged whole, then by a point extending its first vertex, which turns it. Which vertices of a rigid polygon offer a handle waits on #3804. |  |
