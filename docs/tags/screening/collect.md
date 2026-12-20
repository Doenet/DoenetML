# Screening: the `<collect>` tests

Where each of the JavaScript core's `<collect>` tests went, and those of the collections it is one
of, by the line it starts on, sorted into the categories of the
[README](../README.md#the-categories): a case in the tag spec, [`collect.md`](../collect.md), or
under a principle; a principle or a tag statement with no case yet; the JavaScript core's
internals; a duplicate of another test; or open, with why. A test that checks several things is
sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`collect.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/collect.test.ts)
- [`collectionDescriptionAtLoad.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/collectionDescriptionAtLoad.test.ts)
- [`collectionsNumItems.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/collectionsNumItems.test.ts)
- [`listcomponentcollections.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/listcomponentcollections.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Most `collect.test.ts` tests are `internal` because they read a collect's entries through its
replacements or a list's entries (`entriesOrReplacements`), or a `<p>`'s children through
`activeChildren`; a case reads what the document shows, an entry by its index (`$c[2]`), and types
into or clicks a collected input or button by its path (`c[1]`). `collectionsNumItems.test.ts`
loads each document twice, with `<collect>`, `<sort>`, `<shuffle>` and `<repeat>` built as one
list and as a composite, which no author can choose or tell apart (LISTS-2.2, its Tier 3): a case
loads the document once, on each core. Its typed list tags (`<pointList>`, …) act as a `<list>` of
their type (LISTS' Tier 3); a case writes `<list type="point">`. It expects a name or property
after a collection to be a warning (`w0200`, `w0104`), where LISTS-2.3, DIAGNOSTICS-2.7 and
NAMES-1.1 make it an error with an error box: the cases state the error, which the JavaScript core
fails (#2674).

## [`collect.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/collect.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 64 | collect points from graphs | tag spec case | `collect.component-type: points from two graphs, an extend among them, in document order`, `collect.follows: entries follow their sources as they are dragged`, `collect.follows: a collect follows a repeat's count, and a repeat over it, and a collect of that` | The test's document: the points of two graphs in a `<div>`, an extend and a point defined from another among them, collected in document order, which the first case checks; each drag of a source, an extend or the point defined from another moves the entries, the second. The test reads the entries' coordinates through repeats over the collect, which the third case's repeat over a collect checks; its `<mean>` of such a repeat is `<mean>` reading a list (LISTS-1.2). | internal |
| 227 | collect dynamic points from graphs | tag spec case | `collect.follows: a collect follows a repeat's count, and a repeat over it, and a collect of that` | The case's document, in graphs: a collect of a repeat's points, a repeat over it, a collect of both graphs and a collect of that, followed as the count grows, shrinks and grows again and as the points move. The test writes the first collect in a `<setup>` inside the graph it collects from; the case writes it outside, since whether a collect finds what is in a `<setup>` is open (the cores differ). The test's `<asList>` is gone (LISTS-1.1). | internal |
| 1049 | collect dynamic points from groups | tag spec case | `collect.follows: a collect follows a repeat's count, and a repeat over it, and a collect of that` | The test at line 227 with `<group>`s and a `<section>` in place of the graphs: the same collecting, followed the same way. | internal |
| 1870 | maximum number | open: pending a decision | `#NEW-collect-max-number-changes`, `collect.max-number: maxNumber keeps the first, and with none there is no limit` | `maxNumber` from an input, which the collects follow as it and the count change. The cores differ: the JavaScript core follows it, the cells core refuses a `maxNumber` that isn't a literal (an error at the collect), and no principle decides. A literal `maxNumber` is the case's. | internal |
| 2792 | collect, extract, copy multiple ways | principle case | `LISTS-1.2: what is typed in a collected input, or in an extend of one, goes to its source`, `collect.follows: a collect follows a repeat's count, and a repeat over it, and a collect of that` | Inputs a repeat makes, collected, typed into through the collect, its copies and the sources, every copy showing what was typed, which the first case checks, as the count changes; their values read through a repeat over the collect, the second. The test finds the inputs to type into through `activeChildren`; its `<asList>` is gone (LISTS-1.1). | internal |
| 2961 | test macros by collecting inputs and others | principle case | `LISTS-1.4: a collected input is the input, not its value, by reference too` | A collect of a group's inputs, and a bare reference to it, are the inputs, not their values. The test collects `componentType="_input"`, a name for every input, which isn't an author's tag (#2647); the case collects a text input and a boolean input. It also counts a reference to the group, whose inputs are inputs again (REFERENCES-1.3), through `activeChildren`. | internal |
| 3104 | collect does not ignore hide, and its own hide does not reveal what it collects | principle case | `LISTS-1.5: a collect keeps a hidden source hidden, its hide="false" too; an extend that sets hide shows it` | The test's document: a hidden text isn't shown by a collect, nor by one with `hide="false"`, and an extend of its entry that writes `hide="false"` shows it. The test writes the extend in a repeat over the collect; the case extends `$c[1]`. | |
| 3144 | collect keeps hidden children hidden | tag spec case | `collect.component-type: a paragraph is collected as it is shown, what is hidden in it hidden` | Paragraphs and their extends collected from a section: a hidden text in one stays hidden, and a hidden paragraph isn't shown. The test reads the paragraphs' `text` and `hidden` through the collects' replacements, also of a collect with `hide="false"`, whose entries' text it reads. | internal |
| 3249 | collecting from within a hidden section | tag spec case | `collect.hidden-source: texts from a hidden section are shown, a hidden one isn't`, `collect.component-type: a paragraph is collected as it is shown, what is hidden in it hidden` | The test at line 3144 with the section hidden: what is collected from it is shown where the collect is, and what has a `hide` of its own isn't, which the first case checks with texts; the paragraphs are the second's. | internal |
| 3354 | collects hide dynamically | principle case | `LISTS-1.5: a collect's own hide hides what it shows as the hide changes, while it follows its source` | A collect whose `hide` is a boolean input's: it shows nothing while hidden, follows the repeat it collects meanwhile, and shows all of it again. The test's letters from a `<repeatForSequence type="letters">` are maths in the case (the cells core refuses letters whose length changes). | |
| 3450 | asList | principle case | `LISTS-1.1: a collect's displayWithCommas="false", written asList before, shows its entries with spaces` | A collect shows its entries with commas, and with spaces under `asList="false"`, which the case writes as `displayWithCommas="false"` too, with the deprecation warning LISTS-1.1 asks for at `asList`. | |
| 3472 | collect warnings (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5) | tag spec case | `collect.no-component-type: no componentType collects nothing, with a warning`, `collect.from-nothing: from naming nothing is one error, at the reference`, `collect.unknown-type: a componentType naming no tag is an error at it` | A collect with no `componentType` is a warning at it, the first case; one whose `from` names nothing is an error at the reference, the second; a `componentType` naming no tag, the third. The test pins the JavaScript core's warning that no source was found beside the reference's error, and a warning at the unknown `componentType`: the cases state one error at the reference (DIAGNOSTICS-2.4) and an error at the attribute (DIAGNOSTICS-2.8), which the JavaScript core fails. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, changed |
| 3531 | allChildrenOrdered consistent with dynamic collect and adapters | JavaScript internals | | It checks only the order of the core's components among a `<p>`'s children (`allChildrenOrdered`, `adapterUsed`, `replacements`), with repeats built as composites. | internal |
| 3649 | overwrite attributes using collect | tag spec case | `collect.extend: an extend of a graph holding a collect has its entries, fixed as the collect says`, `LISTS-1.5: a collect's fixed fills in what an entry's source doesn't set, as it changes` | A collect whose `fixed` is a boolean input's, in a graph, and an extend of that graph: the entries of both are fixed as the input says, and the sources aren't, which the first case checks through the extend; the collect's own entries are the second's. The test reaches the entries by the names of their sources (`c.A`), which name nothing after a collection (LISTS-2.3); the cases index them. | |
| 3721 | collect from source that initially does not exist | tag spec case | `collect.source-later: a graph in a case is collected while the case is shown` | A collect from a graph in a case not shown collects its points once the case is shown. | internal |
| 3764 | an index inside an attribute of a collected component survives the collection | principle case | `LISTS-1.4: a collected button does what its source does, with the index in its target` | The test's document: buttons a repeat makes, each targeting `$m[$i]`, collected, and each collected button, clicked, changes the entry its source does. | |
| 3802 | gives its replacements ids that a rebuild reproduces | JavaScript internals | | It checks only the `stateId`s of a composite collect's replacements, which key saved state (SAVING-2.5), read from the core's components: a reader sees them only through a reload, which the cases of SAVING-2.1 check. | internal |

## [`collectionDescriptionAtLoad.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/collectionDescriptionAtLoad.test.ts)

<!-- For the coordinator: worker D's rows go here. -->

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |

## [`collectionsNumItems.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/collectionsNumItems.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 102 | numItems on every collection, built either way | principle case | `LISTS-2.3: numItems counts the items of every kind of collection`, `LISTS-2.3: numItems of a list operator, a selection of several and the iterates of a function` | `numItems` of lists, a sequence, selections and samplers of several, collects, a sort, a shuffle, repeats, list operators and `<functionIterates>`, which the two cases check, the typed lists written as `<list type>`. | LISTS-2.3, LISTS-2.2 |
| 228 | a conditionalContent or a one-pick chooser has no numItems (CHOICES-1.8) | principle case | `LISTS-1.3: a selection that picks one has no numItems`, `CHOICES-1.8: a conditional has no numItems` | `numItems` names nothing after a selection that picks one, the first case, and after a `<conditionalContent>`, the second. The test expects warnings; the cases errors (#2674). | LISTS-2.2 |
| 259 | numItems follows the items | principle case | `LISTS-2.3: numItems follows the number of items as it changes` | The test's document: a `<repeatForSequence>` and a `<sequence>` whose length is an input's, their `numItems` following it. | LISTS-2.3 |
| 297 | numItems wins over the items' numItems; an item that is a collection is reached by index | principle case | `LISTS-2.3: numItems is the collection's, not an item's; an item that is a collection is reached by index` | The test's document. | LISTS-2.3, LISTS-2.2 |
| 319 | text a shuffle leaves out is not an item | open: another spec | `<shuffle>` | The text `, ` written between a `<shuffle>`'s items is no item of it, with a warning: what a shuffle takes as its items is the `<shuffle>` spec's. | LISTS-2.3, LISTS-2.2 |
| 343 | a group holding one collection has its numItems and settings (LISTS-2.4), built either way | principle case | `LISTS-2.4: a group holding one collection has its numItems and settings; another property names nothing` | The test's document, less a second graph: groups holding a reference to a repeat, a collect, a sort or a `<conditionalContent>`, and one with a repeat written in it, their `numItems` and `fixed`, and a property or a name after one that names nothing. | LISTS-2.4, LISTS-2.2 |
| 398 | an alias a collect, sort or shuffle would inherit from a list names nothing, built either way | principle case | `LISTS-2.3: the older count names, and the aliases a list has, name nothing on a collect, sort or shuffle` | The older count names, a list's `maxNumber` and `unordered`, a coordinate and a point's `numDimensions` after a collect, a sort and a shuffle name nothing, while `numItems` counts. The test also collects vectors and intervals, whose count names behave the same. | LISTS-2.3, LISTS-2.2 |
| 477 | the lists an author writes keep their older names for the count | duplicate | `102: numItems on every collection, built either way` | `numItems` of a `<pointList>`, a `<vectorList>`, an `<intervalList>` and a `<numberList>`, which the test at line 102 checks with other numbers. | LISTS-2.3 |
| 500 | a polygon's vertices from a collect of points, built either way (#2270) | principle case | `LISTS-1.2: a polygon's vertices read a collect of points as its entries` | The test's document. | LISTS-2.2 |
| 518 | a collection's settings are its own | principle case | `LISTS-2.3: a collection's fixed, hide and disabled are its own, not its items'` | The test's document: a collection's `fixed`, `hide` and `disabled` are its own while its items are fixed, and an item's `fixed`, by index, is the item's. | LISTS-2.3, LISTS-2.2 |
| 553 | a collection's own properties in another case name nothing, built either way (NAMES-1.1) | principle case | `LISTS-2.3: a collection's own property written in another case names nothing` | `numItems` and `fixed` written in another case after a repeat, a collect and a sort name nothing, as any property in another case does. The test expects warnings (and also writes a selection and a shuffle); the case errors (#2674). | LISTS-2.2 |
| 590 | a collection's attributes are not properties of its own | principle case | `LISTS-2.3: a collection's attributes are not properties of its own` | `$c.from`, `$r.length` and `$sq.length` name nothing, which the case checks with errors. | LISTS-2.3, LISTS-2.2 |
| 611 | an attribute of a collection is not a property of its own, so names nothing (LISTS-2.3) | principle case | `LISTS-2.3: a collection's attributes are not properties of its own` | A collection's attributes (a collect's `maxNumber`, a selection's `numToSelect`, …) name nothing after it, while `numItems` and its settings do. The test writes more collections (a sort, `<functionIterates>`, `<searchSorted>`, `<binCounts>`, …) whose attributes behave the same; the case writes a collect, a repeat, a sequence and a selection. | LISTS-2.3, LISTS-2.2 |
| 669 | how a list you write reads its maths is not a property of it | principle case | `LISTS-2.3: how a list reads its maths is not a property of it` | The test's document, as a `<list>`. | LISTS-2.3, LISTS-2.2 |
| 692 | keeps an attribute documented as a property of a list, a tally or a sampler | principle case | `LISTS-2.3: a list's maxNumber is its own property`, `LISTS-2.3: a list's unordered is its own property, carried by an extend`, `LISTS-2.3: a tally's categories describe it as a whole`, `LISTS-2.3: a sampler's distribution describes it as a whole; its count of samples is not its own` | A list's `maxNumber` and `unordered`, a tally's `categories` and a sampler's distribution (`mean`, `type`, `from`, a multivariate sampler's `numTotal`) are their own, each checked by one case; a sampler's `numSamples` isn't, the last. | LISTS-2.3, LISTS-2.2 |

## [`listcomponentcollections.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/listcomponentcollections.test.ts)

<!-- For the coordinator: worker D's rows go here. -->

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
