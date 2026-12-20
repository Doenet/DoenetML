# Screening: the `<group>` and `<stickyGroup>` tests

Where each of the JavaScript core's `<group>` and `<stickyGroup>` tests went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case in the tag
spec, [`group.md`](../group.md), or under a principle; a principle or a tag statement with no case
yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test that
checks several things is sorted by the part least covered, and the cases that check the rest are
named beside it. `src/test/principles/screening.test.ts` checks the record against the tests and
the spec files.

**Covers:**

- [`group.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/group.test.ts)
- [`stickygroup.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/stickygroup.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

A `<group>` is the principles' tag: what it does is stated by PLACEMENT-1.2, LISTS-1.1, LISTS-2.4,
the references' and copies' principles and INHERITANCE-1.5 ([`group.md`](../group.md) lists them),
so its tests are sorted as those principles' cases. The tests read each paragraph's `text`, or
whether a component exists in the core's state; a case reads what the document shows.

`<stickyGroup>` is a tag of its own, which has no spec yet: its tests are sorted `open: another
spec`, as the split of these tests decided (#3792). Most of them drag one vertex of a polygon or a
polyline, or one endpoint of a segment, which a step can't do yet; those name that feature too.

## [`group.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/group.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 203 | nested groups, extended | principle case | `REFERENCES-1.10: groups extended inside groups that are extended are reached through each extend's name, and follow their source` | Groups nested three deep, with extends of a paragraph and of a group inside them and the whole extended twice: each paragraph, reached by a path through the extends (`g6.g5.g4.plantp2`), shows its sentence, and every one follows the text inputs. The case's document, with one input: the test's second input reads the same way. | |
| 228 | nested groups, initially unresolved, reffed | principle case | `REFERENCES-1.2: a bare reference to a group, written before the group and the texts it reads, shows its content again, live`, `REFERENCES-1.10: groups extended inside groups that are extended are reached through each extend's name, and follow their source` | The document of the test at line 203 with `$g1` written before the group, and the sentences made from texts whose extends, chained, are written after it: every paragraph shows the same as there. The first case writes the bare reference first and the texts after, through chains of extends; the paths through nested extends are the second's. | |
| 269 | group with a map that begins zero length, copied multiple times | principle case | `PLACEMENT-1.2: an extend of a group, and an extend of that, show its repeat's items as their number changes, from none` | A group holding a repeat over a sequence whose length starts at 0, extended, and that extended, and its paragraph extended three times: each shows the squares as the length goes to 1, back to 0, to 2 and 3, and the limits change. The case's document, with the length changed; the limits are the sequence's. An extend of the paragraph is a container's extend, as the group's is (REFERENCES-1.9). `asList` on the group changes nothing here: the repeat's items show with commas (LISTS-1.1). | |
| 377 | group with mutual references | principle case | `PLACEMENT-1.2: a group adds no wall around names, so two groups can each read what the other holds` | Two groups, each holding a math that reads a math named in the other, shown together, by bare references and by extends of their paragraph, all follow both inputs. The test puts them in an `<asList>` tag, which LISTS-1.1 retires (`<group displayWithCommas>`); the case writes the comma between them. | |
| 439 | fixed propagated when copy group | principle case | `INHERITANCE-1.5: fixed written on a group's extend fixes what it shows; the source still moves it`, `INHERITANCE-1.6: fixed="false" on an extend of a fixed group's extend can't unfix what it shows`, `INHERITANCE-1.7: a copy of a fixed group's extend is fixed, and unlinked; with fixed="false" written on it, it drags on its own` | A point in a group, the group's extend written `fixed`, an extend of that written `fixed="false"`, and a copy of it written `fixed="false"`: the fixed extend's point can't be dragged and follows the source; the copy's point starts where the source's was and drags on its own. The test expects the extend written `fixed="false"` to be unfixed, and a drag of it to move the source (its comment says this was refused before); INHERITANCE-1.6 says `false` can't unfix a fixed source, which the second case checks, and both cores fail (#3204). | |
| 636 | disabled propagated when copy group | principle case | `INHERITANCE-2.4: disabled written on a group's extend; disabled="false" on an extend of that, or on a copy of it, decides` | The case's document: a text input in a group, the group's extend written `disabled`, an extend of that and a copy of it written `disabled="false"`. Typing into the disabled extend's input does nothing; typing into the source or the extend that writes `false` changes all three linked inputs, and into the copy's, only the copy. | |
| 801 | change rendered | principle case | `PLACEMENT-1.2: an extend of a group not rendered withholds its children too, and they come back as they were`, `PLACEMENT-1.2: a group not rendered withholds its children` | Two groups whose `rendered` follows a boolean input, each extended: a group and its extend withhold their paragraph while `rendered` is false and show it again when it is true. The test reads whether the paragraph exists in the core's state; the cases read what is shown. | PLACEMENT-1.2, internal |
| 930 | index into a group holding a reference to a group that mixes components and references | principle, no case yet | `LISTS-2.4` | `h` holds only `$g`, a reference to a group of four (a reference to a math, two maths and a sequence whose length follows an input), so `h` stands for that reference, a group of several, and `$h[1]` to `$h[6]` name nothing, whatever the sequence's length: blanks, with a diagnostic at each. LISTS-2.4 makes each an error (the JavaScript core gives a warning, #2674). No case checks an index after a group holding a reference to a group of several. | LISTS-2.4 |
| 985 | index into a group holding a reference to a group whose items contain references | principle, no case yet | `LISTS-2.4` | `h` holds only `$g`, a reference to a group of three maths, two of them made from references: `$h[1]` to `$h[3]` name nothing, blanks with a diagnostic at each, as at line 930 (`930: index into a group holding a reference to a group that mixes components and references`). LISTS-2.4 makes each an error; no case checks it yet. | |

## [`stickygroup.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/stickygroup.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 295 | attract polygons and point when translating | open: another spec | `<stickyGroup>` | Two polygons and a point in a `<stickyGroup>`, extended into three more graphs: a polygon translated near the other's vertex or edge, or the point dragged near a vertex, snaps to it, and one dragged farther away doesn't; every extend shows the same. A whole polygon and a point can be dragged by a step; what snaps is `<stickyGroup>`'s, which has no spec yet. | |
| 629 | attract parallel edges of polygons when translating | open: another spec | `<stickyGroup>` | Two polygons in a `<stickyGroup>`, extended into three more graphs: a polygon translated with an edge near a parallel edge of the other snaps onto it, its vertices onto the other's when close, and not when farther. A whole polygon can be dragged by a step; what snaps is `<stickyGroup>`'s. | |
| 932 | attract polygons when moving vertices, rigid and non-rigid | open: another spec | `<stickyGroup>`, `a drag of one vertex of a polygon or an endpoint of a segment` | A rigid polygon rotated by one vertex so that an edge nearly matches the slope of the other polygon's edge, or is nearly vertical or horizontal, snaps to that slope, and a vertex dragged near the other's vertex snaps to it; a non-rigid polygon's vertex dragged alone does the same. What snaps is `<stickyGroup>`'s; dragging one vertex also needs a step that can. | internal |
| 1398 | attract rigid polyline and preserveSimilarity polygon when moving vertices | open: another spec | `<stickyGroup>`, `a drag of one vertex of a polygon or an endpoint of a segment` | A rigid polyline rotated by one vertex snaps to the slope of a polygon's edge, or to vertical, while the edge a polyline doesn't close never attracts; a `preserveSimilarity` polygon's vertex dragged does the same. What snaps is `<stickyGroup>`'s; dragging one vertex of a polyline or a polygon also needs a step that can. | internal |
| 1705 | attract line segments | open: another spec | `<stickyGroup>`, `a drag of one vertex of a polygon or an endpoint of a segment` | Two segments in a `<stickyGroup>`: an endpoint dragged near the other segment, or near its endpoint, snaps onto it, and not when farther or only near the segment's extension; a whole segment translated snaps the same way. What snaps is `<stickyGroup>`'s; dragging one endpoint also needs a step that can. | internal |
| 1941 | a symbolic vertex does not abort the drag | open: another spec | `<stickyGroup>`, `a drag of one vertex of a polygon or an endpoint of a segment` | A polygon with a vertex `(a,b)` that has no numeric value: one of its other vertices dragged near the other polygon's vertex still snaps to it, the symbolic vertex has no numeric coordinates, and the third is unchanged. What snaps is `<stickyGroup>`'s; dragging one vertex also needs a step that can. | |
