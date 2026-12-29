# Screening: the `<blockQuote>` tests

Where each of the JavaScript core's `<blockQuote>` tests went, by the line it starts on, sorted
into the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`blockQuote.md`](../blockQuote.md), or under a principle; a principle or a tag statement with no
case yet; the JavaScript core's internals; a duplicate of another test; or open, with why.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`blockQuote.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/blockQuote.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

## [`blockQuote.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/blockQuote.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 13 | preserves blank string children between inline children | open: needs a format feature | `the whitespace between a container's children`, `blockQuote.content` | The space between two `<text>`s written directly in a block quote is kept: `hello there`, not `hellothere`, which `blockQuote.content` states. The test reads it through `activeChildren`, which isn't public, but the space is what the renderer is sent (both cores send the block quote three children: the first `<text>`, the string `" "`, the second), so the row isn't internals. No case can check it yet: `shows` ignores whitespace, so `blockQuote.content: a block quote keeps the spaces between its children` passes with the space left out too, no `renders` field describes a block quote, and a block quote has no `text` to read it through (a `<p>`'s `text` is how `p.content` checks the same). | internal |
