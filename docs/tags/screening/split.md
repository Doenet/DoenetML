# Screening: the split tests

Where each of the JavaScript core's `<split>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in a tag spec or under a
principle; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`split.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/split.test.ts)

The last column is the tags each test carries; neither carries any. The tests are screened against
the [`<split>`](../split.md) spec.

## [`split.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/split.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 48 | split strings | tag spec case | `split.pieces: by letter by default, by word, or by comma` | The same text split by default, by letter, by word and by comma, each piece read by its index: the case, which reads the pieces by what they show and two by index. |  |
| 88 | split dynamic string | tag spec case | `split.follows: it follows a text input, also after a reload` | A split of a text input's value follows what is typed, `hello` then `bye`: the case. |  |
