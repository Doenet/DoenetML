# Screening: the `<hint>` tests

Where each of the JavaScript core's `<hint>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`hint.md`](../hint.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`hint.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/hint.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests open and close hints with the `revealHint` and `closeHint` actions, which a case's `open`
and `close` steps send, and read a hint's `title` and `open`, which the schema lists; a case reads
the heading drawn and whether it is open with `renders`.

## [`hint.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/hint.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | hints with and without title | tag spec case | `hint.open: a hint is headed by its title, else Hint`, `hint.open: a hint opens and closes, and a reload keeps it open` | A hint with no `<title>` is titled "Hint", one with a title by it (the first case); each starts closed, and opens and closes on its own, one left closed while the other opens (the second). |  |
| 103 | copy and overwrite title | tag spec case | `hint.extend: opening an extended hint opens its source, and a reload keeps both open`, `REFERENCES-1.7: a title written inside a section's extend replaces the source's` | An extend of a hint with a `<title>` of its own: its title replaces the source's, for `$revised.title` too, which the REFERENCES-1.7 case checks for a section's extend. The test pins the extend opening and closing apart from its source; decided on #3250, an extended hint shares its source's `open` (`hint.extend`, SAVING-2.2), which the JavaScript core fails (#4129). The case replaces the test. |  |
| 209 | Can open hint in read only mode | open: unstated, checkable now | `hint.open: a hint opens and closes, and a reload keeps it open` | With the host's `readOnly` flag, which disables the text input beside it, a reader can still open and close a hint. No statement says what `readOnly` leaves the reader; a case sets it in its `flags`. |  |
