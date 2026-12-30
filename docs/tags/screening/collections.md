# Screening: the collections conformance matrix

Where each of the JavaScript core's tests in `collections.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`collections.test.ts`](../../../packages/doenetml-worker-javascript/src/test/conformance/collections.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read (each source's
`describe` is tagged `internal`, as its texts are read through the core's components; what they
read is each named component's `text`, which a case reads as what the document shows).

The file is a matrix: for each of seventeen sources of several things (a `<list>` of values and of
objects, each typed list tag, `<sequence>`, `<collect>`, `<sort>`, `<shuffle>`, `<repeat>`, a
`<select>` of two, `$P.xs`, `$poly.vertices`, a list made from a repeat in a case) at three, two,
one and no items, a reference to it and an index into it, each row's DoenetML, its text and its
diagnostics. Each `it` written once stands for every cell it makes. The rows follow LISTS-1.3,
LISTS-1.7, LISTS-2.3, LISTS-2.5, LISTS-2.9, REFERENCES-1.9, REFERENCES-2.2, VALUES-1.2 and
DIAGNOSTICS-2.7. Where a cell pins a warning (`doenet-w0200`, `w0100`, `w0104`) for a reference
the DoenetML proves names nothing, it is reversed on purpose: DIAGNOSTICS-2.7 makes it an error,
which the test at line 1124 checks and the JavaScript core fails (#2674).

## [`collections.test.ts`](../../../packages/doenetml-worker-javascript/src/test/conformance/collections.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 1015 | the definitions give no diagnostics | principle case | `REFERENCES-1.9: a tag of its own kind made from each kind of collection, by extend and by copy, and a list made from it, hold its items, with no diagnostic` | Each source, and a tag of its kind made from it, loads with no diagnostic: the case has thirteen sources, an extend of each and a copy of twelve. Typed list tags are `<list type="…">` there, so their deprecation warnings (`list.typed-tags`) aren't there; a `<shuffle>` and a `<select>` of several, whose order is random, aren't in it. |  |
| 1035 | shows its ${n} items in some order | tag spec case | `shuffle.items: a shuffle holds each item once, in the order drawn`, `shuffle.items: no items is an empty shuffle, and one item is itself`, `select.picks: several picks without withReplacement are different options` | A shuffle of three, two, one or no maths shows each once, and a select of two picks two different options. |  |
| 1052 | gap ? `${title} [gap: ${gap}]` : title | principle case | `LISTS-1.3: each kind of collection gives an item by an index, its items twice in a list, sorted in a sort and as the arguments of a function, and an entry of it is one item`, `REFERENCES-1.9: a tag of its own kind made from each kind of collection, by extend and by copy, and a list made from it, hold its items, with no diagnostic`, `LISTS-2.3: numItems counts the items of every kind of collection`, `LISTS-2.3: a collection's fixed, hide and disabled are its own, not its items'`, `LISTS-2.9: an empty list in brackets`, `LISTS-2.5: an empty list keeps its own type where it is named, where its type is written and where it holds content` | Every cell of the matrix, source by source. The cases check, for nine kinds of collection or more, an index, twice in a list, in a sort, as a function's arguments, an entry twice in a list, an extend, a copy and a list made from it. The other cells (`numItems`, `hide`, brackets, a math outside brackets, another type beside it, a group made from it) are checked for some kinds each, by the cases named after them. An index past the end is an error (DIAGNOSTICS-2.7), as in the test at line 1124. | tagsOf(column, cell) |
| 1124 | ${title} is an error at load [gap: DIAGNOSTICS-2.7: a reference proved to name nothing is not an error of its own code] | principle case | `DIAGNOSTICS-2.7: an item's property after a collection, an index past its end, and an index into or numItems of an item that is one value are errors, for each kind of collection`, `LISTS-2.3: a name after a collection is an error`, `LISTS-2.3: a list's text is not its own` | A property after a collection, an index past its end, an index into an item that is one value, and `numItems` after an index are each an error at load, for up to eight kinds of collection. The cases named after it check a name after one, and a list's `text`. | DIAGNOSTICS-1.1 |
