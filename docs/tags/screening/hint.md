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
| 9 | hints with and without title | tag spec case | `hint.open: a hint is headed by its title, else Hint`, `hint.open: a hint opens and closes, and a reload keeps it open` | A hint with no `<title>` is titled "Hint", one with a title by it (the first case); each starts closed, and opens and closes on its own: one left closed while the other opens, both open at once, and one closed while the other stays open (the second). |  |
| 103 | copy and overwrite title | tag spec case | `hint.extend: opening an extended hint leaves its source closed, and a reload keeps each`, `hint.extend: an extended hint's title property is the title written in it` | An extend of a hint with a `<title>` and a paragraph of its own: its title replaces the source's, for `$revised.title` too, while `$hint1.title` stays the source's (the second case); the extend opens and closes on its own, apart from its source: both open at once, and the source closed while the extend stays open (the first, decided on #3250). |  |
| 209 | Can open hint in read only mode | principle case | `INHERITANCE-1.4: read-only, a reader opens hints and a solution, and an action that only opens a hint acts; nothing else changes`, `hint.open: a hint is headed by its title, else Hint` | With the host's `readOnly` flag, a reader can still open and close a hint, while the text input beside it refuses typing, which INHERITANCE-1.4 states and its case checks (the test reads the input's `disabled`, `true`, which the case reads too, and checks that typing is refused). The hint's title heading it is the second case's. |  |
