# Screening: the tests of the one-shown-thing functions

Where each of the JavaScript core's tests in `oneShownAtLoad.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`oneShownAtLoad.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/oneShownAtLoad.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

These tests call the JavaScript core's one definition of a one-shown thing at load
(`oneShownAtLoad.ts`) directly, on components built by hand, and load no document. The file is
screened rather than left out, as principles tag its tests (the README's "Every test is
screened"); every test reads only what the functions return.

## [`oneShownAtLoad.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/oneShownAtLoad.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 77 | a conditionalContent, also with copy or extend | JavaScript internals |  | It calls `isOneShownThingAtLoad` and `isWrapperOfOneAtLoad`, the core's functions, on serialized components it builds by hand (a `_copy` with `_createComponentOfType`, one without it): what it checks is what those functions return, not a document. What they decide shows in a document as CHOICES-1.8 (a conditional, also by copy or extend, is one shown thing), whose cases check it. | LISTS-1.3, internal |
| 87 | a select with no numToSelect or a literal 1; another literal or a reference is a collection | JavaScript internals |  | It calls `isOneShownThingAtLoad` and `isWrapperOfOneAtLoad`, the core's functions, on serialized components it builds by hand (a `_copy` with `_createComponentOfType`, one without it): what it checks is what those functions return, not a document. In a document: a select with no `numToSelect` or a literal 1 picks one, another literal or a reference is a collection (CHOICES-1.8, LISTS-1.3). | LISTS-1.3, internal |
| 115 | the other choosers and samplers pick one by default | JavaScript internals |  | It calls `isOneShownThingAtLoad` and `isWrapperOfOneAtLoad`, the core's functions, on serialized components it builds by hand (a `_copy` with `_createComponentOfType`, one without it): what it checks is what those functions return, not a document. In a document: the other choosers and the samplers pick one by default (CHOICES-1.8, LISTS-1.3). | LISTS-1.3, internal |
| 148 | a copy of a chooser picks as its own count says, else as its source, through a chain of copies | JavaScript internals |  | It calls `isOneShownThingAtLoad` and `isWrapperOfOneAtLoad`, the core's functions, on serialized components it builds by hand (a `_copy` with `_createComponentOfType`, one without it): what it checks is what those functions return, not a document. In a document: a copy of a chooser picks as its own count says, else as its source's, through a chain of copies (CHOICES-1.8). | LISTS-1.3, internal |
| 181 | a wrapper of one: a group whose written content is one component | JavaScript internals |  | It calls `isOneShownThingAtLoad` and `isWrapperOfOneAtLoad`, the core's functions, on serialized components it builds by hand (a `_copy` with `_createComponentOfType`, one without it): what it checks is what those functions return, not a document. In a document: a group whose written content is one component, blank text and a setup aside, is a wrapper of one (LISTS-2.4). | LISTS-2.4, internal |
